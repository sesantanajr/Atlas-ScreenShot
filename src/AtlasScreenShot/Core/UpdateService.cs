using System;
using System.ComponentModel;
using System.Globalization;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Net;
using System.Net.Http;
using System.Security.Cryptography;
using System.Security.Principal;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;
using System.Threading.Tasks;
using Atlas.ScreenShot.Localization;

namespace Atlas.ScreenShot.Core
{
    public sealed class UpdateReleaseInfo
    {
        public string Version { get; set; } = string.Empty;
        public string TagName { get; set; } = string.Empty;
        public string ReleasePageUrl { get; set; } = string.Empty;
        public string MsiUrl { get; set; } = string.Empty;
        public string MsiFileName { get; set; } = string.Empty;
        public string PortableZipUrl { get; set; } = string.Empty;
        public string PortableZipFileName { get; set; } = string.Empty;
        public string ChecksumsUrl { get; set; } = string.Empty;
        public bool IsPrerelease { get; set; }
        public string Source { get; set; } = string.Empty;
    }

    public sealed class UpdateCheckResult
    {
        public bool UpdateAvailable { get; set; }
        public string CurrentVersion { get; set; } = string.Empty;
        public UpdateReleaseInfo LatestRelease { get; set; }
        public string ErrorMessage { get; set; }
        /// <summary>Updates are turned off (EnableAutoUpdate or AutoUpdateMode "Disabled"): not an error.</summary>
        public bool Disabled { get; set; }
    }

    /// <summary>
    /// GitHub Releases automatic & silent updater, fully governed by ADMX/ADML policies
    /// (EnableAutoUpdate, AutoUpdateMode, UpdateCheckIntervalHours, CustomUpdateUrl); stable releases only.
    /// Verifies SHA-256 against SHA256SUMS.txt before applying either a silent MSI upgrade or atomic portable swap.
    /// </summary>
    public static class UpdateService
    {
        public const string DefaultRepoSlug = UpdateRules.DefaultRepoSlug;
        private static readonly HttpClient Client = CreateHttpClient();

        private static HttpClient CreateHttpClient()
        {
            var handler = new HttpClientHandler
            {
                AllowAutoRedirect = true,
                AutomaticDecompression = DecompressionMethods.GZip | DecompressionMethods.Deflate
            };
            var client = new HttpClient(handler) { Timeout = TimeSpan.FromMinutes(6) };
            client.DefaultRequestHeaders.UserAgent.ParseAdd($"AtlasScreenShot/{App.AppVersion}");
            client.DefaultRequestHeaders.Accept.ParseAdd("application/vnd.github+json");
            return client;
        }

        public static bool IsCurrentProcessElevated()
        {
            try
            {
                using (var identity = WindowsIdentity.GetCurrent())
                {
                    if (identity == null) return false;
                    return new WindowsPrincipal(identity).IsInRole(WindowsBuiltInRole.Administrator);
                }
            }
            catch
            {
                return false;
            }
        }

        public static void CleanupOldBinaries()
        {
            try
            {
                string exePath = Environment.ProcessPath ?? Process.GetCurrentProcess().MainModule?.FileName;
                if (string.IsNullOrWhiteSpace(exePath)) return;
                string dir = Path.GetDirectoryName(exePath);
                if (string.IsNullOrEmpty(dir)) return;
                foreach (var pattern in new[] { "AtlasScreenShot.exe*.old", "AtlasGuardian.exe*.old" })
                {
                    foreach (var old in Directory.GetFiles(dir, pattern))
                    {
                        try { File.Delete(old); } catch { }
                    }
                }
            }
            catch { }
        }

