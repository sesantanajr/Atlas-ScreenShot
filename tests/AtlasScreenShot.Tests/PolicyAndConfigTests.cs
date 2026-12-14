using System.Collections.Generic;
using Atlas.ScreenShot.Core;
using Xunit;

namespace Atlas.ScreenShot.Tests
{
    [Collection("PolicyManager")]
    public class PolicyAndConfigTests
    {
        [Fact]
        public void HklmPolicy_OverridesHkcuAndUserSettings_WhenEnforced()
        {
            var user = new AppSettings
            {
                ThemeMode = "Light",
                AccentColor = "#EF4444",
                StartWithWindows = false,
                DefaultDelaySeconds = 0,
                DefaultCaptureMode = "Region",
                DefaultStepStartNumber = 1
            };

            var hkcu = new Dictionary<string, object>
            {
                ["AppThemeMode"] = "Dark",
                ["ThemeAccentColor"] = "#10B981",
                ["DefaultDelaySeconds"] = 3
            };
            var hklm = new Dictionary<string, object>
            {
                ["PolicyEnforcementMode"] = 0,
                ["ThemeAccentColor"] = "#D99B26",
                ["StartWithWindows"] = 1,
                ["DefaultCaptureMode"] = "Circular",
                ["DefaultStepStartNumber"] = 5
            };

            PolicyManager.LoadFromDictionaries(hklm, hkcu);
            var effective = PolicyManager.ResolveEffective(user);

            Assert.Equal(PolicyEnforcementMode.Enforced, PolicyManager.EnforcementMode);
            Assert.Equal("Dark", effective.ThemeMode);
            Assert.Equal("#D99B26", effective.AccentColor);
            Assert.True(effective.StartWithWindows);
            Assert.Equal(3, effective.DefaultDelaySeconds);
            Assert.Equal("Circular", effective.DefaultCaptureMode);
            Assert.Equal(5, effective.DefaultStepStartNumber);
            Assert.True(PolicyManager.IsSettingLocked("ThemeAccentColor"));
            Assert.True(PolicyManager.IsSettingLocked("StartWithWindows"));
            Assert.False(PolicyManager.IsSettingLocked("AutoSaveCaptures"));

            PolicyManager.LoadFromDictionaries(null, null);
        }

        [Fact]
        public void SeedDefaultsMode_DoesNotLockUiAndPreservesUserChanges()
        {
            var user = new AppSettings { ThemeMode = "Light", AccentColor = "#8B5CF6" };
            var hklm = new Dictionary<string, object>
            {
                ["PolicyEnforcementMode"] = 1,
                ["AppThemeMode"] = "Dark",
                ["ThemeAccentColor"] = "#3B82F6"
            };

            PolicyManager.LoadFromDictionaries(hklm, null);
            Assert.Equal(PolicyEnforcementMode.SeedDefaults, PolicyManager.EnforcementMode);
            Assert.False(PolicyManager.IsSettingLocked("AppThemeMode"));

            var effective = PolicyManager.ResolveEffective(user);
            Assert.Equal("Light", effective.ThemeMode);
            Assert.Equal("#8B5CF6", effective.AccentColor);

            var seeded = PolicyManager.ResolveSeeded(new AppSettings());
            Assert.Equal("Dark", seeded.ThemeMode);
            Assert.Equal("#3B82F6", seeded.AccentColor);

            PolicyManager.LoadFromDictionaries(null, null);
        }

        [Theory]
        [InlineData("AtlasBlue", "#3B82F6")]
        [InlineData("JornadaCyan", "#06B6D4")]
        [InlineData("TitanGold", "#D99B26")]
        [InlineData("Rose", "#F43F5E")]
        [InlineData("Indigo", "#6366F1")]
        [InlineData("Coral", "#F97316")]
        [InlineData("Slate", "#64748B")]
        [InlineData("ff00aa", "#FF00AA")]
        [InlineData("#123456", "#123456")]
        [InlineData("##4f6bf6", "#4F6BF6")] // MSI property remembered from the registry: AppSearch doubles the '#'
        [InlineData("invalid", "#3B82F6")]
        public void AccentColorNormalization_HandlesPresetsAndHex(string raw, string expected)
        {
            Assert.Equal(expected, AppSettings.NormalizeAccentColor(raw));
        }

