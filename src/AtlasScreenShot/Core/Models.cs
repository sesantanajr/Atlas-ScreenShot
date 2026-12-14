using System;
using System.Collections.Generic;
using System.Globalization;
using System.Windows;

namespace Atlas.ScreenShot.Core
{
    public enum CaptureMode
    {
        Region,
        Circular,
        Window,
        Monitor,
        FullScreen,
        Freeform
    }

    public enum AnnotationTool
    {
        Select,
        SpotlightDim,
        Blur,
        Pixelate,
        Arrow,
        Rectangle,
        Ellipse,
        Line,
        Measure,
        Pen,
        Highlighter,
        Text,
        StepMarker
    }

    public enum PolicyEnforcementMode
    {
        Enforced = 0,
        SeedDefaults = 1,
        EnforcedLockedUi = 2
    }

    public enum CorporateProtectionProfile
    {
        Standard = 0,
        ManagedTray = 1,
        MaximumResilience = 2
    }

    public enum PostCaptureWorkflowMode
    {
        Annotate,
        QuickCopy,
        QuickSaveAndCopy,
        OpenStudio
    }

    public enum TrayClickActionMode
    {
        StartCapture,
        OpenHub,
        QuickOcr,
        RepeatLastRegion
    }

    public class AppSettings
    {
        public int ConfigSchemaVersion { get; set; } = 2;

        public string Language { get; set; } = "Auto";
        public string ThemeMode { get; set; } = "System";
        public string AccentColor { get; set; } = "#4F6BF6";

        public bool StartWithWindows { get; set; } = true;
        public bool StartMinimizedInTray { get; set; } = true;
        public bool CloseToTray { get; set; } = true;

        public bool ReplacePrintScreen { get; set; } = true;
        public int? PreviousWindowsSnippingSetting { get; set; }

        public string PrimaryPrintHotkey { get; set; } = "PrintScreen";
        public string RegionHotkey { get; set; } = "Ctrl+Shift+S";
        public string CircularHotkey { get; set; } = "Ctrl+Shift+C";
        public string FreeformHotkey { get; set; } = "Ctrl+Shift+L";
        public string RepeatLastRegionHotkey { get; set; } = "Ctrl+Shift+R";
        public string WindowHotkey { get; set; } = "Alt+PrintScreen";
        public string MonitorHotkey { get; set; } = "Ctrl+Alt+PrintScreen";
        public string FullScreenHotkey { get; set; } = "Ctrl+PrintScreen";
        public string DelayedCaptureHotkey { get; set; } = "Ctrl+Shift+D";
        public string QuickOcrHotkey { get; set; } = "Ctrl+Shift+O";
        public string ColorPickerHotkey { get; set; } = "Ctrl+Shift+P";
        public string OpenAppHotkey { get; set; } = "Ctrl+Shift+A";
        public bool AllowPrintScreenFallbacks { get; set; } = true;
        public bool ForcePrintScreenKey { get; set; } = false;
        public bool InterceptWinShiftS { get; set; } = false;
        public bool LockHotkeys { get; set; } = false;

        public string DefaultCaptureMode { get; set; } = "Region";
        public string PostCaptureWorkflow { get; set; } = "Annotate";
        public int DefaultDelaySeconds { get; set; } = 0;
        public bool IncludeCursor { get; set; } = false;

        public int DefaultStepStartNumber { get; set; } = 1;
        public double DimOpacity { get; set; } = 0.55;
        public int BlurStrength { get; set; } = 14;
        public string StrokeColor { get; set; } = "#EF4444";
        public double StrokeThickness { get; set; } = 3.0;

        public bool AutoCopyToClipboard { get; set; } = true;
        public bool AutoSaveCaptures { get; set; } = false;
        public string SaveFolder { get; set; } = @"%USERPROFILE%\Pictures\Atlas ScreenShot";
        public string FileNamePattern { get; set; } = "Atlas_{date}_{time}_{seq}";
        public string ImageFormat { get; set; } = "PNG";

        public bool ShowNotifications { get; set; } = true;
        public bool DisableOcr { get; set; } = false;
        public bool DisableQrScanner { get; set; } = false;
        public bool DisablePinToScreen { get; set; } = false;
        public bool DisableSaveToDisk { get; set; } = false;

