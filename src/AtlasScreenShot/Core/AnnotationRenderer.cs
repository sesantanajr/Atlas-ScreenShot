using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using Drawing = System.Drawing;
using DrawingImaging = System.Drawing.Imaging;

namespace Atlas.ScreenShot.Core
{
    /// <summary>
    /// Renders vector annotations and pixel effects (Esmaecer/Spotlight Dim, Gaussian/Box Blur,
    /// Mosaic Pixelate, Arrows, Rectangles, Ellipses, Lines, Pen, Highlighter, Text, and Step Badges 1,2,3...)
    /// identically for both live interactive WPF display and final high-DPI export.
    /// </summary>
    public static class AnnotationRenderer
    {
        public static BitmapSource RenderFinalBitmap(
            BitmapSource baseImage,
            IList<AnnotationItem> annotations,
            CaptureMode captureMode,
            double dimOpacity,
            List<Point> freeformNormalizedPolygon = null,
            bool addPresentationFrame = false,
            string watermarkText = null,
            StudioFrameOptions studioOptions = null)
        {
            if (baseImage == null) return null;
            int w = baseImage.PixelWidth;
            int h = baseImage.PixelHeight;
            if (w <= 0 || h <= 0) return baseImage;

            // Step 1: Apply SkiaSharp hardware-quality pixel effects (Gaussian Blur & Mosaic Pixelate)
            BitmapSource workingSource = baseImage;
            var pixelEffects = annotations?.Where(a => a.Tool == AnnotationTool.Blur || a.Tool == AnnotationTool.Pixelate).ToList();
            if (pixelEffects != null && pixelEffects.Count > 0)
            {
                using (var skBmp = SkiaImageEngine.ToSKBitmap(baseImage))
                {
                    foreach (var fx in pixelEffects)
                    {
                        var r = NormalizeRect(fx.Start, fx.End, w, h);
                        if (r.Width < 2 || r.Height < 2) continue;
                        var skRect = new SkiaSharp.SKRectI(r.Left, r.Top, r.Right, r.Bottom);
                        if (fx.Tool == AnnotationTool.Blur)
                            SkiaImageEngine.ApplyGaussianBlur(skBmp, skRect, Math.Max(4f, fx.BlurStrength * 0.85f));
                        else
                            SkiaImageEngine.ApplyMosaicPixelate(skBmp, skRect, Math.Max(6, fx.BlurStrength));
                    }
                    workingSource = SkiaImageEngine.ToBitmapSource(skBmp);
                }
            }

            // Step 2: Compose vector layers & Spotlight Dim onto a RenderTargetBitmap at 1:1 physical pixel dimensions
            var visual = new DrawingVisual();
            using (var dc = visual.RenderOpen())
            {
                if (captureMode == CaptureMode.Circular)
                {
                    dc.PushClip(new EllipseGeometry(new Rect(0, 0, w, h)));
                }
                else if (captureMode == CaptureMode.Freeform && freeformNormalizedPolygon != null && freeformNormalizedPolygon.Count >= 3)
                {
                    var geo = new StreamGeometry();
                    using (var ctx = geo.Open())
                    {
                        ctx.BeginFigure(freeformNormalizedPolygon[0], true, true);
                        ctx.PolyLineTo(freeformNormalizedPolygon.Skip(1).ToList(), true, true);
                    }
                    geo.Freeze();
                    dc.PushClip(geo);
                }

                dc.DrawImage(workingSource, new Rect(0, 0, w, h));

                if (annotations != null && annotations.Count > 0)
                {
                    DrawSpotlightDimLayer(dc, annotations, new Rect(0, 0, w, h), dimOpacity);
                    foreach (var item in annotations)
                    {
                        if (item.Tool == AnnotationTool.Blur || item.Tool == AnnotationTool.Pixelate || item.Tool == AnnotationTool.SpotlightDim)
                            continue;
                        DrawVectorAnnotation(dc, item, 1.0);
                    }
                }

                if (captureMode == CaptureMode.Circular || (captureMode == CaptureMode.Freeform && freeformNormalizedPolygon != null && freeformNormalizedPolygon.Count >= 3))
                    dc.Pop();

                if (!string.IsNullOrWhiteSpace(watermarkText))
                    DrawWatermark(dc, w, h, watermarkText);
            }

            var rtb = new RenderTargetBitmap(w, h, 96, 96, PixelFormats.Pbgra32);
            rtb.Render(visual);
            rtb.Freeze();
            if (studioOptions != null && (studioOptions.Backdrop != StudioBackdropPreset.None || studioOptions.ShowWindowHeader))
                return SkiaImageEngine.RenderStudioCanvas(rtb, studioOptions);
            return addPresentationFrame ? ApplyPresentationFrame(rtb) : rtb;
        }

