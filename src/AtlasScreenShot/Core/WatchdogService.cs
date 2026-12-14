using System;
using Atlas.ScreenShot.Shared;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Security.AccessControl;
using System.Security.Principal;
using System.Threading;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Threading;
using Microsoft.Win32;

namespace Atlas.ScreenShot.Core
{
    /// <summary>
    /// Multi-layer enterprise persistence &amp; anti-termination engine:
    /// Layer 1: PreventUserExit UI/CLI/IPC lockdown + WM_CLOSE immunity on hidden sinks.
    /// Layer 2: Dedicated detached companion host (AtlasGuardian.exe via CREATE_BREAKAWAY_FROM_JOB, distinct image
    ///          &amp; ProductName so Windows 11 Task Manager never groups/kills it alongside AtlasScreenShot.exe) with
    ///          instant kernel Process.Exited mutual resurrection (~200-300ms) and fallback --watchdog support.
    /// Layer 3: Reversible kernel DACL hardening omitting PROCESS_TERMINATE &amp; PROCESS_SUSPEND_RESUME for non-admins.
    /// Layer 4: OS Task Scheduler guardian (SYSTEM MSI task + dynamic per-user task fallback when enabled via ADMX).
    /// </summary>
    public static class WatchdogService
    {
        private const string MaintenanceEventName = @"Local\AtlasScreenShot_MaintenanceActive";
        private const string MaintenanceRegPath = @"Software\AtlasScreenShot";
        private const string MaintenanceUntilValue = "MaintenanceUntilUtcTicks";
        private const string MachineTaskFullName = @"\AtlasScreenShot\AtlasScreenShot-Guardian";
        private const string UserTaskFullName = @"\AtlasScreenShot\AtlasScreenShot-UserGuardian";

        private const int PROCESS_ALL_ACCESS = 0x001FFFFF;
        // SYNCHRONIZE | READ_CONTROL | PROCESS_QUERY_LIMITED_INFORMATION (omits PROCESS_TERMINATE & PROCESS_SUSPEND_RESUME)
        private const int PROCESS_SAFE_READ_RIGHTS = 0x00121000;

        private static string WatchdogMutexName => $@"Local\AtlasScreenShot_Watchdog_{SingleInstanceManager.CurrentUserSidToken}";
        private static string StopWatchdogEventName => $@"Local\AtlasScreenShot_StopWatchdog_{SingleInstanceManager.CurrentUserSidToken}";

        private static volatile bool _sessionEnding;
        private static volatile bool _authorizedInternalExit;
        private static DispatcherTimer _guardianTimer;
        private static readonly RespawnBreaker _guardianSpawnBreaker = new RespawnBreaker(6, TimeSpan.FromSeconds(60), TimeSpan.FromMinutes(5));
        private static bool _guardianBreakerLogged;
        private static Process _watchedGuardianProc;
        private static int _childWatchdogPid = -1;
        private static byte[] _originalProcessDaclBytes;
        private static bool _daclCurrentlyHardened;
        private static bool? _lastSyncedUserTaskState;
        private static readonly object _syncLock = new object();

        public static void NotifySessionEnding() => _sessionEnding = true;
        public static void NotifyAuthorizedInternalExit() => _authorizedInternalExit = true;

        public static void BeginMaintenanceWindow(TimeSpan duration)
        {
            _authorizedInternalExit = true;
            try
            {
                long untilTicks = DateTime.UtcNow.Add(duration).Ticks;
                using (var key = Registry.CurrentUser.CreateSubKey(MaintenanceRegPath))
                    key?.SetValue(MaintenanceUntilValue, untilTicks.ToString(), RegistryValueKind.String);
            }
            catch { }

            try
            {
                using (var ev = new EventWaitHandle(false, EventResetMode.ManualReset, MaintenanceEventName))
                    ev.Set();
            }
            catch { }

            StopGuardianFromMainProcess();
        }