        [Fact]
        public void AdmxPrimaryPrintScreen_AutoEnablesReplacePrintScreen_AndSupportsEnterpriseBranding()
        {
            var user = new AppSettings
            {
                ReplacePrintScreen = false,
                PrimaryPrintHotkey = "F12",
                PostCaptureWorkflow = "Annotate"
            };

            var hklm = new Dictionary<string, object>
            {
                ["PolicyEnforcementMode"] = 0,
                ["PrimaryPrintHotkeyPreset"] = "PrintScreen",
                ["PrimaryPrintHotkey"] = "Fn + Print Screen",
                ["AllowPrintScreenFallbacks"] = 1,
                ["PostCaptureWorkflow"] = "QuickCopy",
                ["DefaultStudioBackdrop"] = "Aurora",
                ["DefaultFileNamePattern"] = "{company}_{date}_{seq}",
                ["CompanyName"] = "Contoso Enterprise",
                ["CustomAppSubtitle"] = "TI Global",
                ["CustomSupportLabel"] = "Suporte TI",
                ["CustomSupportUrl"] = "https://servicedesk.contoso.com",
                ["HideUpdateSettings"] = 1,
                ["HideAboutSection"] = 1
            };

            PolicyManager.LoadFromDictionaries(hklm, null);
            try
            {
                var eff = PolicyManager.ResolveEffective(user);
                Assert.True(eff.ReplacePrintScreen);
                Assert.Equal("PrintScreen", eff.PrimaryPrintHotkey);
                Assert.True(eff.AllowPrintScreenFallbacks);
                Assert.Equal("QuickCopy", eff.PostCaptureWorkflow);
                Assert.Equal("Aurora", eff.DefaultStudioBackdrop);
                Assert.Equal("{company}_{date}_{seq}", eff.FileNamePattern);
                Assert.Equal("Contoso Enterprise", eff.CompanyName);
                Assert.Equal("TI Global", eff.CustomAppSubtitle);
                Assert.Equal("Suporte TI", eff.CustomSupportLabel);
                Assert.Equal("https://servicedesk.contoso.com/", eff.CustomSupportUrl);
                Assert.True(eff.HideUpdateSettings);
                Assert.True(eff.HideAboutSection);
                Assert.True(PolicyManager.IsSettingLocked("PrimaryPrintHotkey"));
                Assert.True(PolicyManager.IsSettingLocked("CompanyName"));

                string wm = AppSettings.ExpandWatermark("{company} · {user}", new System.DateTime(2026, 12, 4, 15, 0, 0), eff.CompanyName);
                Assert.StartsWith("Contoso Enterprise · ", wm);

                string fn = ScreenCaptureService.BuildFileName(eff.FileNamePattern, eff.CompanyName);
                Assert.StartsWith("Contoso Enterprise_", fn);
            }
            finally
            {
                PolicyManager.LoadFromDictionaries(null, null);
            }
        }

        [Theory]
        [InlineData("https://support.contoso.com", "https://support.contoso.com/")]
        [InlineData("mailto:ti@contoso.com", "mailto:ti@contoso.com")]
        [InlineData("javascript:alert(1)", "")]
        [InlineData("file:///C:/Windows/cmd.exe", "")]
        public void SafeSupportUrl_AllowsOnlyHttpHttpsOrMailto(string raw, string expected)
        {
            Assert.Equal(expected, AppSettings.NormalizeSafeSupportUrl(raw));
        }

        [Fact]
        public void UnifiedPreventUserExit_AutoActivatesWatchdogDaclAndAlwaysShowTray()
        {
            var user = new AppSettings
            {
                PreventUserExit = false,
                EnableWatchdogGuardian = false,
                ProtectProcessDacl = false,
                AlwaysShowTrayIcon = false,
                StartWithWindows = false,
                CloseToTray = false
            };

            var hklm = new Dictionary<string, object>
            {
                ["PolicyEnforcementMode"] = 0,
                ["PreventUserExit"] = 1
            };

            PolicyManager.LoadFromDictionaries(hklm, null);
            try
            {
                var eff = PolicyManager.ResolveEffective(user);
                Assert.True(eff.PreventUserExit);
                Assert.True(eff.EnableWatchdogGuardian);
                Assert.True(eff.ProtectProcessDacl);
                Assert.True(eff.AlwaysShowTrayIcon);
                Assert.True(eff.StartWithWindows);
                Assert.True(eff.CloseToTray);

                Assert.True(PolicyManager.IsSettingLocked("PreventUserExit"));
                Assert.True(PolicyManager.IsSettingLocked("EnableWatchdogGuardian"));
                Assert.True(PolicyManager.IsSettingLocked("ProtectProcessDacl"));
                Assert.True(PolicyManager.IsSettingLocked("AlwaysShowTrayIcon"));
                Assert.True(WatchdogService.IsMachineAntiTerminationEnforced());
            }
            finally
            {
                PolicyManager.LoadFromDictionaries(null, null);
            }
        }

