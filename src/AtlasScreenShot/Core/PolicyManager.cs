using System;
using System.Collections.Generic;
using System.Linq;
using Microsoft.Win32;

namespace Atlas.ScreenShot.Core
{
    /// <summary>
    /// Reads Group Policy / Microsoft Intune ADMX policies from HKLM\Software\Policies\AtlasScreenShot
    /// and HKCU\Software\Policies\AtlasScreenShot. HKLM takes precedence over HKCU.
    /// Supports both Enforced (locks UI controls) and SeedDefaults (pre-fills corporate defaults).
    /// </summary>
    public static class PolicyManager
    {
        public const string PolicyRegistryPath = @"Software\Policies\AtlasScreenShot";

        private static Dictionary<string, object> _machinePolicies = new Dictionary<string, object>(StringComparer.OrdinalIgnoreCase);
        private static Dictionary<string, object> _userPolicies = new Dictionary<string, object>(StringComparer.OrdinalIgnoreCase);

        public static PolicyEnforcementMode EnforcementMode { get; private set; } = PolicyEnforcementMode.Enforced;
        public static bool HasActivePolicies => _machinePolicies.Count > 0 || _userPolicies.Count > 0;

        public static void Refresh()
        {
            var hklm = ReadScope(Registry.LocalMachine);
            var hkcu = ReadScope(Registry.CurrentUser);
            LoadFromDictionaries(hklm, hkcu);
        }

        internal static void LoadFromDictionaries(IDictionary<string, object> hklm, IDictionary<string, object> hkcu)
        {
            _machinePolicies = hklm != null
                ? new Dictionary<string, object>(hklm, StringComparer.OrdinalIgnoreCase)
                : new Dictionary<string, object>(StringComparer.OrdinalIgnoreCase);

            _userPolicies = hkcu != null
                ? new Dictionary<string, object>(hkcu, StringComparer.OrdinalIgnoreCase)
                : new Dictionary<string, object>(StringComparer.OrdinalIgnoreCase);

            EnforcementMode = PolicyEnforcementMode.Enforced;
            var merged = GetMergedValues();
            if (merged.TryGetValue("PolicyEnforcementMode", out var modeObj) && modeObj != null)
            {
                var s = modeObj.ToString().Trim();
                if (s == "1" || s.Equals("SeedDefaults", StringComparison.OrdinalIgnoreCase))
                    EnforcementMode = PolicyEnforcementMode.SeedDefaults;
            }
        }

        private static Dictionary<string, object> ReadScope(RegistryKey root)
        {
            try
            {
                using (var key = root.OpenSubKey(PolicyRegistryPath))
                {
                    if (key == null) return new Dictionary<string, object>(StringComparer.OrdinalIgnoreCase);
                    return ConfigStore.ReadRegistryValues(key);
                }
            }
            catch
            {
                return new Dictionary<string, object>(StringComparer.OrdinalIgnoreCase);
            }
        }

        private static Dictionary<string, object> GetMergedValues()
        {
            var merged = new Dictionary<string, object>(_userPolicies, StringComparer.OrdinalIgnoreCase);
            foreach (var kv in _machinePolicies)
                merged[kv.Key] = kv.Value; // HKLM wins over HKCU
            return merged;
        }

        public static bool IsSettingLocked(string policyKey)
        {
            if (EnforcementMode != PolicyEnforcementMode.Enforced) return false;
            return _machinePolicies.ContainsKey(policyKey) || _userPolicies.ContainsKey(policyKey);
        }

        public static List<ActivePolicyEntry> GetActiveEntries()
        {
            var merged = GetMergedValues();
            var list = new List<ActivePolicyEntry>();
            foreach (var kv in merged.OrderBy(k => k.Key, StringComparer.OrdinalIgnoreCase))
            {
                if (kv.Key.Equals("PolicyEnforcementMode", StringComparison.OrdinalIgnoreCase)) continue;
                list.Add(new ActivePolicyEntry
                {
                    Key = kv.Key,
                    Source = _machinePolicies.ContainsKey(kv.Key) ? "HKLM (Device / Intune)" : "HKCU (User / GPO)",
                    Value = kv.Value?.ToString() ?? string.Empty,
                    Enforced = EnforcementMode == PolicyEnforcementMode.Enforced
                });
            }
            return list;
        }

        public static AppSettings ResolveEffective(AppSettings userSettings)
        {
            var result = (userSettings ?? new AppSettings()).Clone();
            var merged = GetMergedValues();
            if (merged.Count == 0)
            {
                ConfigStore.Normalize(result);
                return result;
            }

            // In SeedDefaults mode, policies apply only if the caller specifically resolves initial seeding;
            // in Enforced mode, policies always override user values.
            bool applyOverrides = EnforcementMode == PolicyEnforcementMode.Enforced;
            if (!applyOverrides)
            {
                ConfigStore.Normalize(result);
                return result;
            }

            ApplyPoliciesToSettings(result, merged);
            ConfigStore.Normalize(result);
            return result;
        }

        internal static AppSettings ResolveSeeded(AppSettings baseSettings)
        {
            var result = (baseSettings ?? new AppSettings()).Clone();
            ApplyPoliciesToSettings(result, GetMergedValues());
            ConfigStore.Normalize(result);
            return result;
        }