        // v1.1.0: Presentation, Watermark, History & GitHub Auto-Update
        public bool BeautyFrameByDefault { get; set; } = false;
        public bool EnableWatermark { get; set; } = false;
        public string WatermarkTemplate { get; set; } = "{user} · {machine} · {date} {time}";
        public int MaxHistoryItems { get; set; } = 24;
        public int JpegQuality { get; set; } = 94;

        public bool EnableAutoUpdate { get; set; } = true;
        public string AutoUpdateMode { get; set; } = "AutoInstall";
        public int UpdateCheckIntervalHours { get; set; } = 24;
        public string UpdateChannel { get; set; } = "Stable";
        public string CustomUpdateUrl { get; set; } = string.Empty;
        public string LastUpdateCheckUtc { get; set; } = string.Empty;
        public string LastAttemptedAutoUpdateVersion { get; set; } = string.Empty;
        public string LastAttemptedAutoUpdateUtc { get; set; } = string.Empty;

        // v1.2.3: Corporate Persistence & Anti-Termination Policies
        public int ProtectionProfile { get; set; } = 0;
        public bool PreventUserExit { get; set; } = false;
        public bool EnableWatchdogGuardian { get; set; } = false;
        public bool ProtectProcessDacl { get; set; } = false;

        // v1.2.2: Studio Defaults & Enterprise Customization (ADMX/ADML Branding)
        public string DefaultStudioBackdrop { get; set; } = "None";
        public string CompanyName { get; set; } = string.Empty;
        public string CustomAppSubtitle { get; set; } = string.Empty;
        public string CustomLogoPath { get; set; } = string.Empty;
        public string CustomSupportLabel { get; set; } = string.Empty;
        public string CustomSupportUrl { get; set; } = string.Empty;
        public bool HideUpdateSettings { get; set; } = false;
        public bool HideAboutSection { get; set; } = false;

        // v1.2.3: Tray Non-Disappearance (Hidden Icons Guard) & Capture HUD Personalization
        public bool AlwaysShowTrayIcon { get; set; } = true;
        public string TrayClickAction { get; set; } = "StartCapture";
        public bool ShowMagnifierLoupe { get; set; } = true;
        public bool ShowCrosshairGuides { get; set; } = true;
        public bool PlayCaptureSound { get; set; } = false;

        public AppSettings Clone()
        {
            return (AppSettings)MemberwiseClone();
        }

        public CaptureMode GetCaptureModeEnum()
        {
            return ParseCaptureMode(DefaultCaptureMode);
        }

        public static CaptureMode ParseCaptureMode(string value)
        {
            if (string.IsNullOrWhiteSpace(value)) return CaptureMode.Region;
            if (Enum.TryParse<CaptureMode>(value.Trim(), true, out var parsed)) return parsed;
            return CaptureMode.Region;
        }

        public static string NormalizeThemeMode(string value)
        {
            if (string.Equals(value, "Dark", StringComparison.OrdinalIgnoreCase)) return "Dark";
            if (string.Equals(value, "Light", StringComparison.OrdinalIgnoreCase)) return "Light";
            return "System";
        }

        public static string NormalizeLanguage(string value)
        {
            if (string.IsNullOrWhiteSpace(value) || string.Equals(value, "Auto", StringComparison.OrdinalIgnoreCase))
                return "Auto";
            var v = value.Trim();
            if (v.StartsWith("pt", StringComparison.OrdinalIgnoreCase)) return "pt-BR";
            if (v.StartsWith("es", StringComparison.OrdinalIgnoreCase)) return "es-ES";
            if (v.StartsWith("en", StringComparison.OrdinalIgnoreCase)) return "en-US";
            return "Auto";
        }

