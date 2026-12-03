using System;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Input;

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
            Left = SystemParameters.WorkArea.Right - 270;
            Top = SystemParameters.WorkArea.Top + 24;
            KeyDown += (s, e) => { if (e.Key == Key.Escape) { _cancelled = true; Close(); } };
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