        public static void DrawWatermark(DrawingContext dc, double width, double height, string text)
        {
            if (string.IsNullOrWhiteSpace(text)) return;
            var tf = new Typeface(new FontFamily("Segoe UI"), FontStyles.Normal, FontWeights.SemiBold, FontStretches.Normal);
            var ft = new FormattedText(text, CultureInfo.CurrentUICulture, FlowDirection.LeftToRight, tf, 12.5,
                new SolidColorBrush(Color.FromArgb(230, 241, 245, 249)), 1.0);
            double padX = 10, padY = 5;
            double boxW = ft.Width + padX * 2;
            double boxH = ft.Height + padY * 2;
            double x = Math.Max(8, width - boxW - 12);
            double y = Math.Max(8, height - boxH - 12);
            dc.DrawRoundedRectangle(new SolidColorBrush(Color.FromArgb(158, 10, 17, 34)),
                new Pen(new SolidColorBrush(Color.FromArgb(110, 148, 163, 184)), 1),
                new Rect(x, y, boxW, boxH), 6, 6);
            dc.DrawText(ft, new Point(x + padX, y + padY));
        }

        /// <summary>Wraps a capture in a modern SkiaSharp Studio presentation frame with rounded corners, realistic drop shadow, and gradient backdrop.</summary>
        public static BitmapSource ApplyPresentationFrame(BitmapSource inner)
        {
            return SkiaImageEngine.RenderStudioCanvas(inner, new StudioFrameOptions
            {
                Backdrop = StudioBackdropPreset.Aurora,
                Padding = 42,
                CornerRadius = 14f,
                ShowWindowHeader = false
            });
        }

        public static void DrawSpotlightDimLayer(DrawingContext dc, IList<AnnotationItem> annotations, Rect canvasBounds, double dimOpacity)
        {
            var spotlights = annotations.Where(a => a.Tool == AnnotationTool.SpotlightDim).ToList();
            if (spotlights.Count == 0) return;

            var focusSpots = spotlights.Where(s => s.IsSpotlight).ToList();
            var fadeBoxes = spotlights.Where(s => !s.IsSpotlight).ToList();

            byte alpha = (byte)Math.Max(40, Math.Min(230, (int)Math.Round(dimOpacity * 255)));
            var dimBrush = new SolidColorBrush(Color.FromArgb(alpha, 8, 12, 22));
            dimBrush.Freeze();

            if (focusSpots.Count > 0)
            {
                Geometry combined = new RectangleGeometry(canvasBounds);
                foreach (var spot in focusSpots)
                {
                    var r = new Rect(spot.Start, spot.End);
                    if (r.Width < 3 || r.Height < 3) continue;
                    var cutout = new RectangleGeometry(r, 8, 8);
                    combined = new CombinedGeometry(GeometryCombineMode.Exclude, combined, cutout);
                }
                dc.DrawGeometry(dimBrush, null, combined);

                // Crisp glowing outline around each spotlight focus window
                var borderPen = new Pen(new SolidColorBrush(Color.FromArgb(200, 125, 211, 252)), 1.75);
                borderPen.Freeze();
                foreach (var spot in focusSpots)
                {
                    var r = new Rect(spot.Start, spot.End);
                    if (r.Width >= 3 && r.Height >= 3)
                        dc.DrawRoundedRectangle(null, borderPen, r, 8, 8);
                }
            }

            foreach (var box in fadeBoxes)
            {
                var r = new Rect(box.Start, box.End);
                if (r.Width >= 2 && r.Height >= 2)
                    dc.DrawRoundedRectangle(dimBrush, null, r, 6, 6);
            }
        }

