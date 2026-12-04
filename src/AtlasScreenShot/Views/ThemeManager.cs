using System;
using System.Windows;
using System.Windows.Interop;
using System.Windows.Media;
using Atlas.ScreenShot.Core;
using Microsoft.Win32;

namespace Atlas.ScreenShot.Views
{
    public static class ThemeManager
    {
        public static bool IsDark { get; private set; }
        public static string CurrentAccentHex { get; private set; } = "#3B82F6";

        private static bool _listening;
        private static string _overrideTheme;
        private static string _overrideAccent;

        public static event Action ThemeChanged;

        public static void Initialize(string overrideTheme = null, string overrideAccent = null)
        {
            _overrideTheme = string.IsNullOrWhiteSpace(overrideTheme) ? null : AppSettings.NormalizeThemeMode(overrideTheme);
            _overrideAccent = string.IsNullOrWhiteSpace(overrideAccent) ? null : AppSettings.NormalizeAccentColor(overrideAccent);
            Apply();

            if (_listening) return;
            _listening = true;
            SystemEvents.UserPreferenceChanged += (s, e) =>
            {
                if (e.Category != UserPreferenceCategory.General) return;
                Application.Current?.Dispatcher.BeginInvoke(new Action(() =>
                {
                    if ((_overrideTheme ?? ConfigStore.Effective.ThemeMode) == "System")
                        Apply();
                }));
            };
        }

        public static bool SystemPrefersDark()
        {
            try
            {
                using (var key = Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"))
                    return key?.GetValue("AppsUseLightTheme") is int v && v == 0;
            }
            catch
            {
                return true;
            }
        }

        public static void Apply(string overrideTheme = null, string overrideAccent = null)
        {
            if (!string.IsNullOrWhiteSpace(overrideTheme))
                _overrideTheme = AppSettings.NormalizeThemeMode(overrideTheme);
            if (!string.IsNullOrWhiteSpace(overrideAccent))
                _overrideAccent = AppSettings.NormalizeAccentColor(overrideAccent);

            var app = Application.Current;
            if (app == null) return;

            var eff = ConfigStore.Effective;
            string mode = _overrideTheme ?? eff.ThemeMode;
            bool dark = mode == "Dark" || (mode == "System" && SystemPrefersDark());
            string accentHex = _overrideAccent ?? eff.AccentColor;
            accentHex = AppSettings.NormalizeAccentColor(accentHex);

            var merged = app.Resources.MergedDictionaries;
            string themeUri = dark
                ? "pack://application:,,,/AtlasScreenShot;component/Themes/Dark.xaml"
                : "pack://application:,,,/AtlasScreenShot;component/Themes/Light.xaml";

            var iconsDict = new ResourceDictionary { Source = new Uri("pack://application:,,,/AtlasScreenShot;component/Themes/Icons.xaml") };
            var themeDict = new ResourceDictionary { Source = new Uri(themeUri) };
            ApplyDynamicAccent(themeDict, accentHex, dark);

            var stylesDict = new ResourceDictionary { Source = new Uri("pack://application:,,,/AtlasScreenShot;component/Styles.xaml") };

            merged.Clear();
            merged.Add(iconsDict);
            merged.Add(themeDict);
            merged.Add(stylesDict);

            IsDark = dark;
            CurrentAccentHex = accentHex;

            foreach (Window w in app.Windows)
                ApplyWindowFrame(w);

            ThemeChanged?.Invoke();
        }

        private static void ApplyDynamicAccent(ResourceDictionary dict, string hex, bool dark)
        {
            var baseCol = AnnotationRenderer.ParseColor(hex, Color.FromRgb(59, 130, 246));
            var lighter = ShiftColor(baseCol, dark ? 0.18 : 0.10);
            var darker = ShiftColor(baseCol, -0.18);
            var soft = dark
                ? Color.FromArgb(255, (byte)(baseCol.R * 0.22 + 12), (byte)(baseCol.G * 0.22 + 16), (byte)(baseCol.B * 0.22 + 28))
                : Color.FromArgb(255, (byte)(baseCol.R * 0.14 + 219), (byte)(baseCol.G * 0.14 + 219), (byte)(baseCol.B * 0.14 + 219));

            dict["Brand"] = new SolidColorBrush(baseCol);
            dict["BrandHover"] = new SolidColorBrush(lighter);
            dict["BrandPressed"] = new SolidColorBrush(darker);
            dict["BrandSoft"] = new SolidColorBrush(soft);
            dict["BrandText"] = new SolidColorBrush(dark ? ShiftColor(baseCol, 0.35) : darker);

            var primary = new LinearGradientBrush(lighter, darker, new Point(0, 0), new Point(0, 1));
            dict["PrimaryBrush"] = primary;
        }

        private static Color ShiftColor(Color c, double delta)
        {
            byte Shift(byte ch)
            {
                double v = delta >= 0 ? ch + (255 - ch) * delta : ch * (1.0 + delta);
                return (byte)Math.Max(0, Math.Min(255, Math.Round(v)));
            }
            return Color.FromRgb(Shift(c.R), Shift(c.G), Shift(c.B));
        }

        public static void ApplyWindowFrame(Window window)
        {
            if (window == null) return;
            try
            {
                var hwnd = new WindowInteropHelper(window).Handle;
                if (hwnd == IntPtr.Zero) return;
                int darkVal = IsDark ? 1 : 0;
                NativeMethods.DwmSetWindowAttribute(hwnd, NativeMethods.DWMWA_USE_IMMERSIVE_DARK_MODE, ref darkVal, sizeof(int));
                int round = NativeMethods.DWM_CORNER_ROUND;
                NativeMethods.DwmSetWindowAttribute(hwnd, NativeMethods.DWMWA_WINDOW_CORNER_PREFERENCE, ref round, sizeof(int));
            }
            catch { }
        }
    }
}
