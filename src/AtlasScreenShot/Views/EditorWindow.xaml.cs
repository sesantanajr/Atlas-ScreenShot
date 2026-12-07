using System;
using System.Collections.Generic;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using Atlas.ScreenShot.Core;
using Atlas.ScreenShot.Localization;
using CaptureMode = Atlas.ScreenShot.Core.CaptureMode;
using Microsoft.Win32;

namespace Atlas.ScreenShot.Views
{
    public partial class EditorWindow : Window
    {
        private bool _updatingStepBox;
        private double _zoom = 1.0;
        private readonly List<Tuple<string, Border>> _swatchBorders = new List<Tuple<string, Border>>();
        private readonly List<Tuple<StudioBackdropPreset, Border>> _backdropBorders = new List<Tuple<StudioBackdropPreset, Border>>();
        private readonly StudioFrameOptions _studio = new StudioFrameOptions { Backdrop = StudioBackdropPreset.None, Padding = 44, CornerRadius = 14f };

        private static readonly string[] Palette = { "#F43F5E", "#FB923C", "#FACC15", "#10B981", "#06B6D4", "#3B82F6", "#8B5CF6", "#F8FAFC", "#1E293B" };

        public EditorWindow(BitmapSource image, CaptureMode clipMode, int stepStartNumber)
        {
            InitializeComponent();
            SourceInitialized += (s, e) => ThemeManager.ApplyWindowFrame(this);
            StateChanged += (s, e) =>
            {
                if (WindowOuterBorder != null)
                    WindowOuterBorder.BorderThickness = WindowState == WindowState.Maximized ? new Thickness(0) : new Thickness(1);
            };

            var eff = ConfigStore.Effective;
            _studio.Backdrop = AppSettings.ParseStudioBackdrop(eff.DefaultStudioBackdrop);

            Canvas.ClipMode = clipMode;
            Canvas.CurrentColorHex = eff.StrokeColor == "#EF4444" ? "#F43F5E" : eff.StrokeColor;
            Canvas.CurrentThickness = eff.StrokeThickness;
            Canvas.DimOpacity = eff.DimOpacity;
            Canvas.BlurStrength = eff.BlurStrength;
            Canvas.WatermarkText = eff.EnableWatermark ? AppSettings.ExpandWatermark(eff.WatermarkTemplate) : null;
            Canvas.StudioOptions = _studio;
            Canvas.SetBaseImage(image, stepStartNumber);
            Canvas.StateChanged += SyncStepTextBox;

            BtnOcr.Visibility = eff.DisableOcr ? Visibility.Collapsed : Visibility.Visible;
            if (BtnQr != null) BtnQr.Visibility = eff.DisableQrScanner ? Visibility.Collapsed : Visibility.Visible;
            BtnPin.Visibility = eff.DisablePinToScreen ? Visibility.Collapsed : Visibility.Visible;
            if (BtnSave != null) BtnSave.Visibility = eff.DisableSaveToDisk ? Visibility.Collapsed : Visibility.Visible;
            BtnStudioWatermark.IsChecked = eff.EnableWatermark;
            BtnStudioWatermark.IsEnabled = !PolicyManager.IsSettingLocked("EnforceWatermark");

            BuildColorSwatches();
            SyncThicknessButtons(Canvas.CurrentThickness);
            BuildBackdropSwatches();
            RefreshStudioPreview();
            SyncStepTextBox();
            TxtDims.Text = image != null ? $"{image.PixelWidth} × {image.PixelHeight} px" : string.Empty;
            TxtStatus.Text = Loc.Get("Studio_ReadyStatus");

            KeyDown += OnEditorKeyDown;
        }