        [Fact]
        public void NotebookFnPrintPreset_ForcePrintScreen_LockHotkeys_AndPersonalizationPolicies_WorkTogether()
        {
            var user = new AppSettings
            {
                ReplacePrintScreen = false,
                InterceptWinShiftS = false,
                AlwaysShowTrayIcon = false,
                TrayClickAction = "StartCapture",
                ShowMagnifierLoupe = true,
                ShowCrosshairGuides = true,
                PlayCaptureSound = false
            };

            var hklm = new Dictionary<string, object>
            {
                ["PolicyEnforcementMode"] = 0,
                ["PrimaryPrintHotkeyPreset"] = "Fn+PrintScreen",
                ["ForcePrintScreenKey"] = 1,
                ["LockHotkeys"] = 1,
                ["FreeformHotkey"] = "Ctrl+Alt+L",
                ["RepeatLastRegionHotkey"] = "Ctrl+Alt+R",
                ["AlwaysShowTrayIcon"] = 1,
                ["TrayClickAction"] = "RepeatLastRegion",
                ["ShowMagnifierLoupe"] = 0,
                ["ShowCrosshairGuides"] = 0,
                ["PlayCaptureSound"] = 1
            };

            PolicyManager.LoadFromDictionaries(hklm, null);
            try
            {
                var eff = PolicyManager.ResolveEffective(user);
                Assert.Equal("PrintScreen", eff.PrimaryPrintHotkey);
                Assert.True(eff.ReplacePrintScreen);
                Assert.True(eff.ForcePrintScreenKey);
                Assert.True(eff.AllowPrintScreenFallbacks);
                Assert.True(eff.InterceptWinShiftS);
                Assert.True(eff.LockHotkeys);
                Assert.Equal("Ctrl+Alt+L", eff.FreeformHotkey);
                Assert.Equal("Ctrl+Alt+R", eff.RepeatLastRegionHotkey);
                Assert.True(eff.AlwaysShowTrayIcon);
                Assert.Equal("RepeatLastRegion", eff.TrayClickAction);
                Assert.False(eff.ShowMagnifierLoupe);
                Assert.False(eff.ShowCrosshairGuides);
                Assert.True(eff.PlayCaptureSound);

                Assert.True(PolicyManager.IsSettingLocked("RegionHotkey"));
                Assert.True(PolicyManager.IsSettingLocked("FreeformHotkey"));
                Assert.True(PolicyManager.IsSettingLocked("RepeatLastRegionHotkey"));
                Assert.True(PolicyManager.IsSettingLocked("OpenAppHotkey"));
                Assert.True(PolicyManager.IsSettingLocked("ReplacePrintScreen"));
            }
            finally
            {
                PolicyManager.LoadFromDictionaries(null, null);
            }
        }

        [Fact]
        public void ProtectionProfile_ManagedTray_And_MaximumResilience_EnforceExpectedLayers()
        {
            var user = new AppSettings
            {
                ProtectionProfile = 0,
                PreventUserExit = false,
                EnableWatchdogGuardian = false,
                ProtectProcessDacl = false,
                AlwaysShowTrayIcon = false,
                StartWithWindows = false,
                CloseToTray = false
            };

            // Profile 1: Managed Tray (no exit + always show tray, without forcing DACL/Watchdog)
            PolicyManager.LoadFromDictionaries(new Dictionary<string, object>
            {
                ["PolicyEnforcementMode"] = 0,
                ["ProtectionProfile"] = 1
            }, null);
            try
            {
                var effTray = PolicyManager.ResolveEffective(user);
                Assert.Equal(1, effTray.ProtectionProfile);
                Assert.True(effTray.PreventUserExit);
                Assert.True(effTray.AlwaysShowTrayIcon);
                Assert.True(effTray.StartWithWindows);
                Assert.True(effTray.CloseToTray);
                Assert.False(effTray.EnableWatchdogGuardian);
                Assert.False(effTray.ProtectProcessDacl);
            }
            finally
            {
                PolicyManager.LoadFromDictionaries(null, null);
            }

            // Profile 2: Maximum Resilience (AtlasGuardian + DACL + Tray + AutoStart)
            PolicyManager.LoadFromDictionaries(new Dictionary<string, object>
            {
                ["PolicyEnforcementMode"] = 0,
                ["ProtectionProfile"] = 2
            }, null);
            try
            {
                var effMax = PolicyManager.ResolveEffective(user);
                Assert.Equal(2, effMax.ProtectionProfile);
                Assert.True(effMax.PreventUserExit);
                Assert.True(effMax.EnableWatchdogGuardian);
                Assert.True(effMax.ProtectProcessDacl);
                Assert.True(effMax.AlwaysShowTrayIcon);
                Assert.True(effMax.StartWithWindows);
                Assert.True(effMax.CloseToTray);
                Assert.True(WatchdogService.IsMachineAntiTerminationEnforced());
            }
            finally
            {
                PolicyManager.LoadFromDictionaries(null, null);
            }
        }

