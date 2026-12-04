using System;
using System.Collections.Generic;
using System.IO;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Interop;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using Drawing = System.Drawing;
using Drawing2D = System.Drawing.Drawing2D;
using DrawingImaging = System.Drawing.Imaging;
using WinForms = System.Windows.Forms;

namespace Atlas.ScreenShot.Core
{
    public sealed class CapturedScreenData : IDisposable
    {
        public Drawing.Bitmap PhysicalBitmap { get; set; }
        public BitmapSource WpfBitmap { get; set; }
        public int VirtualLeft { get; set; }
        public int VirtualTop { get; set; }
        public int VirtualWidth { get; set; }
        public int VirtualHeight { get; set; }
        internal List<NativeMethods.MonitorDescriptor> Monitors { get; set; } = new List<NativeMethods.MonitorDescriptor>();

        public void Dispose()
        {
            PhysicalBitmap?.Dispose();
            PhysicalBitmap = null;
        }
    }

    public static class ScreenCaptureService
    {
        private static int _sequenceCounter = 0;

        public static CapturedScreenData CaptureVirtualScreen(bool includeCursor)
        {
            var monitors = NativeMethods.EnumerateMonitors();
            if (monitors.Count == 0)
            {
                int idx = 1;
                foreach (var sc in WinForms.Screen.AllScreens)
                {
                    monitors.Add(new NativeMethods.MonitorDescriptor
                    {
                        Index = idx++,
                        DeviceName = sc.DeviceName,
                        PhysicalBounds = new NativeMethods.RECT { Left = sc.Bounds.Left, Top = sc.Bounds.Top, Right = sc.Bounds.Right, Bottom = sc.Bounds.Bottom },
                        WorkBounds = new NativeMethods.RECT { Left = sc.WorkingArea.Left, Top = sc.WorkingArea.Top, Right = sc.WorkingArea.Right, Bottom = sc.WorkingArea.Bottom },
                        IsPrimary = sc.Primary,
                        DpiX = 96,
                        DpiY = 96
                    });
                }
            }

            int left = int.MaxValue, top = int.MaxValue, right = int.MinValue, bottom = int.MinValue;
            foreach (var m in monitors)
            {
                if (m.PhysicalBounds.Left < left) left = m.PhysicalBounds.Left;
                if (m.PhysicalBounds.Top < top) top = m.PhysicalBounds.Top;
                if (m.PhysicalBounds.Right > right) right = m.PhysicalBounds.Right;
                if (m.PhysicalBounds.Bottom > bottom) bottom = m.PhysicalBounds.Bottom;
            }
            if (monitors.Count == 0 || right <= left || bottom <= top)
            {
                left = NativeMethods.GetSystemMetrics(NativeMethods.SM_XVIRTUALSCREEN);
                top = NativeMethods.GetSystemMetrics(NativeMethods.SM_YVIRTUALSCREEN);
                right = left + Math.Max(1, NativeMethods.GetSystemMetrics(NativeMethods.SM_CXVIRTUALSCREEN));
                bottom = top + Math.Max(1, NativeMethods.GetSystemMetrics(NativeMethods.SM_CYVIRTUALSCREEN));
            }

            int width = Math.Max(1, right - left);
            int height = Math.Max(1, bottom - top);

            var bmp = new Drawing.Bitmap(width, height, DrawingImaging.PixelFormat.Format32bppArgb);
            bmp.SetResolution(96f, 96f);

            IntPtr screenDc = NativeMethods.CreateDC("DISPLAY", null, null, IntPtr.Zero);
            bool usedCreateDc = screenDc != IntPtr.Zero;
            IntPtr desktopHwnd = IntPtr.Zero;
            if (!usedCreateDc)
            {
                desktopHwnd = NativeMethods.GetDesktopWindow();
                screenDc = NativeMethods.GetWindowDC(desktopHwnd);
            }

            IntPtr destDc = IntPtr.Zero;
            IntPtr hBitmap = IntPtr.Zero;
            IntPtr oldObj = IntPtr.Zero;

            try
            {
                destDc = NativeMethods.CreateCompatibleDC(screenDc);
                hBitmap = NativeMethods.CreateCompatibleBitmap(screenDc, width, height);
                oldObj = NativeMethods.SelectObject(destDc, hBitmap);

                // Capture each physical monitor explicitly into its true virtual-desktop offset
                // so mixed-DPI monitors and irregular multi-monitor layouts never stretch or capture dead-zone garbage.
                if (monitors.Count > 0)
                {
                    foreach (var m in monitors)
                    {
                        int mw = Math.Max(1, m.PhysicalBounds.Width);
                        int mh = Math.Max(1, m.PhysicalBounds.Height);
                        NativeMethods.BitBlt(
                            destDc,
                            m.PhysicalBounds.Left - left,
                            m.PhysicalBounds.Top - top,
                            mw,
                            mh,
                            screenDc,
                            m.PhysicalBounds.Left,
                            m.PhysicalBounds.Top,
                            NativeMethods.SRCCOPY | NativeMethods.CAPTUREBLT);
                    }
                }
                else
                {
                    NativeMethods.BitBlt(destDc, 0, 0, width, height, screenDc, left, top, NativeMethods.SRCCOPY | NativeMethods.CAPTUREBLT);
                }

                if (includeCursor)
                    DrawCursorOntoDc(destDc, left, top);

                using (var raw = Drawing.Image.FromHbitmap(hBitmap))
                using (var g = Drawing.Graphics.FromImage(bmp))
                {
                    g.Clear(Drawing.Color.Black);
                    g.DrawImage(raw, 0, 0, width, height);
                }
            }
            finally
            {
                if (oldObj != IntPtr.Zero && destDc != IntPtr.Zero) NativeMethods.SelectObject(destDc, oldObj);
                if (hBitmap != IntPtr.Zero) NativeMethods.DeleteObject(hBitmap);
                if (destDc != IntPtr.Zero) NativeMethods.DeleteDC(destDc);
                if (screenDc != IntPtr.Zero)
                {
                    if (usedCreateDc) NativeMethods.DeleteDC(screenDc);
                    else NativeMethods.ReleaseDC(desktopHwnd, screenDc);
                }
            }

            return new CapturedScreenData
            {
                PhysicalBitmap = bmp,
                WpfBitmap = ToBitmapSource(bmp),
                VirtualLeft = left,
                VirtualTop = top,
                VirtualWidth = width,
                VirtualHeight = height,
                Monitors = monitors
            };
        }

