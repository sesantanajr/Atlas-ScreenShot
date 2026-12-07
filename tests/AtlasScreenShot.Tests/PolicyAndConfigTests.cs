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
        [InlineData("ff00aa", "#FF00AA")]
        [InlineData("#123456", "#123456")]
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
                Assert.True(PolicyManager.IsSettingLocked("ReplacePrintScreen"));
            }
            finally { PolicyManager.LoadFromDictionaries(null, null); }
        }

    }
}
