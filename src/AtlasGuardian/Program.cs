using System;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Security.AccessControl;
using System.Security.Principal;
using System.Text.RegularExpressions;
using System.Threading;
using Microsoft.Win32;

namespace Atlas.Guardian
{
    internal static class Program
    {
        private const string PolicyRegPath = @"Software\Policies\AtlasScreenShot";
        private const string DefaultsRegPath = @"Software\AtlasScreenShot\Defaults";
        private const string MaintenanceRegPath = @"Software\AtlasScreenShot";
        private const string MaintenanceUntilValue = "MaintenanceUntilUtcTicks";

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
                    EvaluatePolicyState(out bool guardianRequired, out bool hardenDacl, out bool machineEnforced, out bool startAtLogon);

                    if (isAtLogon && startAtLogon && !guardianRequired && !IsShutdownAuthorized(machineEnforced))
                    {
                        if (!IsMutexActivelyOwnedByAnotherProcess(primaryMutexName))
                            StartDetachedProcess(targetExe, "--background");
                        return 0;
                    }

                    if (!guardianRequired) return 0;
                    if (hardenDacl) HardenCurrentProcessDacl();

                    int consecutiveFastCrashes = 0;
                    DateTime lastSpawnUtc = DateTime.MinValue;

                    while (true)
                    {
                        EvaluatePolicyState(out guardianRequired, out hardenDacl, out machineEnforced, out _);
                        if (!guardianRequired || IsShutdownAuthorized(machineEnforced))
                            break;

                        if (!machineEnforced && stopEvent != null && stopEvent.WaitOne(0))
                            break;

                        if (WaitIfTargetAlive(watchedPid, 320))
                            continue;

                        // Target PID exited or was not provided: settle briefly for kernel handle rundown
                        Thread.Sleep(180);

                        EvaluatePolicyState(out guardianRequired, out _, out machineEnforced, out _);
                        if (!guardianRequired || IsShutdownAuthorized(machineEnforced))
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

                        // Smart crash backoff: if previous spawn ran healthy (>= 2.5s) before user killed it in Task Manager,
                        // reset crash counter so recovery stays instant (~250ms) even across 50+ repeated manual kill tests!
                        if (lastSpawnUtc != DateTime.MinValue && (DateTime.UtcNow - lastSpawnUtc).TotalSeconds >= 2.5)
                            consecutiveFastCrashes = 0;

                        if (consecutiveFastCrashes >= 5)
                        {
                            int backoffMs = Math.Min(10000, 1000 * (consecutiveFastCrashes - 3));
                            Thread.Sleep(backoffMs);
                        }

                        lastSpawnUtc = DateTime.UtcNow;
                        int spawnedPid = StartDetachedProcess(targetExe, "--background");
                        if (spawnedPid > 0)
                        {
                            watchedPid = spawnedPid;
                            consecutiveFastCrashes++;
                            Thread.Sleep(450);
                        }
                        else
                        {
                            consecutiveFastCrashes++;
                            Thread.Sleep(1000);
                        }
                    }
                }
                finally
                {
                    try { stopEvent?.Dispose(); } catch { }
                    try { mutex.ReleaseMutex(); } catch { }
                }
            }
            return 0;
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
                foreach (var p in Process.GetProcessesByName("AtlasScreenShot"))
                {
                    try { if (!p.HasExited) return p.Id; }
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
            bool preventExit = false;
            bool watchdog = false;
            bool dacl = false;
            bool autoStart = true;
            machineEnforced = false;

            // 1. User settings.json baseline
            try
            {
                string dataDir = Environment.GetEnvironmentVariable("ATLAS_SCREENSHOT_DATA");
                if (string.IsNullOrWhiteSpace(dataDir))
                    dataDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "AtlasScreenShot");
                string jsonPath = Path.Combine(dataDir, "settings.json");
                if (File.Exists(jsonPath))
                {
                    string json = File.ReadAllText(jsonPath);
                    if (TryMatchJsonBool(json, "PreventUserExit", out bool uPrev)) preventExit = uPrev;
                    if (TryMatchJsonBool(json, "EnableWatchdogGuardian", out bool uWatch)) watchdog = uWatch;
                    if (TryMatchJsonBool(json, "ProtectProcessDacl", out bool uDacl)) dacl = uDacl;
                    if (TryMatchJsonBool(json, "StartWithWindows", out bool uAuto)) autoStart = uAuto;
                    if (TryMatchJsonInt(json, "ProtectionProfile", out int uProf))
                    {
                        if (uProf >= 2) { preventExit = true; watchdog = true; dacl = true; autoStart = true; }
                        else if (uProf == 1) { preventExit = true; autoStart = true; }
                    }
                }
            }
            catch { }

            // 2. MSI Machine Defaults fallback
            ApplyRegOverrides(Registry.LocalMachine, DefaultsRegPath, ref preventExit, ref watchdog, ref dacl, ref autoStart, out _);

            // 3. Policies (HKCU then HKLM, unless PolicyEnforcementMode == 1 SeedDefaults)
            int enfMode = ReadPolicyEnforcementMode();
            if (enfMode != 1)
            {
                ApplyRegOverrides(Registry.CurrentUser, PolicyRegPath, ref preventExit, ref watchdog, ref dacl, ref autoStart, out _);
                ApplyRegOverrides(Registry.LocalMachine, PolicyRegPath, ref preventExit, ref watchdog, ref dacl, ref autoStart, out bool hklmHit);
                machineEnforced = hklmHit && (preventExit || watchdog);
            }

            guardianRequired = watchdog;
            hardenDacl = dacl;
            startAtLogon = autoStart || preventExit || watchdog;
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

        private static void ApplyRegOverrides(RegistryKey root, string subPath, ref bool preventExit, ref bool watchdog, ref bool dacl, ref bool autoStart, out bool anyMatched)
        {
            anyMatched = false;
            try
            {
                using (var key = root.OpenSubKey(subPath))
                {
                    if (key == null) return;
                    if (TryReadRegBool(key, "StartWithWindows", out bool s)) { autoStart = s; anyMatched = true; }

                    bool hasExplicitWatch = TryReadRegBool(key, "EnableWatchdogGuardian", out bool w);
                    bool hasExplicitDacl = TryReadRegBool(key, "ProtectProcessDacl", out bool d);
                    bool hasProfile = TryReadRegInt(key, "ProtectionProfile", out int profile);
                    if (hasExplicitWatch) { watchdog = w; anyMatched = true; }
                    if (hasExplicitDacl) { dacl = d; anyMatched = true; }

                    if (hasProfile)
                    {
                        anyMatched = true;
                        if (profile >= 2)
                        {
                            preventExit = true;
                            autoStart = true;
                            if (!hasExplicitWatch) watchdog = true;
                            if (!hasExplicitDacl) dacl = true;
                        }
                        else if (profile == 1)
                        {
                            preventExit = true;
                            autoStart = true;
                        }
                    }

                    if (TryReadRegBool(key, "PreventUserExit", out bool p))
                    {
                        preventExit = p;
                        anyMatched = true;
                        if (p)
                        {
                            autoStart = true;
                            if (!hasProfile || profile != 1)
                            {
                                if (!hasExplicitWatch) watchdog = true;
                                if (!hasExplicitDacl) dacl = true;
                            }
                        }
                    }
                }
            }
            catch { }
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
