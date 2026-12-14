using System;
using System.Collections.Generic;
using System.IO;
using System.Runtime.Serialization.Json;
using Microsoft.Win32;

namespace Atlas.ScreenShot.Core
{
    public static class ConfigStore
    {
        public const string MsiDefaultsRegistryPath = @"Software\AtlasScreenShot\Defaults";

        private static readonly DataContractJsonSerializer Serializer = new DataContractJsonSerializer(typeof(AppSettings));

        public static string DataDirectory
        {
            get
            {
                var overrideDir = Environment.GetEnvironmentVariable("ATLAS_SCREENSHOT_DATA");
                if (!string.IsNullOrWhiteSpace(overrideDir)) return overrideDir;
                return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "AtlasScreenShot");
            }
        }

        public static string SettingsFilePath => Path.Combine(DataDirectory, "settings.json");

        public static AppSettings UserSettings { get; private set; } = new AppSettings();
        public static AppSettings Effective => PolicyManager.ResolveEffective(UserSettings);

        public static event Action SettingsChanged;

        public static void Load()
        {
            var loaded = new AppSettings();
            bool hasSavedFile = false;

            try
            {
                ApplyMsiDefaults(loaded, Registry.LocalMachine, MsiDefaultsRegistryPath);
            }
            catch { }

            try
            {
                if (File.Exists(SettingsFilePath))
                {
                    using (var fs = new FileStream(SettingsFilePath, FileMode.Open, FileAccess.Read, FileShare.ReadWrite))
                    {
                        var deserialized = Serializer.ReadObject(fs) as AppSettings;
                        if (deserialized != null)
                        {
                            if (deserialized.ConfigSchemaVersion < 2)
                            {
                                deserialized.AlwaysShowTrayIcon = true;
                                deserialized.ShowMagnifierLoupe = true;
                                deserialized.ShowCrosshairGuides = true;
                                if (string.IsNullOrWhiteSpace(deserialized.FreeformHotkey)) deserialized.FreeformHotkey = "Ctrl+Shift+L";
                                if (string.IsNullOrWhiteSpace(deserialized.RepeatLastRegionHotkey)) deserialized.RepeatLastRegionHotkey = "Ctrl+Shift+R";
                                if (string.IsNullOrWhiteSpace(deserialized.TrayClickAction)) deserialized.TrayClickAction = "StartCapture";
                                deserialized.ConfigSchemaVersion = 2;
                            }
                            // Never trust an update source from the user-writable settings file (machine policy only).
                            deserialized.CustomUpdateUrl = string.Empty;
                            loaded = deserialized;
                            hasSavedFile = true;
                        }
                    }
                }
            }
            catch (Exception ex)
            {
                PreserveUnreadableSettingsFile(ex);
            }

            Normalize(loaded);
            UserSettings = loaded;
            PolicyManager.Refresh();

            if (!hasSavedFile)
            {
                // Seed initial settings from SeedDefaults policies if present
                if (PolicyManager.EnforcementMode == PolicyEnforcementMode.SeedDefaults && PolicyManager.HasActivePolicies)
                {
                    UserSettings = PolicyManager.ResolveSeeded(UserSettings);
                }
                Save(raiseEvent: false);
            }
        }

        internal static void ApplyMsiDefaults(AppSettings target, RegistryKey rootKey, string subKeyPath)
        {
            if (target == null || rootKey == null) return;
            using (var key = rootKey.OpenSubKey(subKeyPath))
            {
                if (key == null) return;
                ApplyDictionaryDefaults(target, ReadRegistryValues(key));
            }
        }

