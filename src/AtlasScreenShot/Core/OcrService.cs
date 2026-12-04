using System;
using System.Linq;
using System.Runtime.InteropServices.WindowsRuntime;
using System.Threading.Tasks;
using System.Windows.Media;
using System.Windows.Media.Imaging;

namespace Atlas.ScreenShot.Core
{
    /// <summary>
    /// Native in-process offline OCR using Windows 10/11 WinRT Windows.Media.Ocr (zero PowerShell, zero cloud).
    /// </summary>
    public static class OcrService
    {
        public static async Task<string> ExtractTextAsync(BitmapSource image)
        {
            if (image == null || image.PixelWidth <= 0 || image.PixelHeight <= 0)
                return string.Empty;

            try
            {
                var converted = image.Format == PixelFormats.Bgra32
                    ? image
                    : new FormatConvertedBitmap(image, PixelFormats.Bgra32, null, 0);

                int width = converted.PixelWidth;
                int height = converted.PixelHeight;
                int stride = width * 4;
                byte[] pixels = new byte[stride * height];
                converted.CopyPixels(pixels, stride, 0);

                return await Task.Run(async () =>
                {
                    using (var softwareBitmap = Windows.Graphics.Imaging.SoftwareBitmap.CreateCopyFromBuffer(
                        pixels.AsBuffer(),
                        Windows.Graphics.Imaging.BitmapPixelFormat.Bgra8,
                        width,
                        height,
                        Windows.Graphics.Imaging.BitmapAlphaMode.Premultiplied))
                    {
                        var engine = Windows.Media.Ocr.OcrEngine.TryCreateFromUserProfileLanguages();
                        if (engine == null)
                        {
                            var avail = Windows.Media.Ocr.OcrEngine.AvailableRecognizerLanguages;
                            if (avail != null && avail.Count > 0)
                                engine = Windows.Media.Ocr.OcrEngine.TryCreateFromLanguage(avail[0]);
                        }
                        if (engine == null) return string.Empty;

                        var result = await engine.RecognizeAsync(softwareBitmap).AsTask().ConfigureAwait(false);
                        if (result == null || result.Lines == null || result.Lines.Count == 0)
                            return string.Empty;

                        return string.Join(Environment.NewLine, result.Lines.Select(l => l.Text)).Trim();
                    }
                }).ConfigureAwait(false);
            }
            catch
            {
                return string.Empty;
            }
        }
    }
}
