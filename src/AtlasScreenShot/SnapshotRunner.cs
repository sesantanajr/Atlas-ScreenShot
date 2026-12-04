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

namespace Atlas.ScreenShot
{
    /// <summary>
    /// Deterministic headless/CI screenshot generator (--snapshot <outputDir>) sized cleanly within the
    /// 1024x768 Windows runner screen so every screenshot renders edge-to-edge with zero Win32 clipping.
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
                ThemeManager.Apply("Dark", "#4F6BF6");
                RenderMainWindowSection("home", 1020, 730, Path.Combine(outputDir, "dashboard-dark.png"));

                // 2. Settings - Updates & Intune Governance (Dark)
                RenderMainWindowSection("updates", 1020, 730, Path.Combine(outputDir, "updates-intune.png"));

                // 3. Settings - Hotkeys & PrintScreen (Dark)
                RenderMainWindowSection("hotkeys", 1020, 730, Path.Combine(outputDir, "settings-hotkeys.png"));

                // 4. Settings - Capture & Timer (Dark)
                RenderMainWindowSection("capture", 1020, 730, Path.Combine(outputDir, "settings-capture.png"));

                // 5. Setup / Installer Completion Wizard (Dark)
                RenderSetupWizardDemo(Path.Combine(outputDir, "installer-wizard.png"));

                // 6. Dashboard Light (pt-BR)
                ThemeManager.Apply("Light", "#3354E8");
                RenderMainWindowSection("home", 1020, 730, Path.Combine(outputDir, "dashboard-light.png"));

                // 7. Pre-Selection Capture HUD + Circular Optical Loupe Demo (capture-hud.png)
                ThemeManager.Apply("Dark", "#4F6BF6");
                RenderCaptureHudDemo(Path.Combine(outputDir, "capture-hud.png"));

                // 8. Live Capture & Annotation Overlay Demo (Esmaecer, Skia Blur, Measure, Arrow, Rect, Circle, Steps 3-4-5)
                RenderCaptureOverlayDemo(Path.Combine(outputDir, "capture-editor.png"));