        private static void DrawCursorOntoDc(IntPtr destDc, int virtualLeft, int virtualTop)
        {
            try
            {
                var ci = new NativeMethods.CURSORINFO { cbSize = Marshal.SizeOf(typeof(NativeMethods.CURSORINFO)) };
                if (!NativeMethods.GetCursorInfo(out ci) || (ci.flags & 0x00000001) == 0) return;

                IntPtr hIcon = NativeMethods.CopyIcon(ci.hCursor);
                if (hIcon == IntPtr.Zero) return;
                try
                {
                    if (NativeMethods.GetIconInfo(hIcon, out var info))
                    {
                        int x = ci.ptScreenPos.X - info.xHotspot - virtualLeft;
                        int y = ci.ptScreenPos.Y - info.yHotspot - virtualTop;
                        NativeMethods.DrawIcon(destDc, x, y, hIcon);
                        if (info.hbmColor != IntPtr.Zero) NativeMethods.DeleteObject(info.hbmColor);
                        if (info.hbmMask != IntPtr.Zero) NativeMethods.DeleteObject(info.hbmMask);
                    }
                }
                finally
                {
                    NativeMethods.DestroyIcon(hIcon);
                }
            }
            catch { }
        }

        public static Drawing.Rectangle GetMonitorBoundsUnderCursor()
        {
            NativeMethods.GetCursorPos(out var pt);
            var monitors = NativeMethods.EnumerateMonitors();
            foreach (var m in monitors)
            {
                if (pt.X >= m.PhysicalBounds.Left && pt.X < m.PhysicalBounds.Right &&
                    pt.Y >= m.PhysicalBounds.Top && pt.Y < m.PhysicalBounds.Bottom)
                {
                    return new Drawing.Rectangle(m.PhysicalBounds.Left, m.PhysicalBounds.Top, m.PhysicalBounds.Width, m.PhysicalBounds.Height);
                }
            }
            var screen = WinForms.Screen.FromPoint(new Drawing.Point(pt.X, pt.Y));
            return screen.Bounds;
        }

