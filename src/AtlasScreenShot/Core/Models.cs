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
        Pen,
        Highlighter,
        Text,
        StepMarker
    }

    public enum PolicyEnforcementMode
    {
        Enforced = 0,
        SeedDefaults = 1
    }

    public class AppSettings
    {
        public string Language { get; set; } = "Auto";
        public string ThemeMode { get; set; } = "System";
        public string AccentColor { get; set; } = "#3B82F6";

        public bool StartWithWindows { get; set; } = true;
        public bool StartMinimizedInTray { get; set; } = true;
        public bool CloseToTray { get; set; } = true;

        public bool ReplacePrintScreen { get; set; } = true;
        public int? PreviousWindowsSnippingSetting { get; set; }

        public string PrimaryPrintHotkey { get; set; } = "PrintScreen";
        public string RegionHotkey { get; set; } = "Ctrl+Shift+S";
        public string CircularHotkey { get; set; } = "Ctrl+Shift+C";
        public string WindowHotkey { get; set; } = "Alt+PrintScreen";
        public string MonitorHotkey { get; set; } = "Ctrl+Alt+PrintScreen";
        public string FullScreenHotkey { get; set; } = "Ctrl+PrintScreen";
        public string DelayedCaptureHotkey { get; set; } = "Ctrl+Shift+D";
        public string OpenAppHotkey { get; set; } = "Ctrl+Shift+A";

        public string DefaultCaptureMode { get; set; } = "Region";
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
        public bool DisablePinToScreen { get; set; } = false;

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
                case "slate": return "#64748B";
            }
            if (!v.StartsWith("#")) v = "#" + v;
            if (v.Length == 7 && int.TryParse(v.Substring(1), NumberStyles.HexNumber, CultureInfo.InvariantCulture, out _))
                return v.ToUpperInvariant();
            return "#3B82F6";
        }

        public static string NormalizeImageFormat(string value)
        {
            if (string.Equals(value, "JPEG", StringComparison.OrdinalIgnoreCase) ||
                string.Equals(value, "JPG", StringComparison.OrdinalIgnoreCase)) return "JPEG";
            if (string.Equals(value, "BMP", StringComparison.OrdinalIgnoreCase)) return "BMP";
            return "PNG";
        }

        public static int ClampDelay(int seconds) => Math.Max(0, Math.Min(30, seconds));
        public static int ClampStepStart(int start) => Math.Max(1, Math.Min(999, start));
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
        public System.Windows.Media.Imaging.BitmapSource Preview { get; set; }

        public string DimensionsText => $"{Width} × {Height} px";
        public string TimestampText => CapturedAt.ToString("HH:mm:ss · dd/MM");
    }

    public class ActivePolicyEntry
    {
        public string Key { get; set; }
        public string Source { get; set; }
        public string Value { get; set; }
        public bool Enforced { get; set; }
    }
}
