using System;
using System.ComponentModel;
using System.Diagnostics;
using System.IO;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using Atlas.ScreenShot.Core;
using Atlas.ScreenShot.Localization;
using CaptureMode = Atlas.ScreenShot.Core.CaptureMode;
using WinForms = System.Windows.Forms;

namespace Atlas.ScreenShot.Views
{
    public partial class MainWindow : Window
    {
        public const string LinkedInUrl = "https://www.linkedin.com/in/sergiosantanacloud/";
        public const string Jornada365Url = "https://jornada365.cloud";
        public const string GitHubRepoUrl = "https://github.com/sesantanajr/Atlas-ScreenShot";

        private static readonly string[] AccentPresets = { "#4F6BF6", "#06B6D4", "#D99B26", "#10B981", "#8B5CF6", "#F43F5E" };
        private static readonly string[] StrokePresets = { "#EF4444", "#F97316", "#FACC15", "#22C55E", "#06B6D4", "#3B82F6", "#A855F7", "#FFFFFF" };

        private bool _loadingUi;
        private int _quickDelaySeconds;
        private UpdateReleaseInfo _pendingRelease;

        public MainWindow()
        {
            InitializeComponent();
            SourceInitialized += (s, e) => ThemeManager.ApplyWindowFrame(this);
            StateChanged += (s, e) =>
            {
                if (WindowOuterBorder != null)
                    WindowOuterBorder.BorderThickness = WindowState == WindowState.Maximized ? new Thickness(0) : new Thickness(1);
            };

            BuildSwatches(AccentSwatches, AccentPresets, hex =>
            {
                if (PolicyManager.IsSettingLocked("ThemeAccentColor") || PolicyManager.IsSettingLocked("ThemeAccentPreset")) return;
                ConfigStore.UserSettings.AccentColor = hex;
                TxtAccentHex.Text = hex;
                ConfigStore.Save();
            });
            BuildSwatches(DefaultStrokeSwatches, StrokePresets, hex =>
            {
                ConfigStore.UserSettings.StrokeColor = hex;
                ConfigStore.Save();
            });

            BindHotkeyRecorder(HkPrimary, v => ConfigStore.UserSettings.PrimaryPrintHotkey = v);
            BindHotkeyRecorder(HkRegion, v => ConfigStore.UserSettings.RegionHotkey = v);
            BindHotkeyRecorder(HkCircular, v => ConfigStore.UserSettings.CircularHotkey = v);
            BindHotkeyRecorder(HkWindow, v => ConfigStore.UserSettings.WindowHotkey = v);
            BindHotkeyRecorder(HkMonitor, v => ConfigStore.UserSettings.MonitorHotkey = v);
            BindHotkeyRecorder(HkFull, v => ConfigStore.UserSettings.FullScreenHotkey = v);
            BindHotkeyRecorder(HkDelayed, v => ConfigStore.UserSettings.DelayedCaptureHotkey = v);
            BindHotkeyRecorder(HkColorPicker, v => ConfigStore.UserSettings.ColorPickerHotkey = v);
            BindHotkeyRecorder(HkOpenApp, v => ConfigStore.UserSettings.OpenAppHotkey = v);

            RecentList.ItemsSource = App.CurrentApp?.RecentCaptures;
            if (App.CurrentApp != null)
                App.CurrentApp.RecentCaptures.CollectionChanged += (s, e) => UpdateRecentEmptyVisibility();

            Loc.LanguageChanged += RefreshLocalizedLabels;
            ThemeManager.ThemeChanged += UpdateThemeVisuals;
            PreviewKeyDown += OnWindowPreviewKeyDown;

            LoadSettingsIntoUi();
            UpdateThemeVisuals();
            UpdateRecentEmptyVisibility();
        }

        private void OnWindowPreviewKeyDown(object sender, KeyEventArgs e)
        {
            if (e.Key == Key.V && (Keyboard.Modifiers & ModifierKeys.Control) == ModifierKeys.Control && !(Keyboard.FocusedElement is TextBox))
            {
                if (Clipboard.ContainsImage())
                {
                    PasteEdit_Click(this, new RoutedEventArgs());
                    e.Handled = true;
                }
            }
        }

        private void BindHotkeyRecorder(Controls.HotkeyBox box, Action<string> assign)
        {
            box.ShortcutRecorded += val =>
            {
                if (_loadingUi) return;
                assign(val);
                ConfigStore.Save();
                RefreshLocalizedLabels();
            };
        }