        public static void DrawVectorAnnotation(DrawingContext dc, AnnotationItem item, double dpiScale)
        {
            if (item == null) return;
            var color = ParseColor(item.ColorHex, Colors.Red);
            var brush = new SolidColorBrush(color);
            brush.Freeze();
            var shadowBrush = new SolidColorBrush(Color.FromArgb(115, 0, 0, 0));
            shadowBrush.Freeze();

            double thickness = Math.Max(1.0, item.Thickness);
            var pen = new Pen(brush, thickness)
            {
                StartLineCap = PenLineCap.Round,
                EndLineCap = PenLineCap.Round,
                LineJoin = PenLineJoin.Round
            };
            pen.Freeze();

            switch (item.Tool)
            {
                case AnnotationTool.Rectangle:
                    {
                        var rect = new Rect(item.Start, item.End);
                        Brush fill = item.Filled ? new SolidColorBrush(Color.FromArgb(65, color.R, color.G, color.B)) : null;
                        dc.DrawRoundedRectangle(fill, pen, rect, 5, 5);
                        break;
                    }
                case AnnotationTool.Ellipse:
                    {
                        var rect = new Rect(item.Start, item.End);
                        Brush fill = item.Filled ? new SolidColorBrush(Color.FromArgb(65, color.R, color.G, color.B)) : null;
                        dc.DrawEllipse(fill, pen, new Point(rect.X + rect.Width / 2, rect.Y + rect.Height / 2), rect.Width / 2, rect.Height / 2);
                        break;
                    }
                case AnnotationTool.Line:
                    dc.DrawLine(pen, item.Start, item.End);
                    break;

                case AnnotationTool.Measure:
                    DrawMeasureRuler(dc, item.Start, item.End, brush, thickness, dpiScale);
                    break;

                case AnnotationTool.Arrow:
                    DrawArrow(dc, item.Start, item.End, brush, shadowBrush, thickness);
                    break;

                case AnnotationTool.Pen:
                    DrawStrokePath(dc, item.Points, pen);
                    break;

                case AnnotationTool.Highlighter:
                    {
                        var hiColor = Color.FromArgb(108, color.R, color.G, color.B);
                        var hiBrush = new SolidColorBrush(hiColor);
                        hiBrush.Freeze();
                        var hiPen = new Pen(hiBrush, Math.Max(14, thickness * 5.0))
                        {
                            StartLineCap = PenLineCap.Flat,
                            EndLineCap = PenLineCap.Flat,
                            LineJoin = PenLineJoin.Round
                        };
                        hiPen.Freeze();
                        DrawStrokePath(dc, item.Points, hiPen);
                        break;
                    }
                case AnnotationTool.Text:
                    DrawTextCallout(dc, item, color, dpiScale);
                    break;

                case AnnotationTool.StepMarker:
                    DrawStepBadge(dc, item, color, dpiScale);
                    break;
            }
        }

        private static void DrawStrokePath(DrawingContext dc, List<Point> points, Pen pen)
        {
            if (points == null || points.Count < 2) return;
            var geo = new StreamGeometry();
            using (var ctx = geo.Open())
            {
                ctx.BeginFigure(points[0], false, false);
                ctx.PolyLineTo(points.Skip(1).ToList(), true, true);
            }
            geo.Freeze();
            dc.DrawGeometry(null, pen, geo);
        }

        public static void DrawArrow(DrawingContext dc, Point start, Point end, Brush fill, Brush shadow, double thickness)
        {
            Vector dir = end - start;
            double len = dir.Length;
            if (len < 3) return;
            dir.Normalize();
            Vector perp = new Vector(-dir.Y, dir.X);

            double headLen = Math.Max(14, thickness * 4.5);
            double headHalfW = Math.Max(7, thickness * 2.4);
            double shaftHalfW = Math.Max(1.8, thickness * 0.65);

            Point baseCenter = end - dir * Math.Min(headLen * 0.72, len * 0.6);
            Point tipLeft = end - dir * headLen + perp * headHalfW;
            Point tipRight = end - dir * headLen - perp * headHalfW;

            var geo = new StreamGeometry();
            using (var ctx = geo.Open())
            {
                ctx.BeginFigure(start + perp * (shaftHalfW * 0.55), true, true);
                ctx.LineTo(baseCenter + perp * shaftHalfW, true, false);
                ctx.LineTo(tipLeft, true, false);
                ctx.LineTo(end, true, false);
                ctx.LineTo(tipRight, true, false);
                ctx.LineTo(baseCenter - perp * shaftHalfW, true, false);
                ctx.LineTo(start - perp * (shaftHalfW * 0.55), true, false);
            }
            geo.Freeze();

            dc.PushTransform(new TranslateTransform(1.5, 2.0));
            dc.DrawGeometry(shadow, null, geo);
            dc.Pop();

            var outlinePen = new Pen(new SolidColorBrush(Color.FromArgb(200, 255, 255, 255)), 1.0);
            outlinePen.Freeze();
            dc.DrawGeometry(fill, outlinePen, geo);
        }

