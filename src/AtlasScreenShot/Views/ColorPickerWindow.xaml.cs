using System;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using Atlas.ScreenShot.Core;

namespace Atlas.ScreenShot.Views
{
    public partial class ColorPickerWindow : Window
    {
        private readonly CapturedScreenData _screen;
        private double _scaleX = 1.0, _scaleY = 1.0;
        private string _hex = "#000000";
        private string _rgb = "rgb(0, 0, 0)";

        public string CopiedValue { get; private set; }

        public ColorPickerWindow(CapturedScreenData screen)
        {
            InitializeComponent();
            _screen = screen;
            BackdropImage.Source = screen.WpfBitmap;
            MultiMonitorHelper.PinWindowToVirtualScreen(this, _screen);
            Loaded += (s, e) => { RefreshScale(); Activate(); Focus(); };
            SizeChanged += (s, e) => RefreshScale();
            MouseMove += OnMove;
            MouseLeftButtonDown += (s, e) => { CopiedValue = _hex; ClipboardHelper.TrySetText(_hex); Close(); };
            MouseRightButtonDown += (s, e) => { CopiedValue = _rgb; ClipboardHelper.TrySetText(_rgb); Close(); };
            KeyDown += (s, e) => { if (e.Key == Key.Escape) Close(); };
        }

        private void RefreshScale()
        {
            double fbX = 1.0, fbY = 1.0;
            var src = PresentationSource.FromVisual(this);
            if (src?.CompositionTarget != null)
            {
                fbX = src.CompositionTarget.TransformToDevice.M11;
                fbY = src.CompositionTarget.TransformToDevice.M22;
            }
            MultiMonitorHelper.ComputeScaleFactors(ActualWidth, ActualHeight, _screen.VirtualWidth, _screen.VirtualHeight, fbX, fbY, out _scaleX, out _scaleY);
        }

        private void OnMove(object sender, MouseEventArgs e)
        {
            RefreshScale();
            Point pos = e.GetPosition(this);
            int px = Math.Max(0, Math.Min(_screen.VirtualWidth - 1, (int)Math.Round(pos.X * _scaleX)));
            int py = Math.Max(0, Math.Min(_screen.VirtualHeight - 1, (int)Math.Round(pos.Y * _scaleY)));
            try
            {
                if (_screen.TrySamplePixel(px, py, out byte r, out byte g, out byte b))
                {
                    _hex = $"#{r:X2}{g:X2}{b:X2}";
                    _rgb = $"rgb({r}, {g}, {b})";
                    var brush = new SolidColorBrush(Color.FromRgb(r, g, b));
                    brush.Freeze();
                    ColorPreview.Background = brush;
                    TxtHex.Text = _hex;
                    TxtRgb.Text = _rgb;
                }

                int half = 6;
                int rx = Math.Max(0, Math.Min(_screen.VirtualWidth - half * 2, px - half));
                int ry = Math.Max(0, Math.Min(_screen.VirtualHeight - half * 2, py - half));
                LoupeImage.Source = new CroppedBitmap(_screen.WpfBitmap, new Int32Rect(rx, ry, Math.Min(half * 2, _screen.VirtualWidth - rx), Math.Min(half * 2, _screen.VirtualHeight - ry)));

                var monRect = MultiMonitorHelper.GetMonitorLogicalBoundsForPoint(
                    pos, _screen.Monitors, _screen.VirtualLeft, _screen.VirtualTop, _scaleX, _scaleY, ActualWidth, ActualHeight, out _);

                double lx = pos.X + 24;
                double ly = pos.Y + 24;
                if (lx + 168 > monRect.Right - 8) lx = pos.X - 180;
                if (ly + 206 > monRect.Bottom - 8) ly = pos.Y - 214;
                var clamped = MultiMonitorHelper.ClampPopupToMonitor(lx, ly, 166, 204, monRect, 8.0);
                Canvas.SetLeft(LoupeCard, clamped.X);
                Canvas.SetTop(LoupeCard, clamped.Y);
                LoupeCard.Visibility = Visibility.Visible;
            }
            catch { }
        }
    }
}
