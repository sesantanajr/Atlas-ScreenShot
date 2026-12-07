using System;
using System.Windows;
using System.Windows.Input;
using System.Windows.Media.Imaging;
using Atlas.ScreenShot.Core;
using Microsoft.Win32;

namespace Atlas.ScreenShot.Views
{
    public partial class PinWindow : Window
    {
        private readonly BitmapSource _image;
        private double _scale = 1.0;
        private System.Windows.Threading.DispatcherTimer _hudTimer;

        public PinWindow(BitmapSource image)
        {
            InitializeComponent();
            _image = image;
            PinnedImage.Source = image;
            MaxWidth = SystemParameters.PrimaryScreenWidth * 0.88;
            MaxHeight = SystemParameters.PrimaryScreenHeight * 0.88;

            var eff = ConfigStore.Effective;
            if (MenuSave != null) MenuSave.Visibility = eff.DisableSaveToDisk ? Visibility.Collapsed : Visibility.Visible;
            if (MenuOcr != null) MenuOcr.Visibility = eff.DisableOcr ? Visibility.Collapsed : Visibility.Visible;

            KeyDown += (s, e) =>
            {
                if (e.Key == Key.Escape) Close();
                else if (e.Key == Key.C && (Keyboard.Modifiers & ModifierKeys.Control) != 0) Copy_Click(null, null);
                else if (e.Key == Key.O && Keyboard.Modifiers == ModifierKeys.None && !ConfigStore.Effective.DisableOcr) Ocr_Click(null, null);
            };
        }

        private void ShowPinBadge(string label)
        {
            if (PinHudBadge == null || TxtPinHud == null) return;
            TxtPinHud.Text = label;
            PinHudBadge.Visibility = Visibility.Visible;
            if (_hudTimer == null)
            {
                _hudTimer = new System.Windows.Threading.DispatcherTimer { Interval = TimeSpan.FromMilliseconds(1600) };
                _hudTimer.Tick += (s, e) =>
                {
                    _hudTimer.Stop();
                    if (PinHudBadge != null) PinHudBadge.Visibility = Visibility.Collapsed;
                };
            }
            _hudTimer.Stop();
            _hudTimer.Start();
        }

        private void Frame_MouseLeftButtonDown(object sender, MouseButtonEventArgs e)
        {
            if (e.ClickCount == 2)
            {
                Close();
                return;
            }
            if (e.LeftButton == MouseButtonState.Pressed)
                DragMove();
        }

        private void Frame_MouseWheel(object sender, MouseWheelEventArgs e)
        {
            if ((Keyboard.Modifiers & ModifierKeys.Control) == ModifierKeys.Control && PinScaleTransform != null)
            {
                _scale = Math.Max(0.5, Math.Min(2.5, _scale + (e.Delta > 0 ? 0.10 : -0.10)));
                PinScaleTransform.ScaleX = _scale;
                PinScaleTransform.ScaleY = _scale;
                ShowPinBadge($"{Math.Round(_scale * 100):0}%");
                return;
            }

            double delta = e.Delta > 0 ? 0.08 : -0.08;
            Opacity = Math.Max(0.25, Math.Min(1.0, Opacity + delta));
            ShowPinBadge($"α {Math.Round(Opacity * 100):0}%");
        }

        private void Copy_Click(object sender, RoutedEventArgs e)
        {
            ScreenCaptureService.CopyToClipboard(_image);
            ShowPinBadge("✓ Copy");
        }

        private async void Ocr_Click(object sender, RoutedEventArgs e)
        {
            if (ConfigStore.Effective.DisableOcr || _image == null) return;
            try
            {
                string text = await OcrService.ExtractTextAsync(_image);
                if (!string.IsNullOrWhiteSpace(text))
                {
                    ClipboardHelper.TrySetText(text);
                    ShowPinBadge("✓ OCR");
                }
                else
                {
                    ShowPinBadge("OCR: —");
                }
            }
            catch { }
        }

        private void Save_Click(object sender, RoutedEventArgs e)
        {
            if (ConfigStore.Effective.DisableSaveToDisk) return;
            var dlg = new SaveFileDialog
            {
                Filter = "PNG Image (*.png)|*.png|WebP Image (*.webp)|*.webp|JPEG Image (*.jpg)|*.jpg|Bitmap (*.bmp)|*.bmp",
                FileName = ScreenCaptureService.BuildFileName(ConfigStore.Effective.FileNamePattern)
            };
            if (dlg.ShowDialog() == true)
                ScreenCaptureService.SaveBitmap(_image, dlg.FileName);
        }

        private void Topmost_Click(object sender, RoutedEventArgs e) => Topmost = MenuTopmost.IsChecked;
        private void Close_Click(object sender, RoutedEventArgs e) => Close();
    }
}
