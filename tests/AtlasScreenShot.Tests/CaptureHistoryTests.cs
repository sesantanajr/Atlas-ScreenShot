using System.Threading.Tasks;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using Atlas.ScreenShot.Core;
using Xunit;

namespace Atlas.ScreenShot.Tests
{
    public class CaptureHistoryTests
    {
        private static BitmapSource CreateOpaqueBitmap(int w, int h)
        {
            int stride = w * 4;
            byte[] pixels = new byte[stride * h];
            for (int y = 0; y < h; y++)
            {
                for (int x = 0; x < w; x++)
                {
                    int i = y * stride + x * 4;
                    pixels[i] = (byte)(x % 251);
                    pixels[i + 1] = (byte)(y % 241);
                    pixels[i + 2] = (byte)((x + y) % 239);
                    pixels[i + 3] = 255;
                }
            }
            var bs = BitmapSource.Create(w, h, 96, 96, PixelFormats.Pbgra32, null, pixels, stride);
            bs.Freeze();
            return bs;
        }

        private static byte[] Pixels(BitmapSource bs)
        {
            int stride = bs.PixelWidth * 4;
            var buffer = new byte[stride * bs.PixelHeight];
            bs.CopyPixels(buffer, stride, 0);
            return buffer;
        }

        [Fact]
        public async Task HistoryItem_KeepsSmallPreviewAndLosslessFullImage()
        {
            var original = CreateOpaqueBitmap(1600, 900);
            var item = new CaptureHistoryItem { Width = original.PixelWidth, Height = original.PixelHeight };

            item.SetFullImage(original);
            // +1: the scaled size may round up by a pixel
            Assert.True(item.Preview.PixelWidth <= CaptureHistoryItem.PreviewMaxWidth + 1);
            Assert.True(item.Preview.PixelHeight <= CaptureHistoryItem.PreviewMaxHeight + 1);

            await item.CompressionTask;
            var full = item.GetFullImage();

            Assert.NotSame(original, full); // decoded from the compressed copy, not the bitmap kept alive
            Assert.Equal(original.PixelWidth, full.PixelWidth);
            Assert.Equal(original.PixelHeight, full.PixelHeight);
            Assert.Equal(original.Format, full.Format);
            Assert.True(full.IsFrozen);
            Assert.Equal(Pixels(original), Pixels(full));
        }

        [Fact]
        public void HistoryItem_SmallCaptureIsItsOwnPreview()
        {
            var small = CreateOpaqueBitmap(120, 80);
            var item = new CaptureHistoryItem();
            item.SetFullImage(small);
            Assert.Same(small, item.Preview);
        }
    }
}
