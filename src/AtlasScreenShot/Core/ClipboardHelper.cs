using System;
using System.IO;
using System.Threading;
using System.Windows;
using System.Windows.Media.Imaging;

namespace Atlas.ScreenShot.Core
{
    /// <summary>
    /// Resilient Windows clipboard &amp; path security helper.
    /// Retries transient CLIPBRD_E_CANT_OPEN locks caused by RDP, Teams, DLP agents, or Win+V Clipboard History,
    /// and sanitizes local file paths against remote SMB/UNC NTLM credential-leak vectors.
    /// </summary>
    public static class ClipboardHelper
    {
        private const long MaxSafeLogoBytes = 5L * 1024L * 1024L;

        public static bool TrySetText(string text)
        {
            if (string.IsNullOrEmpty(text)) return false;
            for (int attempt = 0; attempt < 5; attempt++)
            {
                try
                {
                    Clipboard.SetDataObject(text, true);
                    return true;
                }
                catch
                {
                    Thread.Sleep(25);
                }
            }
            return false;
        }

        public static bool TrySetImage(BitmapSource image)
        {
            if (image == null) return false;
            byte[] pngBytes = null;
            try
            {
                using (var ms = new MemoryStream())
                {
                    var enc = new PngBitmapEncoder();
                    enc.Frames.Add(BitmapFrame.Create(image));
                    enc.Save(ms);
                    pngBytes = ms.ToArray();
                }
            }
            catch { }

            for (int attempt = 0; attempt < 5; attempt++)
            {
                try
                {
                    var data = new DataObject();
                    data.SetImage(image);
                    if (pngBytes != null)
                        data.SetData("PNG", new MemoryStream(pngBytes), false);
                    Clipboard.SetDataObject(data, true);
                    return true;
                }
                catch
                {
                    Thread.Sleep(25);
                }
            }

            try { Clipboard.SetImage(image); return true; }
            catch { return false; }
        }

        /// <summary>
        /// Expands environment variables and verifies the path points to a local drive file (&lt;= 5 MB),
        /// rejecting UNC network shares (\\server\share) to prevent involuntary SMB Net-NTLMv2 authentication leaks.
        /// </summary>
        public static string NormalizeSafeLocalImagePath(string rawPath, bool requireExists = true)
        {
            if (string.IsNullOrWhiteSpace(rawPath)) return string.Empty;
            try
            {
                string trimmed = rawPath.Trim().Trim('"');
                if (trimmed.StartsWith(@"\\", StringComparison.OrdinalIgnoreCase) ||
                    trimmed.StartsWith("//", StringComparison.OrdinalIgnoreCase) ||
                    trimmed.StartsWith("file:", StringComparison.OrdinalIgnoreCase) ||
                    trimmed.StartsWith("http:", StringComparison.OrdinalIgnoreCase) ||
                    trimmed.StartsWith("https:", StringComparison.OrdinalIgnoreCase))
                {
                    return string.Empty;
                }

                string expanded = Environment.ExpandEnvironmentVariables(trimmed);
                if (expanded.StartsWith(@"\\", StringComparison.OrdinalIgnoreCase) ||
                    expanded.StartsWith("//", StringComparison.OrdinalIgnoreCase))
                {
                    return string.Empty;
                }

                string full = Path.GetFullPath(expanded);
                if (full.StartsWith(@"\\", StringComparison.OrdinalIgnoreCase))
                    return string.Empty;

                if (!requireExists)
                    return full;

                var info = new FileInfo(full);
                if (!info.Exists || info.Length <= 0 || info.Length > MaxSafeLogoBytes)
                    return string.Empty;

                return full;
            }
            catch
            {
                return string.Empty;
            }
        }
    }
}
