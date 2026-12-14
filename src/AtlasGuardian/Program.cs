using System;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Security.AccessControl;
using System.Security.Principal;
using System.Text.RegularExpressions;
using System.Threading;
using Microsoft.Win32;
using Atlas.ScreenShot.Shared;

namespace Atlas.Guardian
{
    internal static class Program
    {
        private const string PolicyRegPath = @"Software\Policies\AtlasScreenShot";
        private const string DefaultsRegPath = @"Software\AtlasScreenShot\Defaults";
        private const string MaintenanceRegPath = @"Software\AtlasScreenShot";
        private const string MaintenanceUntilValue = "MaintenanceUntilUtcTicks";
        // HKLM value the MSI writes when an install/upgrade/repair finishes, and the per-user (HKCU) copy once handled.
        private const string SetupMarkerValue = "LastSetupUtcTicks";
        private const string SetupSeenValue = "LastSetupSeenUtcTicks";
        // HKCU value the app writes right before it starts the SYSTEM updater task (MachineUpdater.RelaunchRequestValue).
        private const string RelaunchRequestValue = "RelaunchAfterSetupUtcTicks";

        private const int SM_SHUTTINGDOWN = 0x2000;
        private const uint DACL_SECURITY_INFORMATION = 0x00000004;
        private const int PROCESS_ALL_ACCESS = 0x001FFFFF;
        // SYNCHRONIZE | READ_CONTROL | PROCESS_QUERY_LIMITED_INFORMATION (omits PROCESS_TERMINATE & PROCESS_SUSPEND_RESUME)
        private const int PROCESS_SAFE_READ_RIGHTS = 0x00121000;

        private const uint CREATE_NEW_PROCESS_GROUP = 0x00000200;
        private const uint DETACHED_PROCESS = 0x00000008;
        private const uint CREATE_BREAKAWAY_FROM_JOB = 0x01000000;

        private static volatile bool _sessionEnding;