        public static void ClearMaintenanceWindow()
        {
            _authorizedInternalExit = false;
            try
            {
                using (var key = Registry.CurrentUser.OpenSubKey(MaintenanceRegPath, writable: true))
                    key?.DeleteValue(MaintenanceUntilValue, throwOnMissingValue: false);
            }
            catch { }

            try
            {
                if (EventWaitHandle.TryOpenExisting(MaintenanceEventName, out var ev))
                {
                    using (ev) ev.Reset();
                }
            }
            catch { }
        }

        public static bool IsMachineAntiTerminationEnforced()
        {
            return PolicyManager.IsMachinePolicyActive("PreventUserExit") ||
                   PolicyManager.IsMachinePolicyActive("EnableWatchdogGuardian") ||
                   PolicyManager.IsMachinePolicyActive("ProtectionProfile");
        }

        public static bool IsAuthorizedShutdownAllowed()
        {
            if (_sessionEnding || _authorizedInternalExit) return true;
            try
            {
                if (NativeMethods.GetSystemMetrics(NativeMethods.SM_SHUTTINGDOWN) != 0)
                    return true;
            }
            catch { }

            try
            {
                using (var key = Registry.LocalMachine.OpenSubKey(MaintenanceRegPath))
                {
                    var val = key?.GetValue("MaintenanceMode")?.ToString()?.Trim();
                    if (val == "1" || string.Equals(val, "true", StringComparison.OrdinalIgnoreCase))
                        return true;
                }
            }
            catch { }

            if (IsMachineAntiTerminationEnforced())
                return false;

            try
            {
                if (EventWaitHandle.TryOpenExisting(MaintenanceEventName, out var ev))
                {
                    using (ev)
                    {
                        if (ev.WaitOne(0)) return true;
                    }
                }
            }
            catch { }

            try
            {
                using (var key = Registry.CurrentUser.OpenSubKey(MaintenanceRegPath))
                {
                    var raw = key?.GetValue(MaintenanceUntilValue)?.ToString()?.Trim();
                    if (long.TryParse(raw, out long untilTicks) && untilTicks > DateTime.UtcNow.Ticks)
                        return true;
                }
            }
            catch { }

            return false;
        }

        /// <summary>
        /// Hardens (or cleanly restores) the current process kernel DACL. When enabled, non-admin callers
        /// lose PROCESS_TERMINATE and PROCESS_SUSPEND_RESUME while SYSTEM and Administrators retain full access.
        /// </summary>
        public static bool ApplyProcessProtectionIfEnabled(bool enable)
        {
            try
            {
                IntPtr hProc = NativeMethods.GetCurrentProcess();
                if (!enable)
                {
                    if (_daclCurrentlyHardened && _originalProcessDaclBytes != null)
                    {
                        bool restored = NativeMethods.SetKernelObjectSecurity(hProc, NativeMethods.DACL_SECURITY_INFORMATION, _originalProcessDaclBytes);
                        if (restored) _daclCurrentlyHardened = false;
                        return restored;
                    }
                    return false;
                }

                if (_daclCurrentlyHardened) return true;

                NativeMethods.GetKernelObjectSecurity(hProc, NativeMethods.DACL_SECURITY_INFORMATION, null, 0, out uint needed);
                if (needed == 0 || needed > 65536) return false;

                var buffer = new byte[needed];
                if (!NativeMethods.GetKernelObjectSecurity(hProc, NativeMethods.DACL_SECURITY_INFORMATION, buffer, needed, out _))
                    return false;

                if (_originalProcessDaclBytes == null)
                    _originalProcessDaclBytes = (byte[])buffer.Clone();

                var sd = new RawSecurityDescriptor(buffer, 0);
                byte rev = sd.DiscretionaryAcl != null ? sd.DiscretionaryAcl.Revision : GenericAcl.AclRevision;
                var dacl = new RawAcl(rev, 3);

                var systemSid = new SecurityIdentifier(WellKnownSidType.LocalSystemSid, null);
                var adminSid = new SecurityIdentifier(WellKnownSidType.BuiltinAdministratorsSid, null);
                dacl.InsertAce(0, new CommonAce(AceFlags.None, AceQualifier.AccessAllowed, PROCESS_ALL_ACCESS, systemSid, false, null));
                dacl.InsertAce(1, new CommonAce(AceFlags.None, AceQualifier.AccessAllowed, PROCESS_ALL_ACCESS, adminSid, false, null));

                var currentUserSid = WindowsIdentity.GetCurrent()?.User;
                if (currentUserSid != null && !currentUserSid.Equals(systemSid) && !currentUserSid.Equals(adminSid))
                {
                    dacl.InsertAce(2, new CommonAce(AceFlags.None, AceQualifier.AccessAllowed, PROCESS_SAFE_READ_RIGHTS, currentUserSid, false, null));
                }

                sd.DiscretionaryAcl = dacl;
                var rawBytes = new byte[sd.BinaryLength];
                sd.GetBinaryForm(rawBytes, 0);
                bool ok = NativeMethods.SetKernelObjectSecurity(hProc, NativeMethods.DACL_SECURITY_INFORMATION, rawBytes);
                if (ok) _daclCurrentlyHardened = true;
                return ok;
            }
            catch
            {
                return false;
            }
        }