        [Fact]
        public void EnforcedLockedUi_DlpDisableSaveToDisk_AndSecuritySanitization_WorkAsExpected()
        {
            var user = new AppSettings
            {
                AutoSaveCaptures = true,
                PostCaptureWorkflow = "QuickSaveAndCopy",
                JpegQuality = 90
            };

            var hklm = new Dictionary<string, object>
            {
                ["PolicyEnforcementMode"] = 2, // Concise Enterprise Kiosk Mode
                ["DisableSaveToDisk"] = 1,
                ["JpegQuality"] = 82,
                ["CustomLogoPath"] = @"\\attacker.contoso.local\share\evil.png",
                ["CustomUpdateUrl"] = "http://insecure.contoso.local/releases"
            };

            PolicyManager.LoadFromDictionaries(hklm, null);
            try
            {
                var eff = PolicyManager.ResolveEffective(user);
                Assert.Equal(PolicyEnforcementMode.EnforcedLockedUi, PolicyManager.EnforcementMode);
                Assert.True(PolicyManager.IsKioskLockedUi);
                Assert.True(PolicyManager.IsSettingLocked("ThemeAccentColor"));
                Assert.True(PolicyManager.IsSettingLocked("AutoCopyToClipboard"));

                Assert.True(eff.DisableSaveToDisk);
                Assert.False(eff.AutoSaveCaptures);
                Assert.Equal("QuickCopy", eff.PostCaptureWorkflow);
                Assert.Equal(82, eff.JpegQuality);

                // UNC paths and plain HTTP update endpoints must be sanitized out
                Assert.Equal(string.Empty, eff.CustomLogoPath);
                Assert.Equal(string.Empty, eff.CustomUpdateUrl);
            }
            finally
            {
                PolicyManager.LoadFromDictionaries(null, null);
            }
        }

        [Fact]
        public void NewV123Policies_AnnotationStyle_PrivacyRedaction_AndDisableQrScanner_EnforceAndClamp()
        {
            var user = new AppSettings
            {
                StrokeColor = "#EF4444",
                StrokeThickness = 3.0,
                BeautyFrameByDefault = false,
                BlurStrength = 14,
                DimOpacity = 0.55,
                DisableQrScanner = false
            };

            var hklm = new Dictionary<string, object>
            {
                ["PolicyEnforcementMode"] = 0,
                ["DefaultStrokeColor"] = "10b981",
                ["DefaultStrokeThickness"] = 6,
                ["BeautyFrameByDefault"] = 1,
                ["BlurStrength"] = 26,
                ["DimOpacityPercent"] = 75,
                ["DisableQrScanner"] = 1
            };

            PolicyManager.LoadFromDictionaries(hklm, null);
            try
            {
                var eff = PolicyManager.ResolveEffective(user);
                Assert.Equal("#10B981", eff.StrokeColor);
                Assert.Equal(6.0, eff.StrokeThickness, 3);
                Assert.True(eff.BeautyFrameByDefault);
                Assert.Equal(26, eff.BlurStrength);
                Assert.Equal(0.75, eff.DimOpacity, 3);
                Assert.True(eff.DisableQrScanner);

                Assert.True(PolicyManager.IsSettingLocked("DefaultStrokeColor"));
                Assert.True(PolicyManager.IsSettingLocked("DefaultStrokeThickness"));
                Assert.True(PolicyManager.IsSettingLocked("BeautyFrameByDefault"));
                Assert.True(PolicyManager.IsSettingLocked("BlurStrength"));
                Assert.True(PolicyManager.IsSettingLocked("DimOpacityPercent"));
                Assert.True(PolicyManager.IsSettingLocked("DisableQrScanner"));

                // Out-of-bounds values clamp cleanly
                Assert.Equal(1.0, AppSettings.ClampStrokeThickness(-5), 3);
                Assert.Equal(12.0, AppSettings.ClampStrokeThickness(99), 3);
                Assert.Equal(4, AppSettings.ClampBlurStrength(1));
                Assert.Equal(28, AppSettings.ClampBlurStrength(200));
                Assert.Equal(0.20, AppSettings.ClampDimOpacityPct(0), 3);
                Assert.Equal(0.85, AppSettings.ClampDimOpacityPct(100), 3);
            }
            finally
            {
                PolicyManager.LoadFromDictionaries(null, null);
            }
        }