        public static List<Drawing.Rectangle> GetAllMonitorBounds()
        {
            var list = new List<Drawing.Rectangle>();
            foreach (var screen in WinForms.Screen.AllScreens)
                list.Add(screen.Bounds);
            return list;
        }

        public static Drawing.Bitmap CropBitmap(Drawing.Bitmap source, Drawing.Rectangle cropRect, CaptureMode mode, List<Point> freeformLocalPoints = null)
        {
            var clamped = Drawing.Rectangle.Intersect(
                new Drawing.Rectangle(0, 0, source.Width, source.Height),
                cropRect);
            if (clamped.Width <= 0 || clamped.Height <= 0)
                clamped = new Drawing.Rectangle(0, 0, Math.Min(1, source.Width), Math.Min(1, source.Height));

            var output = new Drawing.Bitmap(clamped.Width, clamped.Height, DrawingImaging.PixelFormat.Format32bppArgb);
            using (var g = Drawing.Graphics.FromImage(output))
            {
                g.SmoothingMode = Drawing2D.SmoothingMode.AntiAlias;
                g.InterpolationMode = Drawing2D.InterpolationMode.HighQualityBicubic;
                g.Clear(Drawing.Color.Transparent);

                if (mode == CaptureMode.Circular)
                {
                    using (var path = new Drawing2D.GraphicsPath())
                    {
                        path.AddEllipse(0, 0, clamped.Width - 1, clamped.Height - 1);
                        g.SetClip(path);
                        g.DrawImage(source, new Drawing.Rectangle(0, 0, clamped.Width, clamped.Height), clamped, Drawing.GraphicsUnit.Pixel);
                    }
                }
                else if (mode == CaptureMode.Freeform && freeformLocalPoints != null && freeformLocalPoints.Count >= 3)
                {
                    using (var path = new Drawing2D.GraphicsPath())
                    {
                        var pts = new Drawing.PointF[freeformLocalPoints.Count];
                        for (int i = 0; i < freeformLocalPoints.Count; i++)
                            pts[i] = new Drawing.PointF((float)freeformLocalPoints[i].X, (float)freeformLocalPoints[i].Y);
                        path.AddPolygon(pts);
                        g.SetClip(path);
                        g.DrawImage(source, new Drawing.Rectangle(0, 0, clamped.Width, clamped.Height), clamped, Drawing.GraphicsUnit.Pixel);
                    }
                }
                else
                {
                    g.DrawImage(source, new Drawing.Rectangle(0, 0, clamped.Width, clamped.Height), clamped, Drawing.GraphicsUnit.Pixel);
                }
            }
            return output;
        }

        public static BitmapSource ToBitmapSource(Drawing.Bitmap bitmap)
        {
            if (bitmap == null) return null;
            IntPtr hBitmap = bitmap.GetHbitmap();
            try
            {
                var bs = Imaging.CreateBitmapSourceFromHBitmap(
                    hBitmap,
                    IntPtr.Zero,
                    Int32Rect.Empty,
                    BitmapSizeOptions.FromEmptyOptions());
                bs.Freeze();
                return bs;
            }
            finally
            {
                NativeMethods.DeleteObject(hBitmap);
            }
        }

        public static Drawing.Bitmap FromBitmapSource(BitmapSource source)
        {
            using (var ms = new MemoryStream())
            {
                var encoder = new PngBitmapEncoder();
                encoder.Frames.Add(BitmapFrame.Create(source));
                encoder.Save(ms);
                ms.Position = 0;
                using (var temp = new Drawing.Bitmap(ms))
                    return new Drawing.Bitmap(temp);
            }
        }