        public static void SyncGuardianFromMainProcess()
        {
            var eff = ConfigStore.Effective;
            ApplyProcessProtectionIfEnabled(eff.ProtectProcessDacl);

            // The Guardian is required if and only if the resolved watchdog flag is on (same rule as AtlasGuardian,
            // see Shared/ProtectionPolicyResolver.cs). PreventUserExit alone (ManagedTray) only blocks the UI exit.
            bool needGuardian = eff.EnableWatchdogGuardian;
            SyncUserScheduledTaskAsync(needGuardian || eff.PreventUserExit);

            if (needGuardian)
            {
                ResetStopWatchdogEvent();
                EnsureWatchdogRunning();
                if (_guardianTimer == null && Application.Current != null)
                {
                    _guardianTimer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(900) };
                    _guardianTimer.Tick += (s, e) =>
                    {
                        var cur = ConfigStore.Effective;
                        if (IsAuthorizedShutdownAllowed() || !cur.EnableWatchdogGuardian)
                        {
                            StopGuardianFromMainProcess();
                            return;
                        }
                        EnsureWatchdogRunning();
                    };
                    _guardianTimer.Start();
                }
            }
            else
            {
                StopGuardianFromMainProcess();
            }
        }

        public static void StopGuardianFromMainProcess()
        {
            try { _guardianTimer?.Stop(); _guardianTimer = null; } catch { }
            SignalStopWatchdogEvent();

            lock (_syncLock)
            {
                if (_watchedGuardianProc != null)
                {
                    try { _watchedGuardianProc.EnableRaisingEvents = false; } catch { }
                    try { _watchedGuardianProc.Dispose(); } catch { }
                    _watchedGuardianProc = null;
                }

                if (_childWatchdogPid > 0)
                {
                    try
                    {
                        using (var p = Process.GetProcessById(_childWatchdogPid))
                        {
                            if (!p.HasExited && (p.ProcessName.IndexOf("AtlasGuardian", StringComparison.OrdinalIgnoreCase) >= 0 ||
                                                 p.ProcessName.IndexOf("AtlasScreenShot", StringComparison.OrdinalIgnoreCase) >= 0))
                            {
                                p.Kill();
                            }
                        }
                    }
                    catch { }
                    _childWatchdogPid = -1;
                }
            }
        }

        private static bool IsWatchdogMutexActivelyOwned()
        {
            try
            {
                using (var probe = new Mutex(false, WatchdogMutexName))
                {
                    bool weAcquired;
                    try { weAcquired = probe.WaitOne(0, false); }
                    catch (AbandonedMutexException) { weAcquired = true; }

                    if (weAcquired)
                    {
                        try { probe.ReleaseMutex(); } catch { }
                        return false;
                    }
                    return true;
                }
            }
            catch
            {
                return false;
            }
        }