        internal void ConfigureDemoStudioSnapshot(StudioBackdropPreset backdrop, int padding, bool showHeader, List<AnnotationItem> demoItems, string ocrSample = null)
        {
            _studio.Backdrop = backdrop;
            _studio.Padding = padding;
            _studio.ShowWindowHeader = showHeader;
            BtnStudioHeader.IsChecked = showHeader;
            foreach (var b in new[] { BtnPad0, BtnPad24, BtnPad44, BtnPad68 })
                b.IsChecked = b.Tag?.ToString() == padding.ToString();

            if (demoItems != null)
            {
                foreach (var item in demoItems)
                    Canvas.AddItemProgrammatically(item);
            }
            RefreshStudioPreview();

            if (!string.IsNullOrWhiteSpace(ocrSample))
            {
                ShowInspector(Loc.Get("Editor_OcrCopied"), ocrSample);
            }
        }

        private void OnEditorKeyDown(object sender, KeyEventArgs e)
        {
            if (e.Key == Key.Escape && InspectorDrawer != null && InspectorDrawer.Visibility == Visibility.Visible)
            {
                InspectorDrawer.Visibility = Visibility.Collapsed;
                e.Handled = true;
            }
            else if (e.Key == Key.S && (Keyboard.Modifiers & ModifierKeys.Control) != 0) { Save_Click(null, null); e.Handled = true; }
            else if (e.Key == Key.C && (Keyboard.Modifiers & ModifierKeys.Control) != 0 && !(Keyboard.FocusedElement is TextBox)) { Copy_Click(null, null); e.Handled = true; }
            else if (e.Key == Key.Z && (Keyboard.Modifiers & ModifierKeys.Control) != 0) { Canvas.Undo(); e.Handled = true; }
            else if (e.Key == Key.Y && (Keyboard.Modifiers & ModifierKeys.Control) != 0) { Canvas.Redo(); e.Handled = true; }
            else if (Keyboard.Modifiers == ModifierKeys.None && !(Keyboard.FocusedElement is TextBox))
            {
                switch (e.Key)
                {
                    case Key.V: SelectToolButton(BtnSelect, AnnotationTool.Select); e.Handled = true; break;
                    case Key.D: SelectToolButton(BtnSpotlight, AnnotationTool.SpotlightDim); e.Handled = true; break;
                    case Key.B: SelectToolButton(BtnBlur, AnnotationTool.Blur); e.Handled = true; break;
                    case Key.X: SelectToolButton(BtnPixelate, AnnotationTool.Pixelate); e.Handled = true; break;
                    case Key.A: SelectToolButton(BtnArrow, AnnotationTool.Arrow); e.Handled = true; break;
                    case Key.R: SelectToolButton(BtnRect, AnnotationTool.Rectangle); e.Handled = true; break;
                    case Key.E: SelectToolButton(BtnEllipse, AnnotationTool.Ellipse); e.Handled = true; break;
                    case Key.L: SelectToolButton(BtnLine, AnnotationTool.Line); e.Handled = true; break;
                    case Key.M: SelectToolButton(BtnMeasure, AnnotationTool.Measure); e.Handled = true; break;
                    case Key.P: SelectToolButton(BtnPen, AnnotationTool.Pen); e.Handled = true; break;
                    case Key.H: SelectToolButton(BtnHighlight, AnnotationTool.Highlighter); e.Handled = true; break;
                    case Key.T: SelectToolButton(BtnText, AnnotationTool.Text); e.Handled = true; break;
                    case Key.S: SelectToolButton(BtnStep, AnnotationTool.StepMarker); e.Handled = true; break;
                    case Key.O:
                        if (!ConfigStore.Effective.DisableOcr) { Ocr_Click(null, null); e.Handled = true; }
                        break;
                    case Key.Q:
                        if (!ConfigStore.Effective.DisableQrScanner) { Qr_Click(null, null); e.Handled = true; }
                        break;
                    case Key.Delete:
                    case Key.Back:
                        Canvas.DeleteSelected();
                        e.Handled = true;
                        break;
                }
            }
        }

