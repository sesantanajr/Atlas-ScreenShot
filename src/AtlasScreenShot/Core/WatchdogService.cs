using System;
using System.Diagnostics;
using System.Security.AccessControl;
using System.Security.Principal;
using System.Threading;
using System.Windows;
using System.Windows.Threading;
using Microsoft.Win32;

namespace Atlas.ScreenShot.Core
{
    /// <summary>
    /// Enterprise persistence & anti-termination engine controlled via ADMX/ADML:
    /// 1. PreventUserExit: hides Tray Exit, locks CloseToTray & StartWithWindows, blocks unprivileged --quit/Alt+F4.
    /// 2. EnableWatchdogGuardian: spawns a lightweight mutual-heartbeat companion (--watchdog) that restarts the
    ///    main agent within ~800ms if forcibly terminated in Task Manager / taskkill, while standing down cleanly
    ///    during Windows logoff/shutdown, signed auto-updates, or elevated MSI/Intune maintenance.
    /// 3. ProtectProcessDacl: hardens the process DACL to omit PROCESS_TERMINATE from non-admin ACEs while
    ///    preserving full control for NT AUTHORITY\SYSTEM and BUILTIN\Administrators.
    /// </summary>
    public static class WatchdogService
    {
        private const string WatchdogMutexName = @"Local\AtlasScreenShot_Watchdog_Mutex";
        private const string StopWatchdogEventName = @"Local\AtlasScreenShot_StopWatchdog";
        private const string MaintenanceRegPath = @"Software\AtlasScreenShot";

        // Win32 Process access rights
        private const int PROCESS_ALL_ACCESS = 0x001FFFFF;
        private const int PROCESS_NON_TERMINATE_RIGHTS = 0x00121000; // SYNCHRONIZE | READ_CONTROL | PROCESS_QUERY_LIMITED_INFORMATION

        private static volatile bool _sessionEnding;
        private static volatile bool _authorizedInternalExit;
        private static DispatcherTimer _guardianTimer;
        private static int _childWatchdogPid = -1;

        public static void NotifySessionEnding() => _sessionEnding = true;
        public static void NotifyAuthorizedInternalExit() => _authorizedInternalExit = true;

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

            return false;
        }

        /// <summary>
        /// Hardens the current process kernel DACL when enabled by policy so standard non-elevated callers
        /// do not receive PROCESS_TERMINATE, while keeping NT AUTHORITY\SYSTEM and Administrators with full access
        /// (ensuring MSI/Intune upgrades and uninstalls always succeed cleanly).
        /// </summary>
        public static bool ApplyProcessProtectionIfEnabled(bool enable)
        {
            if (!enable) return false;
            try
            {
                IntPtr hProc = NativeMethods.GetCurrentProcess();
                uint needed = 0;
                NativeMethods.GetKernelObjectSecurity(hProc, NativeMethods.DACL_SECURITY_INFORMATION, null, 0, out needed);
                if (needed == 0 || needed > 65536) return false;

                var buffer = new byte[needed];
                if (!NativeMethods.GetKernelObjectSecurity(hProc, NativeMethods.DACL_SECURITY_INFORMATION, buffer, needed, out _))
                    return false;

                var sd = new RawSecurityDescriptor(buffer, 0);
                byte rev = sd.DiscretionaryAcl != null ? sd.DiscretionaryAcl.Revision : GenericAcl.AclRevision;
                var dacl = new RawAcl(rev, 4);

                var systemSid = new SecurityIdentifier(WellKnownSidType.LocalSystemSid, null);
                var adminSid = new SecurityIdentifier(WellKnownSidType.BuiltinAdministratorsSid, null);
                dacl.InsertAce(0, new CommonAce(AceFlags.None, AceQualifier.AccessAllowed, PROCESS_ALL_ACCESS, systemSid, false, null));
                dacl.InsertAce(1, new CommonAce(AceFlags.None, AceQualifier.AccessAllowed, PROCESS_ALL_ACCESS, adminSid, false, null));

                var currentUserSid = WindowsIdentity.GetCurrent()?.User;
                if (currentUserSid != null && !currentUserSid.Equals(systemSid) && !currentUserSid.Equals(adminSid))
                {
                    dacl.InsertAce(2, new CommonAce(AceFlags.None, AceQualifier.AccessAllowed, PROCESS_NON_TERMINATE_RIGHTS, currentUserSid, false, null));
                }

                sd.DiscretionaryAcl = dacl;
                var rawBytes = new byte[sd.BinaryLength];
                sd.GetBinaryForm(rawBytes, 0);
                return NativeMethods.SetKernelObjectSecurity(hProc, NativeMethods.DACL_SECURITY_INFORMATION, rawBytes);
            }
            catch
            {
                return false;
            }
        }

