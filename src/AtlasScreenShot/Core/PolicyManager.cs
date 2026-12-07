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
        private static string _lastPolicyFingerprint = string.Empty;

        public static PolicyEnforcementMode EnforcementMode { get; private set; } = PolicyEnforcementMode.Enforced;
        public static bool HasActivePolicies => _machinePolicies.Count > 0 || _userPolicies.Count > 0;

        public static void Refresh()
        {
            var hklm = ReadScope(Registry.LocalMachine);
            var hkcu = ReadScope(Registry.CurrentUser);
            LoadFromDictionaries(hklm, hkcu);
        }

        public static bool RefreshIfChanged()
        {
            var hklm = ReadScope(Registry.LocalMachine);
            var hkcu = ReadScope(Registry.CurrentUser);
            string fp = BuildFingerprint(hklm, hkcu);
            if (string.Equals(fp, _lastPolicyFingerprint, StringComparison.Ordinal))
                return false;
            LoadFromDictionaries(hklm, hkcu);
            return true;
        }

        internal static void LoadFromDictionaries(IDictionary<string, object> hklm, IDictionary<string, object> hkcu)
        {
            _machinePolicies = hklm != null
                ? new Dictionary<string, object>(hklm, StringComparer.OrdinalIgnoreCase)
                : new Dictionary<string, object>(StringComparer.OrdinalIgnoreCase);

            _userPolicies = hkcu != null
                ? new Dictionary<string, object>(hkcu, StringComparer.OrdinalIgnoreCase)
                : new Dictionary<string, object>(StringComparer.OrdinalIgnoreCase);

            _lastPolicyFingerprint = BuildFingerprint(_machinePolicies, _userPolicies);

            EnforcementMode = PolicyEnforcementMode.Enforced;
            var merged = GetMergedValues();
            if (merged.TryGetValue("PolicyEnforcementMode", out var modeObj) && modeObj != null)
            {
                var s = modeObj.ToString().Trim();
                if (s == "1" || s.Equals("SeedDefaults", StringComparison.OrdinalIgnoreCase))
                    EnforcementMode = PolicyEnforcementMode.SeedDefaults;
            }
        }

        private static string BuildFingerprint(IDictionary<string, object> hklm, IDictionary<string, object> hkcu)
        {
            var parts = new List<string>();
            if (hklm != null)
            {
                foreach (var kv in hklm.OrderBy(k => k.Key, StringComparer.OrdinalIgnoreCase))
                    parts.Add($"M:{kv.Key}={kv.Value}");
            }
            if (hkcu != null)
            {
                foreach (var kv in hkcu.OrderBy(k => k.Key, StringComparer.OrdinalIgnoreCase))
                    parts.Add($"U:{kv.Key}={kv.Value}");
            }
            return string.Join("|", parts);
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
            // Treat the preset and custom primary shortcut as one policy across scopes.
            if (_machinePolicies.ContainsKey("PrimaryPrintHotkey") || _machinePolicies.ContainsKey("PrimaryPrintHotkeyPreset"))
            {
                merged.Remove("PrimaryPrintHotkey");
                merged.Remove("PrimaryPrintHotkeyPreset");
            }
            foreach (var kv in _machinePolicies)
                merged[kv.Key] = kv.Value; // HKLM wins over HKCU
            merged.Remove("UpdateChannel"); // obsolete: production releases only
            return merged;
        }

        private static readonly HashSet<string> AlwaysEnforcedKeys = new HashSet<string>(StringComparer.OrdinalIgnoreCase)
        {
            "PrimaryPrintHotkey", "PrimaryPrintHotkeyPreset", "ReplacePrintScreen", "AllowPrintScreenFallbacks", "RegionHotkey", "CircularHotkey", "WindowHotkey", "MonitorHotkey", "FullScreenHotkey", "DelayedCaptureHotkey", "QuickOcrHotkey", "ColorPickerHotkey", "OpenAppHotkey", "PreventUserExit", "EnableWatchdogGuardian", "ProtectProcessDacl"
        };

        private static bool IsAlwaysEnforced(string key) => AlwaysEnforcedKeys.Contains(key);

        public static bool IsSettingLocked(string policyKey)
        {
            if (EnforcementMode != PolicyEnforcementMode.Enforced && !IsAlwaysEnforced(policyKey)) return false;
            if (_machinePolicies.ContainsKey(policyKey) || _userPolicies.ContainsKey(policyKey))
                return true;
            if (policyKey.Equals("ReplacePrintScreen", StringComparison.OrdinalIgnoreCase))
            {
                var merged = GetMergedValues();
                if ((ConfigStore.TryGetString(merged, "PrimaryPrintHotkey", out var shortcut) ||
                     ConfigStore.TryGetString(merged, "PrimaryPrintHotkeyPreset", out shortcut)) &&
                    HotkeyBinding.TryParse(shortcut, out var binding) && binding.VirtualKey == NativeMethods.VK_SNAPSHOT)
                    return true;
            }
            if (policyKey.Equals("PrimaryPrintHotkey", StringComparison.OrdinalIgnoreCase))
                return _machinePolicies.ContainsKey("PrimaryPrintHotkeyPreset") || _userPolicies.ContainsKey("PrimaryPrintHotkeyPreset");
            return false;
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
                    Enforced = EnforcementMode == PolicyEnforcementMode.Enforced || IsAlwaysEnforced(kv.Key)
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
                merged = merged.Where(kv => IsAlwaysEnforced(kv.Key))
                    .ToDictionary(kv => kv.Key, kv => kv.Value, StringComparer.OrdinalIgnoreCase);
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

            bool explicitReplacePolicy = ConfigStore.TryGetBool(merged, "ReplacePrintScreen", out bool replacePrt);
            if (explicitReplacePolicy) target.ReplacePrintScreen = replacePrt;

            bool primarySetByPolicy = false;
            if (ConfigStore.TryGetString(merged, "PrimaryPrintHotkeyPreset", out string primaryPreset) &&
                !primaryPreset.Equals("Custom", StringComparison.OrdinalIgnoreCase))
            {
                if (HotkeyBinding.TryParse(primaryPreset, out var presetBinding))
                {
                    target.PrimaryPrintHotkey = presetBinding.Format();
                    primarySetByPolicy = true;
                }
            }

            if (ConfigStore.TryGetString(merged, "PrimaryPrintHotkey", out string primaryHk))
            {
                if (HotkeyBinding.TryParse(primaryHk, out var parsedPrimary))
                {
                    target.PrimaryPrintHotkey = parsedPrimary.Format();
                    primarySetByPolicy = true;
                }
            }

            // Critical ADMX PrintScreen coupling:
            // If policy specifies PrintScreen (or any VK_SNAPSHOT combo) as PrimaryPrintHotkey without
            // explicitly disabling ReplacePrintScreen, automatically enable PrintScreen replacement!
            if (primarySetByPolicy && !explicitReplacePolicy &&
                HotkeyBinding.TryParse(target.PrimaryPrintHotkey, out var effPrimary) &&
                effPrimary.VirtualKey == NativeMethods.VK_SNAPSHOT)
            {
                target.ReplacePrintScreen = true;
            }
            if (explicitReplacePolicy && replacePrt && !HotkeyBinding.TryParse(target.PrimaryPrintHotkey, out _))
            {
                target.PrimaryPrintHotkey = "PrintScreen";
            }

            if (ConfigStore.TryGetBool(merged, "AllowPrintScreenFallbacks", out bool allowFallbacks)) target.AllowPrintScreenFallbacks = allowFallbacks;
            if (ConfigStore.TryGetString(merged, "RegionHotkey", out string regionHk)) target.RegionHotkey = HotkeyBinding.NormalizeOptionalShortcut(regionHk);
            if (ConfigStore.TryGetString(merged, "CircularHotkey", out string circHk)) target.CircularHotkey = HotkeyBinding.NormalizeOptionalShortcut(circHk);
            if (ConfigStore.TryGetString(merged, "WindowHotkey", out string winHk)) target.WindowHotkey = HotkeyBinding.NormalizeOptionalShortcut(winHk);
            if (ConfigStore.TryGetString(merged, "MonitorHotkey", out string monHk)) target.MonitorHotkey = HotkeyBinding.NormalizeOptionalShortcut(monHk);
            if (ConfigStore.TryGetString(merged, "FullScreenHotkey", out string fullHk)) target.FullScreenHotkey = HotkeyBinding.NormalizeOptionalShortcut(fullHk);
            if (ConfigStore.TryGetString(merged, "DelayedCaptureHotkey", out string delayHk)) target.DelayedCaptureHotkey = HotkeyBinding.NormalizeOptionalShortcut(delayHk);
            if (ConfigStore.TryGetString(merged, "QuickOcrHotkey", out string ocrHk)) target.QuickOcrHotkey = HotkeyBinding.NormalizeOptionalShortcut(ocrHk);
            if (ConfigStore.TryGetString(merged, "ColorPickerHotkey", out string colorHk)) target.ColorPickerHotkey = HotkeyBinding.NormalizeOptionalShortcut(colorHk);
            if (ConfigStore.TryGetString(merged, "OpenAppHotkey", out string openHk)) target.OpenAppHotkey = HotkeyBinding.NormalizeOptionalShortcut(openHk);

            if (ConfigStore.TryGetString(merged, "DefaultCaptureMode", out string mode)) target.DefaultCaptureMode = AppSettings.ParseCaptureMode(mode).ToString();
            if (ConfigStore.TryGetString(merged, "PostCaptureWorkflow", out string workflow)) target.PostCaptureWorkflow = AppSettings.NormalizePostCaptureWorkflow(workflow);
            if (ConfigStore.TryGetInt(merged, "DefaultDelaySeconds", out int delay)) target.DefaultDelaySeconds = AppSettings.ClampDelay(delay);

            if (ConfigStore.TryGetString(merged, "AppThemeMode", out string theme)) target.ThemeMode = AppSettings.NormalizeThemeMode(theme);
            if (ConfigStore.TryGetString(merged, "ThemeAccentPreset", out string preset)) target.AccentColor = AppSettings.NormalizeAccentColor(preset);
            if (ConfigStore.TryGetString(merged, "ThemeAccentColor", out string customAccent)) target.AccentColor = AppSettings.NormalizeAccentColor(customAccent);
            if (ConfigStore.TryGetString(merged, "AppLanguage", out string lang)) target.Language = AppSettings.NormalizeLanguage(lang);

            if (ConfigStore.TryGetInt(merged, "DefaultStepStartNumber", out int stepStart)) target.DefaultStepStartNumber = AppSettings.ClampStepStart(stepStart);
            if (ConfigStore.TryGetBool(merged, "AutoCopyToClipboard", out bool autoCopy)) target.AutoCopyToClipboard = autoCopy;
            if (ConfigStore.TryGetBool(merged, "AutoSaveCaptures", out bool autoSave)) target.AutoSaveCaptures = autoSave;
            if (ConfigStore.TryGetString(merged, "DefaultSaveFolder", out string saveDir)) target.SaveFolder = saveDir;
            if (ConfigStore.TryGetString(merged, "DefaultFileNamePattern", out string filePat)) target.FileNamePattern = filePat;
            if (ConfigStore.TryGetString(merged, "DefaultImageFormat", out string fmt)) target.ImageFormat = AppSettings.NormalizeImageFormat(fmt);
            if (ConfigStore.TryGetString(merged, "DefaultStudioBackdrop", out string studioBg)) target.DefaultStudioBackdrop = AppSettings.NormalizeStudioBackdrop(studioBg);

            if (ConfigStore.TryGetBool(merged, "DisableOcr", out bool disOcr)) target.DisableOcr = disOcr;
            if (ConfigStore.TryGetBool(merged, "DisablePinToScreen", out bool disPin)) target.DisablePinToScreen = disPin;

            // v1.1.0: Auto-Update & Governance Policies
            if (ConfigStore.TryGetBool(merged, "EnableAutoUpdate", out bool autoUpd)) target.EnableAutoUpdate = autoUpd;
            if (ConfigStore.TryGetString(merged, "AutoUpdateMode", out string updMode)) target.AutoUpdateMode = AppSettings.NormalizeAutoUpdateMode(updMode);
            if (ConfigStore.TryGetInt(merged, "UpdateCheckIntervalHours", out int updHours)) target.UpdateCheckIntervalHours = AppSettings.ClampUpdateInterval(updHours);
            target.UpdateChannel = "Stable";
            if (ConfigStore.TryGetString(merged, "CustomUpdateUrl", out string customUrl)) target.CustomUpdateUrl = customUrl;
            if (ConfigStore.TryGetBool(merged, "EnforceWatermark", out bool wmEnf)) target.EnableWatermark = wmEnf;
            if (ConfigStore.TryGetString(merged, "WatermarkTemplate", out string wmTpl)) target.WatermarkTemplate = wmTpl;
            if (ConfigStore.TryGetInt(merged, "MaxHistoryItems", out int maxHist)) target.MaxHistoryItems = AppSettings.ClampHistoryLimit(maxHist);

            // v1.2.0: Corporate Persistence & Anti-Termination Policies
            if (ConfigStore.TryGetBool(merged, "PreventUserExit", out bool prevExit)) target.PreventUserExit = prevExit;
            if (ConfigStore.TryGetBool(merged, "EnableWatchdogGuardian", out bool watch)) target.EnableWatchdogGuardian = watch;
            if (ConfigStore.TryGetBool(merged, "ProtectProcessDacl", out bool dacl)) target.ProtectProcessDacl = dacl;

            // v1.2.2: Enterprise Branding & Customization Policies
            if (ConfigStore.TryGetString(merged, "CompanyName", out string company)) target.CompanyName = company;
            if (ConfigStore.TryGetString(merged, "CustomAppSubtitle", out string customSub)) target.CustomAppSubtitle = customSub;
            if (ConfigStore.TryGetString(merged, "CustomLogoPath", out string logoPath)) target.CustomLogoPath = logoPath;
            if (ConfigStore.TryGetString(merged, "CustomSupportLabel", out string supLabel)) target.CustomSupportLabel = supLabel;
            if (ConfigStore.TryGetString(merged, "CustomSupportUrl", out string supUrl)) target.CustomSupportUrl = AppSettings.NormalizeSafeSupportUrl(supUrl);
            if (ConfigStore.TryGetBool(merged, "HideUpdateSettings", out bool hideUpd)) target.HideUpdateSettings = hideUpd;
            if (ConfigStore.TryGetBool(merged, "HideAboutSection", out bool hideAbout)) target.HideAboutSection = hideAbout;

            if (target.PreventUserExit)
            {
                target.CloseToTray = true;
                target.StartWithWindows = true;
            }

            if (!target.EnableAutoUpdate) target.AutoUpdateMode = "Disabled";
        }
    }
}