        private void SyncThicknessButtons(double thickness)
        {
            if (BtnThickS != null) BtnThickS.IsChecked = thickness <= 2.5;
            if (BtnThickM != null) BtnThickM.IsChecked = thickness > 2.5 && thickness <= 5.5;
            if (BtnThickL != null) BtnThickL.IsChecked = thickness > 5.5;
        }

        private void Thickness_Click(object sender, RoutedEventArgs e)
        {
            if (Canvas != null && sender is ToggleButton b && double.TryParse(b.Tag?.ToString(), out double t))
            {
                Canvas.CurrentThickness = t;
                SyncThicknessButtons(t);
            }
        }

        private void CanvasScroller_PreviewMouseWheel(object sender, MouseWheelEventArgs e)
        {
            if ((Keyboard.Modifiers & ModifierKeys.Control) == ModifierKeys.Control)
            {
                ApplyZoom(_zoom + (e.Delta > 0 ? 0.12 : -0.12));
                e.Handled = true;
            }
        }

        private void SelectToolButton(ToggleButton clicked, AnnotationTool tool)
        {
            foreach (var btn in new[] { BtnSelect, BtnSpotlight, BtnBlur, BtnPixelate, BtnArrow, BtnRect, BtnEllipse, BtnLine, BtnMeasure, BtnPen, BtnHighlight, BtnText, BtnStep })
                btn.IsChecked = ReferenceEquals(btn, clicked);
            Canvas.CurrentTool = tool;
        }

        private void BuildColorSwatches()
        {
            ColorSwatches.Children.Clear();
            _swatchBorders.Clear();
            foreach (var hex in Palette)
            {
                var dotBorder = new Border
                {
                    Width = 16,
                    Height = 16,
                    CornerRadius = new CornerRadius(8),
                    Background = new SolidColorBrush(AnnotationRenderer.ParseColor(hex, Colors.Red)),
                    BorderBrush = new SolidColorBrush(Color.FromArgb(115, 255, 255, 255)),
                    BorderThickness = new Thickness(1)
                };
                var btn = new Button
                {
                    Width = 22,
                    Height = 22,
                    Margin = new Thickness(1, 0, 1, 0),
                    Tag = hex,
                    Cursor = Cursors.Hand,
                    Background = Brushes.Transparent,
                    BorderThickness = new Thickness(0),
                    Content = dotBorder
                };
                var ct = new ControlTemplate(typeof(Button));
                var cp = new FrameworkElementFactory(typeof(ContentPresenter));
                cp.SetValue(HorizontalAlignmentProperty, HorizontalAlignment.Center);
                cp.SetValue(VerticalAlignmentProperty, VerticalAlignment.Center);
                ct.VisualTree = cp;
                btn.Template = ct;
                btn.Click += (s, e) =>
                {
                    string chosen = (string)((Button)s).Tag;
                    Canvas.CurrentColorHex = chosen;
                    HighlightActiveSwatch(chosen);
                };
                _swatchBorders.Add(Tuple.Create(hex, dotBorder));
                ColorSwatches.Children.Add(btn);
            }
            HighlightActiveSwatch(Canvas.CurrentColorHex);
        }

        private void HighlightActiveSwatch(string activeHex)
        {
            foreach (var pair in _swatchBorders)
            {
                bool active = string.Equals(pair.Item1, activeHex, StringComparison.OrdinalIgnoreCase);
                pair.Item2.Width = active ? 19 : 15;
                pair.Item2.Height = active ? 19 : 15;
                pair.Item2.CornerRadius = new CornerRadius(active ? 9.5 : 7.5);
                pair.Item2.BorderBrush = active ? Brushes.White : new SolidColorBrush(Color.FromArgb(115, 255, 255, 255));
                pair.Item2.BorderThickness = new Thickness(active ? 2.0 : 1.0);
            }
        }