        // ---- Pure rules live in UpdateRules (unit-tested); these delegates keep the public surface stable ----
        public static bool IsNewerVersion(string candidate, string current) => UpdateRules.IsNewerVersion(candidate, current);
        public static Version ParseSemVer(string raw) => UpdateRules.ParseSemVer(raw);
        public static int? CompareSemVer(string a, string b) => UpdateRules.CompareSemVer(a, b);
        public static string ExtractVersionFromReleaseUrl(string url) => UpdateRules.ExtractVersionFromReleaseUrl(url);
        public static string FindExpectedSha256(string sha256SumsContent, string fileName) => UpdateRules.FindExpectedSha256(sha256SumsContent, fileName);
        public static bool TryResolveSafeUpdateEndpoint(string rawCustomUrl, out string repoSlug, out string repoBaseUrl) => UpdateRules.TryResolveSafeUpdateEndpoint(rawCustomUrl, out repoSlug, out repoBaseUrl);
        public static bool IsGitHubHost(string host) => UpdateRules.IsGitHubHost(host);
        private static bool IsGitHubBaseUrl(string baseUrl) => UpdateRules.IsGitHubBaseUrl(baseUrl);
        public static string PickLatestStableRelease(string json) => UpdateRules.PickLatestStableRelease(json);
        public static (bool Success, string Message, bool Retryable) InterpretMsiExitCode(int exitCode, string logPath) => UpdateRules.InterpretMsiExitCode(exitCode, logPath, Loc.Get("Updates_UacCancelled"));

        public static string ComputeFileSha256(string filePath)
        {
            using (var sha = SHA256.Create())
            using (var fs = File.OpenRead(filePath))
            {
                byte[] hash = sha.ComputeHash(fs);
                var sb = new StringBuilder(64);
                foreach (byte b in hash) sb.Append(b.ToString("X2"));
                return sb.ToString();
            }
        }

        public static UpdateReleaseInfo BuildReleaseInfo(string repoBaseUrl, string version, bool isPrerelease, string source)
        {
            string baseUrl = repoBaseUrl.TrimEnd('/');
            string tag = "v" + version.TrimStart('v', 'V');
            string ver = version.TrimStart('v', 'V');
            string msiName = $"Atlas-ScreenShot-{ver}-x64.msi";
            string zipName = $"Atlas-ScreenShot-{ver}-portable-x64.zip";
            string dlBase = $"{baseUrl}/releases/download/{tag}";
            return new UpdateReleaseInfo
            {
                Version = ver,
                TagName = tag,
                ReleasePageUrl = $"{baseUrl}/releases/tag/{tag}",
                MsiFileName = msiName,
                MsiUrl = $"{dlBase}/{msiName}",
                PortableZipFileName = zipName,
                PortableZipUrl = $"{dlBase}/{zipName}",
                ChecksumsUrl = $"{dlBase}/SHA256SUMS.txt",
                IsPrerelease = isPrerelease,
                Source = source
            };
        }

        /// <summary>
        /// Network, I/O and timeout errors (also as inner exceptions) are worth another try later. A package that fails
        /// verification is reported separately, as a failure that would repeat.
        /// </summary>
        internal static bool IsTransientFailure(Exception ex)
        {
            for (Exception e = ex; e != null; e = e.InnerException)
            {
                if (e is HttpRequestException || e is IOException || e is System.Net.Sockets.SocketException
                    || e is TimeoutException || e is OperationCanceledException)
                    return true;
            }
            return false;
        }

        /// <summary>
        /// Automatic installs of one version are tried at most every 12 hours: a version that keeps failing (no network,
        /// a busy machine) is not retried on every check.
        /// </summary>
        internal static bool IsAutoUpdateAttemptDue(string lastVersion, string lastAttemptUtc, string version, DateTime nowUtc)
        {
            if (!string.Equals(lastVersion, version, StringComparison.OrdinalIgnoreCase))
                return true;
            return !DateTime.TryParse(lastAttemptUtc, CultureInfo.InvariantCulture, DateTimeStyles.RoundtripKind, out DateTime last) ||
                   nowUtc - last.ToUniversalTime() > TimeSpan.FromHours(12);
        }

        public static bool ShouldCheckNow()
        {
            var eff = ConfigStore.Effective;
            if (!eff.EnableAutoUpdate || eff.AutoUpdateMode == "Disabled" || eff.AutoUpdateMode == "ManualOnly")
                return false;
            if (string.IsNullOrWhiteSpace(eff.LastUpdateCheckUtc)) return true;
            if (!DateTime.TryParse(eff.LastUpdateCheckUtc, out var lastUtc)) return true;
            return (DateTime.UtcNow - lastUtc.ToUniversalTime()).TotalHours >= eff.UpdateCheckIntervalHours;
        }