        public static string NormalizeAccentColor(string value)
        {
            if (string.IsNullOrWhiteSpace(value)) return "#3B82F6";
            var v = value.Trim();
            switch (v.ToLowerInvariant())
            {
                case "atlasblue": case "blue": return "#3B82F6";
                case "jornadacyan": case "cyan": return "#06B6D4";
                case "titangold": case "gold": return "#D99B26";
                case "emerald": case "green": return "#10B981";
                case "violet": case "purple": return "#8B5CF6";
                case "crimson": case "red": return "#EF4444";
                case "rose": return "#F43F5E";
                case "indigo": return "#6366F1";
                case "coral": case "orange": return "#F97316";
                case "slate": return "#64748B";
            }
            // "##RRGGBB": an MSI property remembered from the registry comes back with its leading '#' doubled
            v = "#" + v.TrimStart('#');
            if (v.Length == 7 && int.TryParse(v.Substring(1), NumberStyles.HexNumber, CultureInfo.InvariantCulture, out _))
                return v.ToUpperInvariant();
            return "#3B82F6";
        }

        public static string NormalizeImageFormat(string value)
        {
            if (string.Equals(value, "JPEG", StringComparison.OrdinalIgnoreCase) ||
                string.Equals(value, "JPG", StringComparison.OrdinalIgnoreCase)) return "JPEG";
            if (string.Equals(value, "WEBP", StringComparison.OrdinalIgnoreCase)) return "WEBP";
            if (string.Equals(value, "BMP", StringComparison.OrdinalIgnoreCase)) return "BMP";
            return "PNG";
        }

        public static int ClampDelay(int seconds) => Math.Max(0, Math.Min(30, seconds));
        public static int ClampStepStart(int start) => Math.Max(1, Math.Min(999, start));
        public static int ClampUpdateInterval(int hours) => Math.Max(1, Math.Min(720, hours));
        public static int ClampHistoryLimit(int max) => Math.Max(0, Math.Min(100, max));
        public static int ClampImageQuality(int q) => Math.Max(50, Math.Min(100, q));
        public static int ClampProtectionProfile(int p) => Math.Max(0, Math.Min(2, p));
        public static double ClampStrokeThickness(double t) => Math.Max(1.0, Math.Min(12.0, Math.Round(t, 1)));
        public static int ClampBlurStrength(int b) => Math.Max(4, Math.Min(28, b));
        public static double ClampDimOpacityPct(int pct) => Math.Max(20, Math.Min(85, pct)) / 100.0;

        public static string NormalizeStrokeColor(string value)
        {
            if (string.IsNullOrWhiteSpace(value)) return "#EF4444";
            var v = value.Trim();
            if (v.Equals("White", StringComparison.OrdinalIgnoreCase)) return "#FFFFFF";
            if (v.Equals("Yellow", StringComparison.OrdinalIgnoreCase)) return "#FACC15";
            if (!v.StartsWith("#") && v.Length == 6 && int.TryParse(v, NumberStyles.HexNumber, CultureInfo.InvariantCulture, out _))
                return "#" + v.ToUpperInvariant();
            if (v.StartsWith("#") && v.Length == 7 && int.TryParse(v.Substring(1), NumberStyles.HexNumber, CultureInfo.InvariantCulture, out _))
                return v.ToUpperInvariant();
            return NormalizeAccentColor(v);
        }

        public static string NormalizeAutoUpdateMode(string value)
        {
            if (string.IsNullOrWhiteSpace(value)) return "AutoInstall";
            var v = value.Trim();
            if (v.Equals("AutoInstall", StringComparison.OrdinalIgnoreCase) || v.Equals("SilentInstall", StringComparison.OrdinalIgnoreCase)) return "AutoInstall";
            if (v.Equals("NotifyOnly", StringComparison.OrdinalIgnoreCase) || v.Equals("CheckAndNotify", StringComparison.OrdinalIgnoreCase)) return "NotifyOnly";
            if (v.Equals("ManualOnly", StringComparison.OrdinalIgnoreCase) || v.Equals("Manual", StringComparison.OrdinalIgnoreCase)) return "ManualOnly";
            if (v.Equals("Disabled", StringComparison.OrdinalIgnoreCase) || v.Equals("Off", StringComparison.OrdinalIgnoreCase)) return "Disabled";
            return "AutoInstall";
        }

        /// <summary>
        /// Only stable production releases exist since 1.2.6: a saved "Preview"/"Beta" value (or an old UpdateChannel
        /// policy) is read for compatibility and migrated to "Stable".
        /// </summary>
        public static string NormalizeUpdateChannel(string value) => "Stable";