        private void BuildBackdropSwatches()
        {
            BackdropSwatches.Children.Clear();
            _backdropBorders.Clear();

            var presets = new[]
            {
                Tuple.Create(StudioBackdropPreset.None, (Brush)new SolidColorBrush(Color.FromRgb(30, 35, 48)), "None"),
                Tuple.Create(StudioBackdropPreset.Obsidian, (Brush)MakeGrad("#0F121C", "#1C2134"), "Obsidian"),
                Tuple.Create(StudioBackdropPreset.Aurora, (Brush)MakeGrad("#4F46E5", "#06B6D4"), "Aurora"),
                Tuple.Create(StudioBackdropPreset.Oceanic, (Brush)MakeGrad("#0F172A", "#0EA5E9"), "Oceanic"),
                Tuple.Create(StudioBackdropPreset.Emerald, (Brush)MakeGrad("#064E3B", "#14B8A6"), "Emerald"),
                Tuple.Create(StudioBackdropPreset.Sunset, (Brush)MakeGrad("#7C2D12", "#F43F5E"), "Sunset"),
                Tuple.Create(StudioBackdropPreset.Slate, (Brush)MakeGrad("#E2E8F0", "#CBD5E1"), "Slate")
            };

            foreach (var item in presets)
            {
                var bd = new Border
                {
                    Width = 24,
                    Height = 19,
                    CornerRadius = new CornerRadius(5),
                    Background = item.Item2,
                    BorderBrush = new SolidColorBrush(Color.FromArgb(100, 255, 255, 255)),
                    BorderThickness = new Thickness(1)
                };
                if (item.Item1 == StudioBackdropPreset.None)
                {
                    bd.Child = new TextBlock { Text = "∅", Foreground = Brushes.Silver, FontSize = 10.5, HorizontalAlignment = HorizontalAlignment.Center, VerticalAlignment = VerticalAlignment.Center };
                }
                var btn = new Button
                {
                    Margin = new Thickness(2, 0, 2, 0),
                    Tag = item.Item1,
                    ToolTip = item.Item3,
                    Cursor = Cursors.Hand,
                    Content = bd
                };
                var ct = new ControlTemplate(typeof(Button));
                ct.VisualTree = new FrameworkElementFactory(typeof(ContentPresenter));
                btn.Template = ct;
                btn.Click += (s, e) =>
                {
                    _studio.Backdrop = (StudioBackdropPreset)((Button)s).Tag;
                    RefreshStudioPreview();
                };
                _backdropBorders.Add(Tuple.Create(item.Item1, bd));
                BackdropSwatches.Children.Add(btn);
            }
        }

        private static LinearGradientBrush MakeGrad(string hex1, string hex2)
        {
            return new LinearGradientBrush(
                AnnotationRenderer.ParseColor(hex1, Colors.Black),
                AnnotationRenderer.ParseColor(hex2, Colors.Blue),
                new Point(0, 0), new Point(1, 1));
        }

        private void RefreshStudioPreview()
        {
            if (StudioPreviewBackdrop == null || StudioWindowHeaderBar == null || StudioPreviewCard == null) return;
            foreach (var pair in _backdropBorders)
            {
                bool active = pair.Item1 == _studio.Backdrop;
                pair.Item2.BorderBrush = active ? Brushes.White : new SolidColorBrush(Color.FromArgb(95, 255, 255, 255));
                pair.Item2.BorderThickness = new Thickness(active ? 2 : 1);
            }

            if (_studio.Backdrop == StudioBackdropPreset.None)
            {
                StudioPreviewBackdrop.Background = Brushes.Transparent;
                StudioPreviewBackdrop.Padding = new Thickness(0);
            }
            else
            {
                var skCols = SkiaImageEngine.GetPresetColors(_studio.Backdrop);
                var c1 = Color.FromRgb(skCols[0].Red, skCols[0].Green, skCols[0].Blue);
                var c2 = Color.FromRgb(skCols[skCols.Length - 1].Red, skCols[skCols.Length - 1].Green, skCols[skCols.Length - 1].Blue);
                StudioPreviewBackdrop.Background = new LinearGradientBrush(c1, c2, new Point(0, 0), new Point(1, 1));
                StudioPreviewBackdrop.Padding = new Thickness(_studio.Padding);
            }

            StudioWindowHeaderBar.Visibility = _studio.ShowWindowHeader ? Visibility.Visible : Visibility.Collapsed;
            StudioPreviewCard.CornerRadius = new CornerRadius(_studio.Backdrop == StudioBackdropPreset.None && !_studio.ShowWindowHeader ? 2 : 12);
        }

