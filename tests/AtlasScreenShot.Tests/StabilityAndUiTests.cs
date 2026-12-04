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
    }
}