        private static void ApplyPoliciesToSettings(AppSettings target, Dictionary<string, object> merged)
        {
            if (ConfigStore.TryGetBool(merged, "StartWithWindows", out bool startWin)) target.StartWithWindows = startWin;
            if (ConfigStore.TryGetBool(merged, "ReplacePrintScreen", out bool replacePrt)) target.ReplacePrintScreen = replacePrt;
            if (ConfigStore.TryGetString(merged, "PrimaryPrintHotkey", out string primaryHk)) target.PrimaryPrintHotkey = primaryHk;
            if (ConfigStore.TryGetString(merged, "RegionHotkey", out string regionHk)) target.RegionHotkey = regionHk;
            if (ConfigStore.TryGetString(merged, "CircularHotkey", out string circHk)) target.CircularHotkey = circHk;
            if (ConfigStore.TryGetString(merged, "WindowHotkey", out string winHk)) target.WindowHotkey = winHk;
            if (ConfigStore.TryGetString(merged, "MonitorHotkey", out string monHk)) target.MonitorHotkey = monHk;
            if (ConfigStore.TryGetString(merged, "FullScreenHotkey", out string fullHk)) target.FullScreenHotkey = fullHk;
            if (ConfigStore.TryGetString(merged, "DelayedCaptureHotkey", out string delayHk)) target.DelayedCaptureHotkey = delayHk;
            if (ConfigStore.TryGetString(merged, "ColorPickerHotkey", out string colorHk)) target.ColorPickerHotkey = colorHk;

            if (ConfigStore.TryGetString(merged, "DefaultCaptureMode", out string mode)) target.DefaultCaptureMode = AppSettings.ParseCaptureMode(mode).ToString();
            if (ConfigStore.TryGetInt(merged, "DefaultDelaySeconds", out int delay)) target.DefaultDelaySeconds = AppSettings.ClampDelay(delay);

            if (ConfigStore.TryGetString(merged, "AppThemeMode", out string theme)) target.ThemeMode = AppSettings.NormalizeThemeMode(theme);
            if (ConfigStore.TryGetString(merged, "ThemeAccentPreset", out string preset)) target.AccentColor = AppSettings.NormalizeAccentColor(preset);
            if (ConfigStore.TryGetString(merged, "ThemeAccentColor", out string customAccent)) target.AccentColor = AppSettings.NormalizeAccentColor(customAccent);
            if (ConfigStore.TryGetString(merged, "AppLanguage", out string lang)) target.Language = AppSettings.NormalizeLanguage(lang);

            if (ConfigStore.TryGetInt(merged, "DefaultStepStartNumber", out int stepStart)) target.DefaultStepStartNumber = AppSettings.ClampStepStart(stepStart);
            if (ConfigStore.TryGetBool(merged, "AutoCopyToClipboard", out bool autoCopy)) target.AutoCopyToClipboard = autoCopy;
            if (ConfigStore.TryGetBool(merged, "AutoSaveCaptures", out bool autoSave)) target.AutoSaveCaptures = autoSave;
            if (ConfigStore.TryGetString(merged, "DefaultSaveFolder", out string saveDir)) target.SaveFolder = saveDir;
            if (ConfigStore.TryGetString(merged, "DefaultImageFormat", out string fmt)) target.ImageFormat = AppSettings.NormalizeImageFormat(fmt);

            if (ConfigStore.TryGetBool(merged, "DisableOcr", out bool disOcr)) target.DisableOcr = disOcr;
            if (ConfigStore.TryGetBool(merged, "DisablePinToScreen", out bool disPin)) target.DisablePinToScreen = disPin;

            // v1.1.0: Auto-Update & Governance Policies
            if (ConfigStore.TryGetBool(merged, "EnableAutoUpdate", out bool autoUpd)) target.EnableAutoUpdate = autoUpd;
            if (ConfigStore.TryGetString(merged, "AutoUpdateMode", out string updMode)) target.AutoUpdateMode = AppSettings.NormalizeAutoUpdateMode(updMode);
            if (ConfigStore.TryGetInt(merged, "UpdateCheckIntervalHours", out int updHours)) target.UpdateCheckIntervalHours = AppSettings.ClampUpdateInterval(updHours);
            if (ConfigStore.TryGetString(merged, "UpdateChannel", out string updChan)) target.UpdateChannel = AppSettings.NormalizeUpdateChannel(updChan);
            if (ConfigStore.TryGetString(merged, "CustomUpdateUrl", out string customUrl)) target.CustomUpdateUrl = customUrl;
            if (ConfigStore.TryGetBool(merged, "EnforceWatermark", out bool wmEnf)) target.EnableWatermark = wmEnf;
            if (ConfigStore.TryGetString(merged, "WatermarkTemplate", out string wmTpl)) target.WatermarkTemplate = wmTpl;
            if (ConfigStore.TryGetInt(merged, "MaxHistoryItems", out int maxHist)) target.MaxHistoryItems = AppSettings.ClampHistoryLimit(maxHist);

            // v1.2.0: Corporate Persistence & Anti-Termination Policies
            if (ConfigStore.TryGetBool(merged, "PreventUserExit", out bool prevExit)) target.PreventUserExit = prevExit;
            if (ConfigStore.TryGetBool(merged, "EnableWatchdogGuardian", out bool watch)) target.EnableWatchdogGuardian = watch;
            if (ConfigStore.TryGetBool(merged, "ProtectProcessDacl", out bool dacl)) target.ProtectProcessDacl = dacl;

            if (target.PreventUserExit)
            {
                target.CloseToTray = true;
                target.StartWithWindows = true;
            }

            if (!target.EnableAutoUpdate) target.AutoUpdateMode = "Disabled";
        }
    }
}
