using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Interop;

namespace Atlas.ScreenShot.Core
{
    /// <summary>
    /// Handles pixel-exact multi-monitor window pinning (bypassing WPF mixed-DPI WM_DPICHANGED distortion
    /// and WM_GETMINMAXINFO single-monitor clamping) plus pure geometry helpers for single-monitor UI anchoring.
    /// </summary>
    internal static class MultiMonitorHelper
    {
        /// <summary>
        /// Pins a borderless fullscreen overlay window directly to the exact physical virtual desktop bounds
        /// via Win32 SetWindowPos while blocking WM_DPICHANGED resize jumps and expanding WM_GETMINMAXINFO.
        /// </summary>
        public static void PinWindowToVirtualScreen(Window window, CapturedScreenData screen)
        {
            if (window == null || screen == null) return;

            window.WindowStartupLocation = WindowStartupLocation.Manual;

            void ApplyPhysicalBounds()
            {
                var hwnd = new WindowInteropHelper(window).Handle;
                if (hwnd == IntPtr.Zero) return;
                NativeMethods.SetWindowPos(
                    hwnd,
                    NativeMethods.HWND_TOPMOST,
                    screen.VirtualLeft,
                    screen.VirtualTop,
                    screen.VirtualWidth,
                    screen.VirtualHeight,
                    NativeMethods.SWP_NOACTIVATE | NativeMethods.SWP_SHOWWINDOW);
            }

            window.SourceInitialized += (s, e) =>
            {
                var hwnd = new WindowInteropHelper(window).Handle;
                if (hwnd == IntPtr.Zero) return;

                var source = HwndSource.FromHwnd(hwnd);
                source?.AddHook((IntPtr h, int msg, IntPtr wParam, IntPtr lParam, ref bool handled) =>
                {
                    if (msg == NativeMethods.WM_DPICHANGED)
                    {
                        // Critical for mixed-DPI dual/multi-monitor overlays:
                        // Do NOT allow Windows to resize or shift the virtual-screen overlay when spanning DPIs.
                        handled = true;
                        return IntPtr.Zero;
                    }

                    if (msg == NativeMethods.WM_GETMINMAXINFO && lParam != IntPtr.Zero)
                    {
                        // Prevent Windows from clamping a multi-monitor overlay to a single monitor's max track size.
                        var mmi = Marshal.PtrToStructure<NativeMethods.MINMAXINFO>(lParam);
                        int maxW = Math.Max(mmi.ptMaxTrackSize.X, screen.VirtualWidth + 128);
                        int maxH = Math.Max(mmi.ptMaxTrackSize.Y, screen.VirtualHeight + 128);
                        mmi.ptMaxSize.X = Math.Max(mmi.ptMaxSize.X, maxW);
                        mmi.ptMaxSize.Y = Math.Max(mmi.ptMaxSize.Y, maxH);
                        mmi.ptMaxTrackSize.X = maxW;
                        mmi.ptMaxTrackSize.Y = maxH;
                        Marshal.StructureToPtr(mmi, lParam, true);
                        handled = true;
                    }

                    return IntPtr.Zero;
                });

                ApplyPhysicalBounds();
            };

            window.Loaded += (s, e) => ApplyPhysicalBounds();
        }

        /// <summary>
        /// Computes exact logical-to-physical scale factors from the actual rendered overlay size, guaranteeing
        /// 1:1 coordinate fidelity across every monitor regardless of Windows per-monitor DPI scaling.
        /// </summary>
        public static void ComputeScaleFactors(
            double actualLogicalWidth,
            double actualLogicalHeight,
            int virtualWidth,
            int virtualHeight,
            double fallbackDpiX,
            double fallbackDpiY,
            out double scaleX,
            out double scaleY)
        {
            if (actualLogicalWidth > 10.0 && actualLogicalHeight > 10.0 && virtualWidth > 0 && virtualHeight > 0)
            {
                scaleX = virtualWidth / actualLogicalWidth;
                scaleY = virtualHeight / actualLogicalHeight;
                return;
            }

            scaleX = fallbackDpiX > 0.1 ? fallbackDpiX : 1.0;
            scaleY = fallbackDpiY > 0.1 ? fallbackDpiY : 1.0;
        }

