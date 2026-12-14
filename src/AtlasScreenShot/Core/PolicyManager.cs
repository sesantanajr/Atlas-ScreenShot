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
        public static bool IsEnforcing => EnforcementMode == PolicyEnforcementMode.Enforced || EnforcementMode == PolicyEnforcementMode.EnforcedLockedUi;
        public static bool IsKioskLockedUi => EnforcementMode == PolicyEnforcementMode.EnforcedLockedUi && HasActivePolicies;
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
                else if (s == "2" || s.Equals("EnforcedLockedUi", StringComparison.OrdinalIgnoreCase) || s.Equals("Kiosk", StringComparison.OrdinalIgnoreCase))
                    EnforcementMode = PolicyEnforcementMode.EnforcedLockedUi;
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
            // The primary shortcut preset and the custom primary shortcut are one setting: a device (HKLM) value for
            // either replaces both user (HKCU) values, so a user policy can never override the device's shortcut.
            if (_machinePolicies.ContainsKey("PrimaryPrintHotkey") || _machinePolicies.ContainsKey("PrimaryPrintHotkeyPreset"))
            {
                merged.Remove("PrimaryPrintHotkey");
                merged.Remove("PrimaryPrintHotkeyPreset");
            }
            foreach (var kv in _machinePolicies)
                merged[kv.Key] = kv.Value; // HKLM wins over HKCU
            merged.Remove("UpdateChannel"); // obsolete since 1.2.6: stable releases only
            return merged;
        }

        /// <summary>
        /// Shortcut and exit/Guardian protection policies are enforced in every mode. SeedDefaults (mode 1) only seeds
        /// the other settings; AtlasGuardian applies the same rule to the protection policies.
        /// </summary>
        private static readonly HashSet<string> AlwaysEnforcedKeys = new HashSet<string>(StringComparer.OrdinalIgnoreCase)
        {
            "PrimaryPrintHotkey", "PrimaryPrintHotkeyPreset", "ReplacePrintScreen", "AllowPrintScreenFallbacks",
            "ForcePrintScreenKey", "InterceptWinShiftS", "LockHotkeys", "RegionHotkey", "CircularHotkey", "FreeformHotkey",
            "RepeatLastRegionHotkey", "WindowHotkey", "MonitorHotkey", "FullScreenHotkey", "DelayedCaptureHotkey",
            "QuickOcrHotkey", "ColorPickerHotkey", "OpenAppHotkey",
            "ProtectionProfile", "PreventUserExit", "EnableWatchdogGuardian", "ProtectProcessDacl"
        };

        internal static bool IsAlwaysEnforced(string policyKey) => policyKey != null && AlwaysEnforcedKeys.Contains(policyKey);

        /// <summary>The policies that override the user's own settings: all of them, or only the always-enforced ones in SeedDefaults.</summary>
        private static Dictionary<string, object> GetEnforcedValues()
        {
            var merged = GetMergedValues();
            if (IsEnforcing) return merged;
            return merged.Where(kv => IsAlwaysEnforced(kv.Key))
                .ToDictionary(kv => kv.Key, kv => kv.Value, StringComparer.OrdinalIgnoreCase);
        }

        public static bool IsMachinePolicyActive(string policyKey)
        {
            if (!IsEnforcing && !IsAlwaysEnforced(policyKey)) return false;
            return _machinePolicies.ContainsKey(policyKey);
        }

        /// <summary>
        /// True when the managed primary shortcut makes ApplyPoliciesToSettings turn PrintScreen replacement on
        /// (a PrintScreen-based or Fn shortcut), so the user cannot switch it off.
        /// </summary>
        private static bool ManagedPrimaryForcesPrintScreen(Dictionary<string, object> merged)
        {
            if (ConfigStore.TryGetString(merged, "PrimaryPrintHotkeyPreset", out string preset) &&
                !preset.Equals("Custom", StringComparison.OrdinalIgnoreCase) &&
                (preset.IndexOf("Fn+", StringComparison.OrdinalIgnoreCase) >= 0 ||
                 (HotkeyBinding.TryParse(preset, out var presetBinding) && presetBinding.VirtualKey == NativeMethods.VK_SNAPSHOT)))
                return true;
            return ConfigStore.TryGetString(merged, "PrimaryPrintHotkey", out string custom) &&
                   (custom.IndexOf("Fn", StringComparison.OrdinalIgnoreCase) >= 0 ||
                    (HotkeyBinding.TryParse(custom, out var customBinding) && customBinding.VirtualKey == NativeMethods.VK_SNAPSHOT));
        }

        private static bool IsHotkeyPolicyKey(string key)
        {
            switch (key.ToLowerInvariant())
            {
                case "primaryprinthotkey":
                case "replaceprintscreen":
                case "allowprintscreenfallbacks":
                case "forceprintscreenkey":
                case "interceptwinshifts":
                case "regionhotkey":
                case "circularhotkey":
                case "freeformhotkey":
                case "repeatlastregionhotkey":
                case "windowhotkey":
                case "monitorhotkey":
                case "fullscreenhotkey":
                case "delayedcapturehotkey":
                case "quickocrhotkey":
                case "colorpickerhotkey":
                case "openapphotkey":
                    return true;
                default:
                    return false;
            }
        }

        public static bool IsSettingLocked(string policyKey)
        {
            if (string.IsNullOrEmpty(policyKey)) return false;
            if (EnforcementMode == PolicyEnforcementMode.EnforcedLockedUi && HasActivePolicies)
                return true;

            // In SeedDefaults only the always-enforced policies (shortcuts, exit/Guardian protection) lock a control.
            var merged = GetEnforcedValues();
            if (merged.Count == 0) return false;

            if (merged.ContainsKey(policyKey))
                return true;

            if (ConfigStore.TryGetBool(merged, "LockHotkeys", out bool lockHk) && lockHk && IsHotkeyPolicyKey(policyKey))
                return true;

            if (policyKey.Equals("ReplacePrintScreen", StringComparison.OrdinalIgnoreCase) &&
                ((ConfigStore.TryGetBool(merged, "ForcePrintScreenKey", out bool forcePrt) && forcePrt) ||
                 ManagedPrimaryForcesPrintScreen(merged)))
                return true;

            if (policyKey.Equals("AutoSaveCaptures", StringComparison.OrdinalIgnoreCase) &&
                ConfigStore.TryGetBool(merged, "DisableSaveToDisk", out bool disSave) && disSave)
                return true;

            bool profileLocksExit = ConfigStore.TryGetInt(merged, "ProtectionProfile", out int prof) && prof >= 1;
            bool prevExitActive = (ConfigStore.TryGetBool(merged, "PreventUserExit", out bool prevExit) && prevExit) || profileLocksExit;

            if (prevExitActive)
            {
                if (policyKey.Equals("PreventUserExit", StringComparison.OrdinalIgnoreCase) ||
                    policyKey.Equals("AlwaysShowTrayIcon", StringComparison.OrdinalIgnoreCase) ||
                    policyKey.Equals("StartWithWindows", StringComparison.OrdinalIgnoreCase) ||
                    policyKey.Equals("CloseToTray", StringComparison.OrdinalIgnoreCase))
                    return true;

                bool fullResilience = (ConfigStore.TryGetBool(merged, "PreventUserExit", out bool pe) && pe) || prof >= 2;
                if (fullResilience &&
                    (policyKey.Equals("EnableWatchdogGuardian", StringComparison.OrdinalIgnoreCase) ||
                     policyKey.Equals("ProtectProcessDacl", StringComparison.OrdinalIgnoreCase)))
                    return true;
            }

            if (policyKey.Equals("PrimaryPrintHotkey", StringComparison.OrdinalIgnoreCase))
                return merged.ContainsKey("PrimaryPrintHotkeyPreset");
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
                    Enforced = IsEnforcing || IsAlwaysEnforced(kv.Key)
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

            // In Enforced mode every policy overrides the user's value. In SeedDefaults mode the other policies were
            // only used to seed the first settings (ResolveSeeded), but shortcut and exit/Guardian protection
            // policies keep overriding them.
            if (!IsEnforcing)
            {
                merged = GetEnforcedValues();
                if (merged.Count == 0)
                {
                    ConfigStore.Normalize(result);
                    return result;
                }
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
            // Snapshot of the user's own protection choices before any policy is layered on top.
            var baseSettings = new AppSettings
            {
                PreventUserExit = target.PreventUserExit,
                EnableWatchdogGuardian = target.EnableWatchdogGuardian,
                ProtectProcessDacl = target.ProtectProcessDacl,
                StartWithWindows = target.StartWithWindows
            };

            bool? policyAutoStart = null;
            if (ConfigStore.TryGetBool(merged, "StartWithWindows", out bool startWin)) { target.StartWithWindows = startWin; policyAutoStart = startWin; }

            bool explicitReplacePolicy = ConfigStore.TryGetBool(merged, "ReplacePrintScreen", out bool replacePrt);
            if (explicitReplacePolicy) target.ReplacePrintScreen = replacePrt;

            bool primarySetByPolicy = false;
            bool fnPrintPresetChosen = false;
            if (ConfigStore.TryGetString(merged, "PrimaryPrintHotkeyPreset", out string primaryPreset) &&
                !primaryPreset.Equals("Custom", StringComparison.OrdinalIgnoreCase))
            {
                if (primaryPreset.IndexOf("Fn+", StringComparison.OrdinalIgnoreCase) >= 0)
                    fnPrintPresetChosen = true;

                if (HotkeyBinding.TryParse(primaryPreset, out var presetBinding))
                {
                    target.PrimaryPrintHotkey = presetBinding.Format();
                    primarySetByPolicy = true;
                }
            }

            if (ConfigStore.TryGetString(merged, "PrimaryPrintHotkey", out string primaryHk))
            {
                if (primaryHk.IndexOf("Fn", StringComparison.OrdinalIgnoreCase) >= 0)
                    fnPrintPresetChosen = true;

                if (HotkeyBinding.TryParse(primaryHk, out var parsedPrimary))
                {
                    target.PrimaryPrintHotkey = parsedPrimary.Format();
                    primarySetByPolicy = true;
                }
            }

            bool explicitForcePrint = ConfigStore.TryGetBool(merged, "ForcePrintScreenKey", out bool forcePrintVal);
            if (explicitForcePrint) target.ForcePrintScreenKey = forcePrintVal;

            bool explicitWinShiftS = ConfigStore.TryGetBool(merged, "InterceptWinShiftS", out bool winShiftVal);
            if (explicitWinShiftS) target.InterceptWinShiftS = winShiftVal;

            if (ConfigStore.TryGetBool(merged, "LockHotkeys", out bool lockHotkeysVal)) target.LockHotkeys = lockHotkeysVal;

            // Critical ADMX PrintScreen & Notebook Fn+Print coupling:
            // If policy specifies PrintScreen (or Fn+PrintScreen) or ForcePrintScreenKey, enable PrintScreen replacement automatically!
            if (target.ForcePrintScreenKey)
            {
                target.ReplacePrintScreen = true;
            }
            if (fnPrintPresetChosen)
            {
                if (!explicitReplacePolicy) target.ReplacePrintScreen = true;
                target.AllowPrintScreenFallbacks = true;
                if (!explicitWinShiftS) target.InterceptWinShiftS = true;
            }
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
            if (ConfigStore.TryGetString(merged, "FreeformHotkey", out string freeHk)) target.FreeformHotkey = HotkeyBinding.NormalizeOptionalShortcut(freeHk);
            if (ConfigStore.TryGetString(merged, "RepeatLastRegionHotkey", out string repHk)) target.RepeatLastRegionHotkey = HotkeyBinding.NormalizeOptionalShortcut(repHk);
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
            if (ConfigStore.TryGetInt(merged, "JpegQuality", out int imgQual)) target.JpegQuality = AppSettings.ClampImageQuality(imgQual);
            if (ConfigStore.TryGetString(merged, "DefaultStudioBackdrop", out string studioBg)) target.DefaultStudioBackdrop = AppSettings.NormalizeStudioBackdrop(studioBg);

            if (ConfigStore.TryGetBool(merged, "DisableOcr", out bool disOcr)) target.DisableOcr = disOcr;
            if (ConfigStore.TryGetBool(merged, "DisableQrScanner", out bool disQr)) target.DisableQrScanner = disQr;
            if (ConfigStore.TryGetBool(merged, "DisablePinToScreen", out bool disPin)) target.DisablePinToScreen = disPin;
            if (ConfigStore.TryGetBool(merged, "DisableSaveToDisk", out bool disSaveDisk)) target.DisableSaveToDisk = disSaveDisk;

            // v1.2.3: Corporate Annotation & Privacy Redaction Governance Policies
            if (ConfigStore.TryGetString(merged, "DefaultStrokeColor", out string strokeCol))
                target.StrokeColor = AppSettings.NormalizeStrokeColor(strokeCol);
            if (ConfigStore.TryGetInt(merged, "DefaultStrokeThickness", out int strokeThick))
                target.StrokeThickness = AppSettings.ClampStrokeThickness(strokeThick);
            if (ConfigStore.TryGetBool(merged, "BeautyFrameByDefault", out bool beautyDef))
                target.BeautyFrameByDefault = beautyDef;
            if (ConfigStore.TryGetInt(merged, "BlurStrength", out int blurStr))
                target.BlurStrength = AppSettings.ClampBlurStrength(blurStr);
            if (ConfigStore.TryGetInt(merged, "DimOpacityPercent", out int dimPct))
                target.DimOpacity = AppSettings.ClampDimOpacityPct(dimPct);

            // v1.1.0: Auto-Update & Governance Policies
            if (ConfigStore.TryGetBool(merged, "EnableAutoUpdate", out bool autoUpd)) target.EnableAutoUpdate = autoUpd;
            if (ConfigStore.TryGetString(merged, "AutoUpdateMode", out string updMode)) target.AutoUpdateMode = AppSettings.NormalizeAutoUpdateMode(updMode);
            if (ConfigStore.TryGetInt(merged, "UpdateCheckIntervalHours", out int updHours)) target.UpdateCheckIntervalHours = AppSettings.ClampUpdateInterval(updHours);
            target.UpdateChannel = "Stable"; // the UpdateChannel policy is obsolete: stable releases only
            if (ConfigStore.TryGetString(merged, "CustomUpdateUrl", out string customUrl) &&
                UpdateService.TryResolveSafeUpdateEndpoint(customUrl, out _, out _))
            {
                target.CustomUpdateUrl = customUrl.Trim();
            }
            if (ConfigStore.TryGetBool(merged, "EnforceWatermark", out bool wmEnf)) target.EnableWatermark = wmEnf;
            if (ConfigStore.TryGetString(merged, "WatermarkTemplate", out string wmTpl)) target.WatermarkTemplate = wmTpl;
            if (ConfigStore.TryGetInt(merged, "MaxHistoryItems", out int maxHist)) target.MaxHistoryItems = AppSettings.ClampHistoryLimit(maxHist);

            // v1.2.3: Unified Resilience Profile, Anti-Termination & Hidden Icons Policies
            bool hasProfile = ConfigStore.TryGetInt(merged, "ProtectionProfile", out int protProfile);
            if (hasProfile) target.ProtectionProfile = AppSettings.ClampProtectionProfile(protProfile);

            bool explicitPrevExit = ConfigStore.TryGetBool(merged, "PreventUserExit", out bool prevExit);
            if (explicitPrevExit) target.PreventUserExit = prevExit;

            bool explicitWatch = ConfigStore.TryGetBool(merged, "EnableWatchdogGuardian", out bool watch);
            if (explicitWatch) target.EnableWatchdogGuardian = watch;

            bool explicitDacl = ConfigStore.TryGetBool(merged, "ProtectProcessDacl", out bool dacl);
            if (explicitDacl) target.ProtectProcessDacl = dacl;

            bool explicitTrayVis = ConfigStore.TryGetBool(merged, "AlwaysShowTrayIcon", out bool alwaysTray);
            if (explicitTrayVis) target.AlwaysShowTrayIcon = alwaysTray;

            if (ConfigStore.TryGetString(merged, "TrayClickAction", out string trayAction)) target.TrayClickAction = AppSettings.NormalizeTrayClickAction(trayAction);
            if (ConfigStore.TryGetBool(merged, "ShowMagnifierLoupe", out bool showLoupe)) target.ShowMagnifierLoupe = showLoupe;
            if (ConfigStore.TryGetBool(merged, "ShowCrosshairGuides", out bool showCross)) target.ShowCrosshairGuides = showCross;
            if (ConfigStore.TryGetBool(merged, "PlayCaptureSound", out bool playSound)) target.PlayCaptureSound = playSound;

            // v1.2.2: Enterprise Branding & Customization Policies (with UNC NTLM-leak sanitization)
            if (ConfigStore.TryGetString(merged, "CompanyName", out string company)) target.CompanyName = company;
            if (ConfigStore.TryGetString(merged, "CustomAppSubtitle", out string customSub)) target.CustomAppSubtitle = customSub;
            if (ConfigStore.TryGetString(merged, "CustomLogoPath", out string logoPath))
                target.CustomLogoPath = ClipboardHelper.NormalizeSafeLocalImagePath(logoPath, requireExists: false);
            if (ConfigStore.TryGetString(merged, "CustomSupportLabel", out string supLabel)) target.CustomSupportLabel = supLabel;
            if (ConfigStore.TryGetString(merged, "CustomSupportUrl", out string supUrl)) target.CustomSupportUrl = AppSettings.NormalizeSafeSupportUrl(supUrl);
            if (ConfigStore.TryGetBool(merged, "HideUpdateSettings", out bool hideUpd)) target.HideUpdateSettings = hideUpd;
            if (ConfigStore.TryGetBool(merged, "HideAboutSection", out bool hideAbout)) target.HideAboutSection = hideAbout;

            // Apply ProtectionProfile tiers (1 = ManagedTray, 2 = MaximumResilience) through the resolver shared with
            // AtlasGuardian, so both processes always agree on whether the Guardian is required.
            var protection = Atlas.ScreenShot.Shared.ProtectionPolicyResolver.Resolve(
                baseSettings.PreventUserExit, baseSettings.EnableWatchdogGuardian, baseSettings.ProtectProcessDacl, baseSettings.StartWithWindows,
                hasProfile ? protProfile : (int?)null,
                explicitPrevExit ? prevExit : (bool?)null,
                explicitWatch ? watch : (bool?)null,
                explicitDacl ? dacl : (bool?)null,
                policyAutoStart);
            target.PreventUserExit = protection.PreventExit;
            target.EnableWatchdogGuardian = protection.Watchdog;
            target.ProtectProcessDacl = protection.Dacl;
            target.StartWithWindows = protection.AutoStart;

            if (target.PreventUserExit)
            {
                target.CloseToTray = true;
                if (!explicitTrayVis) target.AlwaysShowTrayIcon = true;
            }

            if (target.DisableSaveToDisk)
            {
                target.AutoSaveCaptures = false;
                if (target.PostCaptureWorkflow == "QuickSaveAndCopy")
                    target.PostCaptureWorkflow = "QuickCopy";
            }

            if (!target.EnableAutoUpdate) target.AutoUpdateMode = "Disabled";
        }
    }
}