        public static string NormalizePostCaptureWorkflow(string value)
        {
            if (string.IsNullOrWhiteSpace(value)) return "Annotate";
            var v = value.Trim();
            if (v.Equals("QuickCopy", StringComparison.OrdinalIgnoreCase) || v.Equals("InstantCopy", StringComparison.OrdinalIgnoreCase))
                return "QuickCopy";
            if (v.Equals("QuickSaveAndCopy", StringComparison.OrdinalIgnoreCase) || v.Equals("InstantSave", StringComparison.OrdinalIgnoreCase))
                return "QuickSaveAndCopy";
            if (v.Equals("OpenStudio", StringComparison.OrdinalIgnoreCase) || v.Equals("Studio", StringComparison.OrdinalIgnoreCase))
                return "OpenStudio";
            return "Annotate";
        }

        public static PostCaptureWorkflowMode ParsePostCaptureWorkflow(string value)
        {
            string norm = NormalizePostCaptureWorkflow(value);
            return Enum.TryParse<PostCaptureWorkflowMode>(norm, true, out var mode) ? mode : PostCaptureWorkflowMode.Annotate;
        }

        public static string NormalizeStudioBackdrop(string value)
        {
            if (string.IsNullOrWhiteSpace(value)) return "None";
            var v = value.Trim();
            foreach (var preset in new[] { "None", "Obsidian", "Aurora", "Oceanic", "Emerald", "Sunset", "Slate" })
            {
                if (v.Equals(preset, StringComparison.OrdinalIgnoreCase)) return preset;
            }
            return "None";
        }

        public static StudioBackdropPreset ParseStudioBackdrop(string value)
        {
            string norm = NormalizeStudioBackdrop(value);
            return Enum.TryParse<StudioBackdropPreset>(norm, true, out var preset) ? preset : StudioBackdropPreset.None;
        }

        public static string NormalizeTrayClickAction(string value)
        {
            if (string.IsNullOrWhiteSpace(value)) return "StartCapture";
            var v = value.Trim();
            if (v.Equals("OpenHub", StringComparison.OrdinalIgnoreCase) || v.Equals("OpenApp", StringComparison.OrdinalIgnoreCase))
                return "OpenHub";
            if (v.Equals("QuickOcr", StringComparison.OrdinalIgnoreCase) || v.Equals("Ocr", StringComparison.OrdinalIgnoreCase))
                return "QuickOcr";
            if (v.Equals("RepeatLastRegion", StringComparison.OrdinalIgnoreCase) || v.Equals("LastRegion", StringComparison.OrdinalIgnoreCase))
                return "RepeatLastRegion";
            return "StartCapture";
        }

        public static TrayClickActionMode ParseTrayClickAction(string value)
        {
            string norm = NormalizeTrayClickAction(value);
            return Enum.TryParse<TrayClickActionMode>(norm, true, out var mode) ? mode : TrayClickActionMode.StartCapture;
        }

        public static string NormalizeSafeSupportUrl(string value)
        {
            if (string.IsNullOrWhiteSpace(value)) return string.Empty;
            var trimmed = value.Trim();
            if (Uri.TryCreate(trimmed, UriKind.Absolute, out var uri))
            {
                if (uri.Scheme.Equals("https", StringComparison.OrdinalIgnoreCase) ||
                    uri.Scheme.Equals("http", StringComparison.OrdinalIgnoreCase) ||
                    uri.Scheme.Equals("mailto", StringComparison.OrdinalIgnoreCase))
                {
                    return uri.AbsoluteUri;
                }
            }
            return string.Empty;
        }

        public static string ExpandWatermark(string template, DateTime? timestamp = null, string companyOverride = null)
        {
            var raw = string.IsNullOrWhiteSpace(template) ? "{user} · {machine} · {date} {time}" : template;
            var dt = timestamp ?? DateTime.Now;
            string company = companyOverride ?? ConfigStore.Effective?.CompanyName ?? string.Empty;
            company = company.Trim();

            string expanded = raw.Replace("{company}", company)
                                 .Replace("{user}", Environment.UserName ?? "user")
                                 .Replace("{machine}", Environment.MachineName ?? "PC")
                                 .Replace("{date}", dt.ToString("yyyy-MM-dd", CultureInfo.InvariantCulture))
                                 .Replace("{time}", dt.ToString("HH:mm", CultureInfo.InvariantCulture));

            while (expanded.Contains(" ·  · "))
                expanded = expanded.Replace(" ·  · ", " · ");
            expanded = expanded.Trim();
            if (expanded.StartsWith("·")) expanded = expanded.TrimStart('·', ' ');
            if (expanded.EndsWith("·")) expanded = expanded.TrimEnd('·', ' ');
            return expanded;
        }
    }

