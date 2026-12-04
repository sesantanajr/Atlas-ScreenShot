using System;
using System.Diagnostics;
using System.Windows;
using Atlas.ScreenShot.Core;

namespace Atlas.ScreenShot.Views
{
    public partial class SetupWindow : Window
    {
        private string _installedExePath;
        public bool ShouldLaunchAfterClose { get; private set; }

        public SetupWindow()
        {
            InitializeComponent();
            SourceInitialized += (s, e) => ThemeManager.ApplyWindowFrame(this);
            TxtSetupVersion.Text = $"v{App.AppVersion} · Windows 10/11 x64 · MIT Open Source";
            TxtInstallScope.Text = SelfInstallerService.GetInstallScopeLabel();

            var eff = ConfigStore.Effective;
            ChkAutoStart.IsChecked = eff.StartWithWindows;
            ChkPrintScreen.IsChecked = eff.ReplacePrintScreen;
            ChkAutoUpdate.IsChecked = eff.EnableAutoUpdate;
        }

        /// <summary>Used by SnapshotRunner to render the graphical Completion state cleanly for CI verification.</summary>
        internal void ConfigureDemoComplete()
        {
            PanelStepOptions.Visibility = Visibility.Collapsed;
            PanelStepProgress.Visibility = Visibility.Collapsed;
            PanelStepComplete.Visibility = Visibility.Visible;
            BtnInstall.Visibility = Visibility.Collapsed;
            BtnCancel.Visibility = Visibility.Collapsed;
            BtnFinish.Visibility = Visibility.Visible;
            ChkFinishAutoStart.IsChecked = true;
            ChkFinishLaunchNow.IsChecked = true;
            TxtInstallScope.Text = "MSI (Program Files · Sistema) · 100%";
        }

        private async void Install_Click(object sender, RoutedEventArgs e)
        {
            PanelStepOptions.Visibility = Visibility.Collapsed;
            PanelStepProgress.Visibility = Visibility.Visible;
            BtnInstall.IsEnabled = false;
            BtnCancel.IsEnabled = false;

            var opts = new InstallOptions
            {
                StartWithWindows = ChkAutoStart.IsChecked == true,
                ReplacePrintScreen = ChkPrintScreen.IsChecked == true,
                CreateDesktopShortcut = ChkDesktop.IsChecked == true,
                EnableAutoUpdate = ChkAutoUpdate.IsChecked == true
            };

            try
            {
                _installedExePath = await SelfInstallerService.InstallAsync(opts, (pct, msg) =>
                {
                    Dispatcher.Invoke(() =>
                    {
                        TxtProgressPct.Text = $"{pct}%";
                        TxtProgressStep.Text = msg;
                        ProgressFill.Width = Math.Max(18, 560.0 * pct / 100.0);
                    });
                });

                ChkFinishAutoStart.IsChecked = opts.StartWithWindows;
                ChkFinishLaunchNow.IsChecked = true;

                PanelStepProgress.Visibility = Visibility.Collapsed;
                PanelStepComplete.Visibility = Visibility.Visible;
                BtnInstall.Visibility = Visibility.Collapsed;
                BtnCancel.Visibility = Visibility.Collapsed;
                BtnFinish.Visibility = Visibility.Visible;
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, ex.Message, "Atlas ScreenShot", MessageBoxButton.OK, MessageBoxImage.Error);
                PanelStepProgress.Visibility = Visibility.Collapsed;
                PanelStepOptions.Visibility = Visibility.Visible;
                BtnInstall.IsEnabled = true;
                BtnCancel.IsEnabled = true;
            }
        }

        private void Finish_Click(object sender, RoutedEventArgs e)
        {
            if (!PolicyManager.IsSettingLocked("StartWithWindows"))
            {
                ConfigStore.UserSettings.StartWithWindows = ChkFinishAutoStart.IsChecked == true;
                ConfigStore.Save();
                StartupManager.SyncWithSettings();
            }

            ShouldLaunchAfterClose = ChkFinishLaunchNow.IsChecked == true;
            if (ShouldLaunchAfterClose && !string.IsNullOrEmpty(_installedExePath))
            {
                string currentExe = Environment.ProcessPath ?? Process.GetCurrentProcess().MainModule?.FileName ?? string.Empty;
                if (!string.Equals(currentExe, _installedExePath, StringComparison.OrdinalIgnoreCase))
                {
                    try { Process.Start(new ProcessStartInfo(_installedExePath) { UseShellExecute = true }); } catch { }
                }
            }
            DialogResult = true;
            Close();
        }

        private void Cancel_Click(object sender, RoutedEventArgs e)
        {
            DialogResult = false;
            Close();
        }
    }
}
