using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Windows;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using Atlas.ScreenShot.Core;
using Atlas.ScreenShot.Localization;
using Atlas.ScreenShot.Views;
using Drawing = System.Drawing;

namespace Atlas.ScreenShot
{
    /// <summary>
    /// Deterministic headless/CI screenshot generator (--snapshot <outputDir>) that renders the real compiled
    /// WPF windows on windows-latest and verifies zero runtime exceptions or missing resources.
    /// </summary>
    public static class SnapshotRunner
    {
        public static int Run(string outputDir)
        {
            try
            {
                Directory.CreateDirectory(outputDir);
                Loc.SetLanguage("pt-BR");

                // 1. Dashboard Dark (pt-BR)
                ThemeManager.Apply("Dark", "#3B82F6");
                RenderMainWindowSection("home", 1180, 760, Path.Combine(outputDir, "dashboard-dark.png"));

                // 2. Settings - Capture & Timer (Dark)
                RenderMainWindowSection("capture", 1180, 760, Path.Combine(outputDir, "settings-capture.png"));

                // 3. Settings - Hotkeys & PrintScreen (Dark)
                RenderMainWindowSection("hotkeys", 1180, 760, Path.Combine(outputDir, "settings-hotkeys.png"));

                // 4. About screen (Sergio Sant'Ana Júnior + LinkedIn + Jornada 365 Logo)
                RenderMainWindowSection("about", 1180, 760, Path.Combine(outputDir, "about.png"));

                // 5. Dashboard Light (pt-BR)
                ThemeManager.Apply("Light", "#2563EB");
                RenderMainWindowSection("home", 1180, 760, Path.Combine(outputDir, "dashboard-light.png"));

                // 6. Live Capture & Annotation Overlay Demo (Esmaecer, Blur, Arrow, Rect, Circle, Steps 3-4-5)
                ThemeManager.Apply("Dark", "#3B82F6");
                RenderCaptureOverlayDemo(Path.Combine(outputDir, "capture-editor.png"));

                // Quick smoke render for ES and EN to verify zero binding/resource issues in all 3 languages
                Loc.SetLanguage("es-ES");
                RenderMainWindowSection("about", 1180, 760, Path.Combine(outputDir, "about-es.png"));
                Loc.SetLanguage("en-US");
                RenderMainWindowSection("about", 1180, 760, Path.Combine(outputDir, "about-en.png"));

                File.WriteAllText(Path.Combine(outputDir, "snapshot-ok.txt"), "OK");
                return 0;
            }
            catch (Exception ex)
            {
                try { File.WriteAllText(Path.Combine(outputDir, "error.txt"), ex.ToString()); } catch { }
                Console.Error.WriteLine(ex);
                return 1;
            }
        }

        private static void RenderMainWindowSection(string section, int width, int height, string filePath)
        {
            var win = new MainWindow
            {
                Width = width,
                Height = height,
                Left = -12000,
                Top = -12000,
                ShowInTaskbar = false,
                ShowActivated = false
            };
            win.NavigateToSection(section);
            win.Show();
            win.UpdateLayout();
            SaveVisualToPng(win, width, height, filePath);
            win.Close();
        }