    public class AnnotationItem
    {
        public Guid Id { get; set; } = Guid.NewGuid();
        public AnnotationTool Tool { get; set; }
        public Point Start { get; set; }
        public Point End { get; set; }
        public List<Point> Points { get; set; } = new List<Point>();
        public string ColorHex { get; set; } = "#EF4444";
        public double Thickness { get; set; } = 3.0;
        public double Opacity { get; set; } = 1.0;
        public bool Filled { get; set; } = false;
        public string Text { get; set; } = string.Empty;
        public double FontSize { get; set; } = 18.0;
        public int StepNumber { get; set; } = 1;
        public int BlurStrength { get; set; } = 14;
        public bool IsSpotlight { get; set; } = true;

        public Rect GetBounds()
        {
            if (Tool == AnnotationTool.Pen || Tool == AnnotationTool.Highlighter)
            {
                if (Points == null || Points.Count == 0)
                    return new Rect(Start, End);
                double minX = double.MaxValue, minY = double.MaxValue;
                double maxX = double.MinValue, maxY = double.MinValue;
                foreach (var p in Points)
                {
                    if (p.X < minX) minX = p.X;
                    if (p.Y < minY) minY = p.Y;
                    if (p.X > maxX) maxX = p.X;
                    if (p.Y > maxY) maxY = p.Y;
                }
                return new Rect(new Point(minX, minY), new Point(maxX, maxY));
            }
            if (Tool == AnnotationTool.StepMarker)
            {
                double r = Math.Max(16, 14 + Thickness * 1.5);
                var badgeRect = new Rect(Start.X - r, Start.Y - r, r * 2, r * 2);
                if ((End - Start).Length > r + 4)
                    badgeRect.Union(End);
                return badgeRect;
            }
            if (Tool == AnnotationTool.Text)
            {
                double w = Math.Max(80, (Text?.Length ?? 4) * (FontSize * 0.62) + 22);
                double h = Math.Max(30, FontSize * 1.7 + 12);
                return new Rect(Start.X, Start.Y, w, h);
            }
            return new Rect(Start, End);
        }

        public void Offset(double dx, double dy)
        {
            Start = new Point(Start.X + dx, Start.Y + dy);
            End = new Point(End.X + dx, End.Y + dy);
            if (Points != null)
            {
                for (int i = 0; i < Points.Count; i++)
                    Points[i] = new Point(Points[i].X + dx, Points[i].Y + dy);
            }
        }

        public AnnotationItem Clone()
        {
            var copy = (AnnotationItem)MemberwiseClone();
            copy.Points = Points != null ? new List<Point>(Points) : new List<Point>();
            return copy;
        }
    }

    public class CaptureHistoryItem
    {
        public string Id { get; set; } = Guid.NewGuid().ToString("N");
        public DateTime CapturedAt { get; set; } = DateTime.Now;
        public string Mode { get; set; } = "Region";
        public int Width { get; set; }
        public int Height { get; set; }
        public string FilePath { get; set; }

        /// <summary>Small copy shown in the history list.</summary>
        public System.Windows.Media.Imaging.BitmapSource Preview { get; set; }

        public string DimensionsText => $"{Width} × {Height} px";
        public string TimestampText => CapturedAt.ToString("HH:mm:ss · dd/MM");

        // The full image stays in memory as PNG (a 4K capture drops from ~33 MB to a few MB): 24 raw captures used to
        // hold gigabytes for as long as the app ran in the tray.
        private readonly object _imageSync = new object();
        private System.Windows.Media.Imaging.BitmapSource _fullImage;
        private byte[] _compressedImage;
        private System.Windows.Media.PixelFormat _fullFormat;