        public static async Task<UpdateCheckResult> CheckForUpdatesAsync(CancellationToken ct = default)
        {
            var eff = ConfigStore.Effective;
            var res = new UpdateCheckResult { CurrentVersion = App.AppVersion };
            if (!eff.EnableAutoUpdate || eff.AutoUpdateMode == "Disabled")
            {
                res.ErrorMessage = "Updates disabled by policy.";
                res.Disabled = true;
                return res;
            }

            try
            {
                if (!TryResolveSafeUpdateEndpoint(eff.CustomUpdateUrl, out string repoSlug, out string repoUrl))
                {
                    res.ErrorMessage = "Invalid or non-HTTPS CustomUpdateUrl rejected for security.";
                    return res;
                }

                UpdateReleaseInfo found = null;

                // Only stable production releases are installed (there is no Preview channel since 1.2.6).
                // Strategy 1: "/releases/latest" redirect (GitHub and GitHub-compatible mirrors; no API rate limit).
                // Mirrors are discovered from THEIR OWN redirect, so version and download always come from one source.
                try
                {
                    using (var req = new HttpRequestMessage(HttpMethod.Head, $"{repoUrl}/releases/latest"))
                    using (var resp = await Client.SendAsync(req, ct))
                    {
                        string finalUri = resp.RequestMessage?.RequestUri?.ToString();
                        string ver = ExtractVersionFromReleaseUrl(finalUri);
                        // The version comes from the redirect target, as before: a static mirror may answer the
                        // tag URL itself with an error, so its status code is not required to be a success.
                        if (!string.IsNullOrEmpty(ver))
                            found = BuildReleaseInfo(repoUrl, ver, false, "github-redirect");
                    }
                }
                catch { }

                // Strategy 2: GitHub REST API "latest release" (fallback for github.com only)
                if (found == null && repoSlug != null && IsGitHubBaseUrl(repoUrl))
                {
                    string apiUrl = $"https://api.github.com/repos/{repoSlug}/releases/latest";

                    using (var resp = await Client.GetAsync(apiUrl, ct))
                    {
                        if (resp.IsSuccessStatusCode)
                        {
                            string json = await resp.Content.ReadAsStringAsync();
                            string latest = PickLatestStableRelease(json);
                            if (latest != null)
                                found = BuildReleaseInfo(repoUrl, latest, false, "github-api");
                        }
                        else
                        {
                            res.ErrorMessage = $"Update server answered HTTP {(int)resp.StatusCode}.";
                        }
                    }
                }

                // Only a conclusive answer postpones the next check; a failed or rate-limited check retries sooner.
                if (found != null)
                {
                    ConfigStore.UserSettings.LastUpdateCheckUtc = DateTime.UtcNow.ToString("O");
                    ConfigStore.Save(raiseEvent: false);
                }

                res.LatestRelease = found;
                res.UpdateAvailable = found != null && IsNewerVersion(found.Version, App.AppVersion);
            }
            catch (Exception ex)
            {
                res.ErrorMessage = ex.Message;
            }

            return res;
        }

