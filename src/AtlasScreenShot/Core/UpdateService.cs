using System;
using System.ComponentModel;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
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
    }

    /// <summary>
    /// GitHub Releases automatic & silent updater, fully governed by ADMX/ADML policies
    /// (EnableAutoUpdate, AutoUpdateMode, UpdateCheckIntervalHours, UpdateChannel, CustomUpdateUrl).
    /// Verifies SHA-256 against SHA256SUMS.txt before applying either a silent MSI upgrade or atomic portable swap.
    /// </summary>
    public static class UpdateService
    {
        public const string DefaultRepoSlug = "sesantanajr/Atlas-ScreenShot";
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

        public static bool IsNewerVersion(string candidate, string current)
        {
            var vCand = ParseSemVer(candidate);
            var vCur = ParseSemVer(current);
            if (vCand == null || vCur == null) return false;
            return vCand > vCur;
        }

        public static Version ParseSemVer(string raw)
        {
            if (string.IsNullOrWhiteSpace(raw)) return null;
            var m = Regex.Match(raw.Trim(), @"v?(?<ver>\d+\.\d+(?:\.\d+)?(?:\.\d+)?)", RegexOptions.IgnoreCase);
            if (!m.Success) return null;
            return Version.TryParse(m.Groups["ver"].Value, out var v) ? v : null;
        }

        public static string ExtractVersionFromReleaseUrl(string url)
        {
            if (string.IsNullOrWhiteSpace(url)) return null;
            var m = Regex.Match(url, @"/releases/tag/v?(?<v>\d+\.\d+(?:\.\d+)?(?:\.\d+)?)", RegexOptions.IgnoreCase);
            return m.Success ? m.Groups["v"].Value : null;
        }

        public static string FindExpectedSha256(string sha256SumsContent, string fileName)
        {
            if (string.IsNullOrWhiteSpace(sha256SumsContent) || string.IsNullOrWhiteSpace(fileName)) return null;
            foreach (var rawLine in sha256SumsContent.Split(new[] { '\r', '\n' }, StringSplitOptions.RemoveEmptyEntries))
            {
                var m = Regex.Match(rawLine.Trim(), @"^(?<hash>[0-9a-fA-F]{64})\s+\*?(?<name>.+)$");
                if (m.Success && m.Groups["name"].Value.Trim().Equals(fileName, StringComparison.OrdinalIgnoreCase))
                    return m.Groups["hash"].Value.ToUpperInvariant();
            }
            return null;
        }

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

        public static bool ShouldCheckNow()
        {
            var eff = ConfigStore.Effective;
            if (!eff.EnableAutoUpdate || eff.AutoUpdateMode == "Disabled" || eff.AutoUpdateMode == "ManualOnly")
                return false;
            if (string.IsNullOrWhiteSpace(eff.LastUpdateCheckUtc)) return true;
            if (!DateTime.TryParse(eff.LastUpdateCheckUtc, out var lastUtc)) return true;
            return (DateTime.UtcNow - lastUtc.ToUniversalTime()).TotalHours >= eff.UpdateCheckIntervalHours;
        }

        /// <summary>
        /// Validates a custom update source: allows either a clean GitHub "owner/repo" slug or an explicit HTTPS URL.
        /// Rejects plain HTTP, file://, UNC, or script URIs to prevent MITM supply-chain tampering.
        /// </summary>
        public static bool TryResolveSafeUpdateEndpoint(string rawCustomUrl, out string repoSlug, out string repoBaseUrl)
        {
            repoSlug = DefaultRepoSlug;
            repoBaseUrl = $"https://github.com/{DefaultRepoSlug}";
            if (string.IsNullOrWhiteSpace(rawCustomUrl)) return true;

            string custom = rawCustomUrl.Trim().TrimEnd('/');
            if (custom.Contains("://") || custom.StartsWith(@"\\", StringComparison.OrdinalIgnoreCase))
            {
                if (Uri.TryCreate(custom, UriKind.Absolute, out var uri) &&
                    uri.Scheme.Equals("https", StringComparison.OrdinalIgnoreCase))
                {
                    repoBaseUrl = custom;
                    return true;
                }
                return false;
            }

            if (Regex.IsMatch(custom, @"^[A-Za-z0-9_.\-]+/[A-Za-z0-9_.\-]+$"))
            {
                repoSlug = custom;
                repoBaseUrl = $"https://github.com/{repoSlug}";
                return true;
            }
            return false;
        }

        public static async Task<UpdateCheckResult> CheckForUpdatesAsync(CancellationToken ct = default)
        {
            var eff = ConfigStore.Effective;
            var res = new UpdateCheckResult { CurrentVersion = App.AppVersion };
            if (!eff.EnableAutoUpdate || eff.AutoUpdateMode == "Disabled")
            {
                res.ErrorMessage = "Updates disabled by policy.";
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
                bool includePreview = string.Equals(eff.UpdateChannel, "Preview", StringComparison.OrdinalIgnoreCase);

                // Strategy 1: GitHub Releases redirect URL (zero API rate-limit issues on corporate NATs)
                if (!includePreview && repoUrl.IndexOf("github.com", StringComparison.OrdinalIgnoreCase) >= 0)
                {
                    try
                    {
                        using (var req = new HttpRequestMessage(HttpMethod.Head, $"{repoUrl}/releases/latest"))
                        using (var resp = await Client.SendAsync(req, ct))
                        {
                            string finalUri = resp.RequestMessage?.RequestUri?.ToString();
                            string ver = ExtractVersionFromReleaseUrl(finalUri);
                            if (!string.IsNullOrEmpty(ver))
                                found = BuildReleaseInfo(repoUrl, ver, false, "github-redirect");
                        }
                    }
                    catch { }
                }

                // Strategy 2: GitHub REST API (supports Preview channel & custom mirrors)
                if (found == null)
                {
                    string apiUrl = repoUrl.IndexOf("api.github.com", StringComparison.OrdinalIgnoreCase) >= 0
                        ? repoUrl
                        : includePreview
                            ? $"https://api.github.com/repos/{repoSlug}/releases?per_page=5"
                            : $"https://api.github.com/repos/{repoSlug}/releases/latest";

                    using (var resp = await Client.GetAsync(apiUrl, ct))
                    {
                        if (resp.IsSuccessStatusCode)
                        {
                            string json = await resp.Content.ReadAsStringAsync();
                            var mTag = Regex.Match(json, @"""tag_name""\s*:\s*""v?(?<v>\d+\.\d+(?:\.\d+)?(?:\.\d+)?)""", RegexOptions.IgnoreCase);
                            if (mTag.Success)
                            {
                                bool pre = Regex.IsMatch(json, @"""prerelease""\s*:\s*true", RegexOptions.IgnoreCase);
                                found = BuildReleaseInfo(repoUrl, mTag.Groups["v"].Value, pre, "github-api");
                            }
                        }
                    }
                }

                ConfigStore.UserSettings.LastUpdateCheckUtc = DateTime.UtcNow.ToString("O");
                ConfigStore.Save(raiseEvent: false);

                res.LatestRelease = found;
                res.UpdateAvailable = found != null && IsNewerVersion(found.Version, App.AppVersion);
            }
            catch (Exception ex)
            {
                res.ErrorMessage = ex.Message;
            }

            return res;
        }

        public static async Task<(bool Success, string Message)> DownloadAndApplyUpdateAsync(
            UpdateReleaseInfo release,
            bool silent,
            Action<int, string> progress = null,
            CancellationToken ct = default)
        {
            if (release == null) return (false, "No release info.");

            bool useMsi = SelfInstallerService.IsMachineMsiInstalled();
            string downloadUrl = useMsi ? release.MsiUrl : release.PortableZipUrl;
            string fileName = Path.GetFileName(useMsi ? release.MsiFileName : release.PortableZipFileName);
            if (!downloadUrl.StartsWith("https://", StringComparison.OrdinalIgnoreCase) ||
                !release.ChecksumsUrl.StartsWith("https://", StringComparison.OrdinalIgnoreCase))
            {
                return (false, "Insecure non-HTTPS update URL blocked.");
            }

            string baseStage = Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                "AtlasScreenShot",
                "Updates",
                $"{release.Version}-{Guid.NewGuid():N}");
            Directory.CreateDirectory(baseStage);
            string packagePath = Path.Combine(baseStage, fileName);

            try
            {
                progress?.Invoke(10, $"Downloading {fileName}...");
                await DownloadFileAsync(downloadUrl, packagePath, p => progress?.Invoke(10 + (int)(p * 0.65), $"Downloading {fileName} ({p}%)..."), ct);

                // Verify SHA-256 against SHA256SUMS.txt using constant-time byte comparison
                progress?.Invoke(78, "Verifying SHA-256 checksum...");
                string sumsText;
                using (var sumsResp = await Client.GetAsync(release.ChecksumsUrl, ct))
                {
                    sumsResp.EnsureSuccessStatusCode();
                    sumsText = await sumsResp.Content.ReadAsStringAsync();
                }
                string expectedHash = FindExpectedSha256(sumsText, fileName);
                if (string.IsNullOrEmpty(expectedHash))
                    return (false, $"SHA256SUMS.txt did not contain an entry for {fileName}.");

                string actualHash = ComputeFileSha256(packagePath);
                byte[] expectedBytes = Encoding.ASCII.GetBytes(expectedHash.ToUpperInvariant());
                byte[] actualBytes = Encoding.ASCII.GetBytes(actualHash.ToUpperInvariant());
                if (!CryptographicOperations.FixedTimeEquals(expectedBytes, actualBytes))
                {
                    try { File.Delete(packagePath); } catch { }
                    return (false, $"SHA-256 verification failed! Expected {expectedHash}, got {actualHash}.");
                }

                progress?.Invoke(88, "Installing verified update...");

                if (useMsi)
                {
                    return ApplyMsiUpdate(packagePath, silent);
                }
                else
                {
                    return ApplyPortableUpdate(packagePath, baseStage, release.Version, silent);
                }
            }
            catch (Exception ex)
            {
                return (false, ex.Message);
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

        private static (bool, string) ApplyMsiUpdate(string msiPath, bool silent)
        {
            bool isElevated = IsCurrentProcessElevated();
            string uiFlag = (silent && isElevated) ? "/qn" : "/passive";
            string msiexecPath = Path.Combine(Environment.SystemDirectory, "msiexec.exe");

            // Pause watchdog across processes before spawning directly verified msiexec.exe (no intermediate .cmd batch!)
            WatchdogService.BeginMaintenanceWindow(TimeSpan.FromMinutes(3));

            try
            {
                var psi = new ProcessStartInfo
                {
                    FileName = msiexecPath,
                    Arguments = $"/i \"{msiPath}\" {uiFlag} /norestart",
                    UseShellExecute = !isElevated,
                    Verb = isElevated ? string.Empty : "runas",
                    WindowStyle = ProcessWindowStyle.Hidden,
                    CreateNoWindow = isElevated
                };
                Process.Start(psi);
                return (true, "MSI update started.");
            }
            catch (Win32Exception ex) when (ex.NativeErrorCode == 1223)
            {
                WatchdogService.ClearMaintenanceWindow();
                return (false, Loc.Get("Updates_UacCancelled"));
            }
            catch (Exception ex)
            {
                WatchdogService.ClearMaintenanceWindow();
                return (false, ex.Message);
            }
        }

        private static (bool, string) ApplyPortableUpdate(string zipPath, string tempDir, string newVersion, bool silent)
        {
            string extractDir = Path.GetFullPath(Path.Combine(tempDir, "extracted"));
            if (Directory.Exists(extractDir)) Directory.Delete(extractDir, true);
            Directory.CreateDirectory(extractDir);

            // Extract with strict Zip-Slip path traversal verification
            using (var archive = ZipFile.OpenRead(zipPath))
            {
                string rootPrefix = extractDir.EndsWith(Path.DirectorySeparatorChar.ToString())
                    ? extractDir
                    : extractDir + Path.DirectorySeparatorChar;

                foreach (var entry in archive.Entries)
                {
                    if (string.IsNullOrEmpty(entry.Name)) continue;
                    string destPath = Path.GetFullPath(Path.Combine(extractDir, entry.FullName));
                    if (!destPath.StartsWith(rootPrefix, StringComparison.OrdinalIgnoreCase))
                        return (false, "Blocked unsafe archive entry path inside portable update.");
                    Directory.CreateDirectory(Path.GetDirectoryName(destPath) ?? extractDir);
                    entry.ExtractToFile(destPath, overwrite: true);
                }
            }

            string newExe = Path.Combine(extractDir, "AtlasScreenShot.exe");
            if (!File.Exists(newExe))
                return (false, "AtlasScreenShot.exe not found inside portable update zip.");

            string currentExe = Environment.ProcessPath ?? Process.GetCurrentProcess().MainModule?.FileName;
            if (string.IsNullOrEmpty(currentExe)) return (false, "Cannot determine current executable path.");

            WatchdogService.BeginMaintenanceWindow(TimeSpan.FromMinutes(2));

            string backupExe = currentExe + ".old";
            try { if (File.Exists(backupExe)) File.Delete(backupExe); } catch { }
            File.Move(currentExe, backupExe);
            File.Copy(newExe, currentExe, overwrite: true);

            // Also swap companion AtlasGuardian.exe when bundled in portable archive
            string newGuardian = Path.Combine(extractDir, "AtlasGuardian.exe");
            string currentDir = Path.GetDirectoryName(currentExe);
            if (File.Exists(newGuardian) && !string.IsNullOrEmpty(currentDir))
            {
                string targetGuardian = Path.Combine(currentDir, "AtlasGuardian.exe");
                try
                {
                    WatchdogService.StopGuardianFromMainProcess();
                    if (File.Exists(targetGuardian))
                    {
                        string oldGuardian = targetGuardian + ".old";
                        try { if (File.Exists(oldGuardian)) File.Delete(oldGuardian); } catch { }
                        try { File.Move(targetGuardian, oldGuardian); } catch { }
                    }
                    File.Copy(newGuardian, targetGuardian, overwrite: true);
                }
                catch { }
            }

            SelfInstallerService.RefreshRegisteredVersion(string.IsNullOrWhiteSpace(newVersion) ? App.AppVersion : newVersion);

            Process.Start(new ProcessStartInfo
            {
                FileName = currentExe,
                Arguments = "--background",
                UseShellExecute = true
            });
            return (true, "Portable update applied.");
        }
    }
}