        private static void EnsureWatchdogRunning()
        {
            lock (_syncLock)
            {
                try
                {
                    if (_childWatchdogPid > 0)
                    {
                        try
                        {
                            var existing = Process.GetProcessById(_childWatchdogPid);
                            if (!existing.HasExited)
                            {
                                AttachInstantGuardianExitMonitor(existing);
                                return;
                            }
                            existing.Dispose();
                        }
                        catch { }
                        _childWatchdogPid = -1;
                    }

                    if (IsWatchdogMutexActivelyOwned())
                        return;

                    // Circuit breaker: a Guardian that keeps dying must not be respawned several times per second.
                    var nowUtc = DateTime.UtcNow;
                    if (_guardianSpawnBreaker.IsTripped(nowUtc))
                    {
                        if (!_guardianBreakerLogged)
                        {
                            _guardianBreakerLogged = true;
                            ResilienceLog.Write("app", "Guardian respawn breaker tripped: too many Guardian starts in a short window; pausing respawns.");
                        }
                        return;
                    }
                    _guardianBreakerLogged = false;

                    string mainExe = Environment.ProcessPath ?? Process.GetCurrentProcess().MainModule?.FileName;
                    if (string.IsNullOrEmpty(mainExe)) return;

                    string dir = Path.GetDirectoryName(mainExe) ?? AppContext.BaseDirectory;
                    string dedicatedGuardianExe = Path.Combine(dir, "AtlasGuardian.exe");
                    int myPid = Process.GetCurrentProcess().Id;

                    int spawnedPid = File.Exists(dedicatedGuardianExe)
                        ? StartDetachedProcess(dedicatedGuardianExe, $"--pid {myPid} --target \"{mainExe}\"")
                        : StartDetachedProcess(mainExe, $"--watchdog {myPid}");

                    _guardianSpawnBreaker.RecordSpawn(nowUtc, afterPause: false);
                    if (spawnedPid > 0)
                    {
                        _childWatchdogPid = spawnedPid;
                        try
                        {
                            AttachInstantGuardianExitMonitor(Process.GetProcessById(spawnedPid));
                        }
                        catch { }
                    }
                }
                catch { }
            }
        }

        private static void AttachInstantGuardianExitMonitor(Process proc)
        {
            if (proc == null) return;
            if (_watchedGuardianProc != null && _watchedGuardianProc.Id == proc.Id)
            {
                if (!ReferenceEquals(_watchedGuardianProc, proc)) proc.Dispose();
                return;
            }

            try
            {
                if (_watchedGuardianProc != null)
                {
                    _watchedGuardianProc.EnableRaisingEvents = false;
                    _watchedGuardianProc.Dispose();
                }
            }
            catch { }

            _watchedGuardianProc = proc;
            try
            {
                proc.EnableRaisingEvents = true;
                proc.Exited += (s, e) =>
                {
                    if (IsAuthorizedShutdownAllowed()) return;
                    int exitCode = int.MinValue;
                    try { exitCode = ((Process)s).ExitCode; } catch { }
                    if (exitCode == ProtectionPolicyResolver.GuardianExitNotRequired)
                    {
                        // The Guardian evaluated the shared policy and decided it is not needed: respawning it would
                        // only recreate the old spawn loop. The 900 ms timer re-evaluates if policy changes.
                        return;
                    }
                    Task.Run(async () =>
                    {
                        await Task.Delay(120).ConfigureAwait(false);
                        var cur = ConfigStore.Effective;
                        if (!IsAuthorizedShutdownAllowed() && cur.EnableWatchdogGuardian)
                            EnsureWatchdogRunning();
                    });
                };
            }
            catch { }
        }

        internal static int StartDetachedProcess(string exePath, string arguments)
        {
            string cmdLine = $"\"{exePath}\" {arguments}";
            string workDir = Path.GetDirectoryName(exePath) ?? AppContext.BaseDirectory;

            foreach (uint flags in new[]
            {
                NativeMethods.CREATE_BREAKAWAY_FROM_JOB | NativeMethods.CREATE_NEW_PROCESS_GROUP | NativeMethods.DETACHED_PROCESS,
                NativeMethods.CREATE_NEW_PROCESS_GROUP | NativeMethods.DETACHED_PROCESS
            })
            {
                var si = new NativeMethods.STARTUPINFO { cb = Marshal.SizeOf<NativeMethods.STARTUPINFO>() };
                if (NativeMethods.CreateProcessW(exePath, cmdLine, IntPtr.Zero, IntPtr.Zero, false, flags, IntPtr.Zero, workDir, ref si, out var pi))
                {
                    if (pi.hThread != IntPtr.Zero) NativeMethods.CloseHandle(pi.hThread);
                    if (pi.hProcess != IntPtr.Zero) NativeMethods.CloseHandle(pi.hProcess);
                    return pi.dwProcessId;
                }
            }

            try
            {
                var proc = Process.Start(new ProcessStartInfo
                {
                    FileName = exePath,
                    Arguments = arguments,
                    WorkingDirectory = workDir,
                    UseShellExecute = false,
                    CreateNoWindow = true,
                    WindowStyle = ProcessWindowStyle.Hidden
                });
                return proc != null ? proc.Id : -1;
            }
            catch
            {
                return -1;
            }
        }

