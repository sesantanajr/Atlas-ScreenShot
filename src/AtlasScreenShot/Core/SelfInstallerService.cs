using System;
using System.Diagnostics;
using System.IO;
using System.Text;
using System.Threading.Tasks;
using Microsoft.Win32;

namespace Atlas.ScreenShot.Core
{
    public sealed class InstallOptions
    {
        public bool StartWithWindows { get; set; } = true;
        public bool ReplacePrintScreen { get; set; } = true;
        public bool CreateDesktopShortcut { get; set; } = false;
        public bool EnableAutoUpdate { get; set; } = true;
        public bool LaunchAfterFinish { get; set; } = true;
    }

    /// <summary>
    /// Built-in per-user installer, uninstaller, shortcut creator, and Intune diagnostic reporter.
    /// Allows silent or graphical self-installation when running outside the MSI, and cleanly detects MSI installs.
    /// </summary>
    public static class SelfInstallerService
    {
        private const string UserUninstallKey = @"Software\Microsoft\Windows\CurrentVersion\Uninstall\AtlasScreenShot";

        public static string PerUserInstallDir =>
            Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Programs", "Atlas ScreenShot");

        public static string PerUserExePath => Path.Combine(PerUserInstallDir, "AtlasScreenShot.exe");

        public static bool IsMachineMsiInstalled()
        {
            try
            {
                string currentExe = Environment.ProcessPath ?? Process.GetCurrentProcess().MainModule?.FileName ?? string.Empty;
                string pf = Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles);
                if (!string.IsNullOrEmpty(pf) && currentExe.StartsWith(pf, StringComparison.OrdinalIgnoreCase))
                    return true;
                using (var key = Registry.LocalMachine.OpenSubKey(ConfigStore.MsiDefaultsRegistryPath))
                    return key?.GetValue("InstalledVersion") != null;
            }
            catch { return false; }
        }

        public static string GetInstallScopeLabel()
        {
            if (IsMachineMsiInstalled()) return "MSI (Program Files · Sistema)";
            string current = Environment.ProcessPath ?? Process.GetCurrentProcess().MainModule?.FileName ?? string.Empty;
            if (current.StartsWith(PerUserInstallDir, StringComparison.OrdinalIgnoreCase))
                return "Per-User (LocalAppData)";
            return "Portable";
        }

        public static async Task<string> InstallAsync(InstallOptions options, Action<int, string> progress = null)
        {
            options = options ?? new InstallOptions();
            string currentExe = Environment.ProcessPath ?? Process.GetCurrentProcess().MainModule?.FileName;
            string targetExe = IsMachineMsiInstalled() ? currentExe : PerUserExePath;

            progress?.Invoke(15, "Preparando diretório de instalação...");
            await Task.Delay(180);

            if (!IsMachineMsiInstalled() && !string.IsNullOrEmpty(currentExe))
            {
                Directory.CreateDirectory(PerUserInstallDir);
                if (!string.Equals(Path.GetFullPath(currentExe), Path.GetFullPath(targetExe), StringComparison.OrdinalIgnoreCase))
                {
                    progress?.Invoke(38, "Copiando AtlasScreenShot.exe...");
                    if (File.Exists(targetExe))
                    {
                        string old = targetExe + ".old";
                        try { if (File.Exists(old)) File.Delete(old); } catch { }
                        try { File.Move(targetExe, old); } catch { }
                    }
                    File.Copy(currentExe, targetExe, overwrite: true);

                    string srcGuardian = Path.Combine(Path.GetDirectoryName(currentExe) ?? string.Empty, "AtlasGuardian.exe");
                    string dstGuardian = Path.Combine(PerUserInstallDir, "AtlasGuardian.exe");
                    if (File.Exists(srcGuardian))
                    {
                        try
                        {
                            if (File.Exists(dstGuardian))
                            {
                                string oldG = dstGuardian + ".old";
                                try { if (File.Exists(oldG)) File.Delete(oldG); } catch { }
                                try { File.Move(dstGuardian, oldG); } catch { }
                            }
                            File.Copy(srcGuardian, dstGuardian, overwrite: true);
                        }
                        catch { }
                    }
                }

                progress?.Invoke(58, "Criando atalhos no Menu Iniciar...");
                string startMenu = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Programs), "Atlas ScreenShot.lnk");
                CreateShortcut(startMenu, targetExe, "Atlas ScreenShot");

