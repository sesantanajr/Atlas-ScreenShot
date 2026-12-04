using System;
using System.Diagnostics;
using Microsoft.Win32;

namespace Atlas.ScreenShot.Core
{
    public static class StartupManager
    {
        private const string RunKeyPath = @"Software\Microsoft\Windows\CurrentVersion\Run";
        private const string ValueName = "AtlasScreenShot";

        public static void SyncWithSettings()
        {
            var effective = ConfigStore.Effective;
            try
            {
                string exePath = Environment.ProcessPath ?? Process.GetCurrentProcess().MainModule?.FileName;
                if (string.IsNullOrWhiteSpace(exePath)) return;

                // If HKLM Run already registers us (via MSI AUTOSTART=1), only manage HKCU when user toggles off/on
                bool hklmHasRun = false;
                try
                {
                    using (var hklm = Registry.LocalMachine.OpenSubKey(RunKeyPath))
                        hklmHasRun = hklm?.GetValue(ValueName) != null;
                }
                catch { }

                using (var key = Registry.CurrentUser.OpenSubKey(RunKeyPath, writable: true))
                {
                    if (key == null) return;
                    if (effective.StartWithWindows)
                    {
                        if (!hklmHasRun)
                            key.SetValue(ValueName, $"\"{exePath}\" --background", RegistryValueKind.String);
                    }
                    else
                    {
                        if (key.GetValue(ValueName) != null)
                            key.DeleteValue(ValueName, throwOnMissingValue: false);
                    }
                }
            }
            catch { }
        }
    }
}
