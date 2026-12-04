using System;
using System.Collections.Generic;
using System.Linq;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using ZXing;
using ZXing.Common;

namespace Atlas.ScreenShot.Core
{
    /// <summary>
    /// High-speed offline QR Code and 1D/2D Barcode decoder powered by ZXing.Net directly on in-memory BGRA32 pixels.
    /// </summary>
    public static class QrCodeService
    {
        public static List<string> DecodeAll(BitmapSource image)
        {
            var results = new List<string>();
            if (image == null || image.PixelWidth < 8 || image.PixelHeight < 8)
                return results;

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

                var luminance = new RGBLuminanceSource(pixels, width, height, RGBLuminanceSource.BitmapFormat.BGRA32);
                var reader = new BarcodeReaderGeneric
                {
                    AutoRotate = true,
                    Options = new DecodingOptions
                    {
                        TryHarder = true,
                        TryInverted = true
                    }
                };

                var multi = reader.DecodeMultiple(luminance);
                if (multi != null && multi.Length > 0)
                {
                    foreach (var r in multi)
                    {
                        if (!string.IsNullOrWhiteSpace(r?.Text) && !results.Contains(r.Text))
                            results.Add(r.Text);
                    }
                }
                else
                {
                    var single = reader.Decode(luminance);
                    if (!string.IsNullOrWhiteSpace(single?.Text))
                        results.Add(single.Text);
                }
            }
            catch { }

            return results.Distinct(StringComparer.Ordinal).ToList();
        }
    }
}
