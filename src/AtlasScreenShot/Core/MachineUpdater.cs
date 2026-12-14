using System;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Security.Principal;
using System.Threading.Tasks;
using Microsoft.Win32;

namespace Atlas.ScreenShot.Core
{
    /// <summary>Last result of the machine updater task, as recorded under HKLM\Software\AtlasScreenShot\Updater.</summary>
    public sealed class MachineUpdaterStatus
    {
        /// <summary>checking, up-to-date, disabled, skipped, installing, installed or failed.</summary>
        public string State { get; set; } = string.Empty;
        public string Version { get; set; } = string.Empty;
        public string Message { get; set; } = string.Empty;
        public string LogPath { get; set; } = string.Empty;
        public DateTime? LastRunUtc { get; set; }
    }

    /// <summary>
    /// Silent updates of per-machine (MSI) installs: no UAC prompt, no installer window, no notification.
    /// The MSI registers the on-demand scheduled task <see cref="TaskPath"/>, which runs
    /// "AtlasScreenShot.exe --update --silent" as SYSTEM and which any signed-in user may start; the app starts it
    /// when an update is due and none of its windows is open. Whatever that task decides comes from HKLM (policies and
    /// MSI defaults) and from the update source, never from the user who started it. It writes only in SYSTEM's own
    /// profile (downloads, msiexec logs) and records its last result here, in HKLM, where users can read it.
    /// </summary>
    public static class MachineUpdater
    {
        public const string TaskPath = @"\AtlasScreenShot\AtlasScreenShot-Updater";
        private const string StatusKeyPath = @"Software\AtlasScreenShot\Updater";
        private const string UserKeyPath = @"Software\AtlasScreenShot";

        /// <summary>
        /// HKCU value read by AtlasGuardian: once the setup has finished, reopen the app in this session even when it
        /// does not start with Windows (the user had it open when the update began).
        /// </summary>
        public const string RelaunchRequestValue = "RelaunchAfterSetupUtcTicks";

        /// <summary>A package that failed verification is not downloaded again for this long.</summary>
        private static readonly TimeSpan BlockedVersionDuration = TimeSpan.FromHours(24);

        public static bool IsRunningAsSystem()
        {
            try
            {
                using (var identity = WindowsIdentity.GetCurrent())
                    return identity.IsSystem;
            }
            catch
            {
                return false;
            }
        }

        /// <summary>Starts the SYSTEM updater task; false when it is missing or this user may not start it.</summary>
        public static bool TryStart(out string error)
        {
            error = null;
            try
            {
                var psi = new ProcessStartInfo(Path.Combine(Environment.SystemDirectory, "schtasks.exe"), $"/run /tn \"{TaskPath}\"")
                {
                    UseShellExecute = false,
                    CreateNoWindow = true,
                    RedirectStandardOutput = true,
                    RedirectStandardError = true
                };
                using (var p = Process.Start(psi))
                {
                    if (p == null)
                    {
                        error = "schtasks.exe could not be started.";
                        return false;
                    }

                    var stdout = p.StandardOutput.ReadToEndAsync();
                    var stderr = p.StandardError.ReadToEndAsync();
                    if (!p.WaitForExit(15000))
                    {
                        try { p.Kill(); } catch { }
                        error = "schtasks.exe did not answer within 15 seconds.";
                        return false;
                    }

                    if (p.ExitCode == 0) return true;
                    error = $"schtasks.exe exit code {p.ExitCode}: {(stderr.Result + " " + stdout.Result).Trim()}";
                    return false;
                }
            }
            catch (Exception ex)
            {
                error = ex.Message;
                return false;
            }
        }

        public static Task<(bool Started, string Error)> TryStartAsync()
        {
            return Task.Run(() =>
            {
                bool started = TryStart(out string error);
                return (started, error);
            });
        }