        private void ApplyZoom(double z)
        {
            if (CanvasZoomTransform == null || BtnZoomReset == null) return;
            _zoom = Math.Max(0.4, Math.Min(2.5, z));
            CanvasZoomTransform.ScaleX = _zoom;
            CanvasZoomTransform.ScaleY = _zoom;
            BtnZoomReset.Content = $"{Math.Round(_zoom * 100):0}%";
        }

        private void ZoomOut_Click(object sender, RoutedEventArgs e) => ApplyZoom(_zoom - 0.15);
        private void ZoomIn_Click(object sender, RoutedEventArgs e) => ApplyZoom(_zoom + 0.15);
        private void ZoomReset_Click(object sender, RoutedEventArgs e) => ApplyZoom(1.0);

        private void Padding_Click(object sender, RoutedEventArgs e)
        {
            if (StudioPreviewBackdrop == null) return;
            if (sender is ToggleButton tb && int.TryParse(tb.Tag?.ToString(), out int pad))
            {
                _studio.Padding = pad;
                foreach (var b in new[] { BtnPad0, BtnPad24, BtnPad44, BtnPad68 })
                    b.IsChecked = ReferenceEquals(b, tb);
                if (_studio.Backdrop == StudioBackdropPreset.None && pad > 0)
                    _studio.Backdrop = StudioBackdropPreset.Aurora;
                RefreshStudioPreview();
            }
        }

        private void StudioHeader_Click(object sender, RoutedEventArgs e)
        {
            if (BtnStudioHeader == null) return;
            _studio.ShowWindowHeader = BtnStudioHeader.IsChecked == true;
            RefreshStudioPreview();
        }

        private void StudioWatermark_Click(object sender, RoutedEventArgs e)
        {
            if (Canvas == null || BtnStudioWatermark == null) return;
            Canvas.WatermarkText = BtnStudioWatermark.IsChecked == true
                ? AppSettings.ExpandWatermark(ConfigStore.Effective.WatermarkTemplate)
                : null;
        }

        private void SyncStepTextBox()
        {
            if (Canvas == null || TxtStepNum == null) return;
            _updatingStepBox = true;
            TxtStepNum.Text = Canvas.StepCounter.NextNumber.ToString();
            _updatingStepBox = false;
        }

        private void Tool_Click(object sender, RoutedEventArgs e)
        {
            if (Canvas == null || !(sender is ToggleButton clicked)) return;
            if (Enum.TryParse<AnnotationTool>(clicked.Tag?.ToString(), out var tool))
                SelectToolButton(clicked, tool);
        }

        private void StepMinus_Click(object sender, RoutedEventArgs e) { if (Canvas != null) Canvas.SetNextStepNumber(Canvas.StepCounter.NextNumber - 1); }
        private void StepPlus_Click(object sender, RoutedEventArgs e) { if (Canvas != null) Canvas.SetNextStepNumber(Canvas.StepCounter.NextNumber + 1); }

        private void TxtStepNum_TextChanged(object sender, TextChangedEventArgs e)
        {
            if (_updatingStepBox || Canvas == null || TxtStepNum == null) return;
            if (int.TryParse(TxtStepNum.Text, out int val) && val >= 1 && val <= 999)
                Canvas.SetNextStepNumber(val);
        }