        public static void DrawMeasureRuler(DrawingContext dc, Point start, Point end, Brush accentBrush, double thickness, double dpiScale)
        {
            Vector dir = end - start;
            double len = dir.Length;
            if (len < 4) return;
            dir.Normalize();
            Vector perp = new Vector(-dir.Y, dir.X);

            var linePen = new Pen(accentBrush, Math.Max(2.0, thickness * 0.75))
            {
                StartLineCap = PenLineCap.Round,
                EndLineCap = PenLineCap.Round
            };
            linePen.Freeze();

            // Main measurement line + perpendicular architectural end-caps
            dc.DrawLine(linePen, start, end);
            double capHalf = 8.0;
            dc.DrawLine(linePen, start - perp * capHalf, start + perp * capHalf);
            dc.DrawLine(linePen, end - perp * capHalf, end + perp * capHalf);

            // Centered pixel distance pill
            int dx = (int)Math.Round(Math.Abs(end.X - start.X));
            int dy = (int)Math.Round(Math.Abs(end.Y - start.Y));
            string label = (dx > 8 && dy > 8) ? $"{Math.Round(len)} px ({dx}×{dy})" : $"{Math.Round(len)} px";

            var tf = new Typeface(new FontFamily("Cascadia Mono, Consolas, Segoe UI"), FontStyles.Normal, FontWeights.SemiBold, FontStretches.Normal);
            var ft = new FormattedText(label, CultureInfo.InvariantCulture, FlowDirection.LeftToRight, tf, 11.5, Brushes.White, dpiScale);
            Point mid = new Point((start.X + end.X) / 2.0, (start.Y + end.Y) / 2.0);
            double bw = ft.Width + 14;
            double bh = ft.Height + 6;
            var pillRect = new Rect(mid.X - bw / 2.0, mid.Y - bh / 2.0, bw, bh);
            dc.DrawRoundedRectangle(new SolidColorBrush(Color.FromArgb(236, 15, 18, 28)),
                new Pen(accentBrush, 1.25), pillRect, 7, 7);
            dc.DrawText(ft, new Point(pillRect.X + 7, pillRect.Y + 3));
        }

        private static void DrawTextCallout(DrawingContext dc, AnnotationItem item, Color color, double dpiScale)
        {
            string text = string.IsNullOrEmpty(item.Text) ? "Texto" : item.Text;
            var typeface = new Typeface(new FontFamily("Segoe UI"), FontStyles.Normal, FontWeights.SemiBold, FontStretches.Normal);
            var ft = new FormattedText(
                text,
                CultureInfo.CurrentUICulture,
                FlowDirection.LeftToRight,
                typeface,
                Math.Max(12, item.FontSize),
                Brushes.White,
                dpiScale);

            var bgRect = new Rect(item.Start.X, item.Start.Y, ft.Width + 20, ft.Height + 12);
            var shadowRect = new Rect(bgRect.X + 2, bgRect.Y + 3, bgRect.Width, bgRect.Height);
            dc.DrawRoundedRectangle(new SolidColorBrush(Color.FromArgb(95, 0, 0, 0)), null, shadowRect, 8, 8);

            var fillBrush = new SolidColorBrush(Color.FromArgb(232, color.R, color.G, color.B));
            var borderPen = new Pen(new SolidColorBrush(Color.FromArgb(215, 255, 255, 255)), 1.4);
            dc.DrawRoundedRectangle(fillBrush, borderPen, bgRect, 8, 8);
            dc.DrawText(ft, new Point(item.Start.X + 10, item.Start.Y + 6));
        }

