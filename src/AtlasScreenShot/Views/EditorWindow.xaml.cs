using System;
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
        private static readonly string[] Palette = { "#EF4444", "#F97316", "#FACC15", "#22C55E", "#06B6D4", "#3B82F6", "#A855F7", "#FFFFFF", "#0F172A" };

        public EditorWindow(BitmapSource image, CaptureMode clipMode, int stepStartNumber)
        {
            InitializeComponent();
            SourceInitialized += (s, e) => ThemeManager.ApplyWindowFrame(this);

            var eff = ConfigStore.Effective;
            Canvas.ClipMode = clipMode;
            Canvas.CurrentColorHex = eff.StrokeColor;
            Canvas.CurrentThickness = eff.StrokeThickness;
            Canvas.DimOpacity = eff.DimOpacity;
            Canvas.BlurStrength = eff.BlurStrength;
            Canvas.SetBaseImage(image, stepStartNumber);
            Canvas.StateChanged += SyncStepTextBox;

            BtnOcr.Visibility = eff.DisableOcr ? Visibility.Collapsed : Visibility.Visible;
            BtnPin.Visibility = eff.DisablePinToScreen ? Visibility.Collapsed : Visibility.Visible;

            BuildColorSwatches();
            SyncStepTextBox();
            TxtDims.Text = image != null ? $"{image.PixelWidth} × {image.PixelHeight} px" : string.Empty;

            KeyDown += (s, e) =>
            {
                if (e.Key == Key.S && (Keyboard.Modifiers & ModifierKeys.Control) != 0) { Save_Click(null, null); e.Handled = true; }
                else if (e.Key == Key.C && (Keyboard.Modifiers & ModifierKeys.Control) != 0) { Copy_Click(null, null); e.Handled = true; }
                else if (e.Key == Key.Z && (Keyboard.Modifiers & ModifierKeys.Control) != 0) { Canvas.Undo(); e.Handled = true; }
                else if (e.Key == Key.Y && (Keyboard.Modifiers & ModifierKeys.Control) != 0) { Canvas.Redo(); e.Handled = true; }
            };
        }

        private void BuildColorSwatches()
        {
            ColorSwatches.Children.Clear();
            foreach (var hex in Palette)
            {
                var btn = new Button
                {
                    Width = 22,
                    Height = 22,
                    Margin = new Thickness(2.5, 0, 2.5, 0),
                    Tag = hex,
                    Cursor = Cursors.Hand,
                    Template = CreateSwatchTemplate(hex)
                };
                btn.Click += (s, e) => Canvas.CurrentColorHex = (string)((Button)s).Tag;
                ColorSwatches.Children.Add(btn);
            }
        }

        private static ControlTemplate CreateSwatchTemplate(string hex)
        {
            var ct = new ControlTemplate(typeof(Button));
            var border = new FrameworkElementFactory(typeof(Border));
            border.SetValue(Border.CornerRadiusProperty, new CornerRadius(11));
            border.SetValue(Border.BackgroundProperty, new SolidColorBrush(AnnotationRenderer.ParseColor(hex, Colors.Red)));
            border.SetValue(Border.BorderBrushProperty, Brushes.White);
            border.SetValue(Border.BorderThicknessProperty, new Thickness(1.5));
            ct.VisualTree = border;
            return ct;
        }

        private void SyncStepTextBox()
        {
            _updatingStepBox = true;
            TxtStepNum.Text = Canvas.StepCounter.NextNumber.ToString();
            _updatingStepBox = false;
        }

        private void Tool_Click(object sender, RoutedEventArgs e)
        {
            if (!(sender is ToggleButton clicked)) return;
            foreach (var btn in new[] { BtnSelect, BtnSpotlight, BtnBlur, BtnPixelate, BtnArrow, BtnRect, BtnEllipse, BtnLine, BtnPen, BtnHighlight, BtnText, BtnStep })
                btn.IsChecked = ReferenceEquals(btn, clicked);
            if (Enum.TryParse<AnnotationTool>(clicked.Tag?.ToString(), out var tool))
                Canvas.CurrentTool = tool;
        }

        private void StepMinus_Click(object sender, RoutedEventArgs e) => Canvas.SetNextStepNumber(Canvas.StepCounter.NextNumber - 1);
        private void StepPlus_Click(object sender, RoutedEventArgs e) => Canvas.SetNextStepNumber(Canvas.StepCounter.NextNumber + 1);

        private void TxtStepNum_TextChanged(object sender, TextChangedEventArgs e)
        {
            if (_updatingStepBox) return;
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
                    MessageBox.Show(this, Loc.Get("Editor_OcrEmpty"), Loc.Get("Editor_OcrTitle"), MessageBoxButton.OK, MessageBoxImage.Information);
                }
                else
                {
                    Clipboard.SetText(text);
                    TxtStatus.Text = Loc.Get("Editor_OcrCopied");
                    MessageBox.Show(this, text, Loc.Get("Editor_OcrTitle"), MessageBoxButton.OK, MessageBoxImage.Information);
                }
            }
            finally
            {
                BtnOcr.IsEnabled = true;
            }
        }

        private void Pin_Click(object sender, RoutedEventArgs e)
        {
            var rendered = Canvas.ExportRenderedBitmap();
            if (rendered != null) new PinWindow(rendered).Show();
        }

        private void Save_Click(object sender, RoutedEventArgs e)
        {
            var rendered = Canvas.ExportRenderedBitmap();
            if (rendered == null) return;
            var dlg = new SaveFileDialog
            {
                Filter = "PNG Image (*.png)|*.png|JPEG Image (*.jpg)|*.jpg|Bitmap (*.bmp)|*.bmp",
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
    }
}
