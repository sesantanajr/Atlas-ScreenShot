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
        private Point _recentDragStart;
        private CaptureHistoryItem _recentDragItem;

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

            BindHotkeyRecorder(HkPrimary, "PrimaryPrintHotkey", v => ConfigStore.UserSettings.PrimaryPrintHotkey = v);
            BindHotkeyRecorder(HkRegion, "RegionHotkey", v => ConfigStore.UserSettings.RegionHotkey = v);
            BindHotkeyRecorder(HkCircular, "CircularHotkey", v => ConfigStore.UserSettings.CircularHotkey = v);
            BindHotkeyRecorder(HkWindow, "WindowHotkey", v => ConfigStore.UserSettings.WindowHotkey = v);
            BindHotkeyRecorder(HkMonitor, "MonitorHotkey", v => ConfigStore.UserSettings.MonitorHotkey = v);
            BindHotkeyRecorder(HkFull, "FullScreenHotkey", v => ConfigStore.UserSettings.FullScreenHotkey = v);
            BindHotkeyRecorder(HkDelayed, "DelayedCaptureHotkey", v => ConfigStore.UserSettings.DelayedCaptureHotkey = v);
            BindHotkeyRecorder(HkQuickOcr, "QuickOcrHotkey", v => ConfigStore.UserSettings.QuickOcrHotkey = v);
            BindHotkeyRecorder(HkColorPicker, "ColorPickerHotkey", v => ConfigStore.UserSettings.ColorPickerHotkey = v);
            BindHotkeyRecorder(HkOpenApp, "OpenAppHotkey", v => ConfigStore.UserSettings.OpenAppHotkey = v);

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

        private static void BuildSwatches(StackPanel host, string[] colors, Action<string> onPick)
        {
            host.Children.Clear();
            foreach (var hex in colors)
            {
                var btn = new Button
                {
                    Width = 24,
                    Height = 24,
                    Margin = new Thickness(0, 0, 6, 0),
                    Tag = hex,
                    Cursor = Cursors.Hand,
                    ToolTip = hex
                };
                var ct = new ControlTemplate(typeof(Button));
                var bd = new FrameworkElementFactory(typeof(Border));
                bd.SetValue(Border.CornerRadiusProperty, new CornerRadius(12));
                bd.SetValue(Border.BackgroundProperty, new SolidColorBrush(AnnotationRenderer.ParseColor(hex, Colors.DodgerBlue)));
                bd.SetValue(Border.BorderBrushProperty, Brushes.White);
                bd.SetValue(Border.BorderThicknessProperty, new Thickness(1.8));
                ct.VisualTree = bd;
                btn.Template = ct;
                btn.Click += (s, e) => onPick((string)((Button)s).Tag);
                host.Children.Add(btn);
            }
        }

        public void NavigateToSection(string section)
        {
            if (string.IsNullOrEmpty(section)) section = "home";
            string normalized = section.ToLowerInvariant();
            if (normalized == "annotations" || normalized == "appearance") normalized = "capture";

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
                SelectComboByTag(CmbStudioBackdrop, eff.DefaultStudioBackdrop);

                ChkReplacePrintScreen.IsChecked = eff.ReplacePrintScreen;
                ChkAllowPrintFallbacks.IsChecked = eff.AllowPrintScreenFallbacks;
                HkPrimary.ShortcutText = eff.PrimaryPrintHotkey;
                HkRegion.ShortcutText = eff.RegionHotkey;
                HkCircular.ShortcutText = eff.CircularHotkey;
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

                ChkStartWithWindows.IsChecked = eff.StartWithWindows;
                ChkStartMinimized.IsChecked = eff.StartMinimizedInTray;
                ChkCloseToTray.IsChecked = eff.CloseToTray;
                ChkShowNotifications.IsChecked = eff.ShowNotifications;

                ChkEnableAutoUpdate.IsChecked = eff.EnableAutoUpdate;
                SelectComboByTag(CmbAutoUpdateMode, eff.AutoUpdateMode);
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

                TxtBrandCompanyName.Text = eff.CompanyName;
                TxtBrandCustomAppSubtitle.Text = eff.CustomAppSubtitle;
                TxtBrandCustomLogoPath.Text = eff.CustomLogoPath;
                TxtBrandCustomSupportLabel.Text = eff.CustomSupportLabel;
                TxtBrandCustomSupportUrl.Text = eff.CustomSupportUrl;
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
            else if (hasCompany)
                TxtBrandSubtitle.Text = Loc.Format("Header_EnterpriseSubtitle", eff.CompanyName.Trim());
            else
                TxtBrandSubtitle.Text = Loc.Get("App_Subtitle");

            // Load custom corporate logo safely if configured via ADMX
            BitmapImage customLogo = TryLoadCustomLogo(eff.CustomLogoPath);
            if (customLogo != null)
                ImgBrandLogo.Source = customLogo;
            else
                ImgBrandLogo.Source = new BitmapImage(new Uri("pack://application:,,,/AtlasScreenShot;component/Assets/app-256.png"));

            bool hasSupport = !string.IsNullOrWhiteSpace(eff.CustomSupportUrl);
            BtnHeaderSupport.Visibility = hasSupport ? Visibility.Visible : Visibility.Collapsed;
            TxtHeaderSupport.Text = !string.IsNullOrWhiteSpace(eff.CustomSupportLabel)
                ? eff.CustomSupportLabel.Trim()
                : Loc.Get("Header_SupportDefault");

            CardGitHubUpdates.Visibility = eff.HideUpdateSettings ? Visibility.Collapsed : Visibility.Visible;
            CardManagedUpdatesNotice.Visibility = eff.HideUpdateSettings ? Visibility.Visible : Visibility.Collapsed;
            NavAbout.Visibility = eff.HideAboutSection ? Visibility.Collapsed : Visibility.Visible;
            BtnHomeQuickOcr.Visibility = eff.DisableOcr ? Visibility.Collapsed : Visibility.Visible;

            if (hasCompany)
                TxtCorporateBrandingStatus.Text = Loc.Format("Policy_BrandingActive", eff.CompanyName.Trim());
            else
                TxtCorporateBrandingStatus.Text = string.Empty;
        }

        private void BrowseBrandLogo_Click(object sender, RoutedEventArgs e)
        {
            if (PolicyManager.IsSettingLocked("CustomLogoPath")) return;
            var dialog = new Microsoft.Win32.OpenFileDialog
            {
                Filter = "Images (*.png;*.jpg;*.jpeg;*.ico)|*.png;*.jpg;*.jpeg;*.ico",
                CheckFileExists = true
            };
            if (dialog.ShowDialog(this) == true) TxtBrandCustomLogoPath.Text = dialog.FileName;
        }

        private void SaveBranding_Click(object sender, RoutedEventArgs e)
        {
            var u = ConfigStore.UserSettings;
            if (!PolicyManager.IsSettingLocked("CustomLogoPath") &&
                !string.IsNullOrWhiteSpace(TxtBrandCustomLogoPath.Text) &&
                TryLoadCustomLogo(TxtBrandCustomLogoPath.Text) == null)
            {
                TxtBrandingFeedback.Text = Loc.Get("Branding_InvalidLogo");
                return;
            }
            if (!PolicyManager.IsSettingLocked("CustomSupportUrl") &&
                !string.IsNullOrWhiteSpace(TxtBrandCustomSupportUrl.Text) &&
                string.IsNullOrWhiteSpace(AppSettings.NormalizeSafeSupportUrl(TxtBrandCustomSupportUrl.Text)))
            {
                TxtBrandingFeedback.Text = Loc.Get("Branding_InvalidUrl");
                return;
            }
            if (!PolicyManager.IsSettingLocked("CompanyName")) u.CompanyName = TxtBrandCompanyName.Text?.Trim() ?? string.Empty;
            if (!PolicyManager.IsSettingLocked("CustomAppSubtitle")) u.CustomAppSubtitle = TxtBrandCustomAppSubtitle.Text?.Trim() ?? string.Empty;
            if (!PolicyManager.IsSettingLocked("CustomLogoPath")) u.CustomLogoPath = TxtBrandCustomLogoPath.Text?.Trim() ?? string.Empty;
            if (!PolicyManager.IsSettingLocked("CustomSupportLabel")) u.CustomSupportLabel = TxtBrandCustomSupportLabel.Text?.Trim() ?? string.Empty;
            if (!PolicyManager.IsSettingLocked("CustomSupportUrl")) u.CustomSupportUrl = TxtBrandCustomSupportUrl.Text?.Trim() ?? string.Empty;
            ConfigStore.Save();
            LoadSettingsIntoUi();
            TxtBrandingFeedback.Text = Loc.Get("Branding_Saved");
        }

        private static BitmapImage TryLoadCustomLogo(string rawPath)
        {
            if (string.IsNullOrWhiteSpace(rawPath)) return null;
            try
            {
                string expanded = Environment.ExpandEnvironmentVariables(rawPath.Trim());
                if (!Path.IsPathFullyQualified(expanded) || expanded.StartsWith(@"\\", StringComparison.Ordinal) ||
                    !File.Exists(expanded)) return null;
                var extension = Path.GetExtension(expanded).ToLowerInvariant();
                if (extension != ".png" && extension != ".jpg" && extension != ".jpeg" && extension != ".ico") return null;
                var info = new FileInfo(expanded);
                if (info.Length <= 0 || info.Length > 10 * 1024 * 1024) return null;
                var bmp = new BitmapImage();
                bmp.BeginInit();
                bmp.CacheOption = BitmapCacheOption.OnLoad;
                bmp.DecodePixelWidth = 64;
                bmp.UriSource = new Uri(expanded, UriKind.Absolute);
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
            ChkAutoCopy.IsEnabled = !PolicyManager.IsSettingLocked("AutoCopyToClipboard");
            ChkAutoSave.IsEnabled = !PolicyManager.IsSettingLocked("AutoSaveCaptures");
            TxtSaveFolder.IsEnabled = !PolicyManager.IsSettingLocked("DefaultSaveFolder");
            TxtFilePattern.IsEnabled = !PolicyManager.IsSettingLocked("DefaultFileNamePattern");
            CmbImageFormat.IsEnabled = !PolicyManager.IsSettingLocked("DefaultImageFormat");
            CmbStudioBackdrop.IsEnabled = !PolicyManager.IsSettingLocked("DefaultStudioBackdrop");

            ChkReplacePrintScreen.IsEnabled = !PolicyManager.IsSettingLocked("ReplacePrintScreen");
            ChkAllowPrintFallbacks.IsEnabled = !PolicyManager.IsSettingLocked("AllowPrintScreenFallbacks");
            HkPrimary.IsEnabled = !PolicyManager.IsSettingLocked("PrimaryPrintHotkey");
            HkRegion.IsEnabled = !PolicyManager.IsSettingLocked("RegionHotkey");
            HkCircular.IsEnabled = !PolicyManager.IsSettingLocked("CircularHotkey");
            HkWindow.IsEnabled = !PolicyManager.IsSettingLocked("WindowHotkey");
            HkMonitor.IsEnabled = !PolicyManager.IsSettingLocked("MonitorHotkey");
            HkFull.IsEnabled = !PolicyManager.IsSettingLocked("FullScreenHotkey");
            HkDelayed.IsEnabled = !PolicyManager.IsSettingLocked("DelayedCaptureHotkey");
            HkQuickOcr.IsEnabled = !PolicyManager.IsSettingLocked("QuickOcrHotkey") && !ConfigStore.Effective.DisableOcr;
            HkColorPicker.IsEnabled = !PolicyManager.IsSettingLocked("ColorPickerHotkey");
            HkOpenApp.IsEnabled = !PolicyManager.IsSettingLocked("OpenAppHotkey");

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
            TxtUpdateInterval.IsEnabled = !PolicyManager.IsSettingLocked("UpdateCheckIntervalHours");
            TxtBrandCompanyName.IsEnabled = !PolicyManager.IsSettingLocked("CompanyName");
            TxtBrandCustomAppSubtitle.IsEnabled = !PolicyManager.IsSettingLocked("CustomAppSubtitle");
            TxtBrandCustomLogoPath.IsEnabled = !PolicyManager.IsSettingLocked("CustomLogoPath");
            TxtBrandCustomSupportLabel.IsEnabled = !PolicyManager.IsSettingLocked("CustomSupportLabel");
            TxtBrandCustomSupportUrl.IsEnabled = !PolicyManager.IsSettingLocked("CustomSupportUrl");
            BtnBrowseBrandLogo.IsEnabled = !PolicyManager.IsSettingLocked("CustomLogoPath");
            ChkPreventUserExit.IsEnabled = !PolicyManager.IsSettingLocked("PreventUserExit");
            ChkEnableWatchdog.IsEnabled = !PolicyManager.IsSettingLocked("EnableWatchdogGuardian");
            ChkProtectDacl.IsEnabled = !PolicyManager.IsSettingLocked("ProtectProcessDacl");

            var entries = PolicyManager.GetActiveEntries();
            PolicyEntriesList.ItemsSource = entries;
            TxtNoPolicies.Visibility = entries.Count == 0 ? Visibility.Visible : Visibility.Collapsed;
            PolicyBanner.Visibility = entries.Count > 0 ? Visibility.Visible : Visibility.Collapsed;

            if (entries.Count > 0)
            {
                TxtPolicyCountChip.Text = Loc.Format("Policy_CountChip", entries.Count);
                TxtPolicyBannerDetail.Text = PolicyManager.EnforcementMode == PolicyEnforcementMode.Enforced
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
            TxtHeaderPrintStatus.Text = eff.ReplacePrintScreen ? shortPrimary : "Win";
            ChipProtected.Visibility = (eff.PreventUserExit || eff.EnableWatchdogGuardian) ? Visibility.Visible : Visibility.Collapsed;
            TxtUpdateCurrentVersion.Text = Loc.Format("Updates_CurrentVersion", App.AppVersion, SelfInstallerService.GetInstallScopeLabel());

            TxtHotkeyEngineBadge.Text = HotkeyManager.LastEngineSummary;
            TxtHomeEngineTip.Text = Loc.Format("Home_EngineStatusTip", eff.PrimaryPrintHotkey, eff.QuickOcrHotkey, HotkeyManager.LastEngineSummary);

            KbdRegion.Text = shortPrimary;
            KbdCircular.Text = ShortenKbd(eff.CircularHotkey);
            KbdWindow.Text = ShortenKbd(eff.WindowHotkey);
            KbdMonitor.Text = ShortenKbd(eff.MonitorHotkey);
            KbdFull.Text = ShortenKbd(eff.FullScreenHotkey);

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
            if (!PolicyManager.IsSettingLocked("DefaultCaptureMode")) u.DefaultCaptureMode = GetComboTag(CmbDefaultMode, "Region");
            if (!PolicyManager.IsSettingLocked("PostCaptureWorkflow")) u.PostCaptureWorkflow = GetComboTag(CmbPostWorkflow, "Annotate");
            u.IncludeCursor = ChkIncludeCursor.IsChecked == true;
            if (!PolicyManager.IsSettingLocked("AutoCopyToClipboard")) u.AutoCopyToClipboard = ChkAutoCopy.IsChecked == true;
            if (!PolicyManager.IsSettingLocked("AutoSaveCaptures")) u.AutoSaveCaptures = ChkAutoSave.IsChecked == true;
            if (!PolicyManager.IsSettingLocked("DefaultSaveFolder")) u.SaveFolder = TxtSaveFolder.Text?.Trim();
            if (!PolicyManager.IsSettingLocked("DefaultFileNamePattern")) u.FileNamePattern = TxtFilePattern.Text?.Trim();
            if (!PolicyManager.IsSettingLocked("DefaultImageFormat")) u.ImageFormat = GetComboTag(CmbImageFormat, "PNG");
            if (!PolicyManager.IsSettingLocked("DefaultStudioBackdrop")) u.DefaultStudioBackdrop = GetComboTag(CmbStudioBackdrop, "None");
            if (!PolicyManager.IsSettingLocked("ReplacePrintScreen")) u.ReplacePrintScreen = ChkReplacePrintScreen.IsChecked == true;
            if (!PolicyManager.IsSettingLocked("AllowPrintScreenFallbacks")) u.AllowPrintScreenFallbacks = ChkAllowPrintFallbacks.IsChecked == true;
            if (!PolicyManager.IsSettingLocked("DefaultStepStartNumber") && int.TryParse(TxtDefaultStepStart.Text, out int stepStart))
                u.DefaultStepStartNumber = AppSettings.ClampStepStart(stepStart);
            u.BeautyFrameByDefault = ChkBeautyFrameDefault.IsChecked == true;
            if (!PolicyManager.IsSettingLocked("EnforceWatermark")) u.EnableWatermark = ChkEnableWatermark.IsChecked == true;
            if (!PolicyManager.IsSettingLocked("WatermarkTemplate")) u.WatermarkTemplate = TxtWatermarkTemplate.Text?.Trim();
            if (!PolicyManager.IsSettingLocked("AppLanguage")) u.Language = GetComboTag(CmbLanguage, "Auto");
            if (!PolicyManager.IsSettingLocked("AppThemeMode")) u.ThemeMode = GetComboTag(CmbTheme, "System");
            if (!PolicyManager.IsSettingLocked("StartWithWindows") && !ConfigStore.Effective.PreventUserExit) u.StartWithWindows = ChkStartWithWindows.IsChecked == true;
            u.StartMinimizedInTray = ChkStartMinimized.IsChecked == true;
            if (!ConfigStore.Effective.PreventUserExit) u.CloseToTray = ChkCloseToTray.IsChecked == true;
            u.ShowNotifications = ChkShowNotifications.IsChecked == true;
            if (!PolicyManager.IsSettingLocked("EnableAutoUpdate")) u.EnableAutoUpdate = ChkEnableAutoUpdate.IsChecked == true;
            if (!PolicyManager.IsSettingLocked("AutoUpdateMode")) u.AutoUpdateMode = GetComboTag(CmbAutoUpdateMode, "AutoInstall");
            if (!PolicyManager.IsSettingLocked("UpdateCheckIntervalHours") && int.TryParse(TxtUpdateInterval.Text, out int hours))
                u.UpdateCheckIntervalHours = AppSettings.ClampUpdateInterval(hours);
            if (!PolicyManager.IsSettingLocked("PreventUserExit")) u.PreventUserExit = ChkPreventUserExit.IsChecked == true;
            if (!PolicyManager.IsSettingLocked("EnableWatchdogGuardian")) u.EnableWatchdogGuardian = ChkEnableWatchdog.IsChecked == true;
            if (!PolicyManager.IsSettingLocked("ProtectProcessDacl")) u.ProtectProcessDacl = ChkProtectDacl.IsChecked == true;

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

        private void ClearRecent_Click(object sender, RoutedEventArgs e)
        {
            App.CurrentApp?.RecentCaptures.Clear();
            UpdateRecentEmptyVisibility();
        }

        private void PresetDesktopHotkeys_Click(object sender, RoutedEventArgs e)
        {
            RestoreDefaultHotkeys_Click(sender, e);
        }

        private void PresetNotebookHotkeys_Click(object sender, RoutedEventArgs e)
        {
            var u = ConfigStore.UserSettings;
            if (!PolicyManager.IsSettingLocked("ReplacePrintScreen")) u.ReplacePrintScreen = true;
            if (!PolicyManager.IsSettingLocked("AllowPrintScreenFallbacks")) u.AllowPrintScreenFallbacks = true;
            if (!PolicyManager.IsSettingLocked("PrimaryPrintHotkey")) u.PrimaryPrintHotkey = "Ctrl+Shift+S";
            if (!PolicyManager.IsSettingLocked("RegionHotkey")) u.RegionHotkey = "F12";
            if (!PolicyManager.IsSettingLocked("WindowHotkey")) u.WindowHotkey = "Ctrl+Shift+W";
            if (!PolicyManager.IsSettingLocked("MonitorHotkey")) u.MonitorHotkey = "Ctrl+Shift+M";
            if (!PolicyManager.IsSettingLocked("FullScreenHotkey")) u.FullScreenHotkey = "Ctrl+Shift+F";
            if (!PolicyManager.IsSettingLocked("QuickOcrHotkey")) u.QuickOcrHotkey = "Ctrl+Shift+O";
            ConfigStore.Save();
            LoadSettingsIntoUi();
        }

        private void RestoreDefaultHotkeys_Click(object sender, RoutedEventArgs e)
        {
            var d = new AppSettings();
            var u = ConfigStore.UserSettings;
            if (!PolicyManager.IsSettingLocked("ReplacePrintScreen")) u.ReplacePrintScreen = d.ReplacePrintScreen;
            if (!PolicyManager.IsSettingLocked("AllowPrintScreenFallbacks")) u.AllowPrintScreenFallbacks = d.AllowPrintScreenFallbacks;
            if (!PolicyManager.IsSettingLocked("PrimaryPrintHotkey")) u.PrimaryPrintHotkey = d.PrimaryPrintHotkey;
            if (!PolicyManager.IsSettingLocked("RegionHotkey")) u.RegionHotkey = d.RegionHotkey;
            if (!PolicyManager.IsSettingLocked("CircularHotkey")) u.CircularHotkey = d.CircularHotkey;
            if (!PolicyManager.IsSettingLocked("WindowHotkey")) u.WindowHotkey = d.WindowHotkey;
            if (!PolicyManager.IsSettingLocked("MonitorHotkey")) u.MonitorHotkey = d.MonitorHotkey;
            if (!PolicyManager.IsSettingLocked("FullScreenHotkey")) u.FullScreenHotkey = d.FullScreenHotkey;
            if (!PolicyManager.IsSettingLocked("DelayedCaptureHotkey")) u.DelayedCaptureHotkey = d.DelayedCaptureHotkey;
            if (!PolicyManager.IsSettingLocked("QuickOcrHotkey")) u.QuickOcrHotkey = d.QuickOcrHotkey;
            if (!PolicyManager.IsSettingLocked("ColorPickerHotkey")) u.ColorPickerHotkey = d.ColorPickerHotkey;
            if (!PolicyManager.IsSettingLocked("OpenAppHotkey")) u.OpenAppHotkey = d.OpenAppHotkey;
            ConfigStore.Save();
            LoadSettingsIntoUi();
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
                    ScreenCaptureService.SaveBitmap(item.Preview, filePath, "PNG");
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
                new EditorWindow(item.Preview, AppSettings.ParseCaptureMode(item.Mode), ConfigStore.Effective.DefaultStepStartNumber).Show();
        }

        private void RecentCopy_Click(object sender, RoutedEventArgs e)
        {
            if (sender is Button b && b.Tag is CaptureHistoryItem item && item.Preview != null)
                ScreenCaptureService.CopyToClipboard(item.Preview);
        }

        private async void RecentOcr_Click(object sender, RoutedEventArgs e)
        {
            if (ConfigStore.Effective.DisableOcr) return;
            if (sender is Button b && b.Tag is CaptureHistoryItem item && item.Preview != null)
            {
                b.IsEnabled = false;
                try
                {
                    string text = await OcrService.ExtractTextAsync(item.Preview);
                    if (!string.IsNullOrWhiteSpace(text))
                    {
                        Clipboard.SetText(text);
                        MessageBox.Show(this, text, Loc.Get("Editor_OcrTitle"), MessageBoxButton.OK, MessageBoxImage.Information);
                    }
                    else
                    {
                        MessageBox.Show(this, Loc.Get("Editor_OcrEmpty"), Loc.Get("Editor_OcrTitle"), MessageBoxButton.OK, MessageBoxImage.Information);
                    }
                }
                finally { b.IsEnabled = true; }
            }
        }

        private void RecentPin_Click(object sender, RoutedEventArgs e)
        {
            if (ConfigStore.Effective.DisablePinToScreen) return;
            if (sender is Button b && b.Tag is CaptureHistoryItem item && item.Preview != null)
                new PinWindow(item.Preview).Show();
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