        private void Undo_Click(object sender, RoutedEventArgs e) => Canvas.Undo();
        private void Redo_Click(object sender, RoutedEventArgs e) => Canvas.Redo();
        private void Clear_Click(object sender, RoutedEventArgs e) => Canvas.ClearAll();

        private async void Ocr_Click(object sender, RoutedEventArgs e)
        {
            BtnOcr.IsEnabled = false;
            try
            {
                var rendered = Canvas.ExportRenderedBitmap();
                string text = await OcrService.ExtractTextAsync(rendered);
                if (string.IsNullOrWhiteSpace(text))
                {
                    ShowInspector(Loc.Get("Editor_OcrTitle"), Loc.Get("Editor_OcrEmpty"));
                }
                else
                {
                    ClipboardHelper.TrySetText(text);
                    TxtStatus.Text = Loc.Get("Editor_OcrCopied");
                    ShowInspector(Loc.Get("Editor_OcrCopied"), text);
                }
            }
            finally
            {
                BtnOcr.IsEnabled = true;
            }
        }

        private void Qr_Click(object sender, RoutedEventArgs e)
        {
            var rendered = Canvas.ExportRenderedBitmap();
            var codes = QrCodeService.DecodeAll(rendered);
            if (codes.Count == 0)
            {
                ShowInspector(Loc.Get("Editor_QrTitle"), Loc.Get("Editor_QrEmpty"));
            }
            else
            {
                string joined = string.Join(Environment.NewLine, codes);
                ClipboardHelper.TrySetText(joined);
                TxtStatus.Text = Loc.Get("Editor_QrCopied");
                ShowInspector(Loc.Get("Editor_QrCopied"), joined);
            }
        }

        private void ShowInspector(string title, string body)
        {
            TxtInspectorTitle.Text = title;
            TxtInspectorBody.Text = body;
            InspectorDrawer.Visibility = Visibility.Visible;
        }

        private void CopyInspector_Click(object sender, RoutedEventArgs e)
        {
            if (!string.IsNullOrWhiteSpace(TxtInspectorBody.Text))
                ClipboardHelper.TrySetText(TxtInspectorBody.Text);
        }

        private void CloseInspector_Click(object sender, RoutedEventArgs e) => InspectorDrawer.Visibility = Visibility.Collapsed;

        private void Pin_Click(object sender, RoutedEventArgs e)
        {
            var rendered = Canvas.ExportRenderedBitmap();
            if (rendered != null) new PinWindow(rendered).Show();
        }

        private void Save_Click(object sender, RoutedEventArgs e)
        {
            if (ConfigStore.Effective.DisableSaveToDisk) return;
            var rendered = Canvas.ExportRenderedBitmap();
            if (rendered == null) return;
            var dlg = new SaveFileDialog
            {
                Filter = "PNG Image (*.png)|*.png|WebP Image (*.webp)|*.webp|JPEG Image (*.jpg)|*.jpg|Bitmap (*.bmp)|*.bmp",
                FileName = ScreenCaptureService.BuildFileName(ConfigStore.Effective.FileNamePattern)
            };
            if (dlg.ShowDialog(this) == true)
            {
                string path = ScreenCaptureService.SaveBitmap(rendered, dlg.FileName);
                TxtStatus.Text = Loc.Format("Editor_Saved", path);
            }
        }

        private void Copy_Click(object sender, RoutedEventArgs e)
        {
            var rendered = Canvas.ExportRenderedBitmap();
            if (rendered == null) return;
            ScreenCaptureService.CopyToClipboard(rendered);
            TxtStatus.Text = Loc.Get("Editor_Copied");
        }

        private void Minimize_Click(object sender, RoutedEventArgs e) => WindowState = WindowState.Minimized;
        private void Maximize_Click(object sender, RoutedEventArgs e) => WindowState = WindowState == WindowState.Maximized ? WindowState.Normal : WindowState.Maximized;
        private void Close_Click(object sender, RoutedEventArgs e) => Close();
    }
}
