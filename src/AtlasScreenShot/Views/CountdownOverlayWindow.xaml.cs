using System;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Input;
using Atlas.ScreenShot.Core;

namespace Atlas.ScreenShot.Views
{
    public partial class CountdownOverlayWindow : Window
    {
        private readonly int _seconds;
        private bool _cancelled;

        public CountdownOverlayWindow(int seconds)
        {
            InitializeComponent();
            _seconds = Math.Max(1, seconds);
            TxtSeconds.Text = _seconds.ToString();
            PositionOnActiveMonitor();
            KeyDown += (s, e) => { if (e.Key == Key.Escape) { _cancelled = true; Close(); } };
        }

        private void PositionOnActiveMonitor()
        {
            try
            {
                if (NativeMethods.GetCursorPos(out var pt))
                {
                    var monitors = NativeMethods.EnumerateMonitors();
                    foreach (var m in monitors)
                    {
                        if (pt.X >= m.PhysicalBounds.Left && pt.X < m.PhysicalBounds.Right &&
                            pt.Y >= m.PhysicalBounds.Top && pt.Y < m.PhysicalBounds.Bottom)
                        {
                            double scaleX = Math.Max(1.0, m.DpiX / 96.0);
                            double scaleY = Math.Max(1.0, m.DpiY / 96.0);
                            Left = (m.WorkBounds.Right / scaleX) - 270;
                            Top = (m.WorkBounds.Top / scaleY) + 24;
                            return;
                        }
                    }
                }
            }
            catch { }

            Left = SystemParameters.WorkArea.Right - 270;
            Top = SystemParameters.WorkArea.Top + 24;
        }

        public async Task<bool> RunCountdownAsync()
        {
            Show();
            for (int remaining = _seconds; remaining >= 1; remaining--)
            {
                if (_cancelled) return false;
                TxtSeconds.Text = remaining.ToString();
                for (int step = 0; step < 10; step++)
                {
                    if (_cancelled) return false;
                    await Task.Delay(100);
                }
            }
            Hide();
            Close();
            return !_cancelled;
        }

        private void Cancel_Click(object sender, RoutedEventArgs e)
        {
            _cancelled = true;
            Close();
        }
    }
}