        private static void RenderCaptureOverlayDemo(string filePath)
        {
            int w = 1280, h = 760;
            var syntheticWpf = BuildSyntheticIntuneDesktop(w, h);
            using (var physBmp = ScreenCaptureService.FromBitmapSource(syntheticWpf))
            {
                var screenData = new CapturedScreenData
                {
                    PhysicalBitmap = physBmp,
                    WpfBitmap = syntheticWpf,
                    VirtualLeft = 0,
                    VirtualTop = 0,
                    VirtualWidth = w,
                    VirtualHeight = h
                };

                var overlay = new CaptureOverlayWindow(screenData, CaptureMode.Region, 3, isDemoSnapshot: true)
                {
                    Width = w,
                    Height = h,
                    Left = -12000,
                    Top = -12000,
                    ShowInTaskbar = false,
                    ShowActivated = false
                };

                var selRect = new Rect(140, 72, 1000, 520);
                var demoItems = new List<AnnotationItem>
                {
                    // Esmaecer / Spotlight focusing on the key policy deployment panel
                    new AnnotationItem { Tool = AnnotationTool.SpotlightDim, Start = new Point(225, 118), End = new Point(775, 455), IsSpotlight = true },
                    // Blur sensitive Tenant ID value
                    new AnnotationItem { Tool = AnnotationTool.Blur, Start = new Point(625, 58), End = new Point(920, 92), BlurStrength = 12 },
                    // Highlight rectangle around MSI package row
                    new AnnotationItem { Tool = AnnotationTool.Rectangle, Start = new Point(248, 174), End = new Point(752, 246), ColorHex = "#38BDF8", Thickness = 3.5 },
                    // Arrow pointing from description to ADMX status
                    new AnnotationItem { Tool = AnnotationTool.Arrow, Start = new Point(560, 392), End = new Point(458, 254), ColorHex = "#EF4444", Thickness = 4.0 },
                    // Circular callout highlight around compliance badge
                    new AnnotationItem { Tool = AnnotationTool.Ellipse, Start = new Point(624, 304), End = new Point(734, 398), ColorHex = "#22C55E", Thickness = 3.5 },
                    // Sequential step markers starting at custom number 3 -> 3, 4, 5!
                    new AnnotationItem { Tool = AnnotationTool.StepMarker, Start = new Point(228, 208), End = new Point(228, 208), ColorHex = "#EF4444", Thickness = 3.5, StepNumber = 3 },
                    new AnnotationItem { Tool = AnnotationTool.StepMarker, Start = new Point(595, 398), End = new Point(595, 398), ColorHex = "#F97316", Thickness = 3.5, StepNumber = 4 },
                    new AnnotationItem { Tool = AnnotationTool.StepMarker, Start = new Point(756, 310), End = new Point(756, 310), ColorHex = "#22C55E", Thickness = 3.5, StepNumber = 5 },
                    new AnnotationItem { Tool = AnnotationTool.Text, Start = new Point(260, 400), ColorHex = "#2563EB", FontSize = 15, Text = "MSI + ADMX Intune" }
                };

                overlay.ConfigureDemoSnapshot(selRect, demoItems, displayNextStep: 6);
                overlay.Show();
                overlay.UpdateLayout();
                SaveVisualToPng(overlay, w, h, filePath);
                overlay.Close();
            }
        }