                // Quick smoke render for ES and EN to verify zero binding/resource issues in all 3 languages
                Loc.SetLanguage("es-ES");
                RenderMainWindowSection("updates", 1020, 730, Path.Combine(outputDir, "updates-es.png"));
                Loc.SetLanguage("en-US");
                RenderMainWindowSection("updates", 1020, 730, Path.Combine(outputDir, "updates-en.png"));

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
                MinWidth = 900,
                MinHeight = 600,
                WindowStyle = WindowStyle.None,
                ResizeMode = ResizeMode.NoResize,
                Left = 0,
                Top = 0,
                ShowInTaskbar = false,
                ShowActivated = false
            };
            win.NavigateToSection(section);
            win.Show();
            win.UpdateLayout();
            var content = win.Content as FrameworkElement ?? (FrameworkElement)win;
            content.Width = width;
            content.Height = height;
            content.Measure(new Size(width, height));
            content.Arrange(new Rect(0, 0, width, height));
            content.UpdateLayout();
            SaveVisualToPng(content, width, height, filePath);
            win.Close();
        }

        private static void RenderSetupWizardDemo(string filePath)
        {
            int w = 620, h = 490;
            var wizard = new SetupWindow
            {
                Width = w,
                Height = h,
                Left = 0,
                Top = 0,
                ShowInTaskbar = false,
                ShowActivated = false
            };
            wizard.ConfigureDemoComplete();
            wizard.Show();
            wizard.UpdateLayout();
            var content = wizard.Content as FrameworkElement ?? (FrameworkElement)wizard;
            content.Width = w;
            content.Height = h;
            content.Measure(new Size(w, h));
            content.Arrange(new Rect(0, 0, w, h));
            content.UpdateLayout();
            SaveVisualToPng(content, w, h, filePath);
            wizard.Close();
        }

        private static void RenderCaptureHudDemo(string filePath)
        {
            int w = 1020, h = 680;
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
                    VirtualHeight = h,
                    Monitors = new List<NativeMethods.MonitorDescriptor>
                    {
                        new NativeMethods.MonitorDescriptor
                        {
                            Index = 1,
                            IsPrimary = true,
                            PhysicalBounds = new NativeMethods.RECT { Left = 0, Top = 0, Right = w, Bottom = h },
                            WorkBounds = new NativeMethods.RECT { Left = 0, Top = 0, Right = w, Bottom = h },
                            DpiX = 96,
                            DpiY = 96
                        }
                    }
                };

                var overlay = new CaptureOverlayWindow(screenData, CaptureMode.Region, 1, isDemoSnapshot: true)
                {
                    Width = w,
                    Height = h,
                    Left = 0,
                    Top = 0,
                    ShowInTaskbar = false,
                    ShowActivated = false
                };

                overlay.ConfigureDemoPreSelectionHud(new Point(774, 398), new Rect(248, 178, 694, 302));
                overlay.Show();
                overlay.UpdateLayout();
                var root = overlay.Content as FrameworkElement ?? (FrameworkElement)overlay;
                root.Width = w;
                root.Height = h;
                root.Measure(new Size(w, h));
                root.Arrange(new Rect(0, 0, w, h));
                root.UpdateLayout();
                SaveVisualToPng(root, w, h, filePath);
                overlay.Close();
            }
        }

        private static void RenderCaptureOverlayDemo(string filePath)
        {
            int w = 1020, h = 680;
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
                    VirtualHeight = h,
                    Monitors = new List<NativeMethods.MonitorDescriptor>
                    {
                        new NativeMethods.MonitorDescriptor
                        {
                            Index = 1,
                            IsPrimary = true,
                            PhysicalBounds = new NativeMethods.RECT { Left = 0, Top = 0, Right = w, Bottom = h },
                            WorkBounds = new NativeMethods.RECT { Left = 0, Top = 0, Right = w, Bottom = h },
                            DpiX = 96,
                            DpiY = 96
                        }
                    }
                };

                var overlay = new CaptureOverlayWindow(screenData, CaptureMode.Region, 3, isDemoSnapshot: true)
                {
                    Width = w,
                    Height = h,
                    Left = 0,
                    Top = 0,
                    ShowInTaskbar = false,
                    ShowActivated = false
                };

                var selRect = new Rect(44, 42, 932, 488);
                var demoItems = new List<AnnotationItem>
                {
                    // Esmaecer / Spotlight focusing on MSI + ADMX + Compliance cards
                    new AnnotationItem { Tool = AnnotationTool.SpotlightDim, Start = new Point(194, 128), End = new Point(910, 444), IsSpotlight = true },
                    // Blur sensitive Tenant ID value inside top header bar
                    new AnnotationItem { Tool = AnnotationTool.Blur, Start = new Point(628, 12), End = new Point(908, 38), BlurStrength = 10 },
                    // Highlight rectangle around MSI package row
                    new AnnotationItem { Tool = AnnotationTool.Rectangle, Start = new Point(206, 138), End = new Point(896, 224), ColorHex = "#38BDF8", Thickness = 3.5 },
                    // Arrow pointing to ADMX active policies
                    new AnnotationItem { Tool = AnnotationTool.Arrow, Start = new Point(536, 404), End = new Point(428, 316), ColorHex = "#EF4444", Thickness = 4.0 },
                    // Circular callout highlight around 99.4% compliance ring
                    new AnnotationItem { Tool = AnnotationTool.Ellipse, Start = new Point(718, 304), End = new Point(824, 410), ColorHex = "#10B981", Thickness = 3.5 },
                    // Pixel ruler measurement demo
                    new AnnotationItem { Tool = AnnotationTool.Measure, Start = new Point(206, 238), End = new Point(632, 238), ColorHex = "#38BDF8", Thickness = 2.5 },
                    // Sequential step markers starting at custom number 3 -> 3, 4, 5!
                    new AnnotationItem { Tool = AnnotationTool.StepMarker, Start = new Point(188, 180), End = new Point(188, 180), ColorHex = "#F43F5E", Thickness = 3.5, StepNumber = 3 },
                    new AnnotationItem { Tool = AnnotationTool.StepMarker, Start = new Point(564, 406), End = new Point(564, 406), ColorHex = "#FB923C", Thickness = 3.5, StepNumber = 4 },
                    new AnnotationItem { Tool = AnnotationTool.StepMarker, Start = new Point(844, 314), End = new Point(844, 314), ColorHex = "#10B981", Thickness = 3.5, StepNumber = 5 },
                    new AnnotationItem { Tool = AnnotationTool.Text, Start = new Point(224, 394), ColorHex = "#4F46E5", FontSize = 14, Text = "SkiaSharp + OCR" }
                };

                overlay.ConfigureDemoSnapshot(selRect, demoItems, displayNextStep: 6);
                overlay.Show();
                overlay.UpdateLayout();
                var root = overlay.Content as FrameworkElement ?? (FrameworkElement)overlay;
                root.Width = w;
                root.Height = h;
                root.Measure(new Size(w, h));
                root.Arrange(new Rect(0, 0, w, h));
                root.UpdateLayout();
                SaveVisualToPng(root, w, h, filePath);
                overlay.Close();
            }
        }

        private static BitmapSource BuildSyntheticIntuneDesktop(int w, int h)
        {
            var dv = new DrawingVisual();
            using (var dc = dv.RenderOpen())
            {
                dc.DrawRectangle(new LinearGradientBrush(Color.FromRgb(12, 22, 46), Color.FromRgb(22, 48, 92), 45), null, new Rect(0, 0, w, h));

                // Simulated modern SaaS Workspace window (clean product showcase)
                var winRect = new Rect(44, 42, 932, 540);
                dc.DrawRoundedRectangle(new SolidColorBrush(Color.FromRgb(248, 250, 252)), new Pen(new SolidColorBrush(Color.FromRgb(203, 213, 225)), 1), winRect, 12, 12);

                // Top header bar
                dc.DrawRoundedRectangle(new SolidColorBrush(Color.FromRgb(15, 23, 42)), null, new Rect(44, 42, 932, 48), 12, 12);
                DrawDemoText(dc, "Atlas Cloud Studio  ·  Projetos > Arquitetura > Release 1.2.1", 68, 57, 14, Colors.White, FontWeights.SemiBold);
                DrawDemoText(dc, "API Token: sk_live_8a365f40_xxxx_4e2b_j365", 614, 59, 12.5, Color.FromRgb(148, 163, 184), FontWeights.Normal);

                // Left nav rail
                dc.DrawRectangle(new SolidColorBrush(Color.FromRgb(241, 245, 249)), null, new Rect(44, 90, 178, 492));
                string[] navs = { "Visão Geral", "Painéis", "Capturas", "Releases", "Políticas ADMX", "Segurança", "Relatórios" };
                for (int i = 0; i < navs.Length; i++)
                {
                    if (i == 3) dc.DrawRoundedRectangle(new SolidColorBrush(Color.FromRgb(219, 234, 254)), null, new Rect(54, 112 + i * 38, 158, 32), 7, 7);
                    DrawDemoText(dc, navs[i], 68, 119 + i * 38, 13, i == 3 ? Color.FromRgb(29, 78, 216) : Color.FromRgb(51, 65, 85), i == 3 ? FontWeights.SemiBold : FontWeights.Normal);
                }

                // Content area cards
                DrawDemoText(dc, "Atlas ScreenShot 1.2.1 — Suíte Studio Self-Contained .NET 8", 248, 110, 18, Color.FromRgb(15, 23, 42), FontWeights.Bold);
                DrawDemoText(dc, "Captura de precisão multi-monitor, motor SkiaSharp, OCR nativo e leitor QR offline", 248, 138, 12.5, Color.FromRgb(100, 116, 139), FontWeights.Normal);

                // Package Row Card
                dc.DrawRoundedRectangle(Brushes.White, new Pen(new SolidColorBrush(Color.FromRgb(226, 232, 240)), 1), new Rect(248, 178, 694, 88), 10, 10);
                DrawDemoText(dc, "Pacote: Atlas-ScreenShot-1.2.1-x64.msi  (Self-Contained .NET 8 · SkiaSharp · WinRT OCR)", 268, 194, 14, Color.FromRgb(15, 23, 42), FontWeights.SemiBold);
                DrawDemoText(dc, "SHA-256 verificado · Exportação PNG / WebP / JPEG · 6 Fundos Studio Gradientes", 268, 224, 12, Color.FromRgb(71, 85, 105), FontWeights.Normal);

                // Highlights Card + Performance ring
                dc.DrawRoundedRectangle(Brushes.White, new Pen(new SolidColorBrush(Color.FromRgb(226, 232, 240)), 1), new Rect(248, 286, 434, 194), 10, 10);
                DrawDemoText(dc, "Recursos Integrados — 100% Independentes", 268, 302, 14, Color.FromRgb(15, 23, 42), FontWeights.SemiBold);
                DrawDemoText(dc, "• HUD Obsidian-Glass + Lupa Óptica Circular (132×132)\n• Desfoque Gaussiano SkiaSharp + Régua em pixels (px)\n• OCR Nativo WinRT (< 60 ms) + QR Code Offline\n• Atualização automática GitHub com validação SHA-256\n• 28 Políticas ADMX/ADML + Proteção Watchdog", 268, 332, 12.5, Color.FromRgb(51, 65, 85), FontWeights.Normal);

                dc.DrawRoundedRectangle(Brushes.White, new Pen(new SolidColorBrush(Color.FromRgb(226, 232, 240)), 1), new Rect(698, 286, 244, 194), 10, 10);
                DrawDemoText(dc, "Qualidade Visual", 720, 302, 14, Color.FromRgb(15, 23, 42), FontWeights.SemiBold);
                dc.DrawEllipse(new SolidColorBrush(Color.FromRgb(220, 252, 231)), new Pen(new SolidColorBrush(Color.FromRgb(22, 163, 74)), 9), new Point(816, 398), 42, 42);
                DrawDemoText(dc, "99.4%", 788, 386, 18, Color.FromRgb(21, 128, 61), FontWeights.Bold);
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