        private static void BuildSwatches(StackPanel host, string[] colors, Action<string> onPick)
        {
            host.Children.Clear();
            foreach (var hex in colors)
            {
                var btn = new Button
                {
                    Width = 28,
                    Height = 28,
                    Margin = new Thickness(0, 0, 8, 0),
                    Tag = hex,
                    Cursor = Cursors.Hand,
                    ToolTip = hex
                };
                var ct = new ControlTemplate(typeof(Button));
                var bd = new FrameworkElementFactory(typeof(Border));
                bd.SetValue(Border.CornerRadiusProperty, new CornerRadius(14));
                bd.SetValue(Border.BackgroundProperty, new SolidColorBrush(AnnotationRenderer.ParseColor(hex, Colors.DodgerBlue)));
                bd.SetValue(Border.BorderBrushProperty, Brushes.White);
                bd.SetValue(Border.BorderThicknessProperty, new Thickness(2));
                ct.VisualTree = bd;
                btn.Template = ct;
                btn.Click += (s, e) => onPick((string)((Button)s).Tag);
                host.Children.Add(btn);
            }
        }

        public void NavigateToSection(string section)
        {
            if (string.IsNullOrEmpty(section)) section = "home";
            switch (section.ToLowerInvariant())
            {
                case "capture": NavCaptureSettings.IsChecked = true; break;
                case "hotkeys": NavHotkeys.IsChecked = true; break;
                case "annotations": NavAnnotations.IsChecked = true; break;
                case "appearance": NavAppearance.IsChecked = true; break;
                case "updates": NavUpdatesIntune.IsChecked = true; break;
                case "about": NavAbout.IsChecked = true; break;
                default: NavCapture.IsChecked = true; break;
            }
            ShowSectionPanel(section);
        }

        private void Nav_Checked(object sender, RoutedEventArgs e)
        {
            if (sender is RadioButton rb && rb.Tag != null)
                ShowSectionPanel(rb.Tag.ToString());
        }

        private void ShowSectionPanel(string key)
        {
            if (PanelHome == null) return;
            PanelHome.Visibility = key == "home" ? Visibility.Visible : Visibility.Collapsed;
            PanelCapture.Visibility = key == "capture" ? Visibility.Visible : Visibility.Collapsed;
            PanelHotkeys.Visibility = key == "hotkeys" ? Visibility.Visible : Visibility.Collapsed;
            PanelAnnotations.Visibility = key == "annotations" ? Visibility.Visible : Visibility.Collapsed;
            PanelAppearance.Visibility = key == "appearance" ? Visibility.Visible : Visibility.Collapsed;
            PanelUpdates.Visibility = key == "updates" ? Visibility.Visible : Visibility.Collapsed;
            PanelAbout.Visibility = key == "about" ? Visibility.Visible : Visibility.Collapsed;
        }

