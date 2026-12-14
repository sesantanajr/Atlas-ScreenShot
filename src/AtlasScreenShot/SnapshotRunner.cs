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
    /// 1024x768 Windows runner screen so all 10 real WPF screenshots render edge-to-edge with zero Win32 clipping.
    /// </summary>
    public static class SnapshotRunner
    {
        public static int Run(string outputDir)
        {
            try
            {
                Directory.CreateDirectory(outputDir);
                Loc.SetLanguage("pt-BR");

                // Seed 3 crisp demo recent captures so the Minimalist Hub shelf showcases Drag-and-Drop previews cleanly
                SeedDemoRecentCaptures();

                // 1. Minimalist Command Hub — Dark (pt-BR)
                ThemeManager.Apply("Dark", "#4F6BF6");
                RenderMainWindowSection("home", 960, 620, Path.Combine(outputDir, "dashboard-dark.png"));

                // 2. Settings — Unified Preferences & Studio (Dark)
                RenderMainWindowSection("capture", 960, 620, Path.Combine(outputDir, "settings-capture.png"));

                // 3. Settings — Hotkeys, PrintScreen Hybrid Engine & Notebook Profiles (Dark)
                RenderMainWindowSection("hotkeys", 960, 620, Path.Combine(outputDir, "settings-hotkeys.png"));

                // 4. Governance — Updates SHA-256 & Security Persistence (Dark)
                RenderMainWindowSection("updates", 960, 620, Path.Combine(outputDir, "updates-intune.png"));

                // 5. Enterprise Branding & ADMX Governance Showcase (corporate-branding.png)
                RenderCorporateBrandingDemo(Path.Combine(outputDir, "corporate-branding.png"));

                // 6. Setup / Installer Completion Wizard (Dark)
                RenderSetupWizardDemo(Path.Combine(outputDir, "installer-wizard.png"));

                // 7. Minimalist Command Hub — Light (pt-BR)
                ThemeManager.Apply("Light", "#3354E8");
                RenderMainWindowSection("home", 960, 620, Path.Combine(outputDir, "dashboard-light.png"));

                // Clear seeded demo items
                App.CurrentApp?.RecentCaptures.Clear();

                // 8. Pre-Selection Capture HUD + Direct OCR Pill + Circular Optical Loupe (capture-hud.png)
                ThemeManager.Apply("Dark", "#4F6BF6");
                RenderCaptureHudDemo(Path.Combine(outputDir, "capture-hud.png"));

                // 9. Compact Floating Annotation Dock Demo (capture-editor.png)
                RenderCaptureOverlayDemo(Path.Combine(outputDir, "capture-editor.png"));

                // 10. Frameless Atlas Studio Editor + Aurora Gradient + Inline OCR Drawer (studio-editor.png)
                RenderStudioEditorDemo(Path.Combine(outputDir, "studio-editor.png"));

                // Quick smoke render for ES and EN to verify zero binding/resource issues in all 3 languages
                Loc.SetLanguage("es-ES");
                RenderMainWindowSection("updates", 960, 620, Path.Combine(outputDir, "updates-es.png"));
                Loc.SetLanguage("en-US");
                RenderMainWindowSection("updates", 960, 620, Path.Combine(outputDir, "updates-en.png"));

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

        private static void SeedDemoRecentCaptures()
        {
            if (App.CurrentApp == null) return;
            App.CurrentApp.RecentCaptures.Clear();
            var dt = new DateTime(2026, 12, 4, 14, 25, 10);
            App.CurrentApp.RecentCaptures.Add(new CaptureHistoryItem
            {
                Mode = "Área Retangular",
                Width = 1280,
                Height = 720,
                CapturedAt = dt,
                Preview = BuildMiniCardPreview("#1D3382", "#06B6D4", "Intune ADMX · 49 Políticas")
            });
            App.CurrentApp.RecentCaptures.Add(new CaptureHistoryItem
            {
                Mode = "Janela",
                Width = 960,
                Height = 620,
                CapturedAt = dt.AddMinutes(-4),
                Preview = BuildMiniCardPreview("#064E3B", "#10B981", "Win32 HotKey · PrtSc OK")
            });
            App.CurrentApp.RecentCaptures.Add(new CaptureHistoryItem
            {
                Mode = "Studio",
                Width = 1440,
                Height = 900,
                CapturedAt = dt.AddMinutes(-12),
                Preview = BuildMiniCardPreview("#4F46E5", "#F43F5E", "Atlas Studio · Aurora")
            });
        }

        private static BitmapSource BuildMiniCardPreview(string hex1, string hex2, string label)
        {
            int w = 260, h = 110;
            var dv = new DrawingVisual();
            using (var dc = dv.RenderOpen())
            {
                var c1 = AnnotationRenderer.ParseColor(hex1, Colors.DarkBlue);
                var c2 = AnnotationRenderer.ParseColor(hex2, Colors.Teal);
                dc.DrawRectangle(new LinearGradientBrush(c1, c2, 35), null, new Rect(0, 0, w, h));
                dc.DrawRoundedRectangle(new SolidColorBrush(Color.FromArgb(230, 15, 23, 42)), new Pen(new SolidColorBrush(Color.FromArgb(90, 255, 255, 255)), 1), new Rect(16, 14, w - 32, h - 28), 8, 8);
                dc.DrawEllipse(new SolidColorBrush(Color.FromRgb(255, 95, 86)), null, new Point(28, 25), 3.5, 3.5);
                dc.DrawEllipse(new SolidColorBrush(Color.FromRgb(255, 189, 46)), null, new Point(39, 25), 3.5, 3.5);
                dc.DrawEllipse(new SolidColorBrush(Color.FromRgb(39, 201, 63)), null, new Point(50, 25), 3.5, 3.5);
                DrawDemoText(dc, label, 28, 46, 12.5, Colors.White, FontWeights.SemiBold);
                DrawDemoText(dc, $"Atlas ScreenShot v{App.AppVersion}", 28, 66, 10.5, Color.FromRgb(148, 163, 184), FontWeights.Normal);
            }
            var rtb = new RenderTargetBitmap(w, h, 96, 96, PixelFormats.Pbgra32);
            rtb.Render(dv);
            rtb.Freeze();
            return rtb;
        }

        private static void RenderCorporateBrandingDemo(string filePath)
        {
            var hklmDemo = new Dictionary<string, object>
            {
                ["PolicyEnforcementMode"] = 0,
                ["CompanyName"] = "Contoso Enterprise",
                ["CustomAppSubtitle"] = "TI Corporativa · Padrão Global",
                ["CustomSupportLabel"] = "Suporte TI",
                ["CustomSupportUrl"] = "https://servicedesk.contoso.com",
                ["ReplacePrintScreen"] = 1,
                ["PrimaryPrintHotkey"] = "PrintScreen",
                ["AllowPrintScreenFallbacks"] = 1,
                ["PostCaptureWorkflow"] = "Annotate",
                ["EnforceWatermark"] = 1,
                ["WatermarkTemplate"] = "{company} · {user} · {date}",
                ["HideUpdateSettings"] = 1,
                ["ProtectionProfile"] = 2,
                ["PreventUserExit"] = 1,
                ["AlwaysShowTrayIcon"] = 1,
                ["ForcePrintScreenKey"] = 1,
                ["InterceptWinShiftS"] = 1,
                ["EnableWatchdogGuardian"] = 1
            };
            try
            {
                PolicyManager.LoadFromDictionaries(hklmDemo, null);
                ThemeManager.Apply("Dark", "#06B6D4");
                RenderMainWindowSection("updates", 960, 620, filePath);
            }
            finally
            {
                PolicyManager.LoadFromDictionaries(null, null);
                ThemeManager.Apply("Dark", "#4F6BF6");
            }
        }

        private static void RenderMainWindowSection(string section, int width, int height, string filePath)
        {
            var win = new MainWindow
            {
                Width = width,
                Height = height,
                MinWidth = 820,
                MinHeight = 540,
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
            EnsureLayoutSettled(win.TopNavContainer, section);
            SaveVisualToPng(content, width, height, filePath);
            win.Close();
        }

        /// <summary>
        /// UpdateLayout gives up on a layout that keeps changing (one handler undoing another) and leaves it half
        /// done, which the capture would then show. Fails when a visible element under <paramref name="root"/> is
        /// still waiting for measure or arrange. Collapsed elements keep their dirty flag by design and are skipped.
        /// </summary>
        private static void EnsureLayoutSettled(UIElement root, string section)
        {
            var pending = new Stack<DependencyObject>();
            pending.Push(root);
            while (pending.Count > 0)
            {
                DependencyObject node = pending.Pop();
                if (node is UIElement element)
                {
                    if (element.Visibility == Visibility.Collapsed) continue;
                    if (!element.IsMeasureValid || !element.IsArrangeValid)
                        throw new InvalidOperationException($"The layout of the '{section}' capture did not settle ({element.GetType().Name} {(element as FrameworkElement)?.Name}).");
                }
                for (int i = 0; i < VisualTreeHelper.GetChildrenCount(node); i++)
                    pending.Push(VisualTreeHelper.GetChild(node, i));
            }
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

        private static void RenderStudioEditorDemo(string filePath)
        {
            int w = 980, h = 640;
            var shot = BuildCompactStudioCard(620, 340);
            var editor = new EditorWindow(shot, CaptureMode.Region, 1)
            {
                Width = w,
                Height = h,
                MinWidth = 820,
                MinHeight = 520,
                WindowStyle = WindowStyle.None,
                ResizeMode = ResizeMode.NoResize,
                Left = 0,
                Top = 0,
                ShowInTaskbar = false,
                ShowActivated = false
            };

            var demoItems = new List<AnnotationItem>
            {
                new AnnotationItem { Tool = AnnotationTool.Rectangle, Start = new Point(26, 92), End = new Point(594, 166), ColorHex = "#38BDF8", Thickness = 3.0 },
                new AnnotationItem { Tool = AnnotationTool.Arrow, Start = new Point(316, 224), End = new Point(256, 174), ColorHex = "#F43F5E", Thickness = 3.5 },
                new AnnotationItem { Tool = AnnotationTool.StepMarker, Start = new Point(24, 128), End = new Point(24, 128), ColorHex = "#F43F5E", Thickness = 3.5, StepNumber = 1 },
                new AnnotationItem { Tool = AnnotationTool.StepMarker, Start = new Point(338, 228), End = new Point(338, 228), ColorHex = "#10B981", Thickness = 3.5, StepNumber = 2 }
            };

            editor.ConfigureDemoStudioSnapshot(
                StudioBackdropPreset.Aurora,
                padding: 36,
                showHeader: true,
                demoItems: demoItems,
                ocrSample: $"Atlas ScreenShot v{App.AppVersion}\nAtlasGuardian.exe + Fn+Print (Win+Shift+S)\n49 Políticas ADMX/ADML · DLP & Bandeja Sempre Visível");

            editor.Show();
            editor.UpdateLayout();
            var content = editor.Content as FrameworkElement ?? (FrameworkElement)editor;
            content.Width = w;
            content.Height = h;
            content.Measure(new Size(w, h));
            content.Arrange(new Rect(0, 0, w, h));
            content.UpdateLayout();
            SaveVisualToPng(content, w, h, filePath);
            editor.Close();
        }

        private static BitmapSource BuildCompactStudioCard(int w, int h)
        {
            var dv = new DrawingVisual();
            using (var dc = dv.RenderOpen())
            {
                dc.DrawRectangle(new SolidColorBrush(Color.FromRgb(248, 250, 252)), null, new Rect(0, 0, w, h));
                dc.DrawRectangle(new SolidColorBrush(Color.FromRgb(15, 23, 42)), null, new Rect(0, 0, w, 44));
                DrawDemoText(dc, $"Atlas ScreenShot {App.AppVersion}  ·  Estação Desktop / Notebook / Intune", 20, 13, 13.5, Colors.White, FontWeights.SemiBold);

                DrawDemoText(dc, "Captura Concisa + Blindagem AtlasGuardian & ADMX", 24, 62, 16, Color.FromRgb(15, 23, 42), FontWeights.Bold);
                dc.DrawRoundedRectangle(Brushes.White, new Pen(new SolidColorBrush(Color.FromRgb(203, 213, 225)), 1), new Rect(24, 96, w - 48, 66), 8, 8);
                DrawDemoText(dc, "PrintScreen Híbrido (Win32 HotKey + Fn+Print / Win+Shift+S)", 48, 108, 13.5, Color.FromRgb(15, 23, 42), FontWeights.SemiBold);
                DrawDemoText(dc, "Funciona sobre gpedit.msc, regedit, notebooks modernos e recarrega ADMX ao vivo.", 48, 132, 11.5, Color.FromRgb(71, 85, 105), FontWeights.Normal);

                dc.DrawRoundedRectangle(Brushes.White, new Pen(new SolidColorBrush(Color.FromRgb(203, 213, 225)), 1), new Rect(24, 180, w - 48, 134), 8, 8);
                DrawDemoText(dc, $"Destaques v{App.AppVersion}", 42, 194, 13.5, Color.FromRgb(15, 23, 42), FontWeights.SemiBold);
                DrawDemoText(dc, "• AtlasGuardian.exe desacoplado (~150ms) + Bandeja Imune a Ícones Ocultos\n• Hub Minimalista 960×620 + 8 alças + Repetir Última Área (Ctrl+Shift+R)\n• OCR Direto da Tela (Ctrl+Shift+O) + Leitor QR offline sem popups bloqueantes\n• 49 Políticas ADMX/ADML: Perfis de Proteção, Modo Kiosk e DLP (Somente Clipboard)", 42, 220, 11.5, Color.FromRgb(51, 65, 85), FontWeights.Normal);
            }
            var rtb = new RenderTargetBitmap(w, h, 96, 96, PixelFormats.Pbgra32);
            rtb.Render(dv);
            rtb.Freeze();
            return rtb;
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
                    new AnnotationItem { Tool = AnnotationTool.SpotlightDim, Start = new Point(194, 128), End = new Point(910, 444), IsSpotlight = true },
                    new AnnotationItem { Tool = AnnotationTool.Blur, Start = new Point(628, 12), End = new Point(908, 38), BlurStrength = 10 },
                    new AnnotationItem { Tool = AnnotationTool.Rectangle, Start = new Point(206, 138), End = new Point(896, 224), ColorHex = "#38BDF8", Thickness = 3.5 },
                    new AnnotationItem { Tool = AnnotationTool.Arrow, Start = new Point(536, 404), End = new Point(428, 316), ColorHex = "#EF4444", Thickness = 4.0 },
                    new AnnotationItem { Tool = AnnotationTool.Ellipse, Start = new Point(718, 304), End = new Point(824, 410), ColorHex = "#10B981", Thickness = 3.5 },
                    new AnnotationItem { Tool = AnnotationTool.Measure, Start = new Point(206, 238), End = new Point(632, 238), ColorHex = "#38BDF8", Thickness = 2.5 },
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

                var winRect = new Rect(44, 42, 932, 540);
                dc.DrawRoundedRectangle(new SolidColorBrush(Color.FromRgb(248, 250, 252)), new Pen(new SolidColorBrush(Color.FromRgb(203, 213, 225)), 1), winRect, 12, 12);

                dc.DrawRoundedRectangle(new SolidColorBrush(Color.FromRgb(15, 23, 42)), null, new Rect(44, 42, 932, 48), 12, 12);
                DrawDemoText(dc, $"Atlas Cloud Studio  ·  Projetos > Arquitetura > Release {App.AppVersion}", 68, 57, 14, Colors.White, FontWeights.SemiBold);
                DrawDemoText(dc, "API Token: sk_live_8a365f40_xxxx_4e2b_j365", 614, 59, 12.5, Color.FromRgb(148, 163, 184), FontWeights.Normal);

                dc.DrawRectangle(new SolidColorBrush(Color.FromRgb(241, 245, 249)), null, new Rect(44, 90, 178, 492));
                string[] navs = { "Visão Geral", "Painéis", "Capturas", "Releases", "Políticas ADMX", "Marca Empresa", "Relatórios" };
                for (int i = 0; i < navs.Length; i++)
                {
                    if (i == 3) dc.DrawRoundedRectangle(new SolidColorBrush(Color.FromRgb(219, 234, 254)), null, new Rect(54, 112 + i * 38, 158, 32), 7, 7);
                    DrawDemoText(dc, navs[i], 68, 119 + i * 38, 13, i == 3 ? Color.FromRgb(29, 78, 216) : Color.FromRgb(51, 65, 85), i == 3 ? FontWeights.SemiBold : FontWeights.Normal);
                }

                DrawDemoText(dc, $"Atlas ScreenShot {App.AppVersion} — Hub Minimalista, AtlasGuardian & Governança ADMX", 248, 110, 18, Color.FromRgb(15, 23, 42), FontWeights.Bold);
                DrawDemoText(dc, "Motor Híbrido PrintScreen (Desktop, Notebook Fn+Print e UIPI), OCR Direto e 49 Políticas ADMX", 248, 138, 12.5, Color.FromRgb(100, 116, 139), FontWeights.Normal);

                dc.DrawRoundedRectangle(Brushes.White, new Pen(new SolidColorBrush(Color.FromRgb(226, 232, 240)), 1), new Rect(248, 178, 694, 88), 10, 10);
                DrawDemoText(dc, $"Pacote: Atlas-ScreenShot-{App.AppVersion}-x64.msi  (Self-Contained .NET 8 · AtlasGuardian · SkiaSharp)", 268, 194, 14, Color.FromRgb(15, 23, 42), FontWeights.SemiBold);
                DrawDemoText(dc, "AtlasGuardian.exe desacoplado · Bandeja sempre visível · 49 Políticas ADMX + Modo DLP/Kiosk", 268, 224, 12, Color.FromRgb(71, 85, 105), FontWeights.Normal);

                dc.DrawRoundedRectangle(Brushes.White, new Pen(new SolidColorBrush(Color.FromRgb(226, 232, 240)), 1), new Rect(248, 286, 434, 194), 10, 10);
                DrawDemoText(dc, "Recursos Integrados — Desktop, Notebook e Empresa", 268, 302, 14, Color.FromRgb(15, 23, 42), FontWeights.SemiBold);
                DrawDemoText(dc, "• PrintScreen confiável sobre janelas Admin e notebooks Fn+Print\n• Anti-encerramento real (AtlasGuardian.exe + DACL + Tarefa OS)\n• OCR Direto da Tela (Ctrl+Shift+O) + 8 alças + Última Área (R)\n• Ícone permanente fora dos ícones ocultos (IsPromoted = 1)\n• 49 Políticas ADMX/ADML com Modo Kiosk e DLP Corporativo", 268, 332, 12.5, Color.FromRgb(51, 65, 85), FontWeights.Normal);

                dc.DrawRoundedRectangle(Brushes.White, new Pen(new SolidColorBrush(Color.FromRgb(226, 232, 240)), 1), new Rect(698, 286, 244, 194), 10, 10);
                DrawDemoText(dc, "Qualidade Visual", 720, 302, 14, Color.FromRgb(15, 23, 42), FontWeights.SemiBold);
                dc.DrawEllipse(new SolidColorBrush(Color.FromRgb(220, 252, 231)), new Pen(new SolidColorBrush(Color.FromRgb(22, 163, 74)), 9), new Point(816, 398), 42, 42);
                DrawDemoText(dc, "99.8%", 788, 386, 18, Color.FromRgb(21, 128, 61), FontWeights.Bold);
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