        public static async Task<(bool Success, string Message, bool Retryable)> DownloadAndApplyUpdateAsync(
            UpdateReleaseInfo release,
            bool silent,
            Action<int, string> progress = null,
            CancellationToken ct = default)
        {
            if (release == null) return (false, "No release info.", false);
            if (release.IsPrerelease || !UpdateRules.IsStableVersion(release.Version))
                return (false, "Only stable production releases are installed.", false);

            bool useMsi = SelfInstallerService.IsMachineMsiInstalled();
            string downloadUrl = useMsi ? release.MsiUrl : release.PortableZipUrl;
            string fileName = Path.GetFileName(useMsi ? release.MsiFileName : release.PortableZipFileName);
            if (!downloadUrl.StartsWith("https://", StringComparison.OrdinalIgnoreCase) ||
                !release.ChecksumsUrl.StartsWith("https://", StringComparison.OrdinalIgnoreCase))
            {
                return (false, "Insecure non-HTTPS update URL blocked.", false);
            }

            CleanupStaleStagingFolders();

            string baseStage = Path.Combine(GetUpdatesRoot(), $"{release.Version}-{Guid.NewGuid():N}");
            Directory.CreateDirectory(baseStage);
            string packagePath = Path.Combine(baseStage, fileName);
            FileStream packageLock = null;

            try
            {
                progress?.Invoke(10, $"Downloading {fileName}...");
                try
                {
                    await DownloadFileAsync(downloadUrl, packagePath, p => progress?.Invoke(10 + (int)(p * 0.65), $"Downloading {fileName} ({p}%)..."), ct);
                }
                catch (Exception ex) when (ex is HttpRequestException || ex is IOException || (ex is TaskCanceledException && !ct.IsCancellationRequested))
                {
                    return (false, "Download failed: " + ex.Message, true);
                }

                // Keep the package open (deny write/delete) from hashing until the installer has read it, so the file
                // that was verified is exactly the file that gets installed.
                packageLock = new FileStream(packagePath, FileMode.Open, FileAccess.Read, FileShare.Read);

                // Integrity: SHA-256 against SHA256SUMS.txt (constant-time comparison)
                progress?.Invoke(78, "Verifying SHA-256 checksum...");
                string sumsText;
                try
                {
                    using (var sumsResp = await Client.GetAsync(release.ChecksumsUrl, ct))
                    {
                        sumsResp.EnsureSuccessStatusCode();
                        sumsText = await sumsResp.Content.ReadAsStringAsync();
                    }
                }
                catch (Exception ex) when (ex is HttpRequestException || (ex is TaskCanceledException && !ct.IsCancellationRequested))
                {
                    return (false, "Could not download SHA256SUMS.txt: " + ex.Message, true);
                }

                string expectedHash = FindExpectedSha256(sumsText, fileName);
                if (string.IsNullOrEmpty(expectedHash))
                    return (false, $"SHA256SUMS.txt did not contain an entry for {fileName}.", false);

                string actualHash = ComputeStreamSha256(packageLock);
                byte[] expectedBytes = Encoding.ASCII.GetBytes(expectedHash.ToUpperInvariant());
                byte[] actualBytes = Encoding.ASCII.GetBytes(actualHash.ToUpperInvariant());
                if (!CryptographicOperations.FixedTimeEquals(expectedBytes, actualBytes))
                    return (false, $"SHA-256 verification failed! Expected {expectedHash}, got {actualHash}.", false);

                progress?.Invoke(88, "Installing verified update...");
                if (useMsi)
                    return await ApplyMsiUpdateAsync(packagePath, release.Version, silent, ct);

                return ApplyPortableUpdate(packageLock, baseStage, release.Version);
            }
            catch (Exception ex)
            {
                // A dropped connection or a timeout may work next time: only failures that would repeat block the version
                return (false, ex.Message, IsTransientFailure(ex));
            }
            finally
            {
                try { packageLock?.Dispose(); } catch { }
            }
        }

        private static string GetUpdatesRoot()
        {
            return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "AtlasScreenShot", "Updates");
        }

