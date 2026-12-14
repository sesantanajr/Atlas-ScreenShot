using System;
using System.IO;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using SkiaSharp;

namespace Atlas.ScreenShot.Core
{
    public enum StudioBackdropPreset
    {
        None,
        Obsidian,
        Aurora,
        Oceanic,
        Emerald,
        Sunset,
        Slate
    }

    public sealed class StudioFrameOptions
    {
        public StudioBackdropPreset Backdrop { get; set; } = StudioBackdropPreset.Aurora;
        public int Padding { get; set; } = 44;
        public float CornerRadius { get; set; } = 14f;
        public bool ShowWindowHeader { get; set; } = false;
    }

    /// <summary>
    /// Native SkiaSharp (libSkiaSharp x64) 2D rendering engine providing hardware-quality Gaussian blur,
    /// Studio gradient presentation frames with realistic shadows, and WebP/PNG/JPEG/BMP encoding.
    /// </summary>
    public static class SkiaImageEngine
    {
        public static SKBitmap ToSKBitmap(BitmapSource source)
        {
            if (source == null) return null;
            var converted = source.Format == PixelFormats.Pbgra32
                ? source
                : new FormatConvertedBitmap(source, PixelFormats.Pbgra32, null, 0);

            int width = converted.PixelWidth;
            int height = converted.PixelHeight;
            int stride = width * 4;
            var info = new SKImageInfo(width, height, SKColorType.Bgra8888, SKAlphaType.Premul);
            var skBmp = new SKBitmap(info);
            byte[] pixels = new byte[stride * height];
            converted.CopyPixels(pixels, stride, 0);
            Marshal.Copy(pixels, 0, skBmp.GetPixels(), pixels.Length);
            return skBmp;
        }

        public static BitmapSource ToBitmapSource(SKBitmap skBmp)
        {
            if (skBmp == null) return null;
            int width = skBmp.Width;
            int height = skBmp.Height;
            int stride = width * 4;
            byte[] pixels = new byte[stride * height];
            Marshal.Copy(skBmp.GetPixels(), pixels, 0, pixels.Length);
            var bs = BitmapSource.Create(width, height, 96, 96, PixelFormats.Pbgra32, null, pixels, stride);
            bs.Freeze();
            return bs;
        }

        /// <summary>Applies smooth Skia Gaussian blur directly over a region with subtle rounded edges.</summary>
        public static void ApplyGaussianBlur(SKBitmap target, SKRectI region, float sigma)
        {
            if (target == null || region.Width < 2 || region.Height < 2) return;
            sigma = Math.Max(2f, Math.Min(36f, sigma));

            var clamped = SKRectI.Intersect(new SKRectI(0, 0, target.Width, target.Height), region);
            if (clamped.Width < 2 || clamped.Height < 2) return;

            using (var snapshot = SKImage.FromBitmap(target))
            using (var canvas = new SKCanvas(target))
            using (var blur = SKImageFilter.CreateBlur(sigma, sigma, SKShaderTileMode.Clamp))
            using (var paint = new SKPaint
            {
                IsAntialias = true,
                ImageFilter = blur
            })
            {
                canvas.Save();
                var rect = new SKRect(clamped.Left, clamped.Top, clamped.Right, clamped.Bottom);
                using (var clip = new SKRoundRect(rect, 6f, 6f))
                    canvas.ClipRoundRect(clip, SKClipOperation.Intersect, true);
                canvas.DrawImage(snapshot, 0, 0, paint);
                canvas.Restore();
            }
        }

