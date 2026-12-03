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
    }
}