        internal static void ApplyDictionaryDefaults(AppSettings target, IDictionary<string, object> values)
        {
            if (target == null || values == null) return;
            if (TryGetBool(values, "AutoStart", out bool autoStart)) target.StartWithWindows = autoStart;
            if (TryGetBool(values, "ReplacePrintScreen", out bool replacePrt)) target.ReplacePrintScreen = replacePrt;
            if (TryGetString(values, "DefaultLanguage", out string lang)) target.Language = AppSettings.NormalizeLanguage(lang);
            if (TryGetString(values, "ThemeMode", out string theme)) target.ThemeMode = AppSettings.NormalizeThemeMode(theme);
            if (TryGetString(values, "AccentColor", out string accent)) target.AccentColor = AppSettings.NormalizeAccentColor(accent);
            if (TryGetString(values, "DefaultCaptureMode", out string mode)) target.DefaultCaptureMode = AppSettings.ParseCaptureMode(mode).ToString();
            if (TryGetInt(values, "DefaultDelaySeconds", out int delay)) target.DefaultDelaySeconds = AppSettings.ClampDelay(delay);
            if (TryGetBool(values, "EnableAutoUpdate", out bool autoUpd)) target.EnableAutoUpdate = autoUpd;
            if (TryGetString(values, "AutoUpdateMode", out string updMode)) target.AutoUpdateMode = AppSettings.NormalizeAutoUpdateMode(updMode);
            if (TryGetInt(values, "ProtectionProfile", out int protProf)) target.ProtectionProfile = AppSettings.ClampProtectionProfile(protProf);
            if (TryGetBool(values, "PreventUserExit", out bool prevExit)) target.PreventUserExit = prevExit;
            if (TryGetBool(values, "DisableSaveToDisk", out bool disSave)) target.DisableSaveToDisk = disSave;
            if (TryGetBool(values, "DisableQrScanner", out bool disQr)) target.DisableQrScanner = disQr;
            if (TryGetInt(values, "JpegQuality", out int jpegQ)) target.JpegQuality = AppSettings.ClampImageQuality(jpegQ);
            if (TryGetBool(values, "EnableWatchdogGuardian", out bool watch)) target.EnableWatchdogGuardian = watch;
            if (TryGetBool(values, "ProtectProcessDacl", out bool dacl)) target.ProtectProcessDacl = dacl;
            if (TryGetBool(values, "AlwaysShowTrayIcon", out bool showTray)) target.AlwaysShowTrayIcon = showTray;
            if (TryGetBool(values, "ForcePrintScreenKey", out bool forcePrt)) target.ForcePrintScreenKey = forcePrt;
            if (TryGetBool(values, "InterceptWinShiftS", out bool winShiftS)) target.InterceptWinShiftS = winShiftS;
            if (TryGetBool(values, "LockHotkeys", out bool lockHk)) target.LockHotkeys = lockHk;

            // Protection flags go through the shared resolver so AtlasGuardian derives exactly the same baseline
            // (the MSI writes every property, "0" meaning "not requested": a profile can only raise the flags).
            var baseline = Atlas.ScreenShot.Shared.ProtectionPolicyResolver.ResolveMsiDefaults(
                target.ProtectionProfile, target.PreventUserExit, target.EnableWatchdogGuardian, target.ProtectProcessDacl, target.StartWithWindows);
            target.PreventUserExit = baseline.PreventExit;
            target.EnableWatchdogGuardian = baseline.Watchdog;
            target.ProtectProcessDacl = baseline.Dacl;
            target.StartWithWindows = baseline.AutoStart;
            if (TryGetString(values, "TrayClickAction", out string trayAct)) target.TrayClickAction = AppSettings.NormalizeTrayClickAction(trayAct);
            if (TryGetString(values, "PostCaptureWorkflow", out string workflow)) target.PostCaptureWorkflow = AppSettings.NormalizePostCaptureWorkflow(workflow);
            if (TryGetString(values, "CompanyName", out string company)) target.CompanyName = company;
            if (TryGetString(values, "CustomAppSubtitle", out string subtitle)) target.CustomAppSubtitle = subtitle;
            if (TryGetString(values, "CustomLogoPath", out string logo)) target.CustomLogoPath = ClipboardHelper.NormalizeSafeLocalImagePath(logo, requireExists: false);
            if (TryGetString(values, "CustomSupportLabel", out string supportLabel)) target.CustomSupportLabel = supportLabel;
            if (TryGetString(values, "CustomSupportUrl", out string supportUrl)) target.CustomSupportUrl = AppSettings.NormalizeSafeSupportUrl(supportUrl);
        }

