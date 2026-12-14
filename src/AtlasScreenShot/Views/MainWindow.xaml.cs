using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Threading.Tasks;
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

        private static readonly string[] AccentPresets = { "#4F6BF6", "#06B6D4", "#10B981", "#8B5CF6", "#F43F5E", "#D99B26", "#F97316", "#6366F1", "#64748B" };
        private static readonly string[] StrokePresets = { "#EF4444", "#F97316", "#FACC15", "#22C55E", "#06B6D4", "#3B82F6", "#A855F7", "#FFFFFF" };
        private static readonly BitmapImage DefaultBrandLogo = LoadPackLogo("pack://application:,,,/AtlasScreenShot;component/Assets/app-256.png");

        // True until the constructor has loaded the settings. While InitializeComponent applies the XAML, WPF raises
        // ValueChanged (a Slider's Minimum moves its Value) and Checked (IsChecked="True"): those handlers saved the
        // placeholder values over the user's settings (JPEG quality 50, stroke 1 px, dim 20%, blur 4, delay 0 s).
        private bool _loadingUi = true;
        private int _quickDelaySeconds;
        private UpdateReleaseInfo _pendingRelease;
        private Point _recentDragStart;
        private CaptureHistoryItem _recentDragItem;
        private System.Windows.Threading.DispatcherTimer _toastTimer;
        private readonly List<Tuple<string, Border>> _accentSwatchDots = new List<Tuple<string, Border>>();
        private readonly List<Tuple<string, Border>> _strokeSwatchDots = new List<Tuple<string, Border>>();

        public MainWindow()
        {
            InitializeComponent();
            SourceInitialized += (s, e) => ThemeManager.ApplyWindowFrame(this);
            StateChanged += (s, e) => ApplyMaximizedInset();
            DpiChanged += (s, e) => ApplyMaximizedInset();
            // Any of these changes the room left for the navigation pills (window width, company badge, support button, language)
            HeaderGrid.SizeChanged += (s, e) => UpdateTopNavDensity();
            HeaderBrand.SizeChanged += (s, e) => UpdateTopNavDensity();
            HeaderQuickControls.SizeChanged += (s, e) => UpdateTopNavDensity();
            TopNavContainer.SizeChanged += (s, e) => UpdateTopNavDensity();

            BuildSwatches(AccentSwatches, AccentPresets, _accentSwatchDots, hex =>
            {
                if (PolicyManager.IsSettingLocked("ThemeAccentColor") || PolicyManager.IsSettingLocked("ThemeAccentPreset")) return;
                ConfigStore.UserSettings.AccentColor = hex;
                TxtAccentHex.Text = hex;
                HighlightSwatchDots(_accentSwatchDots, hex);
                ConfigStore.Save();
            });
            BuildSwatches(DefaultStrokeSwatches, StrokePresets, _strokeSwatchDots, hex =>
            {
                if (PolicyManager.IsSettingLocked("DefaultStrokeColor")) return;
                ConfigStore.UserSettings.StrokeColor = hex;
                HighlightSwatchDots(_strokeSwatchDots, hex);
                ConfigStore.Save();
            });

            BindHotkeyRecorder(HkPrimary, "PrimaryPrintHotkey", v => ConfigStore.UserSettings.PrimaryPrintHotkey = v);
            BindHotkeyRecorder(HkRegion, "RegionHotkey", v => ConfigStore.UserSettings.RegionHotkey = v);
            BindHotkeyRecorder(HkCircular, "CircularHotkey", v => ConfigStore.UserSettings.CircularHotkey = v);
            BindHotkeyRecorder(HkFreeform, "FreeformHotkey", v => ConfigStore.UserSettings.FreeformHotkey = v);
            BindHotkeyRecorder(HkRepeatRegion, "RepeatLastRegionHotkey", v => ConfigStore.UserSettings.RepeatLastRegionHotkey = v);
            BindHotkeyRecorder(HkWindow, "WindowHotkey", v => ConfigStore.UserSettings.WindowHotkey = v);
            BindHotkeyRecorder(HkMonitor, "MonitorHotkey", v => ConfigStore.UserSettings.MonitorHotkey = v);
            BindHotkeyRecorder(HkFull, "FullScreenHotkey", v => ConfigStore.UserSettings.FullScreenHotkey = v);
            BindHotkeyRecorder(HkDelayed, "DelayedCaptureHotkey", v => ConfigStore.UserSettings.DelayedCaptureHotkey = v);
            BindHotkeyRecorder(HkQuickOcr, "QuickOcrHotkey", v => ConfigStore.UserSettings.QuickOcrHotkey = v);
            BindHotkeyRecorder(HkColorPicker, "ColorPickerHotkey", v => ConfigStore.UserSettings.ColorPickerHotkey = v);
            BindHotkeyRecorder(HkOpenApp, "OpenAppHotkey", v => ConfigStore.UserSettings.OpenAppHotkey = v);

            HotkeyManager.DiagnosticKeyObserved += OnDiagnosticKeyObserved;
            Closed += (s, e) =>
            {
                HotkeyManager.IsDiagnosticListening = false;
                HotkeyManager.DiagnosticKeyObserved -= OnDiagnosticKeyObserved;
            };
            // The key test reads every key press and pauses the shortcuts: it must not outlive the window being on screen
            // (closing the window only hides it in the tray).
            IsVisibleChanged += (s, e) =>
            {
                if (!IsVisible && HotkeyManager.IsDiagnosticListening) StopHotkeyDiagnostic();
            };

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

        private void BindHotkeyRecorder(Controls.HotkeyBox box, string policyKey, Action<string> assign)
        {
            box.ShortcutRecorded += val =>
            {
                if (_loadingUi || PolicyManager.IsSettingLocked(policyKey)) return;
                assign(val);
                ConfigStore.Save();
                RefreshLocalizedLabels();
            };
        }

        private static void BuildSwatches(StackPanel host, string[] colors, List<Tuple<string, Border>> registry, Action<string> onPick)
        {
            host.Children.Clear();
            registry.Clear();
            foreach (var hex in colors)
            {
                var dot = new Border
                {
                    Width = 18,
                    Height = 18,
                    CornerRadius = new CornerRadius(9),
                    Background = new SolidColorBrush(AnnotationRenderer.ParseColor(hex, Colors.DodgerBlue)),
                    BorderBrush = new SolidColorBrush(Color.FromArgb(120, 148, 163, 184)),
                    BorderThickness = new Thickness(1.2)
                };
                var btn = new Button
                {
                    Width = 25,
                    Height = 25,
                    Margin = new Thickness(0, 0, 5, 0),
                    Tag = hex,
                    Cursor = Cursors.Hand,
                    ToolTip = hex,
                    Background = Brushes.Transparent,
                    BorderThickness = new Thickness(0),
                    Content = dot
                };
                var ct = new ControlTemplate(typeof(Button));
                var cp = new FrameworkElementFactory(typeof(ContentPresenter));
                cp.SetValue(HorizontalAlignmentProperty, HorizontalAlignment.Center);
                cp.SetValue(VerticalAlignmentProperty, VerticalAlignment.Center);
                ct.VisualTree = cp;
                btn.Template = ct;
                btn.Click += (s, e) => onPick((string)((Button)s).Tag);
                registry.Add(Tuple.Create(hex, dot));
                host.Children.Add(btn);
            }
        }

        private static void HighlightSwatchDots(List<Tuple<string, Border>> registry, string activeHex)
        {
            foreach (var pair in registry)
            {
                bool active = string.Equals(pair.Item1, activeHex, StringComparison.OrdinalIgnoreCase);
                pair.Item2.Width = active ? 22 : 18;
                pair.Item2.Height = active ? 22 : 18;
                pair.Item2.CornerRadius = new CornerRadius(active ? 11 : 9);
                pair.Item2.BorderBrush = active
                    ? (ThemeManager.IsDark ? Brushes.White : new SolidColorBrush(Color.FromRgb(15, 23, 42)))
                    : new SolidColorBrush(Color.FromArgb(120, 148, 163, 184));
                pair.Item2.BorderThickness = new Thickness(active ? 2.2 : 1.2);
            }
        }

        private void ShowHubToast(string message)
        {
            if (HubToast == null || TxtHubToast == null || string.IsNullOrWhiteSpace(message)) return;
            TxtHubToast.Text = message;
            HubToast.Visibility = Visibility.Visible;
            if (_toastTimer == null)
            {
                _toastTimer = new System.Windows.Threading.DispatcherTimer { Interval = TimeSpan.FromMilliseconds(2600) };
                _toastTimer.Tick += (s, e) =>
                {
                    _toastTimer.Stop();
                    if (HubToast != null) HubToast.Visibility = Visibility.Collapsed;
                };
            }
            _toastTimer.Stop();
            _toastTimer.Start();
        }

        public void NavigateToSection(string section)
        {
            if (PolicyManager.IsKioskLockedUi)
                section = "home";
            else if (string.IsNullOrEmpty(section))
                section = "home";

            string normalized = section.ToLowerInvariant();
            if (normalized == "annotations" || normalized == "appearance") normalized = "capture";
            if (normalized == "identity")
            {
                normalized = "capture";
                if (SubNavIdentity != null) SubNavIdentity.IsChecked = true;
            }

            switch (normalized)
            {
                case "capture": NavCaptureSettings.IsChecked = true; break;
                case "hotkeys": NavHotkeys.IsChecked = true; break;
                case "updates": NavUpdatesIntune.IsChecked = true; break;
                case "about": NavAbout.IsChecked = true; break;
                default: NavCapture.IsChecked = true; normalized = "home"; break;
            }
            ShowSectionPanel(normalized);
        }

        private void SettingsSubNav_Checked(object sender, RoutedEventArgs e)
        {
            if (SubPanelGeneral == null || SubPanelIdentity == null || !(sender is RadioButton rb)) return;
            bool isIdentity = string.Equals(rb.Tag?.ToString(), "identity", StringComparison.OrdinalIgnoreCase);
            SubPanelGeneral.Visibility = isIdentity ? Visibility.Collapsed : Visibility.Visible;
            SubPanelIdentity.Visibility = isIdentity ? Visibility.Visible : Visibility.Collapsed;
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
                SelectComboByTag(CmbPostWorkflow, eff.PostCaptureWorkflow);
                SyncQuickWorkflowPills(eff.PostCaptureWorkflow);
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
                if (SldJpegQuality != null) SldJpegQuality.Value = eff.JpegQuality;
                if (TxtJpegQualityValue != null) TxtJpegQualityValue.Text = $"{eff.JpegQuality}%";
                SelectComboByTag(CmbStudioBackdrop, eff.DefaultStudioBackdrop);

                ChkReplacePrintScreen.IsChecked = eff.ReplacePrintScreen;
                ChkForcePrintScreen.IsChecked = eff.ForcePrintScreenKey;
                ChkAllowPrintFallbacks.IsChecked = eff.AllowPrintScreenFallbacks;
                ChkInterceptWinShiftS.IsChecked = eff.InterceptWinShiftS;
                HkPrimary.ShortcutText = eff.PrimaryPrintHotkey;
                HkRegion.ShortcutText = eff.RegionHotkey;
                HkCircular.ShortcutText = eff.CircularHotkey;
                HkFreeform.ShortcutText = eff.FreeformHotkey;
                HkRepeatRegion.ShortcutText = eff.RepeatLastRegionHotkey;
                HkWindow.ShortcutText = eff.WindowHotkey;
                HkMonitor.ShortcutText = eff.MonitorHotkey;
                HkFull.ShortcutText = eff.FullScreenHotkey;
                HkDelayed.ShortcutText = eff.DelayedCaptureHotkey;
                HkQuickOcr.ShortcutText = eff.QuickOcrHotkey;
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
                HighlightSwatchDots(_accentSwatchDots, eff.AccentColor);
                HighlightSwatchDots(_strokeSwatchDots, eff.StrokeColor);

                ChkStartWithWindows.IsChecked = eff.StartWithWindows;
                ChkStartMinimized.IsChecked = eff.StartMinimizedInTray;
                ChkCloseToTray.IsChecked = eff.CloseToTray;
                ChkShowNotifications.IsChecked = eff.ShowNotifications;

                TxtCustomBrandName.Text = eff.CompanyName;
                TxtCustomSubtitle.Text = eff.CustomAppSubtitle;
                TxtCustomLogoPath.Text = eff.CustomLogoPath;
                TxtCustomSupportLabel.Text = eff.CustomSupportLabel;
                TxtCustomSupportUrl.Text = eff.CustomSupportUrl;
                SelectComboByTag(CmbTrayClickAction, eff.TrayClickAction);
                ChkAlwaysShowTray.IsChecked = eff.AlwaysShowTrayIcon;
                ChkAlwaysShowTraySecurity.IsChecked = eff.AlwaysShowTrayIcon;
                ChkShowLoupe.IsChecked = eff.ShowMagnifierLoupe;
                ChkShowCrosshair.IsChecked = eff.ShowCrosshairGuides;
                ChkPlaySound.IsChecked = eff.PlayCaptureSound;

                ChkEnableAutoUpdate.IsChecked = eff.EnableAutoUpdate;
                SelectComboByTag(CmbAutoUpdateMode, eff.AutoUpdateMode);
                TxtUpdateInterval.Text = eff.UpdateCheckIntervalHours.ToString();

                SelectComboByTag(CmbProtectionProfile, eff.ProtectionProfile.ToString());
                ChkPreventUserExit.IsChecked = eff.PreventUserExit;
                ChkEnableWatchdog.IsChecked = eff.EnableWatchdogGuardian;
                ChkProtectDacl.IsChecked = eff.ProtectProcessDacl;

                if (App.CurrentApp?.PendingUpdateRelease != null && _pendingRelease == null)
                {
                    _pendingRelease = App.CurrentApp.PendingUpdateRelease;
                    TxtUpdateStatus.Text = App.CurrentApp.AutoUpdateWaitingForIdle
                        ? Loc.Format("Updates_StatusSilentWhenIdle", _pendingRelease.Version)
                        : Loc.Format("Updates_StatusAvailable", _pendingRelease.Version);
                    BtnInstallUpdate.Visibility = Visibility.Visible;
                }
                else if (_pendingRelease == null)
                {
                    string machineStatus = DescribeMachineUpdaterStatus();
                    if (!string.IsNullOrEmpty(machineStatus)) TxtUpdateStatus.Text = machineStatus;
                }

                ApplyEnterpriseBranding(eff);
                ApplyPolicyLocks();
                RefreshLocalizedLabels();
            }
            finally
            {
                _loadingUi = false;
            }
        }

        private void ApplyEnterpriseBranding(AppSettings eff)
        {
            bool hasCompany = !string.IsNullOrWhiteSpace(eff.CompanyName);
            BorderCompanyBadge.Visibility = hasCompany ? Visibility.Visible : Visibility.Collapsed;
            TxtCompanyBadge.Text = hasCompany ? eff.CompanyName.Trim() : string.Empty;

            if (!string.IsNullOrWhiteSpace(eff.CustomAppSubtitle))
                TxtBrandSubtitle.Text = eff.CustomAppSubtitle.Trim();
            else if (hasCompany && PolicyManager.HasActivePolicies)
                TxtBrandSubtitle.Text = Loc.Format("Header_EnterpriseSubtitle", eff.CompanyName.Trim());
            else
                TxtBrandSubtitle.Text = Loc.Get("App_Subtitle");

            if (TxtProfileModeBadge != null)
            {
                TxtProfileModeBadge.Text = PolicyManager.IsKioskLockedUi
                    ? Loc.Get("Header_ModeKiosk")
                    : PolicyManager.HasActivePolicies
                        ? Loc.Get("Header_ModeCorporate")
                        : Loc.Get("Header_ModePersonal");
            }

            ImgBrandLogo.Source = TryLoadCustomLogo(eff.CustomLogoPath) ?? DefaultBrandLogo;

            bool hasSupport = !string.IsNullOrWhiteSpace(eff.CustomSupportUrl);
            BtnHeaderSupport.Visibility = hasSupport ? Visibility.Visible : Visibility.Collapsed;
            TxtHeaderSupport.Text = !string.IsNullOrWhiteSpace(eff.CustomSupportLabel)
                ? eff.CustomSupportLabel.Trim()
                : Loc.Get("Header_SupportDefault");

            bool kiosk = PolicyManager.IsKioskLockedUi;
            if (TopNavContainer != null) TopNavContainer.Visibility = kiosk ? Visibility.Collapsed : Visibility.Visible;
            if (kiosk && PanelHome != null && PanelHome.Visibility != Visibility.Visible)
                ShowSectionPanel("home");

            CardGitHubUpdates.Visibility = eff.HideUpdateSettings ? Visibility.Collapsed : Visibility.Visible;
            CardManagedUpdatesNotice.Visibility = eff.HideUpdateSettings ? Visibility.Visible : Visibility.Collapsed;
            NavAbout.Visibility = (eff.HideAboutSection || kiosk) ? Visibility.Collapsed : Visibility.Visible;
            BtnHomeQuickOcr.Visibility = eff.DisableOcr ? Visibility.Collapsed : Visibility.Visible;
            if (BtnOpenSaveFolder != null) BtnOpenSaveFolder.Visibility = eff.DisableSaveToDisk ? Visibility.Collapsed : Visibility.Visible;
            if (RbWfSave != null) RbWfSave.Visibility = eff.DisableSaveToDisk ? Visibility.Collapsed : Visibility.Visible;

            if (hasCompany)
                TxtCorporateBrandingStatus.Text = Loc.Format("Policy_BrandingActive", eff.CompanyName.Trim());
            else
                TxtCorporateBrandingStatus.Text = string.Empty;
        }

        private static BitmapImage LoadPackLogo(string packUri)
        {
            try
            {
                var bmp = new BitmapImage();
                bmp.BeginInit();
                bmp.UriSource = new Uri(packUri);
                bmp.CacheOption = BitmapCacheOption.OnLoad;
                bmp.EndInit();
                bmp.Freeze();
                return bmp;
            }
            catch { return null; }
        }

        private static BitmapImage TryLoadCustomLogo(string rawPath)
        {
            string safeLocalPath = ClipboardHelper.NormalizeSafeLocalImagePath(rawPath);
            if (string.IsNullOrEmpty(safeLocalPath)) return null;
            try
            {
                var bmp = new BitmapImage();
                bmp.BeginInit();
                bmp.CacheOption = BitmapCacheOption.OnLoad;
                bmp.DecodePixelWidth = 64;
                bmp.UriSource = new Uri(safeLocalPath, UriKind.Absolute);
                bmp.EndInit();
                bmp.Freeze();
                return bmp;
            }
            catch
            {
                return null;
            }
        }

        private void ApplyPolicyLocks()
        {
            CmbDefaultMode.IsEnabled = !PolicyManager.IsSettingLocked("DefaultCaptureMode");
            CmbPostWorkflow.IsEnabled = !PolicyManager.IsSettingLocked("PostCaptureWorkflow");
            bool wfLocked = PolicyManager.IsSettingLocked("PostCaptureWorkflow");
            RbWfAnnotate.IsEnabled = !wfLocked;
            RbWfCopy.IsEnabled = !wfLocked;
            RbWfSave.IsEnabled = !wfLocked;
            RbWfStudio.IsEnabled = !wfLocked;

            SldDefaultDelay.IsEnabled = !PolicyManager.IsSettingLocked("DefaultDelaySeconds");
            bool delayLocked = PolicyManager.IsSettingLocked("DefaultDelaySeconds");
            if (RbDelay0 != null) RbDelay0.IsEnabled = !delayLocked;
            if (RbDelay3 != null) RbDelay3.IsEnabled = !delayLocked;
            if (RbDelay5 != null) RbDelay5.IsEnabled = !delayLocked;
            if (RbDelay10 != null) RbDelay10.IsEnabled = !delayLocked;

            ChkAutoCopy.IsEnabled = !PolicyManager.IsSettingLocked("AutoCopyToClipboard");
            bool saveDisabled = ConfigStore.Effective.DisableSaveToDisk;
            ChkAutoSave.IsEnabled = !PolicyManager.IsSettingLocked("AutoSaveCaptures") && !saveDisabled;
            TxtSaveFolder.IsEnabled = !PolicyManager.IsSettingLocked("DefaultSaveFolder") && !saveDisabled;
            if (BtnBrowseSaveFolder != null) BtnBrowseSaveFolder.IsEnabled = !PolicyManager.IsSettingLocked("DefaultSaveFolder") && !saveDisabled;
            TxtFilePattern.IsEnabled = !PolicyManager.IsSettingLocked("DefaultFileNamePattern") && !saveDisabled;
            CmbImageFormat.IsEnabled = !PolicyManager.IsSettingLocked("DefaultImageFormat") && !saveDisabled;
            if (SldJpegQuality != null) SldJpegQuality.IsEnabled = !PolicyManager.IsSettingLocked("JpegQuality") && !saveDisabled;
            CmbStudioBackdrop.IsEnabled = !PolicyManager.IsSettingLocked("DefaultStudioBackdrop");

            ChkReplacePrintScreen.IsEnabled = !PolicyManager.IsSettingLocked("ReplacePrintScreen");
            ChkForcePrintScreen.IsEnabled = !PolicyManager.IsSettingLocked("ForcePrintScreenKey");
            ChkAllowPrintFallbacks.IsEnabled = !PolicyManager.IsSettingLocked("AllowPrintScreenFallbacks");
            ChkInterceptWinShiftS.IsEnabled = !PolicyManager.IsSettingLocked("InterceptWinShiftS");
            HkPrimary.IsEnabled = !PolicyManager.IsSettingLocked("PrimaryPrintHotkey");
            HkRegion.IsEnabled = !PolicyManager.IsSettingLocked("RegionHotkey");
            HkCircular.IsEnabled = !PolicyManager.IsSettingLocked("CircularHotkey");
            HkFreeform.IsEnabled = !PolicyManager.IsSettingLocked("FreeformHotkey");
            HkRepeatRegion.IsEnabled = !PolicyManager.IsSettingLocked("RepeatLastRegionHotkey");
            HkWindow.IsEnabled = !PolicyManager.IsSettingLocked("WindowHotkey");
            HkMonitor.IsEnabled = !PolicyManager.IsSettingLocked("MonitorHotkey");
            HkFull.IsEnabled = !PolicyManager.IsSettingLocked("FullScreenHotkey");
            HkDelayed.IsEnabled = !PolicyManager.IsSettingLocked("DelayedCaptureHotkey");
            HkQuickOcr.IsEnabled = !PolicyManager.IsSettingLocked("QuickOcrHotkey") && !ConfigStore.Effective.DisableOcr;
            HkColorPicker.IsEnabled = !PolicyManager.IsSettingLocked("ColorPickerHotkey");
            HkOpenApp.IsEnabled = !PolicyManager.IsSettingLocked("OpenAppHotkey");

            bool allHotkeysLocked = PolicyManager.IsSettingLocked("LockHotkeys") && ConfigStore.Effective.LockHotkeys;
            if (BorderHotkeysLockedNotice != null)
                BorderHotkeysLockedNotice.Visibility = allHotkeysLocked ? Visibility.Visible : Visibility.Collapsed;
            if (BtnPresetDesktop != null) BtnPresetDesktop.IsEnabled = !allHotkeysLocked;
            if (BtnPresetFnPrint != null) BtnPresetFnPrint.IsEnabled = !allHotkeysLocked;
            if (BtnPresetNotebook != null) BtnPresetNotebook.IsEnabled = !allHotkeysLocked;
            if (BtnRestoreHotkeys != null) BtnRestoreHotkeys.IsEnabled = !allHotkeysLocked;

            bool stepLocked = PolicyManager.IsSettingLocked("DefaultStepStartNumber");
            TxtDefaultStepStart.IsEnabled = !stepLocked;
            if (TxtQuickStepStart != null) TxtQuickStepStart.IsEnabled = !stepLocked;
            SldStrokeThickness.IsEnabled = !PolicyManager.IsSettingLocked("DefaultStrokeThickness");
            DefaultStrokeSwatches.IsEnabled = !PolicyManager.IsSettingLocked("DefaultStrokeColor");
            ChkBeautyFrameDefault.IsEnabled = !PolicyManager.IsSettingLocked("BeautyFrameByDefault");
            SldBlurStrength.IsEnabled = !PolicyManager.IsSettingLocked("BlurStrength");
            SldDimOpacity.IsEnabled = !PolicyManager.IsSettingLocked("DimOpacityPercent");
            ChkEnableWatermark.IsEnabled = !PolicyManager.IsSettingLocked("EnforceWatermark");
            TxtWatermarkTemplate.IsEnabled = !PolicyManager.IsSettingLocked("WatermarkTemplate");
            CmbLanguage.IsEnabled = !PolicyManager.IsSettingLocked("AppLanguage");
            CmbTheme.IsEnabled = !PolicyManager.IsSettingLocked("AppThemeMode");
            bool accentLocked = PolicyManager.IsSettingLocked("ThemeAccentColor") || PolicyManager.IsSettingLocked("ThemeAccentPreset");
            TxtAccentHex.IsEnabled = !accentLocked;
            AccentSwatches.IsEnabled = !accentLocked;
            ChkStartWithWindows.IsEnabled = !PolicyManager.IsSettingLocked("StartWithWindows") && !ConfigStore.Effective.PreventUserExit;
            ChkCloseToTray.IsEnabled = !ConfigStore.Effective.PreventUserExit;
            ChkEnableAutoUpdate.IsEnabled = !PolicyManager.IsSettingLocked("EnableAutoUpdate");
            CmbAutoUpdateMode.IsEnabled = !PolicyManager.IsSettingLocked("AutoUpdateMode");
            TxtUpdateInterval.IsEnabled = !PolicyManager.IsSettingLocked("UpdateCheckIntervalHours");
            if (CmbProtectionProfile != null)
                CmbProtectionProfile.IsEnabled = !PolicyManager.IsSettingLocked("ProtectionProfile") && !PolicyManager.IsSettingLocked("PreventUserExit");
            ChkPreventUserExit.IsEnabled = !PolicyManager.IsSettingLocked("PreventUserExit");
            ChkEnableWatchdog.IsEnabled = !PolicyManager.IsSettingLocked("EnableWatchdogGuardian");
            ChkProtectDacl.IsEnabled = !PolicyManager.IsSettingLocked("ProtectProcessDacl");
            bool trayVisLocked = PolicyManager.IsSettingLocked("AlwaysShowTrayIcon");
            ChkAlwaysShowTray.IsEnabled = !trayVisLocked;
            ChkAlwaysShowTraySecurity.IsEnabled = !trayVisLocked;

            TxtCustomBrandName.IsEnabled = !PolicyManager.IsSettingLocked("CompanyName");
            TxtCustomSubtitle.IsEnabled = !PolicyManager.IsSettingLocked("CustomAppSubtitle");
            bool logoLocked = PolicyManager.IsSettingLocked("CustomLogoPath");
            TxtCustomLogoPath.IsEnabled = !logoLocked;
            BtnBrowseLogo.IsEnabled = !logoLocked;
            BtnClearLogo.IsEnabled = !logoLocked;
            TxtCustomSupportLabel.IsEnabled = !PolicyManager.IsSettingLocked("CustomSupportLabel");
            TxtCustomSupportUrl.IsEnabled = !PolicyManager.IsSettingLocked("CustomSupportUrl");
            CmbTrayClickAction.IsEnabled = !PolicyManager.IsSettingLocked("TrayClickAction");
            ChkShowLoupe.IsEnabled = !PolicyManager.IsSettingLocked("ShowMagnifierLoupe");
            ChkShowCrosshair.IsEnabled = !PolicyManager.IsSettingLocked("ShowCrosshairGuides");
            ChkPlaySound.IsEnabled = !PolicyManager.IsSettingLocked("PlayCaptureSound");

            var entries = PolicyManager.GetActiveEntries();
            PolicyEntriesList.ItemsSource = entries;
            TxtNoPolicies.Visibility = entries.Count == 0 ? Visibility.Visible : Visibility.Collapsed;
            PolicyBanner.Visibility = entries.Count > 0 ? Visibility.Visible : Visibility.Collapsed;

            if (entries.Count > 0)
            {
                TxtPolicyCountChip.Text = Loc.Format("Policy_CountChip", entries.Count);
                TxtPolicyBannerDetail.Text = PolicyManager.IsKioskLockedUi
                    ? $"{Loc.Get("Header_ModeKiosk")} · {PolicyManager.PolicyRegistryPath}"
                    : PolicyManager.IsEnforcing
                        ? Loc.Format("Policy_BannerEnforced", PolicyManager.PolicyRegistryPath)
                        : Loc.Get("Policy_BannerSeed");
            }
        }

        private void RefreshLocalizedLabels()
        {
            var eff = ConfigStore.Effective;
            string shortPrimary = ShortenKbd(eff.PrimaryPrintHotkey);
            TxtHomeSubtitle.Text = Loc.Format("Home_Subtitle", eff.PrimaryPrintHotkey);
            TxtPrimaryCtaKbd.Text = shortPrimary;
            TxtAboutVersion.Text = Loc.Format("About_VersionLabel", App.AppVersion);
            TxtHeaderVersionChip.Text = $"v{App.AppVersion}";
            TxtHeaderPrintStatus.Text = shortPrimary;
            ChipProtected.Visibility = (eff.PreventUserExit || eff.EnableWatchdogGuardian) ? Visibility.Visible : Visibility.Collapsed;
            TxtUpdateCurrentVersion.Text = Loc.Format("Updates_CurrentVersion", App.AppVersion, SelfInstallerService.GetInstallScopeLabel());

            TxtHotkeyEngineBadge.Text = HotkeyManager.LastEngineSummary;
            TxtHomeEngineTip.Text = Loc.Format("Home_EngineStatusTip", eff.PrimaryPrintHotkey, eff.QuickOcrHotkey, HotkeyManager.LastEngineSummary);

            KbdRegion.Text = shortPrimary;
            KbdCircular.Text = ShortenKbd(eff.CircularHotkey);
            KbdWindow.Text = ShortenKbd(eff.WindowHotkey);
            KbdMonitor.Text = ShortenKbd(eff.MonitorHotkey);
            KbdFull.Text = ShortenKbd(eff.FullScreenHotkey);
            if (KbdFreeform != null) KbdFreeform.Text = ShortenKbd(eff.FreeformHotkey);

            UpdateHotkeyConflictBanner(eff);
            if (!HotkeyManager.IsDiagnosticListening && TxtTestHotkeyStatus != null)
            {
                BtnTestHotkey.Content = Loc.Get("Hotkeys_TestButton");
                TxtTestHotkeyStatus.Text = Loc.Get("Hotkeys_TestIdle");
            }

            var activeBg = TryFindResource("Brand") as Brush ?? new SolidColorBrush(Color.FromRgb(79, 107, 246));
            var mutedFg = TryFindResource("Muted") as Brush ?? Brushes.Gray;
            BtnLangPt.Background = Loc.CurrentLanguage == "pt-BR" ? activeBg : Brushes.Transparent;
            BtnLangPt.Foreground = Loc.CurrentLanguage == "pt-BR" ? Brushes.White : mutedFg;
            BtnLangEs.Background = Loc.CurrentLanguage == "es-ES" ? activeBg : Brushes.Transparent;
            BtnLangEs.Foreground = Loc.CurrentLanguage == "es-ES" ? Brushes.White : mutedFg;
            BtnLangEn.Background = Loc.CurrentLanguage == "en-US" ? activeBg : Brushes.Transparent;
            BtnLangEn.Foreground = Loc.CurrentLanguage == "en-US" ? Brushes.White : mutedFg;

            ApplyEnterpriseBranding(eff);
        }

        private static string ShortenKbd(string shortcut)
        {
            if (string.IsNullOrWhiteSpace(shortcut)) return "—";
            return shortcut.Replace("PrintScreen", "PrtSc");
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

        public void UpdateRecentEmptyVisibility()
        {
            bool empty = App.CurrentApp == null || App.CurrentApp.RecentCaptures.Count == 0;
            if (RecentEmptyCard != null) RecentEmptyCard.Visibility = empty ? Visibility.Visible : Visibility.Collapsed;
            if (BtnClearHistory != null) BtnClearHistory.Visibility = empty ? Visibility.Collapsed : Visibility.Visible;
        }

        private void SyncQuickWorkflowPills(string workflow)
        {
            string norm = AppSettings.NormalizePostCaptureWorkflow(workflow);
            if (RbWfAnnotate != null) RbWfAnnotate.IsChecked = norm == "Annotate";
            if (RbWfCopy != null) RbWfCopy.IsChecked = norm == "QuickCopy";
            if (RbWfSave != null) RbWfSave.IsChecked = norm == "QuickSaveAndCopy";
            if (RbWfStudio != null) RbWfStudio.IsChecked = norm == "OpenStudio";
        }

        private void QuickWorkflow_Checked(object sender, RoutedEventArgs e)
        {
            if (_loadingUi || PolicyManager.IsSettingLocked("PostCaptureWorkflow")) return;
            if (sender is RadioButton rb && rb.Tag != null)
            {
                ConfigStore.UserSettings.PostCaptureWorkflow = rb.Tag.ToString();
                SelectComboByTag(CmbPostWorkflow, rb.Tag.ToString());
                ConfigStore.Save(raiseEvent: false);
            }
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
            {
                _quickDelaySeconds = d;
                if (!_loadingUi && !PolicyManager.IsSettingLocked("DefaultDelaySeconds"))
                {
                    ConfigStore.UserSettings.DefaultDelaySeconds = d;
                    if (SldDefaultDelay != null) SldDefaultDelay.Value = d;
                    if (TxtDelayValue != null) TxtDelayValue.Text = $"{d}s";
                    ConfigStore.Save(raiseEvent: false);
                }
            }
        }

        private void QuickStepMinus_Click(object sender, RoutedEventArgs e)
        {
            if (PolicyManager.IsSettingLocked("DefaultStepStartNumber")) return;
            int cur = int.TryParse(TxtQuickStepStart.Text, out int v) ? v : 1;
            ApplyQuickStepValue(AppSettings.ClampStepStart(cur - 1));
        }

        private void QuickStepPlus_Click(object sender, RoutedEventArgs e)
        {
            if (PolicyManager.IsSettingLocked("DefaultStepStartNumber")) return;
            int cur = int.TryParse(TxtQuickStepStart.Text, out int v) ? v : 1;
            ApplyQuickStepValue(AppSettings.ClampStepStart(cur + 1));
        }

        private void QuickStep_LostFocus(object sender, RoutedEventArgs e)
        {
            if (_loadingUi || PolicyManager.IsSettingLocked("DefaultStepStartNumber")) return;
            int cur = int.TryParse(TxtQuickStepStart.Text, out int v) ? AppSettings.ClampStepStart(v) : ConfigStore.Effective.DefaultStepStartNumber;
            ApplyQuickStepValue(cur);
        }

        private void ApplyQuickStepValue(int next)
        {
            TxtQuickStepStart.Text = next.ToString();
            if (TxtDefaultStepStart != null) TxtDefaultStepStart.Text = next.ToString();
            ConfigStore.UserSettings.DefaultStepStartNumber = next;
            ConfigStore.Save(raiseEvent: false);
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
            // A control locked by policy shows the policy value: never copy it over the user's own preference,
            // which must come back unchanged when the policy is removed.
            bool Free(string policyKey) => !PolicyManager.IsSettingLocked(policyKey);
            if (Free("DefaultCaptureMode")) u.DefaultCaptureMode = GetComboTag(CmbDefaultMode, "Region");
            if (Free("PostCaptureWorkflow")) u.PostCaptureWorkflow = GetComboTag(CmbPostWorkflow, "Annotate");
            u.IncludeCursor = ChkIncludeCursor.IsChecked == true;
            if (Free("AutoCopyToClipboard")) u.AutoCopyToClipboard = ChkAutoCopy.IsChecked == true;
            if (Free("AutoSaveCaptures")) u.AutoSaveCaptures = ChkAutoSave.IsChecked == true;
            if (Free("DefaultSaveFolder")) u.SaveFolder = TxtSaveFolder.Text?.Trim();
            if (Free("DefaultFileNamePattern")) u.FileNamePattern = TxtFilePattern.Text?.Trim();
            if (Free("DefaultImageFormat")) u.ImageFormat = GetComboTag(CmbImageFormat, "PNG");
            if (Free("DefaultStudioBackdrop")) u.DefaultStudioBackdrop = GetComboTag(CmbStudioBackdrop, "None");
            if (Free("ReplacePrintScreen")) u.ReplacePrintScreen = ChkReplacePrintScreen.IsChecked == true;
            if (Free("ForcePrintScreenKey")) u.ForcePrintScreenKey = ChkForcePrintScreen.IsChecked == true;
            if (Free("AllowPrintScreenFallbacks")) u.AllowPrintScreenFallbacks = ChkAllowPrintFallbacks.IsChecked == true;
            if (Free("InterceptWinShiftS")) u.InterceptWinShiftS = ChkInterceptWinShiftS.IsChecked == true;
            if (Free("DefaultStepStartNumber") && int.TryParse(TxtDefaultStepStart.Text, out int stepStart))
                u.DefaultStepStartNumber = AppSettings.ClampStepStart(stepStart);
            if (Free("BeautyFrameByDefault")) u.BeautyFrameByDefault = ChkBeautyFrameDefault.IsChecked == true;
            if (Free("EnforceWatermark")) u.EnableWatermark = ChkEnableWatermark.IsChecked == true;
            if (Free("WatermarkTemplate")) u.WatermarkTemplate = TxtWatermarkTemplate.Text?.Trim();
            if (Free("AppLanguage")) u.Language = GetComboTag(CmbLanguage, "Auto");
            if (Free("AppThemeMode")) u.ThemeMode = GetComboTag(CmbTheme, "System");
            // Exit protection forces these two on and disables their switches: keep the user's own choice.
            if (Free("StartWithWindows") && !ConfigStore.Effective.PreventUserExit) u.StartWithWindows = ChkStartWithWindows.IsChecked == true;
            u.StartMinimizedInTray = ChkStartMinimized.IsChecked == true;
            if (Free("CloseToTray") && !ConfigStore.Effective.PreventUserExit) u.CloseToTray = ChkCloseToTray.IsChecked == true;
            u.ShowNotifications = ChkShowNotifications.IsChecked == true;
            if (Free("CompanyName")) u.CompanyName = TxtCustomBrandName.Text?.Trim() ?? string.Empty;
            if (Free("CustomAppSubtitle")) u.CustomAppSubtitle = TxtCustomSubtitle.Text?.Trim() ?? string.Empty;
            if (Free("CustomLogoPath")) u.CustomLogoPath = TxtCustomLogoPath.Text?.Trim() ?? string.Empty;
            if (Free("CustomSupportLabel")) u.CustomSupportLabel = TxtCustomSupportLabel.Text?.Trim() ?? string.Empty;
            if (Free("CustomSupportUrl")) u.CustomSupportUrl = AppSettings.NormalizeSafeSupportUrl(TxtCustomSupportUrl.Text);
            if (Free("TrayClickAction")) u.TrayClickAction = GetComboTag(CmbTrayClickAction, "StartCapture");
            if (Free("AlwaysShowTrayIcon")) u.AlwaysShowTrayIcon = ChkAlwaysShowTray.IsChecked == true;
            ChkAlwaysShowTraySecurity.IsChecked = ChkAlwaysShowTray.IsChecked;
            if (Free("ShowMagnifierLoupe")) u.ShowMagnifierLoupe = ChkShowLoupe.IsChecked == true;
            if (Free("ShowCrosshairGuides")) u.ShowCrosshairGuides = ChkShowCrosshair.IsChecked == true;
            if (Free("PlayCaptureSound")) u.PlayCaptureSound = ChkPlaySound.IsChecked == true;
            if (Free("EnableAutoUpdate")) u.EnableAutoUpdate = ChkEnableAutoUpdate.IsChecked == true;
            if (Free("AutoUpdateMode")) u.AutoUpdateMode = GetComboTag(CmbAutoUpdateMode, "AutoInstall");
            if (Free("UpdateCheckIntervalHours") && int.TryParse(TxtUpdateInterval.Text, out int hours))
                u.UpdateCheckIntervalHours = AppSettings.ClampUpdateInterval(hours);
            if (Free("PreventUserExit")) u.PreventUserExit = ChkPreventUserExit.IsChecked == true;
            if (Free("EnableWatchdogGuardian")) u.EnableWatchdogGuardian = ChkEnableWatchdog.IsChecked == true;
            if (Free("ProtectProcessDacl")) u.ProtectProcessDacl = ChkProtectDacl.IsChecked == true;

            ConfigStore.Save();
            SyncQuickWorkflowPills(ConfigStore.Effective.PostCaptureWorkflow);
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

            // Per-machine (MSI) installs: the SYSTEM updater task installs silently, with no UAC prompt or installer
            // window; the setup closes the app and AtlasGuardian reopens it in the tray. The UAC path stays the fallback.
            if (SelfInstallerService.IsMachineMsiInstalled() && !UpdateService.IsCurrentProcessElevated() &&
                App.CurrentApp?.SilentMachineUpdateUnavailable != true &&
                await TrySilentMachineUpdateAsync(_pendingRelease.Version))
                return;

            UpdateProgressTrack.Visibility = Visibility.Visible;
            var res = await UpdateService.DownloadAndApplyUpdateAsync(_pendingRelease, silent: true, (pct, msg) =>
            {
                Dispatcher.Invoke(() =>
                {
                    TxtUpdateStatus.Text = msg;
                    UpdateProgressFill.Width = Math.Max(20, 420.0 * pct / 100.0);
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

        /// <summary>
        /// Starts the SYSTEM updater task and follows its result. False when the task could not be started (the caller
        /// then asks for the UAC confirmation); otherwise the setup closes this app, or the buttons come back with the
        /// reason when the task ends without installing.
        /// </summary>
        private async Task<bool> TrySilentMachineUpdateAsync(string version)
        {
            DateTime startedUtc = DateTime.UtcNow;
            MachineUpdater.RequestRelaunchAfterSetup();
            var (started, _) = await MachineUpdater.TryStartAsync();
            if (!started) return false;

            TxtUpdateStatus.Text = Loc.Format("Updates_StatusInstallingSilently", version);
            for (int i = 0; i < 120; i++)
            {
                await Task.Delay(TimeSpan.FromSeconds(5));
                var status = MachineUpdater.ReadStatus();
                if (status?.LastRunUtc == null || status.LastRunUtc.Value < startedUtc.AddSeconds(-5)) continue;
                if (status.State == "failed" || status.State == "skipped" || status.State == "disabled" || status.State == "up-to-date")
                {
                    TxtUpdateStatus.Text = Loc.Format("Updates_StatusError", status.Message);
                    break;
                }
            }
            BtnInstallUpdate.IsEnabled = true;
            BtnCheckUpdates.IsEnabled = true;
            return true;
        }

        /// <summary>The SYSTEM updater's last result worth showing: this version installed by it, or a recent failure.</summary>
        private static string DescribeMachineUpdaterStatus()
        {
            var status = MachineUpdater.ReadStatus();
            if (status?.LastRunUtc == null || DateTime.UtcNow - status.LastRunUtc.Value > TimeSpan.FromDays(14)) return null;
            string when = status.LastRunUtc.Value.ToLocalTime().ToString("g", CultureInfo.CurrentCulture);
            if ((status.State == "installing" || status.State == "installed") &&
                string.Equals(status.Version, App.AppVersion, StringComparison.OrdinalIgnoreCase))
                return Loc.Format("Updates_MachineInstalled", status.Version, when);
            if (status.State == "failed" || status.State == "skipped")
                return Loc.Format("Updates_MachineFailed", when, status.Message);
            return null;
        }

        /// <summary>
        /// A maximized WindowChrome window extends past the screen by its resize frame (8 px at 100%), which cut the
        /// edges of the content: keep the content inside the visible area while maximized.
        /// </summary>
        private bool _updatingTopNav;

        /// <summary>
        /// The navigation pills sit between the brand (with the company badge) and the quick controls (with the support
        /// button). When their labels do not fit there, the pills show only their icons, with the label as a tooltip,
        /// instead of sliding under the controls next to them.
        /// </summary>
        private void UpdateTopNavDensity()
        {
            if (_updatingTopNav || HeaderGrid == null || TopNavContainer == null || TopNavPills == null) return;
            double available = HeaderGrid.ColumnDefinitions[1].ActualWidth;
            if (available <= 0) return;
            _updatingTopNav = true;
            try
            {
                SetTopNavCompact(false);
                TopNavContainer.Measure(new Size(double.PositiveInfinity, double.PositiveInfinity));
                SetTopNavCompact(TopNavContainer.DesiredSize.Width + 16 > available);
            }
            finally
            {
                _updatingTopNav = false;
            }
        }

        private void SetTopNavCompact(bool compact)
        {
            foreach (RadioButton pill in TopNavPills.Children.OfType<RadioButton>())
            {
                if (!(pill.Content is StackPanel content)) continue;
                TextBlock label = content.Children.OfType<TextBlock>().FirstOrDefault();
                System.Windows.Shapes.Path icon = content.Children.OfType<System.Windows.Shapes.Path>().FirstOrDefault();
                if (label == null) continue;
                label.Visibility = compact ? Visibility.Collapsed : Visibility.Visible;
                if (icon != null) icon.Margin = compact ? new Thickness(0) : new Thickness(0, 0, 6, 0);
                if (compact) pill.SetBinding(ToolTipProperty, new System.Windows.Data.Binding(nameof(TextBlock.Text)) { Source = label });
                else pill.ClearValue(ToolTipProperty);
            }
        }

        private void ApplyMaximizedInset()
        {
            if (WindowOuterBorder == null) return;
            bool maximized = WindowState == WindowState.Maximized;
            WindowOuterBorder.BorderThickness = maximized ? new Thickness(0) : new Thickness(1);
            WindowOuterBorder.Margin = maximized ? GetMaximizedFrameInset() : new Thickness(0);
        }

        private Thickness GetMaximizedFrameInset()
        {
            try
            {
                var dpi = VisualTreeHelper.GetDpi(this);
                uint dpiX = (uint)Math.Round(dpi.PixelsPerInchX);
                uint dpiY = (uint)Math.Round(dpi.PixelsPerInchY);
                double x = (NativeMethods.GetSystemMetricsForDpi(NativeMethods.SM_CXSIZEFRAME, dpiX) +
                            NativeMethods.GetSystemMetricsForDpi(NativeMethods.SM_CXPADDEDBORDER, dpiX)) / dpi.DpiScaleX;
                double y = (NativeMethods.GetSystemMetricsForDpi(NativeMethods.SM_CYSIZEFRAME, dpiY) +
                            NativeMethods.GetSystemMetricsForDpi(NativeMethods.SM_CXPADDEDBORDER, dpiY)) / dpi.DpiScaleY;
                if (x > 0 && y > 0 && x < 40 && y < 40) return new Thickness(x, y, x, y);
            }
            catch { }
            return SystemParameters.WindowResizeBorderThickness;
        }

        private void OpenSetupWizard_Click(object sender, RoutedEventArgs e)
        {
            var wizard = new SetupWindow { Owner = this };
            wizard.ShowDialog();
            LoadSettingsIntoUi();
        }

        private void ProtectionProfile_Changed(object sender, SelectionChangedEventArgs e)
        {
            if (_loadingUi) return;
            int prof = int.TryParse(GetComboTag(CmbProtectionProfile, "0"), out int p) ? AppSettings.ClampProtectionProfile(p) : 0;
            var u = ConfigStore.UserSettings;
            u.ProtectionProfile = prof;
            if (prof == 0)
            {
                if (!PolicyManager.IsSettingLocked("PreventUserExit")) u.PreventUserExit = false;
                if (!PolicyManager.IsSettingLocked("EnableWatchdogGuardian")) u.EnableWatchdogGuardian = false;
                if (!PolicyManager.IsSettingLocked("ProtectProcessDacl")) u.ProtectProcessDacl = false;
            }
            else if (prof == 1)
            {
                if (!PolicyManager.IsSettingLocked("PreventUserExit")) u.PreventUserExit = true;
                if (!PolicyManager.IsSettingLocked("AlwaysShowTrayIcon")) u.AlwaysShowTrayIcon = true;
                if (!PolicyManager.IsSettingLocked("EnableWatchdogGuardian")) u.EnableWatchdogGuardian = false;
                if (!PolicyManager.IsSettingLocked("ProtectProcessDacl")) u.ProtectProcessDacl = false;
            }
            else
            {
                if (!PolicyManager.IsSettingLocked("PreventUserExit")) u.PreventUserExit = true;
                if (!PolicyManager.IsSettingLocked("AlwaysShowTrayIcon")) u.AlwaysShowTrayIcon = true;
                if (!PolicyManager.IsSettingLocked("EnableWatchdogGuardian")) u.EnableWatchdogGuardian = true;
                if (!PolicyManager.IsSettingLocked("ProtectProcessDacl")) u.ProtectProcessDacl = true;
            }
            ConfigStore.Save();
            LoadSettingsIntoUi();
        }

        private void ExportDiagnostics_Click(object sender, RoutedEventArgs e)
        {
            if (ClipboardHelper.TrySetText(SelfInstallerService.BuildDiagnosticsJson()))
                ShowHubToast(Loc.Get("Intune_DiagCopied"));
        }

        private void JpegQualitySlider_ValueChanged(object sender, RoutedPropertyChangedEventArgs<double> e)
        {
            if (_loadingUi || TxtJpegQualityValue == null || SldJpegQuality == null) return;
            int q = AppSettings.ClampImageQuality((int)Math.Round(SldJpegQuality.Value));
            TxtJpegQualityValue.Text = $"{q}%";
            ConfigStore.UserSettings.JpegQuality = q;
            ConfigStore.Save(raiseEvent: false);
        }

        private void DelaySlider_ValueChanged(object sender, RoutedPropertyChangedEventArgs<double> e)
        {
            if (_loadingUi || TxtDelayValue == null) return;
            int sec = (int)Math.Round(SldDefaultDelay.Value);
            TxtDelayValue.Text = $"{sec}s";
            ConfigStore.UserSettings.DefaultDelaySeconds = sec;
            SyncQuickDelayPills(sec);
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
        private void RepeatLastRegion_Click(object sender, RoutedEventArgs e) => App.CurrentApp?.RepeatLastRegionCapture();
        private void QuickOcr_Click(object sender, RoutedEventArgs e) => App.CurrentApp?.StartCapture(CaptureMode.Region, _quickDelaySeconds, quickOcrOnly: true);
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
                ShowHubToast(Loc.Get("Home_PasteEmpty"));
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

        private void ClearRecent_Click(object sender, RoutedEventArgs e)
        {
            App.CurrentApp?.RecentCaptures.Clear();
            UpdateRecentEmptyVisibility();
        }

        private void SecurityTrayToggle_Click(object sender, RoutedEventArgs e)
        {
            if (_loadingUi) return;
            ChkAlwaysShowTray.IsChecked = ChkAlwaysShowTraySecurity.IsChecked == true;
            SettingsChanged_Handler(sender, e);
        }

        private void BrowseLogo_Click(object sender, RoutedEventArgs e)
        {
            var dlg = new Microsoft.Win32.OpenFileDialog
            {
                Filter = "Images & Icons (*.png;*.ico;*.jpg)|*.png;*.ico;*.jpg|All files (*.*)|*.*"
            };
            if (dlg.ShowDialog(this) == true)
            {
                TxtCustomLogoPath.Text = dlg.FileName;
                ConfigStore.UserSettings.CustomLogoPath = dlg.FileName;
                ConfigStore.Save();
            }
        }

        private void ClearLogo_Click(object sender, RoutedEventArgs e)
        {
            TxtCustomLogoPath.Text = string.Empty;
            ConfigStore.UserSettings.CustomLogoPath = string.Empty;
            ConfigStore.Save();
        }

        private System.Windows.Threading.DispatcherTimer _hotkeyDiagnosticTimeout;

        private void ToggleHotkeyDiagnostic_Click(object sender, RoutedEventArgs e)
        {
            if (HotkeyManager.IsDiagnosticListening)
            {
                StopHotkeyDiagnostic();
                return;
            }

            HotkeyManager.IsDiagnosticListening = true;
            BtnTestHotkey.Content = Loc.Get("Hotkeys_TestStop");
            TxtTestHotkeyStatus.Text = Loc.Get("Hotkeys_TestListening");
            TxtTestHotkeyStatus.Foreground = TryFindResource("BrandText") as Brush ?? Brushes.DodgerBlue;

            // Stops by itself after 2 minutes, so a forgotten test does not keep the shortcuts paused
            if (_hotkeyDiagnosticTimeout == null)
            {
                _hotkeyDiagnosticTimeout = new System.Windows.Threading.DispatcherTimer { Interval = TimeSpan.FromMinutes(2) };
                _hotkeyDiagnosticTimeout.Tick += (s, args) => StopHotkeyDiagnostic();
            }
            _hotkeyDiagnosticTimeout.Stop();
            _hotkeyDiagnosticTimeout.Start();
        }

        private void StopHotkeyDiagnostic()
        {
            _hotkeyDiagnosticTimeout?.Stop();
            HotkeyManager.IsDiagnosticListening = false;
            if (BtnTestHotkey == null || TxtTestHotkeyStatus == null) return;
            BtnTestHotkey.Content = Loc.Get("Hotkeys_TestButton");
            TxtTestHotkeyStatus.Text = Loc.Get("Hotkeys_TestIdle");
            TxtTestHotkeyStatus.Foreground = TryFindResource("Muted") as Brush ?? Brushes.Gray;
        }

        private void OnDiagnosticKeyObserved(string report)
        {
            if (TxtTestHotkeyStatus == null) return;
            TxtTestHotkeyStatus.Text = Loc.Format("Hotkeys_TestDetected", report);
            TxtTestHotkeyStatus.Foreground = TryFindResource("Success") as Brush ?? Brushes.LimeGreen;
        }

        private void UpdateHotkeyConflictBanner(AppSettings eff)
        {
            if (BorderHotkeyConflict == null || TxtHotkeyConflict == null) return;
            var dupes = HotkeyManager.FindDuplicateShortcuts(eff);
            if (dupes.Count == 0)
            {
                BorderHotkeyConflict.Visibility = Visibility.Collapsed;
            }
            else
            {
                BorderHotkeyConflict.Visibility = Visibility.Visible;
                TxtHotkeyConflict.Text = Loc.Format("Hotkeys_ConflictWarning", string.Join(", ", dupes.OrderBy(x => x)));
            }
        }

        private void PresetDesktopHotkeys_Click(object sender, RoutedEventArgs e)
        {
            RestoreDefaultHotkeys_Click(sender, e);
        }

        private void PresetFnPrintHotkeys_Click(object sender, RoutedEventArgs e)
        {
            var u = ConfigStore.UserSettings;
            if (!PolicyManager.IsSettingLocked("ReplacePrintScreen")) u.ReplacePrintScreen = true;
            if (!PolicyManager.IsSettingLocked("ForcePrintScreenKey")) u.ForcePrintScreenKey = true;
            if (!PolicyManager.IsSettingLocked("AllowPrintScreenFallbacks")) u.AllowPrintScreenFallbacks = true;
            if (!PolicyManager.IsSettingLocked("InterceptWinShiftS")) u.InterceptWinShiftS = true;
            if (!PolicyManager.IsSettingLocked("PrimaryPrintHotkey")) u.PrimaryPrintHotkey = "PrintScreen";
            if (!PolicyManager.IsSettingLocked("RegionHotkey")) u.RegionHotkey = "Ctrl+Shift+S";
            if (!PolicyManager.IsSettingLocked("RepeatLastRegionHotkey")) u.RepeatLastRegionHotkey = "Ctrl+Shift+R";
            if (!PolicyManager.IsSettingLocked("FreeformHotkey")) u.FreeformHotkey = "Ctrl+Shift+L";
            if (!PolicyManager.IsSettingLocked("QuickOcrHotkey")) u.QuickOcrHotkey = "Ctrl+Shift+O";
            ConfigStore.Save();
            LoadSettingsIntoUi();
            ShowHubToast(Loc.Get("Toast_ProfileApplied"));
        }

        private void PresetNotebookHotkeys_Click(object sender, RoutedEventArgs e)
        {
            var u = ConfigStore.UserSettings;
            if (!PolicyManager.IsSettingLocked("ReplacePrintScreen")) u.ReplacePrintScreen = true;
            if (!PolicyManager.IsSettingLocked("ForcePrintScreenKey")) u.ForcePrintScreenKey = true;
            if (!PolicyManager.IsSettingLocked("AllowPrintScreenFallbacks")) u.AllowPrintScreenFallbacks = true;
            if (!PolicyManager.IsSettingLocked("InterceptWinShiftS")) u.InterceptWinShiftS = true;
            if (!PolicyManager.IsSettingLocked("PrimaryPrintHotkey")) u.PrimaryPrintHotkey = "Ctrl+Shift+S";
            if (!PolicyManager.IsSettingLocked("RegionHotkey")) u.RegionHotkey = "F12";
            if (!PolicyManager.IsSettingLocked("FreeformHotkey")) u.FreeformHotkey = "Ctrl+Shift+L";
            if (!PolicyManager.IsSettingLocked("RepeatLastRegionHotkey")) u.RepeatLastRegionHotkey = "Ctrl+Shift+R";
            if (!PolicyManager.IsSettingLocked("WindowHotkey")) u.WindowHotkey = "Ctrl+Shift+W";
            if (!PolicyManager.IsSettingLocked("MonitorHotkey")) u.MonitorHotkey = "Ctrl+Shift+M";
            if (!PolicyManager.IsSettingLocked("FullScreenHotkey")) u.FullScreenHotkey = "Ctrl+Shift+F";
            if (!PolicyManager.IsSettingLocked("QuickOcrHotkey")) u.QuickOcrHotkey = "Ctrl+Shift+O";
            ConfigStore.Save();
            LoadSettingsIntoUi();
            ShowHubToast(Loc.Get("Toast_ProfileApplied"));
        }

        private void RestoreDefaultHotkeys_Click(object sender, RoutedEventArgs e)
        {
            var d = new AppSettings();
            var u = ConfigStore.UserSettings;
            if (!PolicyManager.IsSettingLocked("ReplacePrintScreen")) u.ReplacePrintScreen = d.ReplacePrintScreen;
            if (!PolicyManager.IsSettingLocked("ForcePrintScreenKey")) u.ForcePrintScreenKey = d.ForcePrintScreenKey;
            if (!PolicyManager.IsSettingLocked("AllowPrintScreenFallbacks")) u.AllowPrintScreenFallbacks = d.AllowPrintScreenFallbacks;
            if (!PolicyManager.IsSettingLocked("InterceptWinShiftS")) u.InterceptWinShiftS = d.InterceptWinShiftS;
            if (!PolicyManager.IsSettingLocked("PrimaryPrintHotkey")) u.PrimaryPrintHotkey = d.PrimaryPrintHotkey;
            if (!PolicyManager.IsSettingLocked("RegionHotkey")) u.RegionHotkey = d.RegionHotkey;
            if (!PolicyManager.IsSettingLocked("CircularHotkey")) u.CircularHotkey = d.CircularHotkey;
            if (!PolicyManager.IsSettingLocked("FreeformHotkey")) u.FreeformHotkey = d.FreeformHotkey;
            if (!PolicyManager.IsSettingLocked("RepeatLastRegionHotkey")) u.RepeatLastRegionHotkey = d.RepeatLastRegionHotkey;
            if (!PolicyManager.IsSettingLocked("WindowHotkey")) u.WindowHotkey = d.WindowHotkey;
            if (!PolicyManager.IsSettingLocked("MonitorHotkey")) u.MonitorHotkey = d.MonitorHotkey;
            if (!PolicyManager.IsSettingLocked("FullScreenHotkey")) u.FullScreenHotkey = d.FullScreenHotkey;
            if (!PolicyManager.IsSettingLocked("DelayedCaptureHotkey")) u.DelayedCaptureHotkey = d.DelayedCaptureHotkey;
            if (!PolicyManager.IsSettingLocked("QuickOcrHotkey")) u.QuickOcrHotkey = d.QuickOcrHotkey;
            if (!PolicyManager.IsSettingLocked("ColorPickerHotkey")) u.ColorPickerHotkey = d.ColorPickerHotkey;
            if (!PolicyManager.IsSettingLocked("OpenAppHotkey")) u.OpenAppHotkey = d.OpenAppHotkey;
            ConfigStore.Save();
            LoadSettingsIntoUi();
            ShowHubToast(Loc.Get("Toast_ProfileApplied"));
        }

        private void RecentCard_MouseDown(object sender, MouseButtonEventArgs e)
        {
            if (sender is FrameworkElement fe && fe.Tag is CaptureHistoryItem item)
            {
                _recentDragStart = e.GetPosition(this);
                _recentDragItem = item;
            }
        }

        private void RecentCard_MouseMove(object sender, MouseEventArgs e)
        {
            if (ConfigStore.Effective.DisableSaveToDisk) return;
            if (e.LeftButton != MouseButtonState.Pressed || _recentDragItem?.Preview == null) return;
            Point cur = e.GetPosition(this);
            if ((cur - _recentDragStart).Length < 10) return;

            var item = _recentDragItem;
            _recentDragItem = null;
            try
            {
                string filePath = item.FilePath;
                if (string.IsNullOrWhiteSpace(filePath) || !File.Exists(filePath))
                {
                    string dragDir = Path.Combine(Path.GetTempPath(), "AtlasScreenShot-Drag");
                    Directory.CreateDirectory(dragDir);
                    filePath = Path.Combine(dragDir, $"Atlas_{item.Id.Substring(0, 8)}.png");
                    ScreenCaptureService.SaveBitmap(item.GetFullImage(), filePath, "PNG");
                    item.FilePath = filePath;
                }
                var data = new DataObject(DataFormats.FileDrop, new[] { filePath });
                DragDrop.DoDragDrop((DependencyObject)sender, data, DragDropEffects.Copy);
            }
            catch { }
        }

        private void RecentEdit_Click(object sender, RoutedEventArgs e)
        {
            if (sender is Button b && b.Tag is CaptureHistoryItem item && item.Preview != null)
                new EditorWindow(item.GetFullImage(), AppSettings.ParseCaptureMode(item.Mode), ConfigStore.Effective.DefaultStepStartNumber).Show();
        }

        private void RecentCopy_Click(object sender, RoutedEventArgs e)
        {
            if (sender is Button b && b.Tag is CaptureHistoryItem item && item.Preview != null)
            {
                ScreenCaptureService.CopyToClipboard(item.GetFullImage());
                ShowHubToast(Loc.Get("Editor_Copied"));
            }
        }

        private async void RecentOcr_Click(object sender, RoutedEventArgs e)
        {
            if (ConfigStore.Effective.DisableOcr) return;
            if (sender is Button b && b.Tag is CaptureHistoryItem item && item.Preview != null)
            {
                b.IsEnabled = false;
                try
                {
                    string text = await OcrService.ExtractTextAsync(item.GetFullImage());
                    if (!string.IsNullOrWhiteSpace(text))
                    {
                        ClipboardHelper.TrySetText(text);
                        b.Content = "✓ OCR";
                        await System.Threading.Tasks.Task.Delay(1400);
                        b.Content = "OCR";
                    }
                    else
                    {
                        b.Content = "—";
                        await System.Threading.Tasks.Task.Delay(1200);
                        b.Content = "OCR";
                    }
                }
                finally { b.IsEnabled = true; }
            }
        }

        private void RecentPin_Click(object sender, RoutedEventArgs e)
        {
            if (ConfigStore.Effective.DisablePinToScreen) return;
            if (sender is Button b && b.Tag is CaptureHistoryItem item && item.Preview != null)
                new PinWindow(item.GetFullImage()).Show();
        }

        private void SupportLink_Click(object sender, RoutedEventArgs e)
        {
            string url = ConfigStore.Effective.CustomSupportUrl;
            if (!string.IsNullOrWhiteSpace(url)) OpenUrl(url);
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