                if (options.CreateDesktopShortcut)
                {
                    string desktop = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory), "Atlas ScreenShot.lnk");
                    CreateShortcut(desktop, targetExe, "Atlas ScreenShot");
                }

                RegisterPerUserUninstall(targetExe);
            }

            progress?.Invoke(78, "Aplicando configurações de inicialização e PrintScreen...");
            await Task.Delay(180);

            if (!PolicyManager.IsSettingLocked("StartWithWindows"))
                ConfigStore.UserSettings.StartWithWindows = options.StartWithWindows;
            if (!PolicyManager.IsSettingLocked("ReplacePrintScreen"))
                ConfigStore.UserSettings.ReplacePrintScreen = options.ReplacePrintScreen;
            if (!PolicyManager.IsSettingLocked("EnableAutoUpdate"))
                ConfigStore.UserSettings.EnableAutoUpdate = options.EnableAutoUpdate;

            ConfigStore.Save();
            StartupManager.SyncWithSettings();
            HotkeyManager.SyncWindowsPrintScreenSetting(ConfigStore.Effective.ReplacePrintScreen);

            progress?.Invoke(100, "Instalação concluída com sucesso!");
            return targetExe;
        }

        public static bool UninstallPerUser()
        {
            if (ConfigStore.Effective.PreventUserExit && !UpdateService.IsCurrentProcessElevated() && !WatchdogService.IsAuthorizedShutdownAllowed())
            {
                return false;
            }
            try
            {
                WatchdogService.BeginMaintenanceWindow(TimeSpan.FromMinutes(2));
                SingleInstanceManager.SignalQuit();
                using (var runKey = Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Run", writable: true))
                    runKey?.DeleteValue("AtlasScreenShot", throwOnMissingValue: false);

                Registry.CurrentUser.DeleteSubKeyTree(UserUninstallKey, throwOnMissingSubKey: false);

                string startMenu = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Programs), "Atlas ScreenShot.lnk");
                string desktop = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory), "Atlas ScreenShot.lnk");
                try { if (File.Exists(startMenu)) File.Delete(startMenu); } catch { }
                try { if (File.Exists(desktop)) File.Delete(desktop); } catch { }

                if (Directory.Exists(PerUserInstallDir))
                {
                    string cmd = $"/c timeout /t 2 /nobreak >nul & rmdir /s /q \"{PerUserInstallDir}\"";
                    Process.Start(new ProcessStartInfo("cmd.exe", cmd) { CreateNoWindow = true, WindowStyle = ProcessWindowStyle.Hidden, UseShellExecute = false });
                }
                return true;
            }
            catch { return false; }
        }

        public static void RefreshRegisteredVersion(string version)
        {
            try
            {
                using (var k = Registry.CurrentUser.OpenSubKey(UserUninstallKey, writable: true))
                {
                    if (k != null) k.SetValue("DisplayVersion", version);
                }
            }
            catch { }
        }

        private static void RegisterPerUserUninstall(string targetExe)
        {
            try
            {
                using (var k = Registry.CurrentUser.CreateSubKey(UserUninstallKey))
                {
                    if (k == null) return;
                    k.SetValue("DisplayName", "Atlas ScreenShot");
                    k.SetValue("DisplayVersion", App.AppVersion);
                    k.SetValue("Publisher", "Jornada 365");
                    k.SetValue("DisplayIcon", targetExe);
                    k.SetValue("InstallLocation", Path.GetDirectoryName(targetExe));
                    k.SetValue("UninstallString", $"\"{targetExe}\" --uninstall");
                    k.SetValue("QuietUninstallString", $"\"{targetExe}\" --uninstall --silent");
                    k.SetValue("URLInfoAbout", "https://github.com/sesantanajr/Atlas-ScreenShot");
                    k.SetValue("NoModify", 1, RegistryValueKind.DWord);
                    k.SetValue("NoRepair", 1, RegistryValueKind.DWord);
                    k.SetValue("EstimatedSize", (int)(new FileInfo(targetExe).Length / 1024), RegistryValueKind.DWord);
                }
            }
            catch { }
        }

        private static void CreateShortcut(string shortcutPath, string targetPath, string description)
        {
            try
            {
                var shellType = Type.GetTypeFromProgID("WScript.Shell");
                if (shellType == null) return;
                object shell = Activator.CreateInstance(shellType);
                object link = shellType.InvokeMember("CreateShortcut", System.Reflection.BindingFlags.InvokeMethod, null, shell, new object[] { shortcutPath });
                var linkType = link.GetType();
                linkType.InvokeMember("TargetPath", System.Reflection.BindingFlags.SetProperty, null, link, new object[] { targetPath });
                linkType.InvokeMember("WorkingDirectory", System.Reflection.BindingFlags.SetProperty, null, link, new object[] { Path.GetDirectoryName(targetPath) ?? string.Empty });
                linkType.InvokeMember("Description", System.Reflection.BindingFlags.SetProperty, null, link, new object[] { description });
                linkType.InvokeMember("IconLocation", System.Reflection.BindingFlags.SetProperty, null, link, new object[] { targetPath + ",0" });
                linkType.InvokeMember("Save", System.Reflection.BindingFlags.InvokeMethod, null, link, null);
            }
            catch { }
        }

        /// <summary>Structured JSON health/inventory report for Microsoft Intune Proactive Remediations (--status).</summary>
        public static string BuildDiagnosticsJson()
        {
            var eff = ConfigStore.Effective;
            var policies = PolicyManager.GetActiveEntries();
            var sb = new StringBuilder();
            sb.AppendLine("{");
            sb.AppendLine($"  \"product\": \"Atlas ScreenShot\",");
            sb.AppendLine($"  \"version\": \"{EscapeJson(App.AppVersion)}\",");
            sb.AppendLine($"  \"installScope\": \"{EscapeJson(GetInstallScopeLabel())}\",");
            sb.AppendLine($"  \"machineMsiInstalled\": {IsMachineMsiInstalled().ToString().ToLowerInvariant()},");
            sb.AppendLine($"  \"language\": \"{EscapeJson(eff.Language)}\",");
            sb.AppendLine($"  \"themeMode\": \"{EscapeJson(eff.ThemeMode)}\",");
            sb.AppendLine($"  \"accentColor\": \"{EscapeJson(eff.AccentColor)}\",");
            sb.AppendLine($"  \"startWithWindows\": {eff.StartWithWindows.ToString().ToLowerInvariant()},");
            sb.AppendLine($"  \"replacePrintScreen\": {eff.ReplacePrintScreen.ToString().ToLowerInvariant()},");
            sb.AppendLine($"  \"forcePrintScreenKey\": {eff.ForcePrintScreenKey.ToString().ToLowerInvariant()},");
            sb.AppendLine($"  \"allowPrintScreenFallbacks\": {eff.AllowPrintScreenFallbacks.ToString().ToLowerInvariant()},");
            sb.AppendLine($"  \"interceptWinShiftS\": {eff.InterceptWinShiftS.ToString().ToLowerInvariant()},");
            sb.AppendLine($"  \"lockHotkeys\": {eff.LockHotkeys.ToString().ToLowerInvariant()},");
            sb.AppendLine($"  \"primaryHotkey\": \"{EscapeJson(eff.PrimaryPrintHotkey)}\",");
            sb.AppendLine($"  \"freeformHotkey\": \"{EscapeJson(eff.FreeformHotkey)}\",");
            sb.AppendLine($"  \"repeatLastRegionHotkey\": \"{EscapeJson(eff.RepeatLastRegionHotkey)}\",");
            sb.AppendLine($"  \"hotkeyEngine\": \"{EscapeJson(HotkeyManager.LastEngineSummary)}\",");
            sb.AppendLine($"  \"osHotkeysRegistered\": {HotkeyManager.LastOsRegisteredCount},");
            sb.AppendLine($"  \"defaultCaptureMode\": \"{EscapeJson(eff.DefaultCaptureMode)}\",");
            sb.AppendLine($"  \"postCaptureWorkflow\": \"{EscapeJson(eff.PostCaptureWorkflow)}\",");
            sb.AppendLine($"  \"defaultDelaySeconds\": {eff.DefaultDelaySeconds},");
            sb.AppendLine($"  \"alwaysShowTrayIcon\": {eff.AlwaysShowTrayIcon.ToString().ToLowerInvariant()},");
            sb.AppendLine($"  \"trayClickAction\": \"{EscapeJson(eff.TrayClickAction)}\",");
            sb.AppendLine($"  \"companyName\": \"{EscapeJson(eff.CompanyName)}\",");
            sb.AppendLine($"  \"enableAutoUpdate\": {eff.EnableAutoUpdate.ToString().ToLowerInvariant()},");
            sb.AppendLine($"  \"autoUpdateMode\": \"{EscapeJson(eff.AutoUpdateMode)}\",");
            sb.AppendLine($"  \"updateChannel\": \"{EscapeJson(eff.UpdateChannel)}\",");
            sb.AppendLine($"  \"preventUserExit\": {eff.PreventUserExit.ToString().ToLowerInvariant()},");
            sb.AppendLine($"  \"protectionProfile\": {eff.ProtectionProfile},");
            sb.AppendLine($"  \"watchdogEnabled\": {eff.EnableWatchdogGuardian.ToString().ToLowerInvariant()},");
            sb.AppendLine($"  \"protectProcessDacl\": {eff.ProtectProcessDacl.ToString().ToLowerInvariant()},");
            sb.AppendLine($"  \"disableSaveToDisk\": {eff.DisableSaveToDisk.ToString().ToLowerInvariant()},");
            sb.AppendLine($"  \"disableQrScanner\": {eff.DisableQrScanner.ToString().ToLowerInvariant()},");
            sb.AppendLine($"  \"jpegQuality\": {eff.JpegQuality},");
            sb.AppendLine($"  \"guardianHostPresent\": {File.Exists(Path.Combine(AppContext.BaseDirectory, "AtlasGuardian.exe")).ToString().ToLowerInvariant()},");
            sb.AppendLine($"  \"policyEnforcementMode\": \"{PolicyManager.EnforcementMode}\",");
            sb.AppendLine($"  \"activePolicyCount\": {policies.Count}");
            sb.AppendLine("}");
            return sb.ToString();
        }

        private static string EscapeJson(string s)
        {
            return (s ?? string.Empty).Replace("\\", "\\\\").Replace("\"", "\\\"");
        }
    }
}
