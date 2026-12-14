using System;
using System.Collections.Generic;
using System.IO;
using Atlas.ScreenShot.Core;
using Xunit;

namespace Atlas.ScreenShot.Tests
{
    [Collection("PolicyManager")]
    public class UpdateAndSetupTests
    {
        [Theory]
        [InlineData("1.1.0", "1.0.0", true)]
        [InlineData("v1.2.0", "1.1.0", true)]
        [InlineData("1.1.0", "1.1.0", false)]
        [InlineData("1.0.9", "1.1.0", false)]
        public void IsNewerVersion_ComparesSemVerCorrectly(string candidate, string current, bool expected)
        {
            Assert.Equal(expected, UpdateService.IsNewerVersion(candidate, current));
        }

        [Fact]
        public void ExtractVersionFromReleaseUrl_ParsesStandardGitHubRedirect()
        {
            Assert.Equal("1.1.0", UpdateService.ExtractVersionFromReleaseUrl("https://github.com/sesantanajr/Atlas-ScreenShot/releases/tag/v1.1.0"));
            Assert.Null(UpdateService.ExtractVersionFromReleaseUrl("https://github.com/sesantanajr/Atlas-ScreenShot/releases"));
        }

        [Theory]
        [InlineData("https://github.com/org/repo/releases/tag/v1.2.3-beta")]
        [InlineData("https://github.com/org/repo/releases/tag/v1.2.3-rc.1")]
        [InlineData("https://github.com/org/repo/releases/tag/v1.2.3/extra")]
        public void ReleaseRedirect_RejectsNonStableTags(string url)
        {
            Assert.True(string.IsNullOrEmpty(UpdateService.ExtractVersionFromReleaseUrl(url)));
        }

        [Fact]
        public void Sha256Sums_FindsHashAndMatchesComputedFile()
        {
            string temp = Path.GetTempFileName();
            try
            {
                File.WriteAllText(temp, "Atlas ScreenShot v1.1.0 verification payload");
                string actual = UpdateService.ComputeFileSha256(temp);
                Assert.Equal(64, actual.Length);

                string sums = $"{actual}  Atlas-ScreenShot-1.1.0-x64.msi\n" +
                              "0000000000000000000000000000000000000000000000000000000000000000  other.zip\n";

                string parsed = UpdateService.FindExpectedSha256(sums, "Atlas-ScreenShot-1.1.0-x64.msi");
                Assert.Equal(actual, parsed);
            }
            finally
            {
                try { File.Delete(temp); } catch { }
            }
        }

        [Fact]
        public void AutoUpdateAndWatermarkPolicies_ApplyCorrectly()
        {
            var user = new AppSettings { EnableAutoUpdate = true, AutoUpdateMode = "AutoInstall", EnableWatermark = false };
            var hklm = new Dictionary<string, object>
            {
                ["EnableAutoUpdate"] = 1,
                ["AutoUpdateMode"] = "NotifyOnly",
                ["UpdateCheckIntervalHours"] = 12,
                ["UpdateChannel"] = "Preview",
                ["CustomUpdateUrl"] = "https://mirror.corp.local/atlas-screenshot",
                ["EnforceWatermark"] = 1,
                ["WatermarkTemplate"] = "CONFIDENTIAL - {date}",
                ["MaxHistoryItems"] = 10
            };

            PolicyManager.LoadFromDictionaries(hklm, null);
            var eff = PolicyManager.ResolveEffective(user);

            Assert.True(eff.EnableAutoUpdate);
            Assert.Equal("NotifyOnly", eff.AutoUpdateMode);
            Assert.Equal(12, eff.UpdateCheckIntervalHours);
            Assert.Equal("Stable", eff.UpdateChannel); // obsolete policy: stable releases only
            Assert.Equal("https://mirror.corp.local/atlas-screenshot", eff.CustomUpdateUrl);
            Assert.True(eff.EnableWatermark);
            Assert.Equal("CONFIDENTIAL - {date}", eff.WatermarkTemplate);
            Assert.Equal(10, eff.MaxHistoryItems);

            string expanded = AppSettings.ExpandWatermark(eff.WatermarkTemplate, new DateTime(2026, 12, 3, 18, 0, 0));
            Assert.Equal("CONFIDENTIAL - 2026-12-03", expanded);

            string diag = SelfInstallerService.BuildDiagnosticsJson();
            Assert.Contains("\"product\": \"Atlas ScreenShot\"", diag);
            Assert.Contains("\"autoUpdateMode\": \"NotifyOnly\"", diag);

            PolicyManager.LoadFromDictionaries(null, null);
        }

        [Fact]
        public void AntiTerminationPolicies_EnforceTrayLockWatchdogAndDacl()
        {
            var user = new AppSettings
            {
                CloseToTray = false,
                StartWithWindows = false,
                PreventUserExit = false,
                EnableWatchdogGuardian = false,
                ProtectProcessDacl = false
            };

            var hklm = new Dictionary<string, object>
            {
                ["PreventUserExit"] = 1,
                ["EnableWatchdogGuardian"] = 1,
                ["ProtectProcessDacl"] = 1
            };

            PolicyManager.LoadFromDictionaries(hklm, null);
            var eff = PolicyManager.ResolveEffective(user);

            Assert.True(eff.PreventUserExit);
            Assert.True(eff.EnableWatchdogGuardian);
            Assert.True(eff.ProtectProcessDacl);
            Assert.True(eff.CloseToTray);
            Assert.True(eff.StartWithWindows);
            Assert.True(PolicyManager.IsSettingLocked("PreventUserExit"));
            Assert.True(PolicyManager.IsSettingLocked("EnableWatchdogGuardian"));

            string diag = SelfInstallerService.BuildDiagnosticsJson();
            Assert.Contains("\"preventUserExit\": true", diag);
            Assert.Contains("\"watchdogEnabled\": true", diag);
            Assert.Contains("\"protectProcessDacl\": true", diag);

            PolicyManager.LoadFromDictionaries(null, null);
        }
    }
}