        /// <summary>Applies clean Skia mosaic pixelation over a region.</summary>
        public static void ApplyMosaicPixelate(SKBitmap target, SKRectI region, int blockSize)
        {
            if (target == null || region.Width < 2 || region.Height < 2) return;
            blockSize = Math.Max(4, Math.Min(48, blockSize));

            var clamped = SKRectI.Intersect(new SKRectI(0, 0, target.Width, target.Height), region);
            if (clamped.Width < 2 || clamped.Height < 2) return;

            int smallW = Math.Max(1, clamped.Width / blockSize);
            int smallH = Math.Max(1, clamped.Height / blockSize);

            using (var subset = new SKBitmap(clamped.Width, clamped.Height, SKColorType.Bgra8888, SKAlphaType.Premul))
            {
                if (!target.ExtractSubset(subset, clamped)) return;
                using (var tiny = subset.Resize(new SKImageInfo(smallW, smallH, SKColorType.Bgra8888, SKAlphaType.Premul), SKFilterQuality.Low))
                using (var canvas = new SKCanvas(target))
                using (var paint = new SKPaint { FilterQuality = SKFilterQuality.None, IsAntialias = false })
                {
                    if (tiny == null) return;
                    canvas.Save();
                    var rect = new SKRect(clamped.Left, clamped.Top, clamped.Right, clamped.Bottom);
                    canvas.ClipRoundRect(new SKRoundRect(rect, 6f, 6f), SKClipOperation.Intersect, true);
                    canvas.DrawBitmap(tiny, rect, paint);
                    canvas.Restore();
                }
            }
        }

        /// <summary>
        /// Wraps a screenshot in a CleanShot-X-style Studio canvas with curated multi-stop gradient backdrop,
        /// customizable padding, rounded corners, realistic Skia drop shadow, and optional titlebar header dots.
        /// </summary>
        public static BitmapSource RenderStudioCanvas(BitmapSource inner, StudioFrameOptions options)
        {
            if (inner == null) return null;
            options = options ?? new StudioFrameOptions();
            if (options.Backdrop == StudioBackdropPreset.None && !options.ShowWindowHeader && options.Padding <= 0)
                return inner;

            int pad = options.Backdrop == StudioBackdropPreset.None ? 0 : Math.Max(0, Math.Min(120, options.Padding));
            int headerH = options.ShowWindowHeader ? 34 : 0;
            float radius = Math.Max(0f, Math.Min(28f, options.CornerRadius));

            int cardW = inner.PixelWidth;
            int cardH = inner.PixelHeight + headerH;
            int outW = cardW + pad * 2;
            int outH = cardH + pad * 2;

            using (var skInner = ToSKBitmap(inner))
            using (var surface = SKSurface.Create(new SKImageInfo(outW, outH, SKColorType.Bgra8888, SKAlphaType.Premul)))
            {
                var canvas = surface.Canvas;
                canvas.Clear(SKColors.Transparent);

                // 1. Curated multi-stop gradient studio backdrop
                if (options.Backdrop != StudioBackdropPreset.None)
                {
                    var colors = GetPresetColors(options.Backdrop);
                    using (var bgPaint = new SKPaint
                    {
                        IsAntialias = true,
                        Shader = SKShader.CreateLinearGradient(
                            new SKPoint(0, 0),
                            new SKPoint(outW, outH),
                            colors,
                            null,
                            SKShaderTileMode.Clamp)
                    })
                    {
                        canvas.DrawRect(0, 0, outW, outH, bgPaint);
                    }

                    // Soft radial ambient glow highlight
                    using (var glowPaint = new SKPaint
                    {
                        IsAntialias = true,
                        Shader = SKShader.CreateRadialGradient(
                            new SKPoint(outW * 0.25f, outH * 0.18f),
                            Math.Max(outW, outH) * 0.65f,
                            new[] { new SKColor(255, 255, 255, 28), SKColors.Transparent },
                            null,
                            SKShaderTileMode.Clamp)
                    })
                    {
                        canvas.DrawRect(0, 0, outW, outH, glowPaint);
                    }
                }

                var cardRect = new SKRect(pad, pad, pad + cardW, pad + cardH);
                var cardRRect = new SKRoundRect(cardRect, radius, radius);

                // 2. Realistic multi-layer drop shadow
                if (pad >= 8)
                {
                    using (var shadow = SKImageFilter.CreateDropShadowOnly(0, 14, 24, 24, new SKColor(0, 0, 0, 135)))
                    using (var shadowPaint = new SKPaint
                    {
                        IsAntialias = true,
                        Color = new SKColor(8, 10, 18, 220),
                        ImageFilter = shadow
                    })
                    {
                        canvas.DrawRoundRect(cardRRect, shadowPaint);
                    }
                }

                // 3. Clipped screenshot card + optional studio window header bar
                canvas.Save();
                canvas.ClipRoundRect(cardRRect, SKClipOperation.Intersect, true);

                if (headerH > 0)
                {
                    var headerRect = new SKRect(pad, pad, pad + cardW, pad + headerH);
                    using (var hPaint = new SKPaint { Color = new SKColor(22, 25, 34, 255), IsAntialias = true })
                        canvas.DrawRect(headerRect, hPaint);

                    float cy = pad + headerH / 2f;
                    DrawDot(canvas, pad + 18, cy, 5.5f, new SKColor(255, 95, 86));
                    DrawDot(canvas, pad + 36, cy, 5.5f, new SKColor(255, 189, 46));
                    DrawDot(canvas, pad + 54, cy, 5.5f, new SKColor(39, 201, 63));

                    using (var sepPaint = new SKPaint { Color = new SKColor(255, 255, 255, 22), StrokeWidth = 1 })
                        canvas.DrawLine(pad, pad + headerH - 0.5f, pad + cardW, pad + headerH - 0.5f, sepPaint);
                }

                using (var imgPaint = new SKPaint { IsAntialias = true, FilterQuality = SKFilterQuality.High })
                    canvas.DrawBitmap(skInner, new SKRect(pad, pad + headerH, pad + cardW, pad + cardH), imgPaint);

                canvas.Restore();

                // 4. Crisp specular inner hairline border
                using (var borderPaint = new SKPaint
                {
                    IsAntialias = true,
                    Style = SKPaintStyle.Stroke,
                    StrokeWidth = 1.25f,
                    Color = new SKColor(255, 255, 255, 72)
                })
                {
                    canvas.DrawRoundRect(cardRRect, borderPaint);
                }

                using (var img = surface.Snapshot())
                using (var outBmp = SKBitmap.FromImage(img))
                    return ToBitmapSource(outBmp);
            }
        }