        /// <summary>
        /// Called by the main tray process on startup and whenever settings/policies change.
        /// Keeps the companion --watchdog process alive if EnableWatchdogGuardian is enabled.
        /// </summary>
        public static void SyncGuardianFromMainProcess()
        {
            var eff = ConfigStore.Effective;
            ApplyProcessProtectionIfEnabled(eff.ProtectProcessDacl);

            if (eff.EnableWatchdogGuardian)
            {
                ResetStopWatchdogEvent();
                EnsureWatchdogRunning();
                if (_guardianTimer == null && Application.Current != null)
                {
                    _guardianTimer = new DispatcherTimer { Interval = TimeSpan.FromSeconds(2.5) };
                    _guardianTimer.Tick += (s, e) =>
                    {
                        if (IsAuthorizedShutdownAllowed() || !ConfigStore.Effective.EnableWatchdogGuardian)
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
            if (_childWatchdogPid > 0)
            {
                try
                {
                    var p = Process.GetProcessById(_childWatchdogPid);
                    if (!p.HasExited && p.ProcessName.IndexOf("AtlasScreenShot", StringComparison.OrdinalIgnoreCase) >= 0)
                        p.Kill();
                }
                catch { }
                _childWatchdogPid = -1;
            }
        }

        private static void EnsureWatchdogRunning()
        {
            try
            {
                if (_childWatchdogPid > 0)
                {
                    try
                    {
                        var existing = Process.GetProcessById(_childWatchdogPid);
                        if (!existing.HasExited) return;
                    }
                    catch { }
                }

                // Check if another watchdog already holds the mutex
                if (Mutex.TryOpenExisting(WatchdogMutexName, out var existingMutex))
                {
                    existingMutex.Dispose();
                    return;
                }

                string exePath = Environment.ProcessPath ?? Process.GetCurrentProcess().MainModule?.FileName;
                if (string.IsNullOrEmpty(exePath)) return;

                int myPid = Process.GetCurrentProcess().Id;
                var proc = Process.Start(new ProcessStartInfo
                {
                    FileName = exePath,
                    Arguments = $"--watchdog {myPid}",
                    UseShellExecute = false,
                    CreateNoWindow = true,
                    WindowStyle = ProcessWindowStyle.Hidden
                });
                if (proc != null) _childWatchdogPid = proc.Id;
            }
            catch { }
        }

        /// <summary>
        /// Entry point for the headless companion guardian (--watchdog &lt;mainPid&gt;).
        /// Monitors the main Atlas ScreenShot tray agent and relaunches it immediately if terminated forcibly.
        /// </summary>
        public static int RunWatchdogLoop(int initialMainPid)
        {
            using (var mutex = new Mutex(true, WatchdogMutexName, out bool createdNew))
            {
                if (!createdNew) return 0;

                EventWaitHandle stopEvent = null;
                try { stopEvent = new EventWaitHandle(false, EventResetMode.ManualReset, StopWatchdogEventName); }
                catch { }

                try
                {
                    ApplyProcessProtectionIfEnabled(ConfigStore.Effective.ProtectProcessDacl);
                    int guardedPid = initialMainPid;

                    while (true)
                    {
                        if (stopEvent != null && stopEvent.WaitOne(0)) break;
                        if (IsAuthorizedShutdownAllowed()) break;

                        bool mainAlive = IsTargetProcessAlive(guardedPid);
                        if (!mainAlive)
                        {
                            // Wait briefly before re-checking policy/shutdown flags
                            if (stopEvent != null && stopEvent.WaitOne(750)) break;
                            else if (stopEvent == null) Thread.Sleep(750);

                            PolicyManager.Refresh();
                            ConfigStore.Load();
                            if (!ConfigStore.Effective.EnableWatchdogGuardian || IsAuthorizedShutdownAllowed())
                                break;

                            // Check if another main instance already took over
                            int newPid = SpawnMainBackgroundInstance();
                            if (newPid > 0)
                            {
                                guardedPid = newPid;
                            }
                            else
                            {
                                Thread.Sleep(1500);
                            }
                        }
                        else
                        {
                            if (stopEvent != null && stopEvent.WaitOne(900)) break;
                            else if (stopEvent == null) Thread.Sleep(900);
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

        private static bool IsTargetProcessAlive(int pid)
        {
            if (pid <= 0) return false;
            try
            {
                var p = Process.GetProcessById(pid);
                return !p.HasExited && p.ProcessName.IndexOf("AtlasScreenShot", StringComparison.OrdinalIgnoreCase) >= 0;
            }
            catch
            {
                return false;
            }
        }

        private static int SpawnMainBackgroundInstance()
        {
            try
            {
                string exePath = Environment.ProcessPath ?? Process.GetCurrentProcess().MainModule?.FileName;
                if (string.IsNullOrEmpty(exePath)) return -1;

                var proc = Process.Start(new ProcessStartInfo
                {
                    FileName = exePath,
                    Arguments = "--background",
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

        private static void SignalStopWatchdogEvent()
        {
            try
            {
                using (var ev = EventWaitHandle.OpenExisting(StopWatchdogEventName))
                    ev.Set();
            }
            catch { }
        }

        private static void ResetStopWatchdogEvent()
        {
            try
            {
                using (var ev = EventWaitHandle.OpenExisting(StopWatchdogEventName))
                    ev.Reset();
            }
            catch { }
        }
    }
}
