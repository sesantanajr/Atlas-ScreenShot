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

        public PinWindow(BitmapSource image)
        {
            InitializeComponent();
            _image = image;
            PinnedImage.Source = image;
            MaxWidth = SystemParameters.PrimaryScreenWidth * 0.85;
            MaxHeight = SystemParameters.PrimaryScreenHeight * 0.85;
            KeyDown += (s, e) =>
            {
                if (e.Key == Key.Escape) Close();
                else if (e.Key == Key.C && (Keyboard.Modifiers & ModifierKeys.Control) != 0) ScreenCaptureService.CopyToClipboard(_image);
            };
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
            double delta = e.Delta > 0 ? 0.08 : -0.08;
            Opacity = Math.Max(0.25, Math.Min(1.0, Opacity + delta));
        }

        private void Copy_Click(object sender, RoutedEventArgs e) => ScreenCaptureService.CopyToClipboard(_image);

        private void Save_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new SaveFileDialog
            {
                Filter = "PNG Image (*.png)|*.png|JPEG Image (*.jpg)|*.jpg|Bitmap (*.bmp)|*.bmp",
                FileName = ScreenCaptureService.BuildFileName(ConfigStore.Effective.FileNamePattern)
            };
            if (dlg.ShowDialog() == true)
                ScreenCaptureService.SaveBitmap(_image, dlg.FileName);
        }

        private void Topmost_Click(object sender, RoutedEventArgs e) => Topmost = MenuTopmost.IsChecked;
        private void Close_Click(object sender, RoutedEventArgs e) => Close();
    }
}