        [Fact]
        public void SeedDefaults_StillEnforcesConfiguredShortcutsAndExitPolicy()
        {
            PolicyManager.LoadFromDictionaries(new Dictionary<string, object>
            {
                ["PolicyEnforcementMode"] = 1,
                ["RegionHotkey"] = "Ctrl+Shift+R",
                ["PreventUserExit"] = 1
            }, null);
            try
            {
                var effective = PolicyManager.ResolveEffective(new AppSettings { RegionHotkey = "F12" });
                Assert.Equal("Ctrl+Shift+R", effective.RegionHotkey);
                Assert.True(effective.PreventUserExit);
                Assert.True(effective.CloseToTray);
                Assert.True(effective.StartWithWindows);
                Assert.True(PolicyManager.IsSettingLocked("RegionHotkey"));
                Assert.True(PolicyManager.IsSettingLocked("PreventUserExit"));
                Assert.True(PolicyManager.IsMachinePolicyActive("PreventUserExit"));
            }
            finally { PolicyManager.LoadFromDictionaries(null, null); }
        }

        [Fact]
        public void SeedDefaults_OtherPoliciesOnlySeed()
        {
            PolicyManager.LoadFromDictionaries(new Dictionary<string, object>
            {
                ["PolicyEnforcementMode"] = 1,
                ["AutoCopyToClipboard"] = 0,
                ["StartWithWindows"] = 1,
                ["QuickOcrHotkey"] = "Ctrl+Alt+O"
            }, null);
            try
            {
                var effective = PolicyManager.ResolveEffective(new AppSettings { AutoCopyToClipboard = true, StartWithWindows = false });
                Assert.True(effective.AutoCopyToClipboard);
                Assert.False(effective.StartWithWindows);
                Assert.Equal("Ctrl+Alt+O", effective.QuickOcrHotkey);
                Assert.False(PolicyManager.IsSettingLocked("AutoCopyToClipboard"));
                Assert.False(PolicyManager.IsSettingLocked("StartWithWindows"));
                Assert.True(PolicyManager.IsSettingLocked("QuickOcrHotkey"));

                var entries = PolicyManager.GetActiveEntries();
                Assert.Contains(entries, e => e.Key == "QuickOcrHotkey" && e.Enforced);
                Assert.Contains(entries, e => e.Key == "AutoCopyToClipboard" && !e.Enforced);
            }
            finally { PolicyManager.LoadFromDictionaries(null, null); }
        }

        [Fact]
        public void MachinePrimaryPreset_WinsOverUserCustomShortcut()
        {
            PolicyManager.LoadFromDictionaries(
                new Dictionary<string, object> { ["PrimaryPrintHotkeyPreset"] = "PrintScreen" },
                new Dictionary<string, object> { ["PrimaryPrintHotkey"] = "F12" });
            try
            {
                var effective = PolicyManager.ResolveEffective(new AppSettings());
                Assert.Equal("PrintScreen", effective.PrimaryPrintHotkey);
                Assert.True(effective.ReplacePrintScreen);
                Assert.True(PolicyManager.IsSettingLocked("PrimaryPrintHotkey"));
                Assert.True(PolicyManager.IsSettingLocked("ReplacePrintScreen"));
            }
            finally { PolicyManager.LoadFromDictionaries(null, null); }
        }

        [Fact]
        public void ObsoleteUpdateChannelPolicy_IsIgnored()
        {
            PolicyManager.LoadFromDictionaries(new Dictionary<string, object> { ["UpdateChannel"] = "Preview" }, null);
            try
            {
                Assert.Equal("Stable", PolicyManager.ResolveEffective(new AppSettings { UpdateChannel = "Preview" }).UpdateChannel);
                Assert.DoesNotContain(PolicyManager.GetActiveEntries(), e => e.Key == "UpdateChannel");
            }
            finally { PolicyManager.LoadFromDictionaries(null, null); }
        }

        [Fact]
        public void EveryHotkeyAction_HasAPolicyKey()
        {
            foreach (HotkeyAction action in System.Enum.GetValues(typeof(HotkeyAction)))
            {
                string key = HotkeyManager.PolicyKeyOf(action);
                Assert.False(string.IsNullOrEmpty(key), action.ToString());
                Assert.True(PolicyManager.IsAlwaysEnforced(key), key);
            }
        }
    }
}
