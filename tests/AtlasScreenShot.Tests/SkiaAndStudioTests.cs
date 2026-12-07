using System.Collections.Generic;
using System.IO;
using System.Windows;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using Atlas.ScreenShot.Core;
using SkiaSharp;
using Xunit;

namespace Atlas.ScreenShot.Tests
{
    public class SkiaAndStudioTests
    {
        private static BitmapSource CreateSampleBitmap(int w = 160, int h = 100)
        {
            int stride = w * 4;
            byte[] pixels = new byte[stride * h];
            for (int y = 0; y < h; y++)
            {
                for (int x = 0; x < w; x++)
                {
                    int idx = y * stride + x * 4;
                    pixels[idx + 0] = (byte)(x % 256);
                    pixels[idx + 1] = (byte)(y % 256);
                    pixels[idx + 2] = 180;
                    pixels[idx + 3] = 255;
                }
            }
            var bs = BitmapSource.Create(w, h, 96, 96, PixelFormats.Pbgra32, null, pixels, stride);
            bs.Freeze();
            return bs;
        }

        [Fact]
        public void SkiaGaussianBlurAndStudioCanvas_RenderExpectedDimensions()
        {
            var src = CreateSampleBitmap(140, 90);
            using (var skBmp = SkiaImageEngine.ToSKBitmap(src))
            {
                SkiaImageEngine.ApplyGaussianBlur(skBmp, new SKRectI(10, 10, 80, 60), 8f);
                SkiaImageEngine.ApplyMosaicPixelate(skBmp, new SKRectI(80, 20, 130, 80), 8);
                var back = SkiaImageEngine.ToBitmapSource(skBmp);
                Assert.Equal(140, back.PixelWidth);
                Assert.Equal(90, back.PixelHeight);
            }

            var framed = SkiaImageEngine.RenderStudioCanvas(src, new StudioFrameOptions
            {
                Backdrop = StudioBackdropPreset.Aurora,
                Padding = 40,
                CornerRadius = 14f,
                ShowWindowHeader = true
            });

            Assert.Equal(140 + 80, framed.PixelWidth);
            Assert.Equal(90 + 80 + 34, framed.PixelHeight);
        }

        [Fact]
        public void SkiaWebpEncoder_WritesValidWebpFile()
        {
            var src = CreateSampleBitmap(80, 60);
            string tempWebp = Path.Combine(Path.GetTempPath(), $"atlas-test-{System.Guid.NewGuid():N}.webp");
            try
            {
                Assert.Equal("WEBP", AppSettings.NormalizeImageFormat("webp"));
                string saved = ScreenCaptureService.SaveBitmap(src, tempWebp, "WEBP");
                Assert.True(File.Exists(saved));
                byte[] header = File.ReadAllBytes(saved);
                Assert.True(header.Length > 16);
                // RIFF....WEBP magic header
                Assert.Equal((byte)'R', header[0]);
                Assert.Equal((byte)'I', header[1]);
                Assert.Equal((byte)'F', header[2]);
                Assert.Equal((byte)'F', header[3]);
                Assert.Equal((byte)'W', header[8]);
                Assert.Equal((byte)'E', header[9]);
                Assert.Equal((byte)'B', header[10]);
                Assert.Equal((byte)'P', header[11]);
            }
            finally
            {
                try { if (File.Exists(tempWebp)) File.Delete(tempWebp); } catch { }
            }
        }

        [Fact]
        public void MeasureToolAndQrDecoder_ExecuteCleanly()
        {
            var src = CreateSampleBitmap(200, 120);
            var annotations = new List<AnnotationItem>
            {
                new AnnotationItem { Tool = AnnotationTool.Measure, Start = new Point(20, 40), End = new Point(180, 40), ColorHex = "#38BDF8", Thickness = 3 },
                new AnnotationItem { Tool = AnnotationTool.Blur, Start = new Point(20, 60), End = new Point(100, 100), BlurStrength = 10 }
            };

            var rendered = AnnotationRenderer.RenderFinalBitmap(src, annotations, CaptureMode.Region, 0.5, null, addPresentationFrame: false);
            Assert.Equal(200, rendered.PixelWidth);
            Assert.Equal(120, rendered.PixelHeight);

            var qrCodes = QrCodeService.DecodeAll(src);
            Assert.NotNull(qrCodes);
            Assert.Empty(qrCodes);
        }

        [Fact]
        public void HighDpiPhysicalExportScaling_ScalesCoordinatesThicknessFontAndPolylinePoints()
        {
            var logicalItem = new AnnotationItem
            {
                Tool = AnnotationTool.Pen,
                Start = new Point(20, 30),
                End = new Point(100, 90),
                Thickness = 4.0,
                FontSize = 16.0,
                BlurStrength = 12,
                ColorHex = "#4F6BF6",
                Points = new List<Point> { new Point(20, 30), new Point(60, 60), new Point(100, 90) }
            };

            // Simulate 150% Windows DPI (1.5x physical pixels per WPF DIP)
            var physical = Atlas.ScreenShot.Controls.AnnotationCanvas.ScaleItemForPhysicalExport(logicalItem, 1.5, 1.5);

            Assert.Equal(30.0, physical.Start.X, 3);
            Assert.Equal(45.0, physical.Start.Y, 3);
            Assert.Equal(150.0, physical.End.X, 3);
            Assert.Equal(135.0, physical.End.Y, 3);
            Assert.Equal(6.0, physical.Thickness, 3);
            Assert.Equal(24.0, physical.FontSize, 3);
            Assert.Equal(18, physical.BlurStrength);
            Assert.Equal(3, physical.Points.Count);
            Assert.Equal(90.0, physical.Points[1].X, 3);
            Assert.Equal(90.0, physical.Points[1].Y, 3);

            // Original logical item must remain unmutated
            Assert.Equal(20.0, logicalItem.Start.X, 3);
            Assert.Equal(4.0, logicalItem.Thickness, 3);
        }
    }
}