        public void LoadSettingsIntoUi()
        {
            _loadingUi = true;
            try
            {
                var eff = ConfigStore.Effective;

                SelectComboByTag(CmbDefaultMode, eff.DefaultCaptureMode);
                SldDefaultDelay.Value = eff.DefaultDelaySeconds;
                TxtDelayValue.Text = $"{eff.DefaultDelaySeconds}s";
                SyncQuickDelayPills(eff.DefaultDelaySeconds);
                TxtQuickStepStart.Text = eff.DefaultStepStartNumber.ToString();
                ChkQuickCursor.IsChecked = eff.IncludeCursor;

                ChkIncludeCursor.IsChecked = eff.IncludeCursor;
                ChkAutoCopy.IsChecked = eff.AutoCopyToClipboard;
                ChkAutoSave.IsChecked = eff.AutoSaveCaptures;
                TxtSaveFolder.Text = eff.SaveFolder;
                TxtFilePattern.Text = eff.FileNamePattern;
                SelectComboByTag(CmbImageFormat, eff.ImageFormat);

                ChkReplacePrintScreen.IsChecked = eff.ReplacePrintScreen;
                HkPrimary.ShortcutText = eff.PrimaryPrintHotkey;
                HkRegion.ShortcutText = eff.RegionHotkey;
                HkCircular.ShortcutText = eff.CircularHotkey;
                HkWindow.ShortcutText = eff.WindowHotkey;
                HkMonitor.ShortcutText = eff.MonitorHotkey;
                HkFull.ShortcutText = eff.FullScreenHotkey;
                HkDelayed.ShortcutText = eff.DelayedCaptureHotkey;
                HkColorPicker.ShortcutText = eff.ColorPickerHotkey;
                HkOpenApp.ShortcutText = eff.OpenAppHotkey;

                TxtDefaultStepStart.Text = eff.DefaultStepStartNumber.ToString();
                SldStrokeThickness.Value = eff.StrokeThickness;
                TxtThickValue.Text = $"{eff.StrokeThickness:0} px";
                SldDimOpacity.Value = Math.Round(eff.DimOpacity * 100);
                TxtDimValue.Text = $"{Math.Round(eff.DimOpacity * 100):0}%";
                SldBlurStrength.Value = eff.BlurStrength;
                TxtBlurValue.Text = $"{eff.BlurStrength}";
                ChkBeautyFrameDefault.IsChecked = eff.BeautyFrameByDefault;
                ChkEnableWatermark.IsChecked = eff.EnableWatermark;
                TxtWatermarkTemplate.Text = eff.WatermarkTemplate;

                SelectComboByTag(CmbLanguage, eff.Language);
                SelectComboByTag(CmbTheme, eff.ThemeMode);
                TxtAccentHex.Text = eff.AccentColor;

                ChkStartWithWindows.IsChecked = eff.StartWithWindows;
                ChkStartMinimized.IsChecked = eff.StartMinimizedInTray;
                ChkCloseToTray.IsChecked = eff.CloseToTray;
                ChkShowNotifications.IsChecked = eff.ShowNotifications;

                ChkEnableAutoUpdate.IsChecked = eff.EnableAutoUpdate;
                SelectComboByTag(CmbAutoUpdateMode, eff.AutoUpdateMode);
                SelectComboByTag(CmbUpdateChannel, eff.UpdateChannel);
                TxtUpdateInterval.Text = eff.UpdateCheckIntervalHours.ToString();

                ChkPreventUserExit.IsChecked = eff.PreventUserExit;
                ChkEnableWatchdog.IsChecked = eff.EnableWatchdogGuardian;
                ChkProtectDacl.IsChecked = eff.ProtectProcessDacl;

                if (App.CurrentApp?.PendingUpdateRelease != null && _pendingRelease == null)
                {
                    _pendingRelease = App.CurrentApp.PendingUpdateRelease;
                    TxtUpdateStatus.Text = Loc.Format("Updates_StatusAvailable", _pendingRelease.Version);
                    BtnInstallUpdate.Visibility = Visibility.Visible;
                }

                ApplyPolicyLocks();
                RefreshLocalizedLabels();
            }
            finally
            {
                _loadingUi = false;
            }
        }

