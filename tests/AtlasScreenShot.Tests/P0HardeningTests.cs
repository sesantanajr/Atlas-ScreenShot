using System;
using System.Collections.Generic;
using Atlas.ScreenShot.Core;
using Atlas.ScreenShot.Shared;
using Xunit;

namespace Atlas.ScreenShot.Tests
{
    /// <summary>
    /// Regression tests for the P0 hardening: app/Guardian agreement, respawn breaker, update signature policy and
    /// the pure updater rules. Shared/ProtectionPolicyResolver.cs is compiled into both executables, so agreement
    /// between PolicyManager (app) and the resolver (Guardian) is what prevents the old spawn loop.
    /// </summary>
    [Collection("PolicyManager")]
    public class P0HardeningTests
    {
        // ---------------- app <-> Guardian agreement ----------------

        public static IEnumerable<object[]> ProtectionScenarios()
        {
            // user: prevent, watch, dacl | policy: profile, prevent, watch, dacl
            yield return new object[] { false, false, false, null, null, null, null };      // nothing
            yield return new object[] { true, false, false, null, null, null, null };       // UI "ManagedTray" (used to loop)
            yield return new object[] { true, true, true, null, null, null, null };         // UI "Maximum resilience"
            yield return new object[] { false, false, false, 1, null, null, null };         // policy ManagedTray (used to loop)
            yield return new object[] { false, false, false, 2, null, null, null };         // policy MaximumResilience
            yield return new object[] { false, false, false, null, 1, null, null };         // policy PreventUserExit only
            yield return new object[] { false, false, false, null, 1, 0, null };            // PreventUserExit=1, Watchdog=0 (used to loop)
            yield return new object[] { false, false, false, 1, 1, null, null };            // ManagedTray + explicit PreventUserExit
            yield return new object[] { true, false, false, 0, null, null, null };          // profile Standard over UI tray
            yield return new object[] { true, true, true, 1, null, null, null };            // policy tray over UI max
            yield return new object[] { false, false, false, 2, null, 0, 0 };              // max profile with explicit opt-outs
        }

        [Theory]
        [MemberData(nameof(ProtectionScenarios))]
        public void AppAndGuardian_AlwaysAgreeOnGuardianRequirement(
            bool uPrevent, bool uWatch, bool uDacl, int? pProfile, int? pPrevent, int? pWatch, int? pDacl)
        {
            var user = new AppSettings { PreventUserExit = uPrevent, EnableWatchdogGuardian = uWatch, ProtectProcessDacl = uDacl };
            var hklm = new Dictionary<string, object> { ["PolicyEnforcementMode"] = 0 };
            if (pProfile.HasValue) hklm["ProtectionProfile"] = pProfile.Value;
            if (pPrevent.HasValue) hklm["PreventUserExit"] = pPrevent.Value;
            if (pWatch.HasValue) hklm["EnableWatchdogGuardian"] = pWatch.Value;
            if (pDacl.HasValue) hklm["ProtectProcessDacl"] = pDacl.Value;

            PolicyManager.LoadFromDictionaries(hklm, null);
            try
            {
                var eff = PolicyManager.ResolveEffective(user);
                var guardian = ProtectionPolicyResolver.Resolve(
                    uPrevent, uWatch, uDacl, user.StartWithWindows,
                    pProfile, pPrevent.HasValue ? pPrevent != 0 : (bool?)null,
                    pWatch.HasValue ? pWatch != 0 : (bool?)null,
                    pDacl.HasValue ? pDacl != 0 : (bool?)null, null);

                Assert.Equal(guardian.GuardianRequired, eff.EnableWatchdogGuardian);
                Assert.Equal(guardian.PreventExit, eff.PreventUserExit);
                Assert.Equal(guardian.Dacl, eff.ProtectProcessDacl);
            }
            finally
            {
                PolicyManager.LoadFromDictionaries(null, null);
            }
        }