        internal const int PreviewMaxWidth = 560;
        internal const int PreviewMaxHeight = 240;

        /// <summary>Task that compresses the full image (completed when there is nothing to compress).</summary>
        internal System.Threading.Tasks.Task CompressionTask { get; private set; } = System.Threading.Tasks.Task.CompletedTask;

        /// <summary>Keeps <paramref name="bitmap"/> for edit, copy, pin, OCR and drag, and makes the list preview.</summary>
        public void SetFullImage(System.Windows.Media.Imaging.BitmapSource bitmap)
        {
            if (bitmap == null) return;
            if (!bitmap.IsFrozen && bitmap.CanFreeze) bitmap.Freeze();
            lock (_imageSync)
            {
                _fullImage = bitmap;
                _compressedImage = null;
                _fullFormat = bitmap.Format;
            }
            Preview = CreatePreview(bitmap);
            // Only a frozen bitmap may be read on another thread; otherwise the full image simply stays as it is
            if (bitmap.IsFrozen)
                CompressionTask = System.Threading.Tasks.Task.Run(() => Compress(bitmap));
        }

        /// <summary>The capture at full resolution: as captured until it is compressed, then decoded on demand.</summary>
        public System.Windows.Media.Imaging.BitmapSource GetFullImage()
        {
            byte[] data;
            System.Windows.Media.PixelFormat format;
            lock (_imageSync)
            {
                if (_fullImage != null) return _fullImage;
                data = _compressedImage;
                format = _fullFormat;
            }
            if (data == null) return Preview;
            try
            {
                using (var ms = new System.IO.MemoryStream(data, writable: false))
                {
                    var decoder = new System.Windows.Media.Imaging.PngBitmapDecoder(ms,
                        System.Windows.Media.Imaging.BitmapCreateOptions.PreservePixelFormat,
                        System.Windows.Media.Imaging.BitmapCacheOption.OnLoad);
                    System.Windows.Media.Imaging.BitmapSource frame = decoder.Frames[0];
                    if (frame.Format != format)
                        frame = new System.Windows.Media.Imaging.FormatConvertedBitmap(frame, format, null, 0);
                    // A WriteableBitmap holds its own pixels, in the format the capture had
                    var copy = new System.Windows.Media.Imaging.WriteableBitmap(frame);
                    copy.Freeze();
                    return copy;
                }
            }
            catch
            {
                return Preview;
            }
        }

        private void Compress(System.Windows.Media.Imaging.BitmapSource bitmap)
        {
            try
            {
                var encoder = new System.Windows.Media.Imaging.PngBitmapEncoder();
                encoder.Frames.Add(System.Windows.Media.Imaging.BitmapFrame.Create(bitmap));
                byte[] data;
                using (var ms = new System.IO.MemoryStream())
                {
                    encoder.Save(ms);
                    data = ms.ToArray();
                }
                lock (_imageSync)
                {
                    // Replaced meanwhile by SetFullImage: keep the newer image
                    if (!ReferenceEquals(_fullImage, bitmap)) return;
                    _compressedImage = data;
                    _fullImage = null;
                }
            }
            catch
            {
                // Out of memory or an encoder failure: the full image stays uncompressed, as before
            }
        }

        private static System.Windows.Media.Imaging.BitmapSource CreatePreview(System.Windows.Media.Imaging.BitmapSource bitmap)
        {
            try
            {
                double scale = Math.Min(1.0, Math.Min((double)PreviewMaxWidth / Math.Max(1, bitmap.PixelWidth), (double)PreviewMaxHeight / Math.Max(1, bitmap.PixelHeight)));
                if (scale >= 1.0) return bitmap;
                var scaled = new System.Windows.Media.Imaging.TransformedBitmap(bitmap, new System.Windows.Media.ScaleTransform(scale, scale));
                // Copy the pixels: the transformed view alone would keep the full-size source alive
                var preview = new System.Windows.Media.Imaging.WriteableBitmap(scaled);
                preview.Freeze();
                return preview;
            }
            catch
            {
                return bitmap;
            }
        }
    }

    public class ActivePolicyEntry
    {
        public string Key { get; set; }
        public string Source { get; set; }
        public string Value { get; set; }
        public bool Enforced { get; set; }
    }
}