        /// <summary>Asks AtlasGuardian to reopen the app in this user's session once the setup has finished.</summary>
        public static void RequestRelaunchAfterSetup()
        {
            try
            {
                using (var key = Registry.CurrentUser.CreateSubKey(UserKeyPath))
                    key?.SetValue(RelaunchRequestValue, DateTime.UtcNow.Ticks.ToString(CultureInfo.InvariantCulture), RegistryValueKind.String);
            }
            catch { }
        }

        public static MachineUpdaterStatus ReadStatus()
        {
            try
            {
                using (var key = Registry.LocalMachine.OpenSubKey(StatusKeyPath))
                {
                    if (key == null) return null;
                    var status = new MachineUpdaterStatus
                    {
                        State = key.GetValue("State")?.ToString() ?? string.Empty,
                        Version = key.GetValue("Version")?.ToString() ?? string.Empty,
                        Message = key.GetValue("Message")?.ToString() ?? string.Empty,
                        LogPath = key.GetValue("LogPath")?.ToString() ?? string.Empty
                    };
                    if (DateTime.TryParse(key.GetValue("LastRunUtc")?.ToString(), CultureInfo.InvariantCulture,
                            DateTimeStyles.AssumeUniversal | DateTimeStyles.AdjustToUniversal, out DateTime lastRun))
                        status.LastRunUtc = lastRun;
                    return status;
                }
            }
            catch
            {
                return null;
            }
        }

        /// <summary>Records the updater's state. Only SYSTEM or an elevated administrator can write it; otherwise ignored.</summary>
        internal static void WriteStatus(string state, string version, string message, string logPath = null)
        {
            try
            {
                using (var key = Registry.LocalMachine.CreateSubKey(StatusKeyPath))
                {
                    if (key == null) return;
                    key.SetValue("State", state ?? string.Empty, RegistryValueKind.String);
                    key.SetValue("Version", version ?? string.Empty, RegistryValueKind.String);
                    key.SetValue("Message", Truncate(message, 600), RegistryValueKind.String);
                    key.SetValue("LastRunUtc", DateTime.UtcNow.ToString("O", CultureInfo.InvariantCulture), RegistryValueKind.String);
                    if (logPath != null) key.SetValue("LogPath", logPath, RegistryValueKind.String);
                }
            }
            catch { }
        }

        /// <summary>True while <paramref name="version"/> is blocked after its package failed verification.</summary>
        internal static bool IsVersionBlocked(string version)
        {
            try
            {
                using (var key = Registry.LocalMachine.OpenSubKey(StatusKeyPath))
                {
                    if (key == null) return false;
                    return IsBlocked(key.GetValue("BlockedVersion")?.ToString(), key.GetValue("BlockedUntilUtcTicks")?.ToString(), version, DateTime.UtcNow);
                }
            }
            catch
            {
                return false;
            }
        }

        internal static bool IsBlocked(string blockedVersion, string blockedUntilUtcTicks, string version, DateTime nowUtc)
        {
            if (string.IsNullOrEmpty(version) || !string.Equals(blockedVersion, version, StringComparison.OrdinalIgnoreCase))
                return false;
            return long.TryParse(blockedUntilUtcTicks, NumberStyles.Integer, CultureInfo.InvariantCulture, out long until) &&
                   nowUtc.Ticks < until;
        }

        internal static void BlockVersion(string version)
        {
            try
            {
                using (var key = Registry.LocalMachine.CreateSubKey(StatusKeyPath))
                {
                    if (key == null) return;
                    key.SetValue("BlockedVersion", version ?? string.Empty, RegistryValueKind.String);
                    key.SetValue("BlockedUntilUtcTicks", (DateTime.UtcNow + BlockedVersionDuration).Ticks.ToString(CultureInfo.InvariantCulture), RegistryValueKind.String);
                }
            }
            catch { }
        }

        private static string Truncate(string value, int max)
        {
            if (string.IsNullOrEmpty(value)) return string.Empty;
            return value.Length <= max ? value : value.Substring(0, max);
        }
    }
}