        private void ApplyPolicyLocks()
        {
            CmbDefaultMode.IsEnabled = !PolicyManager.IsSettingLocked("DefaultCaptureMode");
            SldDefaultDelay.IsEnabled = !PolicyManager.IsSettingLocked("DefaultDelaySeconds");
            ChkAutoCopy.IsEnabled = !PolicyManager.IsSettingLocked("AutoCopyToClipboard");
            ChkAutoSave.IsEnabled = !PolicyManager.IsSettingLocked("AutoSaveCaptures");
            TxtSaveFolder.IsEnabled = !PolicyManager.IsSettingLocked("DefaultSaveFolder");
            CmbImageFormat.IsEnabled = !PolicyManager.IsSettingLocked("DefaultImageFormat");
            ChkReplacePrintScreen.IsEnabled = !PolicyManager.IsSettingLocked("ReplacePrintScreen");
            HkPrimary.IsEnabled = !PolicyManager.IsSettingLocked("PrimaryPrintHotkey");
            HkRegion.IsEnabled = !PolicyManager.IsSettingLocked("RegionHotkey");
            HkCircular.IsEnabled = !PolicyManager.IsSettingLocked("CircularHotkey");
            HkWindow.IsEnabled = !PolicyManager.IsSettingLocked("WindowHotkey");
            HkMonitor.IsEnabled = !PolicyManager.IsSettingLocked("MonitorHotkey");
            HkFull.IsEnabled = !PolicyManager.IsSettingLocked("FullScreenHotkey");
            HkDelayed.IsEnabled = !PolicyManager.IsSettingLocked("DelayedCaptureHotkey");
            HkColorPicker.IsEnabled = !PolicyManager.IsSettingLocked("ColorPickerHotkey");
            TxtDefaultStepStart.IsEnabled = !PolicyManager.IsSettingLocked("DefaultStepStartNumber");
            ChkEnableWatermark.IsEnabled = !PolicyManager.IsSettingLocked("EnforceWatermark");
            TxtWatermarkTemplate.IsEnabled = !PolicyManager.IsSettingLocked("WatermarkTemplate");
            CmbLanguage.IsEnabled = !PolicyManager.IsSettingLocked("AppLanguage");
            CmbTheme.IsEnabled = !PolicyManager.IsSettingLocked("AppThemeMode");
            TxtAccentHex.IsEnabled = !(PolicyManager.IsSettingLocked("ThemeAccentColor") || PolicyManager.IsSettingLocked("ThemeAccentPreset"));
            ChkStartWithWindows.IsEnabled = !PolicyManager.IsSettingLocked("StartWithWindows") && !ConfigStore.Effective.PreventUserExit;
            ChkCloseToTray.IsEnabled = !ConfigStore.Effective.PreventUserExit;
            ChkEnableAutoUpdate.IsEnabled = !PolicyManager.IsSettingLocked("EnableAutoUpdate");
            CmbAutoUpdateMode.IsEnabled = !PolicyManager.IsSettingLocked("AutoUpdateMode");
            CmbUpdateChannel.IsEnabled = !PolicyManager.IsSettingLocked("UpdateChannel");
            TxtUpdateInterval.IsEnabled = !PolicyManager.IsSettingLocked("UpdateCheckIntervalHours");
            ChkPreventUserExit.IsEnabled = !PolicyManager.IsSettingLocked("PreventUserExit");
            ChkEnableWatchdog.IsEnabled = !PolicyManager.IsSettingLocked("EnableWatchdogGuardian");
            ChkProtectDacl.IsEnabled = !PolicyManager.IsSettingLocked("ProtectProcessDacl");

            var entries = PolicyManager.GetActiveEntries();
            PolicyEntriesList.ItemsSource = entries;
            TxtNoPolicies.Visibility = entries.Count == 0 ? Visibility.Visible : Visibility.Collapsed;
            PolicyBanner.Visibility = entries.Count > 0 ? Visibility.Visible : Visibility.Collapsed;

            SidebarPolicyText.Text = entries.Count > 0 ? Loc.Get("Sidebar_PolicyActive") : Loc.Get("Sidebar_PolicyLocal");
            if (entries.Count > 0)
            {
                TxtPolicyBannerDetail.Text = PolicyManager.EnforcementMode == PolicyEnforcementMode.Enforced
                    ? Loc.Format("Policy_BannerEnforced", PolicyManager.PolicyRegistryPath)
                    : Loc.Get("Policy_BannerSeed");
            }
        }

        private void RefreshLocalizedLabels()
        {
            var eff = ConfigStore.Effective;
            TxtHomeSubtitle.Text = Loc.Format("Home_Subtitle", eff.PrimaryPrintHotkey);
            TxtAboutVersion.Text = Loc.Format("About_VersionLabel", App.AppVersion);
            TxtHeaderVersionChip.Text = $"v{App.AppVersion}";
            TxtHeaderPrintStatus.Text = eff.ReplacePrintScreen ? Loc.Get("Header_PrintActive") : Loc.Get("Header_PrintDefault");
            TxtHeaderUpdateStatus.Text = eff.EnableAutoUpdate && eff.AutoUpdateMode != "Disabled"
                ? Loc.Get("Header_AutoUpdateOn")
                : Loc.Get("Header_AutoUpdateOff");
            ChipProtected.Visibility = (eff.PreventUserExit || eff.EnableWatchdogGuardian) ? Visibility.Visible : Visibility.Collapsed;
            TxtUpdateCurrentVersion.Text = Loc.Format("Updates_CurrentVersion", App.AppVersion, SelfInstallerService.GetInstallScopeLabel());

            KbdRegion.Text = eff.PrimaryPrintHotkey;
            KbdCircular.Text = eff.CircularHotkey;
            KbdWindow.Text = eff.WindowHotkey.Replace("PrintScreen", "PrtSc");
            KbdMonitor.Text = eff.MonitorHotkey.Replace("PrintScreen", "PrtSc");
            KbdFull.Text = eff.FullScreenHotkey.Replace("PrintScreen", "PrtSc");

            SidebarPolicyText.Text = PolicyManager.HasActivePolicies ? Loc.Get("Sidebar_PolicyActive") : Loc.Get("Sidebar_PolicyLocal");
            var activeBg = TryFindResource("Brand") as Brush ?? new SolidColorBrush(Color.FromRgb(59, 130, 246));
            var mutedFg = new SolidColorBrush(Color.FromRgb(167, 180, 202));
            BtnLangPt.Background = Loc.CurrentLanguage == "pt-BR" ? activeBg : Brushes.Transparent;
            BtnLangPt.Foreground = Loc.CurrentLanguage == "pt-BR" ? Brushes.White : mutedFg;
            BtnLangEs.Background = Loc.CurrentLanguage == "es-ES" ? activeBg : Brushes.Transparent;
            BtnLangEs.Foreground = Loc.CurrentLanguage == "es-ES" ? Brushes.White : mutedFg;
            BtnLangEn.Background = Loc.CurrentLanguage == "en-US" ? activeBg : Brushes.Transparent;
            BtnLangEn.Foreground = Loc.CurrentLanguage == "en-US" ? Brushes.White : mutedFg;
        }