        private static void DrawDot(SKCanvas canvas, float cx, float cy, float r, SKColor color)
        {
            using (var p = new SKPaint { Color = color, IsAntialias = true })
                canvas.DrawCircle(cx, cy, r, p);
        }

        public static SKColor[] GetPresetColors(StudioBackdropPreset preset)
        {
            switch (preset)
            {
                case StudioBackdropPreset.Obsidian:
                    return new[] { new SKColor(15, 18, 28), new SKColor(28, 33, 52), new SKColor(10, 12, 18) };
                case StudioBackdropPreset.Oceanic:
                    return new[] { new SKColor(15, 23, 42), new SKColor(29, 78, 216), new SKColor(14, 165, 233) };
                case StudioBackdropPreset.Emerald:
                    return new[] { new SKColor(6, 78, 59), new SKColor(5, 150, 105), new SKColor(20, 184, 166) };
                case StudioBackdropPreset.Sunset:
                    return new[] { new SKColor(124, 45, 18), new SKColor(234, 88, 12), new SKColor(244, 63, 94) };
                case StudioBackdropPreset.Slate:
                    return new[] { new SKColor(226, 232, 240), new SKColor(203, 213, 225), new SKColor(241, 245, 249) };
                case StudioBackdropPreset.Aurora:
                default:
                    return new[] { new SKColor(79, 70, 229), new SKColor(124, 58, 237), new SKColor(6, 182, 212) };
            }
        }

        /// <summary>Encodes and saves a BitmapSource using SkiaSharp (supports WebP, PNG, JPEG).</summary>
        public static bool EncodeToFile(BitmapSource image, string path, string format, int quality = 94)
        {
            if (image == null || string.IsNullOrWhiteSpace(path)) return false;
            SKEncodedImageFormat skFmt;
            if (string.Equals(format, "WEBP", StringComparison.OrdinalIgnoreCase))
                skFmt = SKEncodedImageFormat.Webp;
            else if (string.Equals(format, "JPEG", StringComparison.OrdinalIgnoreCase) || string.Equals(format, "JPG", StringComparison.OrdinalIgnoreCase))
                skFmt = SKEncodedImageFormat.Jpeg;
            else
                skFmt = SKEncodedImageFormat.Png;

            using (var skBmp = ToSKBitmap(image))
            using (var skImg = SKImage.FromBitmap(skBmp))
            using (var data = skImg.Encode(skFmt, Math.Max(50, Math.Min(100, quality))))
            {
                if (data == null) return false;
                using (var fs = new FileStream(path, FileMode.Create, FileAccess.Write))
                    data.SaveTo(fs);
                return true;
            }
        }
    }
}