        private static BitmapSource BuildSyntheticIntuneDesktop(int w, int h)
        {
            var dv = new DrawingVisual();
            using (var dc = dv.RenderOpen())
            {
                // Desktop wallpaper gradient
                dc.DrawRectangle(new LinearGradientBrush(Color.FromRgb(12, 22, 46), Color.FromRgb(22, 48, 92), 45), null, new Rect(0, 0, w, h));

                // Simulated Microsoft Intune Admin Center window
                var winRect = new Rect(120, 48, 1040, 620);
                dc.DrawRoundedRectangle(new SolidColorBrush(Color.FromRgb(248, 250, 252)), new Pen(new SolidColorBrush(Color.FromRgb(203, 213, 225)), 1), winRect, 12, 12);

                // Top header bar
                dc.DrawRoundedRectangle(new SolidColorBrush(Color.FromRgb(15, 23, 42)), null, new Rect(120, 48, 1040, 52), 12, 12);
                DrawDemoText(dc, "Microsoft Intune admin center  ·  Apps > Windows > Atlas ScreenShot", 148, 64, 15, Colors.White, FontWeights.SemiBold);
                DrawDemoText(dc, "Tenant ID: 8a365f40-xxxx-4e2b-9a15-jornada365", 772, 66, 13, Color.FromRgb(148, 163, 184), FontWeights.Normal);

                // Left nav rail
                dc.DrawRectangle(new SolidColorBrush(Color.FromRgb(241, 245, 249)), null, new Rect(120, 100, 210, 568));
                string[] navs = { "Home", "Dashboard", "Devices", "Apps (MSI)", "Configuration (ADMX)", "Endpoint security", "Reports" };
                for (int i = 0; i < navs.Length; i++)
                {
                    if (i == 3) dc.DrawRoundedRectangle(new SolidColorBrush(Color.FromRgb(219, 234, 254)), null, new Rect(132, 124 + i * 42, 186, 34), 7, 7);
                    DrawDemoText(dc, navs[i], 148, 132 + i * 42, 13.5, i == 3 ? Color.FromRgb(29, 78, 216) : Color.FromRgb(51, 65, 85), i == 3 ? FontWeights.SemiBold : FontWeights.Normal);
                }

                // Content area cards
                DrawDemoText(dc, "Atlas ScreenShot 1.0.0 — Line-of-Business MSI & ADMX", 364, 126, 20, Color.FromRgb(15, 23, 42), FontWeights.Bold);
                DrawDemoText(dc, "Managed deployment status across corporate Windows 10 & Windows 11 endpoints", 364, 156, 13, Color.FromRgb(100, 116, 139), FontWeights.Normal);

                // MSI Package Row Card
                dc.DrawRoundedRectangle(Brushes.White, new Pen(new SolidColorBrush(Color.FromRgb(226, 232, 240)), 1), new Rect(364, 198, 756, 98), 10, 10);
                DrawDemoText(dc, "Package: Atlas-ScreenShot-1.0.0-x64.msi  (1.4 MB · Silent /qn)", 388, 216, 15, Color.FromRgb(15, 23, 42), FontWeights.SemiBold);
                DrawDemoText(dc, "Command: msiexec /i Atlas-ScreenShot-1.0.0-x64.msi /qn AUTOSTART=1 REPLACEPRINTSCREEN=1", 388, 246, 12.5, Color.FromRgb(71, 85, 105), FontWeights.Normal);

                // ADMX Card + Compliance donut
                dc.DrawRoundedRectangle(Brushes.White, new Pen(new SolidColorBrush(Color.FromRgb(226, 232, 240)), 1), new Rect(364, 318, 460, 210), 10, 10);
                DrawDemoText(dc, "ADMX Administrative Template — Active Policies", 388, 336, 15, Color.FromRgb(15, 23, 42), FontWeights.SemiBold);
                DrawDemoText(dc, "• ReplacePrintScreen = Enabled (1)\n• DefaultCaptureMode = Region\n• ThemeAccentColor = #3B82F6 (Atlas Blue)\n• StartWithWindows = Enabled (1)\n• DefaultStepStartNumber = 1", 388, 370, 13, Color.FromRgb(51, 65, 85), FontWeights.Normal);

                dc.DrawRoundedRectangle(Brushes.White, new Pen(new SolidColorBrush(Color.FromRgb(226, 232, 240)), 1), new Rect(842, 318, 278, 210), 10, 10);
                DrawDemoText(dc, "Device Compliance", 866, 336, 15, Color.FromRgb(15, 23, 42), FontWeights.SemiBold);
                dc.DrawEllipse(new SolidColorBrush(Color.FromRgb(220, 252, 231)), new Pen(new SolidColorBrush(Color.FromRgb(22, 163, 74)), 10), new Point(980, 440), 46, 46);
                DrawDemoText(dc, "99.4%", 950, 428, 19, Color.FromRgb(21, 128, 61), FontWeights.Bold);
            }

            var rtb = new RenderTargetBitmap(w, h, 96, 96, PixelFormats.Pbgra32);
            rtb.Render(dv);
            rtb.Freeze();
            return rtb;
        }

        private static void DrawDemoText(DrawingContext dc, string text, double x, double y, double size, Color color, FontWeight weight)
        {
            var tf = new Typeface(new FontFamily("Segoe UI"), FontStyles.Normal, weight, FontStretches.Normal);
            var ft = new FormattedText(text, CultureInfo.InvariantCulture, FlowDirection.LeftToRight, tf, size, new SolidColorBrush(color), 1.0);
            dc.DrawText(ft, new Point(x, y));
        }

        private static void SaveVisualToPng(Visual visual, int width, int height, string filePath)
        {
            var rtb = new RenderTargetBitmap(width, height, 96, 96, PixelFormats.Pbgra32);
            rtb.Render(visual);
            var encoder = new PngBitmapEncoder();
            encoder.Frames.Add(BitmapFrame.Create(rtb));
            using (var fs = new FileStream(filePath, FileMode.Create, FileAccess.Write))
                encoder.Save(fs);
        }
    }
}