        /// <summary>Converts a physical virtual-screen RECT into overlay-local logical WPF coordinates.</summary>
        public static Rect PhysicalToLogicalRect(
            NativeMethods.RECT physicalBounds,
            int virtualLeft,
            int virtualTop,
            double scaleX,
            double scaleY,
            double maxLogicalWidth = double.PositiveInfinity,
            double maxLogicalHeight = double.PositiveInfinity)
        {
            double sx = scaleX > 0.01 ? scaleX : 1.0;
            double sy = scaleY > 0.01 ? scaleY : 1.0;

            double x = Math.Max(0, (physicalBounds.Left - virtualLeft) / sx);
            double y = Math.Max(0, (physicalBounds.Top - virtualTop) / sy);
            double r = Math.Min(maxLogicalWidth, (physicalBounds.Right - virtualLeft) / sx);
            double b = Math.Min(maxLogicalHeight, (physicalBounds.Bottom - virtualTop) / sy);
            return new Rect(x, y, Math.Max(0, r - x), Math.Max(0, b - y));
        }

        /// <summary>Converts an overlay-local logical Rect into a bitmap-local physical crop rectangle (0..VirtualWidth, 0..VirtualHeight).</summary>
        public static System.Drawing.Rectangle LogicalToBitmapCropRect(
            Rect logicalRect,
            int virtualWidth,
            int virtualHeight,
            double scaleX,
            double scaleY)
        {
            double sx = scaleX > 0.01 ? scaleX : 1.0;
            double sy = scaleY > 0.01 ? scaleY : 1.0;

            int x = Math.Max(0, Math.Min(Math.Max(0, virtualWidth - 1), (int)Math.Round(logicalRect.X * sx)));
            int y = Math.Max(0, Math.Min(Math.Max(0, virtualHeight - 1), (int)Math.Round(logicalRect.Y * sy)));
            int right = Math.Max(x + 1, Math.Min(virtualWidth, (int)Math.Round(logicalRect.Right * sx)));
            int bottom = Math.Max(y + 1, Math.Min(virtualHeight, (int)Math.Round(logicalRect.Bottom * sy)));
            return new System.Drawing.Rectangle(x, y, Math.Max(1, right - x), Math.Max(1, bottom - y));
        }

        /// <summary>
        /// Finds the logical bounds of the monitor containing the specified overlay-local logical point
        /// (or the nearest monitor if the point falls into a multi-monitor dead zone).
        /// </summary>
        public static Rect GetMonitorLogicalBoundsForPoint(
            Point logicalPt,
            IReadOnlyList<NativeMethods.MonitorDescriptor> monitors,
            int virtualLeft,
            int virtualTop,
            double scaleX,
            double scaleY,
            double fallbackWidth,
            double fallbackHeight,
            out NativeMethods.MonitorDescriptor matchedMonitor)
        {
            matchedMonitor = null;
            if (monitors == null || monitors.Count == 0)
                return new Rect(0, 0, Math.Max(1, fallbackWidth), Math.Max(1, fallbackHeight));

            double bestDistSq = double.MaxValue;
            Rect bestRect = new Rect(0, 0, Math.Max(1, fallbackWidth), Math.Max(1, fallbackHeight));

            foreach (var mon in monitors)
            {
                var r = PhysicalToLogicalRect(mon.PhysicalBounds, virtualLeft, virtualTop, scaleX, scaleY, fallbackWidth, fallbackHeight);
                if (r.Width <= 0 || r.Height <= 0) continue;

                if (logicalPt.X >= r.Left && logicalPt.X <= r.Right &&
                    logicalPt.Y >= r.Top && logicalPt.Y <= r.Bottom)
                {
                    matchedMonitor = mon;
                    return r;
                }

                double cx = Math.Max(r.Left, Math.Min(r.Right, logicalPt.X));
                double cy = Math.Max(r.Top, Math.Min(r.Bottom, logicalPt.Y));
                double dx = logicalPt.X - cx;
                double dy = logicalPt.Y - cy;
                double d2 = dx * dx + dy * dy;
                if (d2 < bestDistSq)
                {
                    bestDistSq = d2;
                    bestRect = r;
                    matchedMonitor = mon;
                }
            }

            return bestRect;
        }

        /// <summary>
        /// Clamps a floating popup/toolbar cleanly inside a single monitor's logical rectangle
        /// so it never straddles the physical bezel between two screens.
        /// </summary>
        public static Point ClampPopupToMonitor(
            double desiredX,
            double desiredY,
            double popupW,
            double popupH,
            Rect monitorLogicalRect,
            double margin = 12.0)
        {
            double minX = monitorLogicalRect.Left + margin;
            double maxX = Math.Max(minX, monitorLogicalRect.Right - popupW - margin);
            double minY = monitorLogicalRect.Top + margin;
            double maxY = Math.Max(minY, monitorLogicalRect.Bottom - popupH - margin);

            double x = Math.Max(minX, Math.Min(maxX, desiredX));
            double y = Math.Max(minY, Math.Min(maxY, desiredY));
            return new Point(x, y);
        }
    }
}