        private static string GetLogsRoot()
        {
            // Always the account's own profile. For SYSTEM (the machine updater task, Intune) that is
            // C:\Windows\System32\config\systemprofile\AppData\Local, which only SYSTEM and administrators can write:
            // in a shared folder such as ProgramData a standard user could prepare links where a SYSTEM process writes.
            string dir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "AtlasScreenShot", "Logs");
            Directory.CreateDirectory(dir);
            return dir;
        }

        /// <summary>Removes staging folders older than a day (previously they accumulated forever).</summary>
        public static void CleanupStaleStagingFolders()
        {
            try
            {
                string root = GetUpdatesRoot();
                if (!Directory.Exists(root)) return;
                foreach (var dir in Directory.GetDirectories(root))
                {
                    try
                    {
                        if (DateTime.UtcNow - Directory.GetCreationTimeUtc(dir) > TimeSpan.FromDays(1))
                            Directory.Delete(dir, true);
                    }
                    catch { }
                }
            }
            catch { }
        }

        private static string ComputeStreamSha256(Stream stream)
        {
            stream.Position = 0;
            using (var sha = SHA256.Create())
            {
                byte[] hash = sha.ComputeHash(stream);
                stream.Position = 0;
                var sb = new StringBuilder(64);
                foreach (byte b in hash) sb.Append(b.ToString("X2"));
                return sb.ToString();
            }
        }

        private static async Task DownloadFileAsync(string url, string destination, Action<int> onPercent, CancellationToken ct)
        {
            using (var resp = await Client.GetAsync(url, HttpCompletionOption.ResponseHeadersRead, ct))
            {
                resp.EnsureSuccessStatusCode();
                long total = resp.Content.Headers.ContentLength ?? -1L;
                using (var src = await resp.Content.ReadAsStreamAsync())
                using (var dst = new FileStream(destination, FileMode.Create, FileAccess.Write, FileShare.None))
                {
                    byte[] buffer = new byte[81920];
                    long readTotal = 0;
                    int read;
                    while ((read = await src.ReadAsync(buffer, 0, buffer.Length, ct)) > 0)
                    {
                        await dst.WriteAsync(buffer, 0, read, ct);
                        readTotal += read;
                        if (total > 0)
                            onPercent?.Invoke((int)Math.Min(100, (readTotal * 100L) / total));
                    }
                }
            }
            onPercent?.Invoke(100);
        }

        private static async Task<(bool, string, bool)> ApplyMsiUpdateAsync(string msiPath, string version, bool silent, CancellationToken ct)
        {
            bool isElevated = IsCurrentProcessElevated();
            string uiFlag = (silent && isElevated) ? "/qn" : "/passive";
            string msiexecPath = Path.Combine(Environment.SystemDirectory, "msiexec.exe");
            string logPath = Path.Combine(GetLogsRoot(), $"msi-update-{version}-{DateTime.UtcNow:yyyyMMddHHmmss}.log");

            // Pause watchdog across processes before spawning directly verified msiexec.exe (no intermediate .cmd batch!)
            WatchdogService.BeginMaintenanceWindow(TimeSpan.FromMinutes(30));

            // When the upgrade works, the setup ends this process before it can report anything: record it first.
            if (isElevated)
                MachineUpdater.WriteStatus("installing", version, "msiexec started; the setup closes Atlas ScreenShot and installs the new version.", logPath);

            try
            {
                var psi = new ProcessStartInfo
                {
                    FileName = msiexecPath,
                    Arguments = $"/i \"{msiPath}\" {uiFlag} /norestart /l*v \"{logPath}\"",
                    UseShellExecute = !isElevated,
                    Verb = isElevated ? string.Empty : "runas",
                    WindowStyle = ProcessWindowStyle.Hidden,
                    CreateNoWindow = isElevated
                };

                using (var proc = Process.Start(psi))
                {
                    if (proc == null)
                    {
                        WatchdogService.ClearMaintenanceWindow();
                        return (false, "msiexec could not be started.", true);
                    }

                    // Wait for the real result instead of reporting success as soon as msiexec starts. When the
                    // upgrade succeeds, the MSI closes this process itself (CloseRunningApp / ForceStopRunningInstances),
                    // so reaching the code below means msiexec finished without replacing us: usually a failure.
                    using (var timeout = CancellationTokenSource.CreateLinkedTokenSource(ct))
                    {
                        timeout.CancelAfter(TimeSpan.FromMinutes(45));
                        try
                        {
                            await proc.WaitForExitAsync(timeout.Token);
                        }
                        catch (OperationCanceledException)
                        {
                            return (false, $"MSI update is still running after 45 minutes. Log: {logPath}", false);
                        }
                    }

                    var result = InterpretMsiExitCode(proc.ExitCode, logPath);
                    if (!result.Success) WatchdogService.ClearMaintenanceWindow();
                    return result;
                }
            }
            catch (Win32Exception ex) when (ex.NativeErrorCode == 1223)
            {
                WatchdogService.ClearMaintenanceWindow();
                return (false, Loc.Get("Updates_UacCancelled"), false);
            }
            catch (Exception ex)
            {
                WatchdogService.ClearMaintenanceWindow();
                return (false, ex.Message, false);
            }
        }

        private static (bool, string, bool) ApplyPortableUpdate(FileStream zipLock, string tempDir, string newVersion)
        {
            string extractDir = Path.GetFullPath(Path.Combine(tempDir, "extracted"));
            if (Directory.Exists(extractDir)) Directory.Delete(extractDir, true);
            Directory.CreateDirectory(extractDir);

            // Extract from the SAME locked stream that was hashed, with strict Zip-Slip path traversal verification
            zipLock.Position = 0;
            using (var archive = new ZipArchive(zipLock, ZipArchiveMode.Read, leaveOpen: true))
            {
                string rootPrefix = extractDir.EndsWith(Path.DirectorySeparatorChar.ToString())
                    ? extractDir
                    : extractDir + Path.DirectorySeparatorChar;

                foreach (var entry in archive.Entries)
                {
                    if (string.IsNullOrEmpty(entry.Name)) continue;
                    string destPath = Path.GetFullPath(Path.Combine(extractDir, entry.FullName));
                    if (!destPath.StartsWith(rootPrefix, StringComparison.OrdinalIgnoreCase))
                        return (false, "Blocked unsafe archive entry path inside portable update.", false);
                    Directory.CreateDirectory(Path.GetDirectoryName(destPath) ?? extractDir);
                    entry.ExtractToFile(destPath, overwrite: true);
                }
            }

            string newExe = Path.Combine(extractDir, "AtlasScreenShot.exe");
            if (!File.Exists(newExe))
                return (false, "AtlasScreenShot.exe not found inside portable update zip.", false);

            string newGuardian = Path.Combine(extractDir, "AtlasGuardian.exe");
            string currentExe = Environment.ProcessPath ?? Process.GetCurrentProcess().MainModule?.FileName;
            if (string.IsNullOrEmpty(currentExe)) return (false, "Cannot determine current executable path.", false);
            string currentDir = Path.GetDirectoryName(currentExe);
            string targetGuardian = string.IsNullOrEmpty(currentDir) ? null : Path.Combine(currentDir, "AtlasGuardian.exe");

            WatchdogService.BeginMaintenanceWindow(TimeSpan.FromMinutes(2));

            // Transactional swap: on any failure, restore both binaries so the app and its Guardian never end up
            // missing or on different versions.
            string backupExe = currentExe + ".old";
            string backupGuardian = targetGuardian != null ? targetGuardian + ".old" : null;
            bool exeMoved = false, guardianMoved = false;
            try
            {
                if (File.Exists(newGuardian) && targetGuardian != null)
                    WatchdogService.StopGuardianFromMainProcess();

                try { if (File.Exists(backupExe)) File.Delete(backupExe); } catch { }
                File.Move(currentExe, backupExe);
                exeMoved = true;
                File.Copy(newExe, currentExe, overwrite: true);

                if (File.Exists(newGuardian) && targetGuardian != null)
                {
                    if (File.Exists(targetGuardian))
                    {
                        try { if (File.Exists(backupGuardian)) File.Delete(backupGuardian); } catch { }
                        File.Move(targetGuardian, backupGuardian);
                        guardianMoved = true;
                    }
                    File.Copy(newGuardian, targetGuardian, overwrite: true);
                }
            }
            catch (Exception ex)
            {
                if (exeMoved)
                {
                    try { if (File.Exists(currentExe)) File.Delete(currentExe); } catch { }
                    try { File.Move(backupExe, currentExe); } catch { }
                }
                if (guardianMoved)
                {
                    try { if (File.Exists(targetGuardian)) File.Delete(targetGuardian); } catch { }
                    try { File.Move(backupGuardian, targetGuardian); } catch { }
                }
                WatchdogService.ClearMaintenanceWindow();
                return (false, "Portable update could not replace the binaries and was rolled back: " + ex.Message, true);
            }

            SelfInstallerService.RefreshRegisteredVersion(string.IsNullOrWhiteSpace(newVersion) ? App.AppVersion : newVersion);

            Process.Start(new ProcessStartInfo
            {
                FileName = currentExe,
                Arguments = "--background --after-update",
                UseShellExecute = true
            });
            return (true, "Portable update applied.", false);
        }
    }
}