        private static void DrawStepBadge(DrawingContext dc, AnnotationItem item, Color color, double dpiScale)
        {
            double radius = Math.Max(15, 13 + item.Thickness * 1.4);
            string label = item.StepNumber.ToString(CultureInfo.InvariantCulture);
            if (label.Length >= 2) radius += 3;
            if (label.Length >= 3) radius += 3;

            var badgeBrush = new SolidColorBrush(color);
            badgeBrush.Freeze();
            var shadowBrush = new SolidColorBrush(Color.FromArgb(115, 0, 0, 0));
            shadowBrush.Freeze();

            // Optional pointer tail if the user dragged while placing the numbered badge
            Vector tail = item.End - item.Start;
            if (tail.Length > radius + 6)
            {
                Vector dir = tail;
                dir.Normalize();
                Point tailStart = item.Start + dir * (radius - 2);
                DrawArrow(dc, tailStart, item.End, badgeBrush, shadowBrush, Math.Max(2.5, item.Thickness * 0.85));
            }

            // Drop shadow
            dc.DrawEllipse(shadowBrush, null, new Point(item.Start.X + 1.5, item.Start.Y + 2.5), radius + 1.5, radius + 1.5);
            // White outer contrast ring + solid color badge
            var ringPen = new Pen(Brushes.White, 2.5);
            ringPen.Freeze();
            dc.DrawEllipse(badgeBrush, ringPen, item.Start, radius, radius);

            var typeface = new Typeface(new FontFamily("Segoe UI"), FontStyles.Normal, FontWeights.Bold, FontStretches.Normal);
            double fontSize = label.Length >= 3 ? radius * 0.85 : radius * 1.05;
            var ft = new FormattedText(
                label,
                CultureInfo.InvariantCulture,
                FlowDirection.LeftToRight,
                typeface,
                fontSize,
                Brushes.White,
                dpiScale);

            dc.DrawText(ft, new Point(item.Start.X - ft.Width / 2.0, item.Start.Y - ft.Height / 2.0 - 0.5));
        }

        public static Color ParseColor(string hex, Color fallback)
        {
            try
            {
                if (!string.IsNullOrWhiteSpace(hex))
                    return (Color)ColorConverter.ConvertFromString(hex);
            }
            catch { }
            return fallback;
        }

        private static Drawing.Rectangle NormalizeRect(Point a, Point b, int maxW, int maxH)
        {
            int x0 = Math.Max(0, Math.Min(maxW, (int)Math.Floor(Math.Min(a.X, b.X))));
            int y0 = Math.Max(0, Math.Min(maxH, (int)Math.Floor(Math.Min(a.Y, b.Y))));
            int x1 = Math.Max(0, Math.Min(maxW, (int)Math.Ceiling(Math.Max(a.X, b.X))));
            int y1 = Math.Max(0, Math.Min(maxH, (int)Math.Ceiling(Math.Max(a.Y, b.Y))));
            return new Drawing.Rectangle(x0, y0, Math.Max(0, x1 - x0), Math.Max(0, y1 - y0));
        }

        public static void ApplyMosaicPixelate(Drawing.Bitmap bmp, Drawing.Rectangle area, int blockSize)
        {
            blockSize = Math.Max(4, blockSize);
            var data = bmp.LockBits(new Drawing.Rectangle(0, 0, bmp.Width, bmp.Height),
                DrawingImaging.ImageLockMode.ReadWrite, DrawingImaging.PixelFormat.Format32bppArgb);
            try
            {
                int stride = data.Stride;
                int totalBytes = Math.Abs(stride) * bmp.Height;
                byte[] buf = new byte[totalBytes];
                Marshal.Copy(data.Scan0, buf, 0, totalBytes);

                for (int by = area.Top; by < area.Bottom; by += blockSize)
                {
                    int yEnd = Math.Min(by + blockSize, area.Bottom);
                    for (int bx = area.Left; bx < area.Right; bx += blockSize)
                    {
                        int xEnd = Math.Min(bx + blockSize, area.Right);
                        long sumB = 0, sumG = 0, sumR = 0, sumA = 0;
                        int count = 0;
                        for (int y = by; y < yEnd; y++)
                        {
                            int row = y * stride;
                            for (int x = bx; x < xEnd; x++)
                            {
                                int idx = row + x * 4;
                                sumB += buf[idx];
                                sumG += buf[idx + 1];
                                sumR += buf[idx + 2];
                                sumA += buf[idx + 3];
                                count++;
                            }
                        }
                        if (count == 0) continue;
                        byte avgB = (byte)(sumB / count);
                        byte avgG = (byte)(sumG / count);
                        byte avgR = (byte)(sumR / count);
                        byte avgA = (byte)(sumA / count);
                        for (int y = by; y < yEnd; y++)
                        {
                            int row = y * stride;
                            for (int x = bx; x < xEnd; x++)
                            {
                                int idx = row + x * 4;
                                buf[idx] = avgB;
                                buf[idx + 1] = avgG;
                                buf[idx + 2] = avgR;
                                buf[idx + 3] = avgA;
                            }
                        }
                    }
                }
                Marshal.Copy(buf, 0, data.Scan0, totalBytes);
            }
            finally
            {
                bmp.UnlockBits(data);
            }
        }

