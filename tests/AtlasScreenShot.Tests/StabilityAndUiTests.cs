using System;
using System.Threading;
using Atlas.ScreenShot.Core;
using Atlas.ScreenShot.Localization;
using Xunit;

namespace Atlas.ScreenShot.Tests
{
    public class StabilityAndUiTests
    {
        [Fact]
        public void Watchdog_MaintenanceWindow_AuthorizesShutdownAndClearsCleanly()
        {
            WatchdogService.ClearMaintenanceWindow();
            try
            {
                WatchdogService.BeginMaintenanceWindow(TimeSpan.FromMinutes(2));
                Assert.True(WatchdogService.IsAuthorizedShutdownAllowed());

                WatchdogService.ClearMaintenanceWindow();
                Assert.False(WatchdogService.IsAuthorizedShutdownAllowed());
            }
            finally
            {
                WatchdogService.ClearMaintenanceWindow();
            }
        }

        [Fact]
        public void SingleInstance_TryAcquire_ClearsStaleQuitEventWithoutFiringQuit()
        {
            using (var staleEvent = new EventWaitHandle(true, EventResetMode.ManualReset, @"Local\AtlasScreenShot_GracefulQuit"))
            {
                staleEvent.Set();
                bool quitFired = false;
                using (var mgr = new SingleInstanceManager())
                {
                    mgr.CommandReceived += cmd =>
                    {
                        if (cmd == "QUIT") quitFired = true;
                    };
                    Assert.True(mgr.TryAcquire());
                    Assert.True(SingleInstanceManager.IsPrimaryInstanceRunning());
                    Thread.Sleep(150);
                    Assert.False(quitFired);
                }
            }
        }

        [Theory]
        [InlineData("pt-BR")]
        [InlineData("es-ES")]
        [InlineData("en-US")]
        public void UpdatesUi_Labels_DoNotIncludeIntune(string lang)
        {
            Loc.Initialize(lang);
            Assert.DoesNotContain("Intune", Loc.Get("Nav_UpdatesIntune"), StringComparison.OrdinalIgnoreCase);
            Assert.DoesNotContain("Intune", Loc.Get("Updates_Title"), StringComparison.OrdinalIgnoreCase);
            Assert.DoesNotContain("Intune", Loc.Get("Updates_Subtitle"), StringComparison.OrdinalIgnoreCase);
            Assert.DoesNotContain("Intune", Loc.Get("Intune_CardTitle"), StringComparison.OrdinalIgnoreCase);
            Assert.DoesNotContain("Intune", Loc.Get("Intune_CardSubtitle"), StringComparison.OrdinalIgnoreCase);
        }

        [Theory]
        [InlineData(@"C:\Program Files\Atlas ScreenShot\AtlasScreenShot.exe", true)]
        [InlineData(@"{6D809377-6AF0-444B-8957-A3773F02200E}\Atlas ScreenShot\AtlasScreenShot.exe", true)]
        [InlineData(@"C:\Users\sergio\AppData\Local\Programs\Atlas ScreenShot\AtlasScreenShot.exe", true)]
        [InlineData(@"C:\Windows\explorer.exe", false)]
        [InlineData("", false)]
        public void TrayService_MatchesWindows11NotifyIconPaths(string path, bool expected)
        {
            Assert.Equal(expected, TrayService.IsAtlasNotifyIconPath(path));
        }

        [Theory]
        [InlineData(@"\\evil-server\share\logo.png")]
        [InlineData(@"//evil-server/share/logo.png")]
        [InlineData(@"file:///C:/Temp/logo.png")]
        [InlineData(@"https://evil.example/logo.png")]
        [InlineData(@"http://evil.example/logo.png")]
        public void ClipboardHelper_NormalizeSafeLocalImagePath_BlocksUncAndRemoteUris(string unsafePath)
        {
            Assert.Equal(string.Empty, ClipboardHelper.NormalizeSafeLocalImagePath(unsafePath, requireExists: false));
        }

        [Theory]
        [InlineData("", true, "https://github.com/sesantanajr/Atlas-ScreenShot")]
        [InlineData("contoso/atlas-fork", true, "https://github.com/contoso/atlas-fork")]
        [InlineData("https://updates.contoso.com/atlas/", true, "https://updates.contoso.com/atlas")]
        [InlineData("http://updates.contoso.com/atlas", false, "")]
        [InlineData(@"\\fileserver\updates\atlas", false, "")]
        [InlineData("file:///C:/updates", false, "")]
        public void UpdateService_TryResolveSafeUpdateEndpoint_EnforcesHttpsOrCleanRepoSlug(string raw, bool expectedOk, string expectedBaseUrl)
        {
            bool ok = UpdateService.TryResolveSafeUpdateEndpoint(raw, out _, out string baseUrl);
            Assert.Equal(expectedOk, ok);
            if (expectedOk)
                Assert.Equal(expectedBaseUrl, baseUrl);
        }
    }
}