        [Fact]
        public void ManagedTray_NeverRequiresGuardian()
        {
            var s = ProtectionPolicyResolver.Resolve(true, false, false, true, 1, null, null, null, null);
            Assert.True(s.PreventExit);
            Assert.False(s.GuardianRequired);
            Assert.True(s.StartAtLogon);
        }

        [Fact]
        public void MsiDefaults_ProfileOnlyRaisesFlags()
        {
            var max = ProtectionPolicyResolver.ResolveMsiDefaults(2, false, false, false, false);
            Assert.True(max.PreventExit && max.Watchdog && max.Dacl && max.AutoStart);

            var none = ProtectionPolicyResolver.ResolveMsiDefaults(0, false, false, false, true);
            Assert.False(none.PreventExit || none.Watchdog || none.Dacl);
        }

        [Fact]
        public void MsiDefaults_AreAppliedThroughTheSharedResolver()
        {
            var target = new AppSettings();
            ConfigStore.ApplyDictionaryDefaults(target, new Dictionary<string, object>
            {
                ["ProtectionProfile"] = "2",
                ["PreventUserExit"] = "0",
                ["EnableWatchdogGuardian"] = "0",
                ["ProtectProcessDacl"] = "0"
            });
            Assert.True(target.PreventUserExit);
            Assert.True(target.EnableWatchdogGuardian);
            Assert.True(target.ProtectProcessDacl);
        }

        // ---------------- respawn breaker ----------------

        [Fact]
        public void RespawnBreaker_AllowsBurstThenPausesThenRecovers()
        {
            var b = new RespawnBreaker(3, TimeSpan.FromSeconds(60), TimeSpan.FromMinutes(5));
            var t = new DateTime(2026, 12, 13, 12, 0, 0, DateTimeKind.Utc);

            for (int i = 0; i < 3; i++)
            {
                Assert.Equal(TimeSpan.Zero, b.NextDelay(t));
                b.RecordSpawn(t, afterPause: false);
                t = t.AddSeconds(1);
            }

            var pause1 = b.NextDelay(t);
            Assert.True(pause1 > TimeSpan.Zero);
            b.RecordSpawn(t, afterPause: true);
            var pause2 = b.NextDelay(t.AddSeconds(1));
            Assert.True(pause2 > pause1, "pauses grow exponentially while the loop persists");
            Assert.True(pause2 <= TimeSpan.FromMinutes(5));

            Assert.Equal(TimeSpan.Zero, b.NextDelay(t.AddMinutes(10)));
        }

        // ---------------- update signature policy ----------------

        private static SignatureInfo Signed(string subject) => new SignatureInfo { IsValid = true, Subject = subject };

        [Fact]
        public void Signature_SignedBuild_RejectsUnsignedAndForeignPackages()
        {
            var current = Signed("CN=Sergio Sant'Ana Junior, O=Jornada 365, C=BR");
            Assert.Equal(UpdateSignatureDecision.Rejected, AuthenticodeVerifier.Decide(current, SignatureInfo.Unsigned(), null, out _));
            Assert.Equal(UpdateSignatureDecision.Rejected, AuthenticodeVerifier.Decide(current, Signed("CN=Evil Corp"), null, out _));
            Assert.Equal(UpdateSignatureDecision.Trusted, AuthenticodeVerifier.Decide(current, Signed("CN=Sergio Sant'Ana Junior,O=Jornada 365,C=BR"), null, out _));
        }

        [Fact]
        public void Signature_PinnedSubject_WinsOverUnsignedRunningBuild()
        {
            Assert.Equal(UpdateSignatureDecision.Rejected, AuthenticodeVerifier.Decide(SignatureInfo.Unsigned(), SignatureInfo.Unsigned(), "CN=Atlas", out _));
            Assert.Equal(UpdateSignatureDecision.Trusted, AuthenticodeVerifier.Decide(SignatureInfo.Unsigned(), Signed("CN=Atlas"), "CN=Atlas", out _));
        }