        public static void CopyToClipboard(BitmapSource image)
        {
            if (image == null) return;
            try
            {
                // Provide both standard WPF DIB + PNG format so apps like Teams/Word/Slack preserve alpha transparency
                var data = new DataObject();
                data.SetImage(image);
                using (var ms = new MemoryStream())
                {
                    var enc = new PngBitmapEncoder();
                    enc.Frames.Add(BitmapFrame.Create(image));
                    enc.Save(ms);
                    data.SetData("PNG", new MemoryStream(ms.ToArray()), false);
                }
                Clipboard.SetDataObject(data, true);
            }
            catch
            {
                try { Clipboard.SetImage(image); } catch { }
            }
        }

        public static string SaveBitmap(BitmapSource image, string explicitPath = null, string formatOverride = null)
        {
            if (image == null) return null;
            string format = AppSettings.NormalizeImageFormat(formatOverride ?? ConfigStore.Effective.ImageFormat);
            string ext = format == "JPEG" ? ".jpg" : format == "WEBP" ? ".webp" : format == "BMP" ? ".bmp" : ".png";

            string path = explicitPath;
            if (string.IsNullOrWhiteSpace(path))
            {
                string folder = ConfigStore.ResolveSaveFolder();
                Directory.CreateDirectory(folder);
                string fileName = BuildFileName(ConfigStore.Effective.FileNamePattern) + ext;
                path = Path.Combine(folder, fileName);
                int dup = 1;
                while (File.Exists(path))
                {
                    path = Path.Combine(folder, $"{Path.GetFileNameWithoutExtension(fileName)}_{dup++}{ext}");
                }
            }
            else
            {
                var dir = Path.GetDirectoryName(path);
                if (!string.IsNullOrEmpty(dir)) Directory.CreateDirectory(dir);
                var chosenExt = Path.GetExtension(path).ToLowerInvariant();
                if (chosenExt == ".jpg" || chosenExt == ".jpeg") format = "JPEG";
                else if (chosenExt == ".webp") format = "WEBP";
                else if (chosenExt == ".bmp") format = "BMP";
                else format = "PNG";
            }

            if (format == "WEBP")
            {
                SkiaImageEngine.EncodeToFile(image, path, "WEBP", ConfigStore.Effective.JpegQuality);
                return path;
            }

            BitmapEncoder encoder;
            if (format == "JPEG")
                encoder = new JpegBitmapEncoder { QualityLevel = ConfigStore.Effective.JpegQuality };
            else if (format == "BMP")
                encoder = new BmpBitmapEncoder();
            else
                encoder = new PngBitmapEncoder();

            encoder.Frames.Add(BitmapFrame.Create(image));
            using (var fs = new FileStream(path, FileMode.Create, FileAccess.Write))
                encoder.Save(fs);

            return path;
        }

        public static string BuildFileName(string pattern, string companyOverride = null)
        {
            _sequenceCounter++;
            var now = DateTime.Now;
            var name = string.IsNullOrWhiteSpace(pattern) ? "Atlas_{date}_{time}_{seq}" : pattern;
            string company = (companyOverride ?? ConfigStore.Effective?.CompanyName ?? string.Empty).Trim();
            if (string.IsNullOrEmpty(company)) company = "Atlas";
            name = name.Replace("{company}", company)
                       .Replace("{user}", Environment.UserName ?? "user")
                       .Replace("{machine}", Environment.MachineName ?? "PC")
                       .Replace("{date}", now.ToString("yyyy-MM-dd"))
                       .Replace("{time}", now.ToString("HH-mm-ss"))
                       .Replace("{seq}", _sequenceCounter.ToString("D3"));
            foreach (char invalid in Path.GetInvalidFileNameChars())
                name = name.Replace(invalid, '_');
            return name;
        }
    }
}