        public static void Save(bool raiseEvent = true)
        {
            Normalize(UserSettings);
            try
            {
                Directory.CreateDirectory(DataDirectory);
                string tmpPath = Path.Combine(DataDirectory, $"settings.{Guid.NewGuid():N}.tmp");
                try
                {
                    using (var ms = new MemoryStream())
                    {
                        Serializer.WriteObject(ms, UserSettings);
                        using (var fs = new FileStream(tmpPath, FileMode.CreateNew, FileAccess.Write, FileShare.None))
                        {
                            ms.Position = 0;
                            ms.CopyTo(fs);
                            // On disk before the rename: a power cut must not leave an empty settings.json behind
                            fs.Flush(flushToDisk: true);
                        }
                    }
                    File.Move(tmpPath, SettingsFilePath, overwrite: true);
                }
                finally
                {
                    try { if (File.Exists(tmpPath)) File.Delete(tmpPath); } catch { }
                }
            }
            catch { }

            if (raiseEvent) SettingsChanged?.Invoke();
        }

        /// <summary>
        /// settings.json could not be read and the next save would replace it with the defaults: keep a copy
        /// (settings.unreadable.json, next to it) so the user's choices can still be recovered.
        /// </summary>
        private static void PreserveUnreadableSettingsFile(Exception ex)
        {
            try
            {
                if (!File.Exists(SettingsFilePath)) return;
                string copy = Path.Combine(DataDirectory, "settings.unreadable.json");
                File.Copy(SettingsFilePath, copy, overwrite: true);
                Atlas.ScreenShot.Shared.ResilienceLog.Write("settings", $"settings.json could not be read ({ex.GetType().Name}: {ex.Message}); kept a copy in {copy} and loaded the defaults.");
            }
            catch { }
        }

        public static void ResetToDefaults()
        {
            var prev = UserSettings.PreviousWindowsSnippingSetting;
            UserSettings = new AppSettings { PreviousWindowsSnippingSetting = prev };
            try { ApplyMsiDefaults(UserSettings, Registry.LocalMachine, MsiDefaultsRegistryPath); } catch { }
            Save();
        }