        [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
        private struct STARTUPINFO
        {
            public int cb;
            public string lpReserved;
            public string lpDesktop;
            public string lpTitle;
            public int dwX, dwY, dwXSize, dwYSize, dwXCountChars, dwYCountChars, dwFillAttribute, dwFlags;
            public short wShowWindow, cbReserved2;
            public IntPtr lpReserved2, hStdInput, hStdOutput, hStdError;
        }

        [StructLayout(LayoutKind.Sequential)]
        private struct PROCESS_INFORMATION
        {
            public IntPtr hProcess;
            public IntPtr hThread;
            public int dwProcessId;
            public int dwThreadId;
        }

        [DllImport("user32.dll")]
        private static extern int GetSystemMetrics(int nIndex);

        [DllImport("kernel32.dll")]
        private static extern IntPtr GetCurrentProcess();

        [DllImport("kernel32.dll", SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool CloseHandle(IntPtr hObject);

        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool CreateProcessW(
            string lpApplicationName,
            string lpCommandLine,
            IntPtr lpProcessAttributes,
            IntPtr lpThreadAttributes,
            [MarshalAs(UnmanagedType.Bool)] bool bInheritHandles,
            uint dwCreationFlags,
            IntPtr lpEnvironment,
            string lpCurrentDirectory,
            ref STARTUPINFO lpStartupInfo,
            out PROCESS_INFORMATION lpProcessInformation);

        [DllImport("advapi32.dll", SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool GetKernelObjectSecurity(IntPtr handle, uint securityInformation, byte[] pSecurityDescriptor, uint nLength, out uint lpnLengthNeeded);

        [DllImport("advapi32.dll", SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        private static extern bool SetKernelObjectSecurity(IntPtr handle, uint securityInformation, byte[] pSecurityDescriptor);

        [STAThread]
        private static int Main(string[] args)
        {
            try { SystemEvents.SessionEnding += (s, e) => _sessionEnding = true; } catch { }

            string sid = GetCurrentUserSidToken();
            string watchdogMutexName = $@"Local\AtlasScreenShot_Watchdog_{sid}";
            string primaryMutexName = $@"Local\AtlasScreenShot_Primary_{sid}";
            string stopEventName = $@"Local\AtlasScreenShot_StopWatchdog_{sid}";

            string baseDir = AppContext.BaseDirectory;
            string targetExe = Path.Combine(baseDir, "AtlasScreenShot.exe");
            int watchedPid = -1;
            bool isAtLogon = false;

            for (int i = 0; i < (args?.Length ?? 0); i++)
            {
                if (args[i].Equals("--pid", StringComparison.OrdinalIgnoreCase) && i + 1 < args.Length && int.TryParse(args[i + 1], out int p))
                    watchedPid = p;
                else if (args[i].Equals("--target", StringComparison.OrdinalIgnoreCase) && i + 1 < args.Length && File.Exists(args[i + 1]))
                    targetExe = args[i + 1];
                else if (args[i].Equals("--at-logon", StringComparison.OrdinalIgnoreCase))
                    isAtLogon = true;
            }

            if (!File.Exists(targetExe)) return 1;

            using (var mutex = new Mutex(false, watchdogMutexName))
            {
                bool acquired;
                try { acquired = mutex.WaitOne(0, false); }
                catch (AbandonedMutexException) { acquired = true; }
                if (!acquired) return 0;

                EventWaitHandle stopEvent = null;
                try { stopEvent = new EventWaitHandle(false, EventResetMode.ManualReset, stopEventName); } catch { }

                try
                {
                    // The setup closes the app to replace it; right after it finishes, bring the app back once
                    // (the scheduled task runs this every minute) instead of leaving it closed until the next logon.
                    bool afterSetup = TryConsumeSetupMarker();
                    // The user had the app open when it started the update: bring it back even if it does not start with Windows.
                    bool relaunchRequested = afterSetup && TryConsumeRelaunchRequest();

                    EvaluatePolicyState(out bool guardianRequired, out bool hardenDacl, out bool machineEnforced, out bool startAtLogon);

                    if ((isAtLogon || afterSetup) && (startAtLogon || relaunchRequested) && !guardianRequired && !IsShutdownAuthorized(machineEnforced))
                    {
                        if (!IsMutexActivelyOwnedByAnotherProcess(primaryMutexName))
                            StartDetachedProcess(targetExe, afterSetup ? "--background --after-update" : "--background");
                        return 0;
                    }

                    if (!guardianRequired) return ProtectionPolicyResolver.GuardianExitNotRequired;
                    if (hardenDacl) HardenCurrentProcessDacl();

                    int exitCode = 0;
                    var breaker = new RespawnBreaker(8, TimeSpan.FromMinutes(5), TimeSpan.FromMinutes(5));

                    while (true)
                    {
                        EvaluatePolicyState(out guardianRequired, out hardenDacl, out machineEnforced, out _);
                        if (!guardianRequired) { exitCode = ProtectionPolicyResolver.GuardianExitNotRequired; break; }
                        if (IsShutdownAuthorized(machineEnforced))
                            break;

                        if (!machineEnforced && stopEvent != null && stopEvent.WaitOne(0))
                            break;

                        if (WaitIfTargetAlive(watchedPid, 320))
                            continue;

                        // Target PID exited or was not provided: settle briefly for kernel handle rundown
                        Thread.Sleep(180);

                        EvaluatePolicyState(out guardianRequired, out _, out machineEnforced, out _);
                        if (!guardianRequired) { exitCode = ProtectionPolicyResolver.GuardianExitNotRequired; break; }
                        if (IsShutdownAuthorized(machineEnforced))
                            break;
                        if (!machineEnforced && stopEvent != null && stopEvent.WaitOne(0))
                            break;

                        // Check if a healthy primary AtlasScreenShot instance already owns the primary mutex
                        if (IsMutexActivelyOwnedByAnotherProcess(primaryMutexName))
                        {
                            watchedPid = FindRunningTargetPid();
                            Thread.Sleep(300);
                            continue;
                        }

                        // Sliding-window circuit breaker: quick recovery from an occasional kill, but an app that keeps
                        // crashing is no longer relaunched once per second forever (exponential pause, logged).
                        var pause = breaker.NextDelay(DateTime.UtcNow);
                        if (pause > TimeSpan.Zero)
                        {
                            ResilienceLog.Write("guardian", $"Respawn breaker tripped; pausing {pause.TotalSeconds:0}s before relaunching the app.");
                            bool stopRequested = stopEvent != null ? stopEvent.WaitOne(pause) : SleepAndFalse(pause);
                            if (stopRequested && !machineEnforced) break;
                            continue;
                        }

                        breaker.RecordSpawn(DateTime.UtcNow, afterPause: false);
                        int spawnedPid = StartDetachedProcess(targetExe, "--background");
                        if (spawnedPid > 0)
                        {
                            watchedPid = spawnedPid;
                            Thread.Sleep(450);
                        }
                        else
                        {
                            Thread.Sleep(1000);
                        }
                    }
                    return exitCode;
                }
                finally
                {
                    try { stopEvent?.Dispose(); } catch { }
                    try { mutex.ReleaseMutex(); } catch { }
                }
            }
        }

        private static bool SleepAndFalse(TimeSpan pause)
        {
            Thread.Sleep(pause);
            return false;
        }

        private static string GetCurrentUserSidToken()
        {
            try { return WindowsIdentity.GetCurrent()?.User?.Value ?? "Default"; }
            catch { return "Default"; }
        }

        private static bool WaitIfTargetAlive(int pid, int timeoutMs)
        {
            if (pid <= 0) return false;
            try
            {
                using (var proc = Process.GetProcessById(pid))
                {
                    if (proc.HasExited) return false;
                    return !proc.WaitForExit(timeoutMs);
                }
            }
            catch
            {
                return false;
            }
        }

        private static int FindRunningTargetPid()
        {
            try
            {
                // Only this Windows session: on shared PCs (fast user switching, RDS) another user's copy is not ours.
                int session;
                using (var self = Process.GetCurrentProcess()) session = self.SessionId;
                foreach (var p in Process.GetProcessesByName("AtlasScreenShot"))
                {
                    try { if (!p.HasExited && p.SessionId == session) return p.Id; }
                    catch { }
                    finally { p.Dispose(); }
                }
            }
            catch { }
            return -1;
        }

        private static bool IsMutexActivelyOwnedByAnotherProcess(string mutexName)
        {
            try
            {
                using (var probe = new Mutex(false, mutexName))
                {
                    bool weAcquired;
                    try { weAcquired = probe.WaitOne(0, false); }
                    catch (AbandonedMutexException) { weAcquired = true; }

                    if (weAcquired)
                    {
                        try { probe.ReleaseMutex(); } catch { }
                        return false; // Nobody actively owned it (or previous owner was killed)
                    }
                    return true; // Another live thread holds ownership right now
                }
            }
            catch
            {
                return false;
            }
        }

        private static int StartDetachedProcess(string exePath, string arguments)
        {
            string cmdLine = $"\"{exePath}\" {arguments}";
            string workDir = Path.GetDirectoryName(exePath) ?? AppContext.BaseDirectory;

            foreach (uint flags in new[]
            {
                CREATE_BREAKAWAY_FROM_JOB | CREATE_NEW_PROCESS_GROUP | DETACHED_PROCESS,
                CREATE_NEW_PROCESS_GROUP | DETACHED_PROCESS
            })
            {
                var si = new STARTUPINFO { cb = Marshal.SizeOf<STARTUPINFO>() };
                if (CreateProcessW(exePath, cmdLine, IntPtr.Zero, IntPtr.Zero, false, flags, IntPtr.Zero, workDir, ref si, out var pi))
                {
                    if (pi.hThread != IntPtr.Zero) CloseHandle(pi.hThread);
                    if (pi.hProcess != IntPtr.Zero) CloseHandle(pi.hProcess);
                    return pi.dwProcessId;
                }
            }

            try
            {
                var p = Process.Start(new ProcessStartInfo
                {
                    FileName = exePath,
                    Arguments = arguments,
                    WorkingDirectory = workDir,
                    UseShellExecute = false,
                    CreateNoWindow = true
                });
                return p?.Id ?? -1;
            }
            catch
            {
                return -1;
            }
        }

        /// <summary>
        /// True once per finished MSI setup (per user) when it happened recently. Also ends the updater's own
        /// maintenance window: it was opened for the installation, and left in place it would keep a protected app
        /// closed for its full length after the update.
        /// </summary>
        private static bool TryConsumeSetupMarker()
        {
            try
            {
                long setupTicks;
                using (var hklm = Registry.LocalMachine.OpenSubKey(MaintenanceRegPath))
                {
                    if (!long.TryParse(hklm?.GetValue(SetupMarkerValue)?.ToString()?.Trim(), out setupTicks)) return false;
                }

                using (var hkcu = Registry.CurrentUser.CreateSubKey(MaintenanceRegPath))
                {
                    if (hkcu == null) return false;
                    long.TryParse(hkcu.GetValue(SetupSeenValue)?.ToString()?.Trim(), out long seenTicks);
                    if (setupTicks <= seenTicks) return false;
                    hkcu.SetValue(SetupSeenValue, setupTicks.ToString(), RegistryValueKind.String);
                    hkcu.DeleteValue(MaintenanceUntilValue, throwOnMissingValue: false);
                }

                // A user who logs on much later is covered by the normal start at logon.
                return DateTime.UtcNow.Ticks - setupTicks < TimeSpan.FromHours(12).Ticks;
            }
            catch
            {
                return false;
            }
        }

        /// <summary>
        /// Consumes the relaunch request the app left before starting the SYSTEM updater task; requests older than
        /// 6 hours (an update that never happened) are dropped.
        /// </summary>
        private static bool TryConsumeRelaunchRequest()
        {
            try
            {
                using (var hkcu = Registry.CurrentUser.OpenSubKey(MaintenanceRegPath, writable: true))
                {
                    string raw = hkcu?.GetValue(RelaunchRequestValue)?.ToString();
                    if (raw == null) return false;
                    hkcu.DeleteValue(RelaunchRequestValue, throwOnMissingValue: false);
                    return long.TryParse(raw.Trim(), out long ticks) && DateTime.UtcNow.Ticks - ticks < TimeSpan.FromHours(6).Ticks;
                }
            }
            catch
            {
                return false;
            }
        }

        private static bool IsShutdownAuthorized(bool machineEnforced)
        {
            if (_sessionEnding) return true;
            try { if (GetSystemMetrics(SM_SHUTTINGDOWN) != 0) return true; } catch { }

            try
            {
                using (var hklm = Registry.LocalMachine.OpenSubKey(MaintenanceRegPath))
                {
                    string val = hklm?.GetValue("MaintenanceMode")?.ToString()?.Trim();
                    if (val == "1" || string.Equals(val, "true", StringComparison.OrdinalIgnoreCase))
                        return true;
                }
            }
            catch { }

            if (machineEnforced) return false;

            try
            {
                using (var hkcu = Registry.CurrentUser.OpenSubKey(MaintenanceRegPath))
                {
                    string raw = hkcu?.GetValue(MaintenanceUntilValue)?.ToString()?.Trim();
                    if (long.TryParse(raw, out long untilTicks) && untilTicks > DateTime.UtcNow.Ticks)
                        return true;
                }
            }
            catch { }

            return false;
        }

        private static void EvaluatePolicyState(out bool guardianRequired, out bool hardenDacl, out bool machineEnforced, out bool startAtLogon)
        {
            // Baseline mirrors ConfigStore.Load(): settings.json wins; MSI machine defaults are used only when the
            // user has no settings.json yet (previously the MSI defaults overrode the user's own choice here, while
            // the app did the opposite, which made the two processes disagree and respawn each other).
            bool preventExit = false, watchdog = false, dacl = false, autoStart = true;
            bool haveUserFile = false;
            try
            {
                string dataDir = Environment.GetEnvironmentVariable("ATLAS_SCREENSHOT_DATA");
                if (string.IsNullOrWhiteSpace(dataDir))
                    dataDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "AtlasScreenShot");
                string jsonPath = Path.Combine(dataDir, "settings.json");
                if (File.Exists(jsonPath))
                {
                    string json = File.ReadAllText(jsonPath);
                    haveUserFile = true;
                    if (TryMatchJsonBool(json, "PreventUserExit", out bool uPrev)) preventExit = uPrev;
                    if (TryMatchJsonBool(json, "EnableWatchdogGuardian", out bool uWatch)) watchdog = uWatch;
                    if (TryMatchJsonBool(json, "ProtectProcessDacl", out bool uDacl)) dacl = uDacl;
                    if (TryMatchJsonBool(json, "StartWithWindows", out bool uAuto)) autoStart = uAuto;
                }
            }
            catch { }

            if (!haveUserFile)
            {
                try
                {
                    using (var key = Registry.LocalMachine.OpenSubKey(DefaultsRegPath))
                    {
                        if (key != null)
                        {
                            int? profile = TryReadRegInt(key, "ProtectionProfile", out int prof) ? prof : (int?)null;
                            if (TryReadRegBool(key, "PreventUserExit", out bool p)) preventExit = p;
                            if (TryReadRegBool(key, "EnableWatchdogGuardian", out bool w)) watchdog = w;
                            if (TryReadRegBool(key, "ProtectProcessDacl", out bool d)) dacl = d;
                            if (TryReadRegBool(key, "AutoStart", out bool a)) autoStart = a;
                            var seeded = ProtectionPolicyResolver.ResolveMsiDefaults(profile, preventExit, watchdog, dacl, autoStart);
                            preventExit = seeded.PreventExit; watchdog = seeded.Watchdog; dacl = seeded.Dacl; autoStart = seeded.AutoStart;
                        }
                    }
                }
                catch { }
            }

            // Policy layer (HKCU then HKLM, HKLM wins), like PolicyManager: exit/Guardian protection policies are
            // enforced in every mode; StartWithWindows is only a seed in SeedDefaults mode (1).
            int? polProfile = null;
            bool? polPrevent = null, polWatch = null, polDacl = null, polAuto = null;
            bool hklmProtectionHit = false;
            bool readAutoStart = ReadPolicyEnforcementMode() != 1;
            ReadPolicyLayer(Registry.CurrentUser, readAutoStart, ref polProfile, ref polPrevent, ref polWatch, ref polDacl, ref polAuto, out _);
            ReadPolicyLayer(Registry.LocalMachine, readAutoStart, ref polProfile, ref polPrevent, ref polWatch, ref polDacl, ref polAuto, out hklmProtectionHit);

            var state = ProtectionPolicyResolver.Resolve(preventExit, watchdog, dacl, autoStart, polProfile, polPrevent, polWatch, polDacl, polAuto);
            guardianRequired = state.GuardianRequired;
            hardenDacl = state.Dacl;
            startAtLogon = state.StartAtLogon;
            machineEnforced = hklmProtectionHit && (state.PreventExit || state.Watchdog);
        }

        private static void ReadPolicyLayer(RegistryKey root, bool readAutoStart, ref int? profile, ref bool? preventExit, ref bool? watchdog, ref bool? dacl, ref bool? autoStart, out bool protectionHit)
        {
            protectionHit = false;
            try
            {
                using (var key = root.OpenSubKey(PolicyRegPath))
                {
                    if (key == null) return;
                    if (TryReadRegInt(key, "ProtectionProfile", out int prof)) { profile = prof; protectionHit = true; }
                    if (TryReadRegBool(key, "PreventUserExit", out bool p)) { preventExit = p; protectionHit = true; }
                    if (TryReadRegBool(key, "EnableWatchdogGuardian", out bool w)) { watchdog = w; protectionHit = true; }
                    if (TryReadRegBool(key, "ProtectProcessDacl", out bool d)) dacl = d;
                    if (readAutoStart && TryReadRegBool(key, "StartWithWindows", out bool a)) autoStart = a;
                }
            }
            catch { }
        }

        private static int ReadPolicyEnforcementMode()
        {
            foreach (var root in new[] { Registry.LocalMachine, Registry.CurrentUser })
            {
                try
                {
                    using (var k = root.OpenSubKey(PolicyRegPath))
                    {
                        var v = k?.GetValue("PolicyEnforcementMode");
                        if (v != null && int.TryParse(v.ToString().Trim(), out int parsed))
                            return parsed;
                    }
                }
                catch { }
            }
            return 0;
        }

        private static bool TryReadRegBool(RegistryKey key, string name, out bool value)
        {
            value = false;
            var raw = key.GetValue(name);
            if (raw == null) return false;
            if (raw is int i) { value = i != 0; return true; }
            string s = raw.ToString().Trim();
            if (s == "1" || s.Equals("true", StringComparison.OrdinalIgnoreCase)) { value = true; return true; }
            if (s == "0" || s.Equals("false", StringComparison.OrdinalIgnoreCase)) { value = false; return true; }
            return false;
        }

        private static bool TryReadRegInt(RegistryKey key, string name, out int value)
        {
            value = 0;
            var raw = key.GetValue(name);
            if (raw == null) return false;
            if (raw is int i) { value = i; return true; }
            return int.TryParse(raw.ToString().Trim(), out value);
        }

        private static bool TryMatchJsonBool(string json, string prop, out bool value)
        {
            value = false;
            var m = Regex.Match(json, $"\"{prop}\"\\s*:\\s*(true|false)", RegexOptions.IgnoreCase);
            if (!m.Success) return false;
            value = m.Groups[1].Value.Equals("true", StringComparison.OrdinalIgnoreCase);
            return true;
        }

        private static bool TryMatchJsonInt(string json, string prop, out int value)
        {
            value = 0;
            var m = Regex.Match(json, $"\"{prop}\"\\s*:\\s*(-?\\d+)", RegexOptions.IgnoreCase);
            if (!m.Success) return false;
            return int.TryParse(m.Groups[1].Value, out value);
        }

        private static void HardenCurrentProcessDacl()
        {
            try
            {
                IntPtr hProc = GetCurrentProcess();
                GetKernelObjectSecurity(hProc, DACL_SECURITY_INFORMATION, null, 0, out uint needed);
                if (needed == 0 || needed > 65536) return;

                var buffer = new byte[needed];
                if (!GetKernelObjectSecurity(hProc, DACL_SECURITY_INFORMATION, buffer, needed, out _)) return;

                var sd = new RawSecurityDescriptor(buffer, 0);
                byte rev = sd.DiscretionaryAcl != null ? sd.DiscretionaryAcl.Revision : GenericAcl.AclRevision;
                var dacl = new RawAcl(rev, 3);

                var systemSid = new SecurityIdentifier(WellKnownSidType.LocalSystemSid, null);
                var adminSid = new SecurityIdentifier(WellKnownSidType.BuiltinAdministratorsSid, null);
                dacl.InsertAce(0, new CommonAce(AceFlags.None, AceQualifier.AccessAllowed, PROCESS_ALL_ACCESS, systemSid, false, null));
                dacl.InsertAce(1, new CommonAce(AceFlags.None, AceQualifier.AccessAllowed, PROCESS_ALL_ACCESS, adminSid, false, null));

                var userSid = WindowsIdentity.GetCurrent()?.User;
                if (userSid != null && !userSid.Equals(systemSid) && !userSid.Equals(adminSid))
                    dacl.InsertAce(2, new CommonAce(AceFlags.None, AceQualifier.AccessAllowed, PROCESS_SAFE_READ_RIGHTS, userSid, false, null));

                sd.DiscretionaryAcl = dacl;
                var rawBytes = new byte[sd.BinaryLength];
                sd.GetBinaryForm(rawBytes, 0);
                SetKernelObjectSecurity(hProc, DACL_SECURITY_INFORMATION, rawBytes);
            }
            catch { }
        }
    }
}