        private void UpdateThemeVisuals()
        {
            if (PathThemeIcon != null)
            {
                string key = ThemeManager.IsDark ? "Geo_Sun" : "Geo_Moon";
                if (TryFindResource(key) is Geometry geo)
                    PathThemeIcon.Data = geo;
            }
            if (ImgJornadaLogo != null)
            {
                string logoUri = ThemeManager.IsDark
                    ? "pack://application:,,,/AtlasScreenShot;component/Assets/j365-logo-dark.png"
                    : "pack://application:,,,/AtlasScreenShot;component/Assets/j365-blog-logo.png";
                ImgJornadaLogo.Source = new BitmapImage(new Uri(logoUri));
            }
        }

        private void UpdateRecentEmptyVisibility()
        {
            bool empty = App.CurrentApp == null || App.CurrentApp.RecentCaptures.Count == 0;
            if (RecentEmptyCard != null) RecentEmptyCard.Visibility = empty ? Visibility.Visible : Visibility.Collapsed;
            if (TxtRecentEmpty != null) TxtRecentEmpty.Visibility = empty ? Visibility.Visible : Visibility.Collapsed;
        }

        private void SyncQuickDelayPills(int sec)
        {
            _quickDelaySeconds = sec >= 10 ? 10 : sec >= 5 ? 5 : sec >= 3 ? 3 : 0;
            if (RbDelay0 != null) RbDelay0.IsChecked = _quickDelaySeconds == 0;
            if (RbDelay3 != null) RbDelay3.IsChecked = _quickDelaySeconds == 3;
            if (RbDelay5 != null) RbDelay5.IsChecked = _quickDelaySeconds == 5;
            if (RbDelay10 != null) RbDelay10.IsChecked = _quickDelaySeconds == 10;
        }

        private void QuickDelayPill_Checked(object sender, RoutedEventArgs e)
        {
            if (sender is RadioButton rb && int.TryParse(rb.Tag?.ToString(), out int d))
                _quickDelaySeconds = d;
        }

        private void QuickStepMinus_Click(object sender, RoutedEventArgs e)
        {
            int cur = int.TryParse(TxtQuickStepStart.Text, out int v) ? v : 1;
            TxtQuickStepStart.Text = AppSettings.ClampStepStart(cur - 1).ToString();
        }

        private void QuickStepPlus_Click(object sender, RoutedEventArgs e)
        {
            int cur = int.TryParse(TxtQuickStepStart.Text, out int v) ? v : 1;
            TxtQuickStepStart.Text = AppSettings.ClampStepStart(cur + 1).ToString();
        }

        private void QuickCursor_Click(object sender, RoutedEventArgs e)
        {
            if (_loadingUi) return;
            bool include = ChkQuickCursor.IsChecked == true;
            ChkIncludeCursor.IsChecked = include;
            ConfigStore.UserSettings.IncludeCursor = include;
            ConfigStore.Save();
        }

        private static void SelectComboByTag(ComboBox combo, string tag)
        {
            if (combo == null) return;
            foreach (ComboBoxItem item in combo.Items)
            {
                if (string.Equals(item.Tag?.ToString(), tag, StringComparison.OrdinalIgnoreCase))
                {
                    combo.SelectedItem = item;
                    return;
                }
            }
            if (combo.Items.Count > 0) combo.SelectedIndex = 0;
        }

        private static string GetComboTag(ComboBox combo, string fallback)
        {
            return (combo?.SelectedItem as ComboBoxItem)?.Tag?.ToString() ?? fallback;
        }

        private void ComboChanged_Handler(object sender, SelectionChangedEventArgs e) => SettingsChanged_Handler(sender, e);