        [Fact]
        public void Signature_LegacyUnsignedChannel_IsHashOnly()
        {
            Assert.Equal(UpdateSignatureDecision.AllowedUnsignedChannel, AuthenticodeVerifier.Decide(SignatureInfo.Unsigned(), SignatureInfo.Unsigned(), "", out _));
        }

        // ---------------- updater rules ----------------

        [Theory]
        [InlineData("1.3.0", "1.3.0-beta.1", true)]
        [InlineData("1.3.0-beta.2", "1.3.0-beta.1", true)]
        [InlineData("1.3.0-beta.10", "1.3.0-beta.9", true)]
        [InlineData("1.3.0-beta.1", "1.3.0", false)]
        [InlineData("1.3.0-beta.1", "1.2.3", true)]
        [InlineData("v1.2.4", "1.2.3", true)]
        [InlineData("garbage", "1.2.3", false)]
        public void SemVer_PreReleaseOrdering(string candidate, string current, bool newer)
        {
            Assert.Equal(newer, UpdateRules.IsNewerVersion(candidate, current));
        }

        [Theory]
        [InlineData("https://github.com.evil.example/x/y", true, null)]          // mirror, never mistaken for GitHub
        [InlineData("https://api.github.com/repos/x/y", false, null)]
        [InlineData("https://github.com/contoso/atlas-fork", true, "contoso/atlas-fork")]
        [InlineData("https://github.com/contoso", false, null)]
        [InlineData("https://user:pass@updates.contoso.com/atlas", false, null)]
        public void Endpoint_UsesRealHostParsing(string raw, bool ok, string slug)
        {
            Assert.Equal(ok, UpdateRules.TryResolveSafeUpdateEndpoint(raw, out string resolvedSlug, out _));
            if (ok) Assert.Equal(slug, resolvedSlug);
            Assert.False(UpdateRules.IsGitHubHost("github.com.evil.example"));
        }

        [Fact]
        public void PickHighestRelease_IgnoresDraftsAndRespectsChannel()
        {
            const string json = @"[
              {""tag_name"":""v1.4.0-beta.1"",""prerelease"":true,""draft"":false},
              {""tag_name"":""v1.3.1"",""prerelease"":false,""draft"":false},
              {""tag_name"":""v9.9.9"",""prerelease"":false,""draft"":true},
              {""tag_name"":""v1.3.0"",""prerelease"":false,""draft"":false}
            ]";
            Assert.Equal("1.4.0-beta.1", UpdateRules.PickHighestRelease(json, true)?.Version);
            Assert.Equal("1.3.1", UpdateRules.PickHighestRelease(json, false)?.Version);
            Assert.Null(UpdateRules.PickHighestRelease("not json", true));
        }

        [Theory]
        [InlineData(0, true, false)]
        [InlineData(3010, true, false)]
        [InlineData(1618, false, true)]
        [InlineData(1603, false, true)]
        [InlineData(1602, false, false)]
        [InlineData(1625, false, false)]
        public void MsiExitCodes_AreInterpreted(int code, bool success, bool retryable)
        {
            var r = UpdateRules.InterpretMsiExitCode(code, "log.txt");
            Assert.Equal(success, r.Success);
            Assert.Equal(retryable, r.Retryable);
        }

        // ---------------- update source only from machine policy ----------------

        [Fact]
        public void CustomUpdateUrl_FromUserPolicyHive_IsIgnored()
        {
            var hkcu = new Dictionary<string, object> { ["CustomUpdateUrl"] = "https://attacker.example/atlas" };
            PolicyManager.LoadFromDictionaries(null, hkcu);
            try
            {
                var eff = PolicyManager.ResolveEffective(new AppSettings { CustomUpdateUrl = "https://also-ignored.example" });
                Assert.Equal(string.Empty, eff.CustomUpdateUrl);
            }
            finally
            {
                PolicyManager.LoadFromDictionaries(null, null);
            }
        }
    }
}