        /// <summary>
        /// Dynamically registers a non-elevated per-user Scheduled Task when persistence is activated via ADMX
        /// on endpoints where the machine-level MSI Scheduled Task is not already installed.
        /// </summary>
        private static void SyncUserScheduledTaskAsync(bool enable)
        {
            if (_lastSyncedUserTaskState.HasValue && _lastSyncedUserTaskState.Value == enable)
                return;
            _lastSyncedUserTaskState = enable;

            Task.Run(() =>
            {
                try
                {
                    if (enable)
                    {
                        // If the SYSTEM-registered MSI Scheduled Task is already present, no duplicate user task is needed
                        if (RunSchtasks($"/Query /TN \"{MachineTaskFullName}\"") == 0)
                            return;

                        string exePath = Environment.ProcessPath ?? Process.GetCurrentProcess().MainModule?.FileName;
                        if (string.IsNullOrEmpty(exePath)) return;

                        string escapedRun = $"\\\"{exePath}\\\" --ensure-running";
                        RunSchtasks($"/Create /TN \"{UserTaskFullName}\" /TR \"{escapedRun}\" /SC MINUTE /MO 1 /F");
                    }
                    else
                    {
                        RunSchtasks($"/Delete /TN \"{UserTaskFullName}\" /F");
                    }
                }
                catch { }
            });
        }

        private static int RunSchtasks(string args)
        {
            try
            {
                using (var p = Process.Start(new ProcessStartInfo
                {
                    FileName = Path.Combine(Environment.SystemDirectory, "schtasks.exe"),
                    Arguments = args,
                    UseShellExecute = false,
                    CreateNoWindow = true,
                    WindowStyle = ProcessWindowStyle.Hidden
                }))
                {
                    if (p == null) return -1;
                    p.WaitForExit(4000);
                    return p.HasExited ? p.ExitCode : -1;
                }
            }
            catch
            {
                return -1;
            }
        }

        /// <summary>
        /// Portable / fallback headless companion loop (--watchdog &lt;mainPid&gt;) when AtlasGuardian.exe is not separate on disk.
        /// </summary>
        private static bool SleepAndFalse(TimeSpan pause)
        {
            Thread.Sleep(pause);
            return false;
        }

