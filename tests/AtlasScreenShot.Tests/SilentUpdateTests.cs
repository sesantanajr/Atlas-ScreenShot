using System;
using System.Globalization;
using System.IO;
using System.Net.Http;
using System.Threading.Tasks;
using Atlas.ScreenShot.Core;
using Xunit;

namespace Atlas.ScreenShot.Tests
{
    public class SilentUpdateTests
    {
        [Fact]
        public void TransientFailures_AreRetriedAndOthersBlockTheVersion()
        {
            Assert.True(UpdateService.IsTransientFailure(new HttpRequestException("connection reset")));
            Assert.True(UpdateService.IsTransientFailure(new TaskCanceledException("HttpClient timeout")));
            Assert.True(UpdateService.IsTransientFailure(new IOException("The response ended prematurely")));
            Assert.True(UpdateService.IsTransientFailure(new InvalidOperationException("wrapper", new System.Net.Sockets.SocketException(10054))));
            Assert.False(UpdateService.IsTransientFailure(new InvalidDataException("corrupt archive")));
            Assert.False(UpdateService.IsTransientFailure(new UnauthorizedAccessException("denied")));
            Assert.False(UpdateService.IsTransientFailure(null));
        }

        private static readonly DateTime Now = new DateTime(2026, 12, 14, 12, 0, 0, DateTimeKind.Utc);

        [Fact]
        public void AutoUpdateAttempt_NewVersionIsDueAtOnce()
        {
            Assert.True(UpdateService.IsAutoUpdateAttemptDue("1.2.6", Now.ToString("O"), "1.2.7", Now));
            Assert.True(UpdateService.IsAutoUpdateAttemptDue("", "", "1.2.7", Now));
        }

        [Fact]
        public void AutoUpdateAttempt_SameVersionWaitsTwelveHours()
        {
            Assert.False(UpdateService.IsAutoUpdateAttemptDue("1.2.7", Now.AddHours(-1).ToString("O"), "1.2.7", Now));
            Assert.False(UpdateService.IsAutoUpdateAttemptDue("1.2.7", Now.AddHours(-11.9).ToString("O"), "1.2.7", Now));
            Assert.True(UpdateService.IsAutoUpdateAttemptDue("1.2.7", Now.AddHours(-12.1).ToString("O"), "1.2.7", Now));
        }

        [Fact]
        public void AutoUpdateAttempt_SettingsFrom126WithoutTimestampRetry()
        {
            // 1.2.6 recorded only the version: the attempt is due again instead of never
            Assert.True(UpdateService.IsAutoUpdateAttemptDue("1.2.7", string.Empty, "1.2.7", Now));
            Assert.True(UpdateService.IsAutoUpdateAttemptDue("1.2.7", "not a date", "1.2.7", Now));
        }

        [Fact]
        public void MachineUpdater_BlocksOnlyTheFailedVersionUntilItExpires()
        {
            string until = Now.AddHours(24).Ticks.ToString(CultureInfo.InvariantCulture);
            Assert.True(MachineUpdater.IsBlocked("1.2.8", until, "1.2.8", Now));
            Assert.True(MachineUpdater.IsBlocked("1.2.8", until, "1.2.8", Now.AddHours(23)));
            Assert.False(MachineUpdater.IsBlocked("1.2.8", until, "1.2.8", Now.AddHours(25)));
            Assert.False(MachineUpdater.IsBlocked("1.2.8", until, "1.2.9", Now));
            Assert.False(MachineUpdater.IsBlocked(null, null, "1.2.8", Now));
            Assert.False(MachineUpdater.IsBlocked("1.2.8", "garbage", "1.2.8", Now));
        }

        [Fact]
        public void MachineUpdater_TargetsTheMsiTask()
        {
            Assert.Equal(@"\AtlasScreenShot\AtlasScreenShot-Updater", MachineUpdater.TaskPath);
        }
    }
}