        public static string ResolveSaveFolder()
        {
            var raw = Effective.SaveFolder;
            if (string.IsNullOrWhiteSpace(raw))
                raw = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.MyPictures), "Atlas ScreenShot");
            var expanded = Environment.ExpandEnvironmentVariables(raw);
            if (expanded.Contains("%OneDriveCommercial%"))
                expanded = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.MyPictures), "Atlas ScreenShot");
            return expanded;
        }

        public static void Normalize(AppSettings s)
        {
            if (s == null) return;
            if (s.ConfigSchemaVersion < 2) s.ConfigSchemaVersion = 2;
            s.Language = AppSettings.NormalizeLanguage(s.Language);
            s.ThemeMode = AppSettings.NormalizeThemeMode(s.ThemeMode);
            s.AccentColor = AppSettings.NormalizeAccentColor(s.AccentColor);
            s.DefaultCaptureMode = AppSettings.ParseCaptureMode(s.DefaultCaptureMode).ToString();
            s.PostCaptureWorkflow = AppSettings.NormalizePostCaptureWorkflow(s.PostCaptureWorkflow);
            s.DefaultStudioBackdrop = AppSettings.NormalizeStudioBackdrop(s.DefaultStudioBackdrop);
            s.TrayClickAction = AppSettings.NormalizeTrayClickAction(s.TrayClickAction);
            s.DefaultDelaySeconds = AppSettings.ClampDelay(s.DefaultDelaySeconds);
            s.DefaultStepStartNumber = AppSettings.ClampStepStart(s.DefaultStepStartNumber);
            s.DimOpacity = Math.Max(0.20, Math.Min(0.85, s.DimOpacity));
            s.BlurStrength = Math.Max(4, Math.Min(32, s.BlurStrength));
            s.StrokeThickness = Math.Max(1.0, Math.Min(20.0, s.StrokeThickness));
            s.ImageFormat = AppSettings.NormalizeImageFormat(s.ImageFormat);
            s.AutoUpdateMode = AppSettings.NormalizeAutoUpdateMode(s.AutoUpdateMode);
            s.UpdateCheckIntervalHours = AppSettings.ClampUpdateInterval(s.UpdateCheckIntervalHours);
            s.UpdateChannel = AppSettings.NormalizeUpdateChannel(s.UpdateChannel);
            s.MaxHistoryItems = AppSettings.ClampHistoryLimit(s.MaxHistoryItems);
            s.JpegQuality = AppSettings.ClampImageQuality(s.JpegQuality);
            s.ProtectionProfile = AppSettings.ClampProtectionProfile(s.ProtectionProfile);
            s.CustomSupportUrl = AppSettings.NormalizeSafeSupportUrl(s.CustomSupportUrl);
            s.CustomLogoPath = ClipboardHelper.NormalizeSafeLocalImagePath(s.CustomLogoPath, requireExists: false);
            if (!UpdateService.TryResolveSafeUpdateEndpoint(s.CustomUpdateUrl, out _, out _))
                s.CustomUpdateUrl = string.Empty;
            if (s.DisableSaveToDisk)
                s.AutoSaveCaptures = false;
            if (string.IsNullOrWhiteSpace(s.StrokeColor)) s.StrokeColor = "#EF4444";
            s.PrimaryPrintHotkey = HotkeyBinding.NormalizeShortcutOrDefault(s.PrimaryPrintHotkey, "PrintScreen");
            s.RegionHotkey = HotkeyBinding.NormalizeOptionalShortcut(s.RegionHotkey);
            s.CircularHotkey = HotkeyBinding.NormalizeOptionalShortcut(s.CircularHotkey);
            s.FreeformHotkey = HotkeyBinding.NormalizeOptionalShortcut(s.FreeformHotkey);
            s.RepeatLastRegionHotkey = HotkeyBinding.NormalizeOptionalShortcut(s.RepeatLastRegionHotkey);
            s.WindowHotkey = HotkeyBinding.NormalizeOptionalShortcut(s.WindowHotkey);
            s.MonitorHotkey = HotkeyBinding.NormalizeOptionalShortcut(s.MonitorHotkey);
            s.FullScreenHotkey = HotkeyBinding.NormalizeOptionalShortcut(s.FullScreenHotkey);
            s.DelayedCaptureHotkey = HotkeyBinding.NormalizeOptionalShortcut(s.DelayedCaptureHotkey);
            s.QuickOcrHotkey = HotkeyBinding.NormalizeOptionalShortcut(s.QuickOcrHotkey);
            s.ColorPickerHotkey = HotkeyBinding.NormalizeOptionalShortcut(s.ColorPickerHotkey);
            s.OpenAppHotkey = HotkeyBinding.NormalizeOptionalShortcut(s.OpenAppHotkey);
            if (string.IsNullOrWhiteSpace(s.FileNamePattern)) s.FileNamePattern = "Atlas_{date}_{time}_{seq}";
            if (string.IsNullOrWhiteSpace(s.WatermarkTemplate)) s.WatermarkTemplate = "{user} · {machine} · {date} {time}";
        }

        internal static Dictionary<string, object> ReadRegistryValues(RegistryKey key)
        {
            var dict = new Dictionary<string, object>(StringComparer.OrdinalIgnoreCase);
            foreach (var name in key.GetValueNames())
            {
                var val = key.GetValue(name);
                if (val != null) dict[name] = val;
            }
            return dict;
        }

        internal static bool TryGetBool(IDictionary<string, object> dict, string key, out bool result)
        {
            result = false;
            if (!dict.TryGetValue(key, out var val) || val == null) return false;
            if (val is int i) { result = i != 0; return true; }
            if (val is long l) { result = l != 0; return true; }
            if (val is bool b) { result = b; return true; }
            var s = val.ToString().Trim();
            if (s == "1" || s.Equals("true", StringComparison.OrdinalIgnoreCase)) { result = true; return true; }
            if (s == "0" || s.Equals("false", StringComparison.OrdinalIgnoreCase)) { result = false; return true; }
            return false;
        }

        internal static bool TryGetInt(IDictionary<string, object> dict, string key, out int result)
        {
            result = 0;
            if (!dict.TryGetValue(key, out var val) || val == null) return false;
            if (val is int i) { result = i; return true; }
            if (val is long l) { result = (int)l; return true; }
            return int.TryParse(val.ToString().Trim(), out result);
        }

        internal static bool TryGetString(IDictionary<string, object> dict, string key, out string result)
        {
            result = null;
            if (!dict.TryGetValue(key, out var val) || val == null) return false;
            var s = val.ToString().Trim();
            if (string.IsNullOrEmpty(s)) return false;
            result = s;
            return true;
        }
    }
}