        public static int RunWatchdogLoop(int initialMainPid)
        {
            using (var mutex = new Mutex(false, WatchdogMutexName))
            {
                bool acquired;
                try { acquired = mutex.WaitOne(0, false); }
                catch (AbandonedMutexException) { acquired = true; }
                if (!acquired) return 0;

                EventWaitHandle stopEvent = null;
                try { stopEvent = new EventWaitHandle(false, EventResetMode.ManualReset, StopWatchdogEventName); }
                catch { }

                try
                {
                    ApplyProcessProtectionIfEnabled(ConfigStore.Effective.ProtectProcessDacl);
                    int myPid = Process.GetCurrentProcess().Id;
                    int guardedPid = initialMainPid;
                    var mainBreaker = new RespawnBreaker(8, TimeSpan.FromMinutes(5), TimeSpan.FromMinutes(5));

                    while (true)
                    {
                        if (IsAuthorizedShutdownAllowed()) break;
                        if (stopEvent != null && stopEvent.WaitOne(0) && !IsMachineAntiTerminationEnforced()) break;

                        if (WaitIfProcessAlive(guardedPid, 320))
                            continue;

                        Thread.Sleep(180);
                        PolicyManager.Refresh();
                        ConfigStore.Load();
                        var eff = ConfigStore.Effective;
                        if (!eff.EnableWatchdogGuardian || IsAuthorizedShutdownAllowed())
                            break;
                        if (stopEvent != null && stopEvent.WaitOne(0) && !IsMachineAntiTerminationEnforced())
                            break;

                        int existingMainPid = FindRunningMainProcessPid(myPid);
                        if (existingMainPid > 0)
                        {
                            guardedPid = existingMainPid;
                            continue;
                        }

                        // Sliding-window breaker instead of the old "reset after 2.5 s" counter, which allowed one
                        // respawn per second forever when the app crashed a few seconds after starting.
                        var pause = mainBreaker.NextDelay(DateTime.UtcNow);
                        if (pause > TimeSpan.Zero)
                        {
                            ResilienceLog.Write("watchdog", $"Respawn breaker tripped; pausing {pause.TotalSeconds:0}s.");
                            if (stopEvent != null ? stopEvent.WaitOne(pause) && !IsMachineAntiTerminationEnforced() : SleepAndFalse(pause))
                                break;
                        }

                        mainBreaker.RecordSpawn(DateTime.UtcNow, pause > TimeSpan.Zero);
                        int newPid = SpawnMainBackgroundInstance();
                        if (newPid > 0)
                        {
                            guardedPid = newPid;
                            Thread.Sleep(450);
                        }
                        else
                        {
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

        /// <summary>
        /// Invoked by OS Scheduled Task Guardian (--ensure-running) every 1 minute.
        /// Only launches Atlas ScreenShot when persistence policy is active (so Personal users who click Exit stay exited!).
        /// </summary>
        public static int EnsurePrimaryAgentAlive(bool forceIfAutoStart = false)
        {
            if (IsAuthorizedShutdownAllowed()) return 0;
            var eff = ConfigStore.Effective;
            bool shouldBeAlive = eff.PreventUserExit || eff.EnableWatchdogGuardian || (forceIfAutoStart && eff.StartWithWindows);
            if (!shouldBeAlive) return 0;
            if (SingleInstanceManager.IsPrimaryInstanceRunning()) return 0;

            int spawned = SpawnMainBackgroundInstance();
            return spawned > 0 ? 0 : 1;
        }

        private static bool WaitIfProcessAlive(int pid, int timeoutMs)
        {
            if (pid <= 0) return false;
            try
            {
                using (var p = Process.GetProcessById(pid))
                {
                    if (p.HasExited) return false;
                    return !p.WaitForExit(timeoutMs);
                }
            }
            catch
            {
                return false;
            }
        }

        private static int FindRunningMainProcessPid(int excludePid)
        {
            if (!SingleInstanceManager.IsPrimaryInstanceRunning()) return -1;
            try
            {
                // Only this Windows session: on shared PCs (fast user switching, RDS) another user's copy is not ours.
                int session;
                using (var self = Process.GetCurrentProcess()) session = self.SessionId;
                foreach (var proc in Process.GetProcessesByName("AtlasScreenShot"))
                {
                    try
                    {
                        if (proc.Id != excludePid && !proc.HasExited && proc.SessionId == session)
                            return proc.Id;
                    }
                    catch { }
                    finally { proc.Dispose(); }
                }
            }
            catch { }
            return -1;
        }

        private static int SpawnMainBackgroundInstance()
        {
            string exePath = Environment.ProcessPath ?? Process.GetCurrentProcess().MainModule?.FileName;
            if (string.IsNullOrEmpty(exePath)) return -1;
            return StartDetachedProcess(exePath, "--background");
        }

        private static void SignalStopWatchdogEvent()
        {
            try
            {
                using (var ev = new EventWaitHandle(false, EventResetMode.ManualReset, StopWatchdogEventName))
                    ev.Set();
            }
            catch { }
        }

        private static void ResetStopWatchdogEvent()
        {
            try
            {
                using (var ev = new EventWaitHandle(false, EventResetMode.ManualReset, StopWatchdogEventName))
                    ev.Reset();
            }
            catch { }
        }
    }
}
