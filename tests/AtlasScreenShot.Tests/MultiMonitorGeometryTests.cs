using System.Collections.Generic;
using System.Windows;
using Atlas.ScreenShot.Core;
using Xunit;

namespace Atlas.ScreenShot.Tests
{
    public class MultiMonitorGeometryTests
    {
        private static List<NativeMethods.MonitorDescriptor> BuildDualMixedDpiMonitors()
        {
            // Left secondary monitor at negative X (-1920..0, 100% DPI), Right primary monitor (0..2560, 150% DPI)
            return new List<NativeMethods.MonitorDescriptor>
            {
                new NativeMethods.MonitorDescriptor
                {
                    Index = 1,
                    DeviceName = @"\\.\DISPLAY2",
                    IsPrimary = false,
                    DpiX = 96,
                    DpiY = 96,
                    PhysicalBounds = new NativeMethods.RECT { Left = -1920, Top = 180, Right = 0, Bottom = 1260 },
                    WorkBounds = new NativeMethods.RECT { Left = -1920, Top = 180, Right = 0, Bottom = 1220 }
                },
                new NativeMethods.MonitorDescriptor
                {
                    Index = 2,
                    DeviceName = @"\\.\DISPLAY1",
                    IsPrimary = true,
                    DpiX = 144,
                    DpiY = 144,
                    PhysicalBounds = new NativeMethods.RECT { Left = 0, Top = 0, Right = 2560, Bottom = 1440 },
                    WorkBounds = new NativeMethods.RECT { Left = 0, Top = 0, Right = 2560, Bottom = 1400 }
                }
            };
        }

        [Fact]
        public void ComputeScaleFactors_MatchesExactActualRenderedRatio()
        {
            // Virtual screen: 4480 x 1440 rendered inside WPF window at 1.25 scale -> ActualWidth = 3584, ActualHeight = 1152
            MultiMonitorHelper.ComputeScaleFactors(3584, 1152, 4480, 1440, 1.5, 1.5, out double sx, out double sy);
            Assert.Equal(1.25, sx, 4);
            Assert.Equal(1.25, sy, 4);
        }

        [Fact]
        public void PhysicalToLogicalAndCropRoundTrip_PreservesExactPixelsWithNegativeOrigin()
        {
            int virtualLeft = -1920;
            int virtualTop = 0;
            int virtualWidth = 4480;
            int virtualHeight = 1440;
            double sx = 1.25, sy = 1.25;

            // Window on the left monitor at physical (-1500, 300) to (-500, 900) -> 1000 x 600 px
            var winPhys = new NativeMethods.RECT { Left = -1500, Top = 300, Right = -500, Bottom = 900 };
            var logical = MultiMonitorHelper.PhysicalToLogicalRect(winPhys, virtualLeft, virtualTop, sx, sy, 3584, 1152);
            var crop = MultiMonitorHelper.LogicalToBitmapCropRect(logical, virtualWidth, virtualHeight, sx, sy);

            Assert.Equal(420, crop.X);     // -1500 - (-1920) = 420
            Assert.Equal(300, crop.Y);
            Assert.Equal(1000, crop.Width);
            Assert.Equal(600, crop.Height);
        }

        [Fact]
        public void ClampPopupToMonitor_KeepsTopBarAndToolbarStrictlyInsideActiveMonitor()
        {
            var monitors = BuildDualMixedDpiMonitors();
            int virtualLeft = -1920;
            int virtualTop = 0;
            double sx = 1.0, sy = 1.0;

            // Cursor on left monitor (overlay logical X=960 -> physical X=-960)
            var leftMonRect = MultiMonitorHelper.GetMonitorLogicalBoundsForPoint(
                new Point(960, 500), monitors, virtualLeft, virtualTop, sx, sy, 4480, 1440, out var mon1);

            Assert.NotNull(mon1);
            Assert.Equal(1, mon1.Index);
            Assert.Equal(0, leftMonRect.Left);
            Assert.Equal(1920, leftMonRect.Right);

            // Suppose floating toolbar tried to overflow past monitor 1's right edge (X = 1600, width = 760 -> 2360 > 1920)
            var clamped = MultiMonitorHelper.ClampPopupToMonitor(1600, 1200, 760, 88, leftMonRect, 12.0);
            Assert.True(clamped.X + 760 <= leftMonRect.Right - 12.0 + 0.01);
            Assert.True(clamped.X >= leftMonRect.Left + 12.0 - 0.01);
            Assert.True(clamped.Y + 88 <= leftMonRect.Bottom - 12.0 + 0.01);

            // Cursor on right primary monitor (overlay logical X=3000 -> physical X=1080)
            var rightMonRect = MultiMonitorHelper.GetMonitorLogicalBoundsForPoint(
                new Point(3000, 400), monitors, virtualLeft, virtualTop, sx, sy, 4480, 1440, out var mon2);

            Assert.NotNull(mon2);
            Assert.Equal(2, mon2.Index);
            Assert.Equal(1920, rightMonRect.Left);
            Assert.Equal(4480, rightMonRect.Right);
        }
    }
}