        public static void ApplyFastBoxBlur(Drawing.Bitmap bmp, Drawing.Rectangle area, int radius)
        {
            radius = Math.Max(2, Math.Min(28, radius));
            var data = bmp.LockBits(new Drawing.Rectangle(0, 0, bmp.Width, bmp.Height),
                DrawingImaging.ImageLockMode.ReadWrite, DrawingImaging.PixelFormat.Format32bppArgb);
            try
            {
                int stride = data.Stride;
                int totalBytes = Math.Abs(stride) * bmp.Height;
                byte[] src = new byte[totalBytes];
                byte[] tmp = new byte[totalBytes];
                Marshal.Copy(data.Scan0, src, 0, totalBytes);
                Array.Copy(src, tmp, totalBytes);

                int w = area.Width;
                int h = area.Height;
                if (w < 2 || h < 2) return;

                // Two separable passes approximate Gaussian blur smoothly
                for (int pass = 0; pass < 2; pass++)
                {
                    // Horizontal
                    for (int y = area.Top; y < area.Bottom; y++)
                    {
                        int row = y * stride;
                        for (int x = area.Left; x < area.Right; x++)
                        {
                            int x0 = Math.Max(area.Left, x - radius);
                            int x1 = Math.Min(area.Right - 1, x + radius);
                            int cnt = x1 - x0 + 1;
                            int sb = 0, sg = 0, sr = 0, sa = 0;
                            for (int k = x0; k <= x1; k++)
                            {
                                int idx = row + k * 4;
                                sb += src[idx]; sg += src[idx + 1]; sr += src[idx + 2]; sa += src[idx + 3];
                            }
                            int dstIdx = row + x * 4;
                            tmp[dstIdx] = (byte)(sb / cnt);
                            tmp[dstIdx + 1] = (byte)(sg / cnt);
                            tmp[dstIdx + 2] = (byte)(sr / cnt);
                            tmp[dstIdx + 3] = (byte)(sa / cnt);
                        }
                    }
                    // Vertical
                    for (int x = area.Left; x < area.Right; x++)
                    {
                        for (int y = area.Top; y < area.Bottom; y++)
                        {
                            int y0 = Math.Max(area.Top, y - radius);
                            int y1 = Math.Min(area.Bottom - 1, y + radius);
                            int cnt = y1 - y0 + 1;
                            int sb = 0, sg = 0, sr = 0, sa = 0;
                            for (int k = y0; k <= y1; k++)
                            {
                                int idx = k * stride + x * 4;
                                sb += tmp[idx]; sg += tmp[idx + 1]; sr += tmp[idx + 2]; sa += tmp[idx + 3];
                            }
                            int dstIdx = y * stride + x * 4;
                            src[dstIdx] = (byte)(sb / cnt);
                            src[dstIdx + 1] = (byte)(sg / cnt);
                            src[dstIdx + 2] = (byte)(sr / cnt);
                            src[dstIdx + 3] = (byte)(sa / cnt);
                        }
                    }
                }

                Marshal.Copy(src, 0, data.Scan0, totalBytes);
            }
            finally
            {
                bmp.UnlockBits(data);
            }
        }
    }
}