        private void SettingsChanged_Handler(object sender, RoutedEventArgs e)
        {
            if (_loadingUi) return;
            var u = ConfigStore.UserSettings;
            u.DefaultCaptureMode = GetComboTag(CmbDefaultMode, "Region");
            u.IncludeCursor = ChkIncludeCursor.IsChecked == true;
            u.AutoCopyToClipboard = ChkAutoCopy.IsChecked == true;
            u.AutoSaveCaptures = ChkAutoSave.IsChecked == true;
            u.SaveFolder = TxtSaveFolder.Text?.Trim();
            u.FileNamePattern = TxtFilePattern.Text?.Trim();
            u.ImageFormat = GetComboTag(CmbImageFormat, "PNG");
            u.ReplacePrintScreen = ChkReplacePrintScreen.IsChecked == true;
            if (int.TryParse(TxtDefaultStepStart.Text, out int stepStart))
                u.DefaultStepStartNumber = AppSettings.ClampStepStart(stepStart);
            u.BeautyFrameByDefault = ChkBeautyFrameDefault.IsChecked == true;
            u.EnableWatermark = ChkEnableWatermark.IsChecked == true;
            u.WatermarkTemplate = TxtWatermarkTemplate.Text?.Trim();
            u.Language = GetComboTag(CmbLanguage, "Auto");
            u.ThemeMode = GetComboTag(CmbTheme, "System");
            u.StartWithWindows = ChkStartWithWindows.IsChecked == true;
            u.StartMinimizedInTray = ChkStartMinimized.IsChecked == true;
            u.CloseToTray = ChkCloseToTray.IsChecked == true;
            u.ShowNotifications = ChkShowNotifications.IsChecked == true;
            u.EnableAutoUpdate = ChkEnableAutoUpdate.IsChecked == true;
            u.AutoUpdateMode = GetComboTag(CmbAutoUpdateMode, "AutoInstall");
            u.UpdateChannel = GetComboTag(CmbUpdateChannel, "Stable");
            if (int.TryParse(TxtUpdateInterval.Text, out int hours))
                u.UpdateCheckIntervalHours = AppSettings.ClampUpdateInterval(hours);
            u.PreventUserExit = ChkPreventUserExit.IsChecked == true;
            u.EnableWatchdogGuardian = ChkEnableWatchdog.IsChecked == true;
            u.ProtectProcessDacl = ChkProtectDacl.IsChecked == true;

            ConfigStore.Save();
            ApplyPolicyLocks();
            RefreshLocalizedLabels();
        }

        private async void CheckUpdates_Click(object sender, RoutedEventArgs e)
        {
            BtnCheckUpdates.IsEnabled = false;
            BtnInstallUpdate.Visibility = Visibility.Collapsed;
            TxtUpdateStatus.Text = Loc.Get("Updates_StatusChecking");
            try
            {
                var result = await UpdateService.CheckForUpdatesAsync();
                if (!string.IsNullOrEmpty(result.ErrorMessage))
                {
                    TxtUpdateStatus.Text = Loc.Format("Updates_StatusError", result.ErrorMessage);
                }
                else if (result.UpdateAvailable && result.LatestRelease != null)
                {
                    _pendingRelease = result.LatestRelease;
                    TxtUpdateStatus.Text = Loc.Format("Updates_StatusAvailable", _pendingRelease.Version);
                    BtnInstallUpdate.Visibility = Visibility.Visible;
                }
                else
                {
                    TxtUpdateStatus.Text = Loc.Format("Updates_StatusUpToDate", App.AppVersion);
                }
            }
            finally
            {
                BtnCheckUpdates.IsEnabled = true;
            }
        }

        private async void InstallUpdate_Click(object sender, RoutedEventArgs e)
        {
            if (_pendingRelease == null) return;
            BtnInstallUpdate.IsEnabled = false;
            BtnCheckUpdates.IsEnabled = false;
            UpdateProgressTrack.Visibility = Visibility.Visible;
            var res = await UpdateService.DownloadAndApplyUpdateAsync(_pendingRelease, silent: true, (pct, msg) =>
            {
                Dispatcher.Invoke(() =>
                {
                    TxtUpdateStatus.Text = msg;
                    UpdateProgressFill.Width = Math.Max(20, 620.0 * pct / 100.0);
                });
            });

            if (res.Success)
            {
                App.CurrentApp?.ExitApplication(internalAuthorized: true);
            }
            else
            {
                TxtUpdateStatus.Text = Loc.Format("Updates_StatusError", res.Message);
                BtnInstallUpdate.IsEnabled = true;
                BtnCheckUpdates.IsEnabled = true;
            }
        }

        private void OpenSetupWizard_Click(object sender, RoutedEventArgs e)
        {
            var wizard = new SetupWindow { Owner = this };
            wizard.ShowDialog();
            LoadSettingsIntoUi();
        }

        private void ExportDiagnostics_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                Clipboard.SetText(SelfInstallerService.BuildDiagnosticsJson());
                MessageBox.Show(this, Loc.Get("Intune_DiagCopied"), "Atlas ScreenShot", MessageBoxButton.OK, MessageBoxImage.Information);
            }
            catch { }
        }

        private void DelaySlider_ValueChanged(object sender, RoutedPropertyChangedEventArgs<double> e)
        {
            if (_loadingUi || TxtDelayValue == null) return;
            int sec = (int)Math.Round(SldDefaultDelay.Value);
            TxtDelayValue.Text = $"{sec}s";
            ConfigStore.UserSettings.DefaultDelaySeconds = sec;
            ConfigStore.Save();
        }

        private void AnnotationSlider_ValueChanged(object sender, RoutedPropertyChangedEventArgs<double> e)
        {
            if (_loadingUi || TxtThickValue == null || TxtDimValue == null || TxtBlurValue == null) return;
            ConfigStore.UserSettings.StrokeThickness = Math.Round(SldStrokeThickness.Value);
            ConfigStore.UserSettings.DimOpacity = Math.Round(SldDimOpacity.Value) / 100.0;
            ConfigStore.UserSettings.BlurStrength = (int)Math.Round(SldBlurStrength.Value);
            TxtThickValue.Text = $"{ConfigStore.UserSettings.StrokeThickness:0} px";
            TxtDimValue.Text = $"{Math.Round(SldDimOpacity.Value):0}%";
            TxtBlurValue.Text = $"{ConfigStore.UserSettings.BlurStrength}";
            ConfigStore.Save();
        }

        private void AccentHex_LostFocus(object sender, RoutedEventArgs e)
        {
            if (_loadingUi) return;
            string normalized = AppSettings.NormalizeAccentColor(TxtAccentHex.Text);
            TxtAccentHex.Text = normalized;
            ConfigStore.UserSettings.AccentColor = normalized;
            ConfigStore.Save();
        }

        private void DefaultStepMinus_Click(object sender, RoutedEventArgs e)
        {
            int cur = int.TryParse(TxtDefaultStepStart.Text, out int v) ? v : 1;
            int next = AppSettings.ClampStepStart(cur - 1);
            TxtDefaultStepStart.Text = next.ToString();
            TxtQuickStepStart.Text = next.ToString();
            ConfigStore.UserSettings.DefaultStepStartNumber = next;
            ConfigStore.Save();
        }

        private void DefaultStepPlus_Click(object sender, RoutedEventArgs e)
        {
            int cur = int.TryParse(TxtDefaultStepStart.Text, out int v) ? v : 1;
            int next = AppSettings.ClampStepStart(cur + 1);
            TxtDefaultStepStart.Text = next.ToString();
            TxtQuickStepStart.Text = next.ToString();
            ConfigStore.UserSettings.DefaultStepStartNumber = next;
            ConfigStore.Save();
        }

        private void QuickCaptureCta_Click(object sender, RoutedEventArgs e) => StartQuickCapture(ConfigStore.Effective.GetCaptureModeEnum());
        private void ColorPicker_Click(object sender, RoutedEventArgs e) => App.CurrentApp?.StartColorPicker();

        private void PasteEdit_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                if (Clipboard.ContainsImage())
                {
                    var img = Clipboard.GetImage();
                    if (img != null)
                    {
                        new EditorWindow(img, CaptureMode.Region, ConfigStore.Effective.DefaultStepStartNumber).Show();
                        return;
                    }
                }
                MessageBox.Show(this, Loc.Get("Home_PasteEmpty"), "Atlas ScreenShot", MessageBoxButton.OK, MessageBoxImage.Information);
            }
            catch { }
        }

        private void ModeCard_Click(object sender, RoutedEventArgs e)
        {
            if (sender is Button btn && btn.Tag != null)
                StartQuickCapture(AppSettings.ParseCaptureMode(btn.Tag.ToString()));
        }

        private void StartQuickCapture(CaptureMode mode)
        {
            int delay = _quickDelaySeconds;
            int stepStart = int.TryParse(TxtQuickStepStart.Text, out int s) ? AppSettings.ClampStepStart(s) : ConfigStore.Effective.DefaultStepStartNumber;
            App.CurrentApp?.StartCapture(mode, delay, stepStart);
        }

        private void QuickLang_Click(object sender, RoutedEventArgs e)
        {
            if (PolicyManager.IsSettingLocked("AppLanguage")) return;
            if (sender is Button b && b.Tag != null)
            {
                ConfigStore.UserSettings.Language = b.Tag.ToString();
                ConfigStore.Save();
                LoadSettingsIntoUi();
            }
        }

        private void ToggleTheme_Click(object sender, RoutedEventArgs e)
        {
            if (PolicyManager.IsSettingLocked("AppThemeMode")) return;
            ConfigStore.UserSettings.ThemeMode = ThemeManager.IsDark ? "Light" : "Dark";
            ConfigStore.Save();
            LoadSettingsIntoUi();
            UpdateThemeVisuals();
        }

        private void BrowseFolder_Click(object sender, RoutedEventArgs e)
        {
            using (var dlg = new WinForms.FolderBrowserDialog { SelectedPath = ConfigStore.ResolveSaveFolder() })
            {
                if (dlg.ShowDialog() == WinForms.DialogResult.OK)
                {
                    TxtSaveFolder.Text = dlg.SelectedPath;
                    ConfigStore.UserSettings.SaveFolder = dlg.SelectedPath;
                    ConfigStore.Save();
                }
            }
        }

        private void OpenSaveFolder_Click(object sender, RoutedEventArgs e)
        {
            string folder = ConfigStore.ResolveSaveFolder();
            Directory.CreateDirectory(folder);
            OpenUrl(folder);
        }

        private void RestoreDefaultHotkeys_Click(object sender, RoutedEventArgs e)
        {
            var d = new AppSettings();
            var u = ConfigStore.UserSettings;
            u.ReplacePrintScreen = d.ReplacePrintScreen;
            u.PrimaryPrintHotkey = d.PrimaryPrintHotkey;
            u.RegionHotkey = d.RegionHotkey;
            u.CircularHotkey = d.CircularHotkey;
            u.WindowHotkey = d.WindowHotkey;
            u.MonitorHotkey = d.MonitorHotkey;
            u.FullScreenHotkey = d.FullScreenHotkey;
            u.DelayedCaptureHotkey = d.DelayedCaptureHotkey;
            u.ColorPickerHotkey = d.ColorPickerHotkey;
            u.OpenAppHotkey = d.OpenAppHotkey;
            ConfigStore.Save();
            LoadSettingsIntoUi();
        }

        private void RecentEdit_Click(object sender, RoutedEventArgs e)
        {
            if (sender is Button b && b.Tag is CaptureHistoryItem item && item.Preview != null)
                new EditorWindow(item.Preview, AppSettings.ParseCaptureMode(item.Mode), ConfigStore.Effective.DefaultStepStartNumber).Show();
        }

        private void RecentCopy_Click(object sender, RoutedEventArgs e)
        {
            if (sender is Button b && b.Tag is CaptureHistoryItem item && item.Preview != null)
                ScreenCaptureService.CopyToClipboard(item.Preview);
        }

        private void RecentPin_Click(object sender, RoutedEventArgs e)
        {
            if (ConfigStore.Effective.DisablePinToScreen) return;
            if (sender is Button b && b.Tag is CaptureHistoryItem item && item.Preview != null)
                new PinWindow(item.Preview).Show();
        }

        private void Minimize_Click(object sender, RoutedEventArgs e) => WindowState = WindowState.Minimized;
        private void Maximize_Click(object sender, RoutedEventArgs e) => WindowState = WindowState == WindowState.Maximized ? WindowState.Normal : WindowState.Maximized;
        private void CloseWindow_Click(object sender, RoutedEventArgs e) => Close();

        private void LinkedIn_Click(object sender, RoutedEventArgs e) => OpenUrl(LinkedInUrl);
        private void Blog_Click(object sender, RoutedEventArgs e) => OpenUrl(Jornada365Url);
        private void Repo_Click(object sender, RoutedEventArgs e) => OpenUrl(GitHubRepoUrl);

        private static void OpenUrl(string target)
        {
            try { Process.Start(new ProcessStartInfo(target) { UseShellExecute = true }); }
            catch { }
        }

        protected override void OnClosing(CancelEventArgs e)
        {
            if ((ConfigStore.Effective.CloseToTray || ConfigStore.Effective.PreventUserExit) && App.CurrentApp != null)
            {
                e.Cancel = true;
                Hide();
                return;
            }
            base.OnClosing(e);
        }
    }
}
