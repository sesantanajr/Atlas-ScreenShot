using System;
using System.Collections.ObjectModel;
using System.IO;
using System.Linq;
using System.Media;
using System.Reflection;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Media.Imaging;
using System.Windows.Threading;
using Atlas.ScreenShot.Core;
using Atlas.ScreenShot.Localization;
using Atlas.ScreenShot.Views;

namespace Atlas.ScreenShot
{
    public partial class App : Application
    {
        public static App CurrentApp => (App)Current;
        public static string AppVersion
        {
            get
            {
                var ver = Assembly.GetExecutingAssembly().GetName().Version;
                return ver != null ? $"{ver.Major}.{ver.Minor}.{ver.Build}" : "1.2.7";
            }
        }

        public ObservableCollection<CaptureHistoryItem> RecentCaptures { get; } = new ObservableCollection<CaptureHistoryItem>();
        public UpdateReleaseInfo PendingUpdateRelease { get; private set; }
        public Rect LastCapturedLogicalRect { get; set; } = Rect.Empty;

        private SingleInstanceManager _singleInstance;
        private HotkeyManager _hotkeyManager;
        private TrayService _trayService;
        private MainWindow _mainWindow;
        private DispatcherTimer _updateTimer;
        private DispatcherTimer _autoUpdateTimer;
        private bool _autoUpdateStarting;

        /// <summary>
        /// The SYSTEM updater task could not be started (removed by an administrator, or blocked): the Updates page then
        /// offers "Update now" with the Windows confirmation (UAC) instead.
        /// </summary>
        public bool SilentMachineUpdateUnavailable { get; private set; }
        /// <summary>True while an automatic update waits for every window of the app to be closed.</summary>
        public bool AutoUpdateWaitingForIdle => _autoUpdateTimer?.IsEnabled == true;
        private DispatcherTimer _policyWatchTimer;
        private bool _captureInProgress;

        protected override void OnStartup(StartupEventArgs e)
        {
            base.OnStartup(e);
            RegisterGlobalExceptionGuards();

            var args = e.Args ?? Array.Empty<string>();

            // Fast CLI utilities (MSI, Intune Proactive Remediations, CI verification)
            if (args.Any(a => a.Equals("--version", StringComparison.OrdinalIgnoreCase)))
            {
                Console.WriteLine(AppVersion);
                Shutdown(0);
                return;
            }

            ConfigStore.Load();
            Loc.Initialize(ConfigStore.Effective.Language);

            if (args.Any(a => a.Equals("--quit", StringComparison.OrdinalIgnoreCase)))
            {
                if (ConfigStore.Effective.PreventUserExit && !UpdateService.IsCurrentProcessElevated() && !WatchdogService.IsAuthorizedShutdownAllowed())
                {
                    Console.Error.WriteLine("Quit blocked by policy (PreventUserExit).");
                    Shutdown(1);
                    return;
                }
                WatchdogService.BeginMaintenanceWindow(TimeSpan.FromSeconds(45));
                SingleInstanceManager.SignalQuit();
                Shutdown(0);
                return;
            }

            // OS Scheduled Task Guardian check (--ensure-running [--at-logon])
            if (args.Any(a => a.Equals("--ensure-running", StringComparison.OrdinalIgnoreCase)))
            {
                bool atLogon = args.Any(a => a.Equals("--at-logon", StringComparison.OrdinalIgnoreCase));
                int grc = WatchdogService.EnsurePrimaryAgentAlive(forceIfAutoStart: atLogon);
                Shutdown(grc);
                return;
            }

            // Companion anti-termination watchdog mode (--watchdog <parentPid>)
            int watchIdx = Array.FindIndex(args, a => a.Equals("--watchdog", StringComparison.OrdinalIgnoreCase));
            if (watchIdx >= 0)
            {
                int parentPid = (watchIdx + 1 < args.Length && int.TryParse(args[watchIdx + 1], out int parsedPid)) ? parsedPid : -1;
                int wrc = WatchdogService.RunWatchdogLoop(parentPid);
                Shutdown(wrc);
                return;
            }

            ThemeManager.Initialize();
            SessionEnding += (s, ev) => WatchdogService.NotifySessionEnding();

            if (args.Any(a => a.Equals("--status", StringComparison.OrdinalIgnoreCase)))
            {
                Console.WriteLine(SelfInstallerService.BuildDiagnosticsJson());
                Shutdown(0);
                return;
            }

            bool isSilent = args.Any(a => a.Equals("--silent", StringComparison.OrdinalIgnoreCase) || a.Equals("--quiet", StringComparison.OrdinalIgnoreCase));

            if (args.Any(a => a.Equals("--uninstall", StringComparison.OrdinalIgnoreCase)))
            {
                bool ok = SelfInstallerService.UninstallPerUser();
                Shutdown(ok ? 0 : 1);
                return;
            }

            if (args.Any(a => a.Equals("--install", StringComparison.OrdinalIgnoreCase) || a.Equals("--setup", StringComparison.OrdinalIgnoreCase)))
            {
                if (isSilent)
                {
                    // Run on the thread pool: InstallAsync awaits without ConfigureAwait(false) (the Setup wizard needs
                    // its progress callbacks on the UI thread), so blocking the Dispatcher thread here deadlocked forever.
                    int installExit = 0;
                    try
                    {
                        Task.Run(() => SelfInstallerService.InstallAsync(new InstallOptions { LaunchAfterFinish = false })).GetAwaiter().GetResult();
                    }
                    catch (Exception ex)
                    {
                        installExit = 1;
                        try { Console.Error.WriteLine("Atlas ScreenShot silent install failed: " + ex.Message); } catch { }
                    }
                    Shutdown(installExit);
                    return;
                }
                var wizard = new SetupWindow();
                bool? ok = wizard.ShowDialog();
                if (ok != true || !wizard.ShouldLaunchAfterClose)
                {
                    Shutdown(0);
                    return;
                }
            }

            if (args.Any(a => a.Equals("--update", StringComparison.OrdinalIgnoreCase)))
            {
                RunCliUpdateAsync(isSilent);
                return;
            }

            // Deterministic CI visual snapshot mode (--snapshot <outputDir>)
            int snapIdx = Array.FindIndex(args, a => a.Equals("--snapshot", StringComparison.OrdinalIgnoreCase));
            if (snapIdx >= 0 && snapIdx + 1 < args.Length)
            {
                string outDir = args[snapIdx + 1];
                int rc = SnapshotRunner.Run(outDir);
                Shutdown(rc);
                return;
            }

            bool startBackground = args.Any(a => a.Equals("--background", StringComparison.OrdinalIgnoreCase) ||
                                                 a.Equals("--minimized", StringComparison.OrdinalIgnoreCase));
            CaptureMode? immediateCapture = ParseCaptureArg(args);

            _singleInstance = new SingleInstanceManager();
            bool afterUpdate = args.Any(a => a.Equals("--after-update", StringComparison.OrdinalIgnoreCase));
            if (!_singleInstance.TryAcquire(afterUpdate ? 20000 : 0))
            {
                if (immediateCapture.HasValue)
                    SingleInstanceManager.TrySendCommand("CAPTURE:" + immediateCapture.Value);
                else if (!startBackground)
                    SingleInstanceManager.TrySendCommand("ACTIVATE");
                Shutdown(0);
                return;
            }

            _singleInstance.CommandReceived += HandleIpcCommand;
            WatchdogService.ClearMaintenanceWindow();
            StartupManager.SyncWithSettings();
            WatchdogService.SyncGuardianFromMainProcess();

            _hotkeyManager = new HotkeyManager();
            _hotkeyManager.HotkeyTriggered += HandleHotkeyAction;
            _hotkeyManager.ExternalPolicyOrSettingChanged += SyncLivePoliciesIfChanged;
            _hotkeyManager.Start();

            _trayService = new TrayService(
                onCaptureRequested: (mode, delay) => StartCapture(mode, delay),
                onRepeatLastRegionRequested: () => RepeatLastRegionCapture(),
                onQuickOcrRequested: () => StartCapture(CaptureMode.Region, 0, quickOcrOnly: true),
                onColorPickerRequested: () => StartColorPicker(),
                onOpenMainWindow: () => ShowMainWindow(),
                onOpenSettings: () => ShowMainWindow("capture"),
                onCheckUpdates: () => ShowMainWindow("updates"),
                onExitRequested: () => ExitApplication(internalAuthorized: false));
            _trayService.Initialize();

            ConfigStore.SettingsChanged += () =>
            {
                PolicyManager.Refresh();
                Loc.SetLanguage(ConfigStore.Effective.Language);
                ThemeManager.Apply();
                StartupManager.SyncWithSettings();
                WatchdogService.SyncGuardianFromMainProcess();
                _hotkeyManager?.ReloadBindings();
                _trayService?.EnsureHealthy();
                _trayService?.RebuildMenu();
                _mainWindow?.LoadSettingsIntoUi();
            };

            StartLivePolicyWatcher();
            StartBackgroundUpdateScheduler();

            if (immediateCapture.HasValue)
                StartCapture(immediateCapture.Value, ConfigStore.Effective.DefaultDelaySeconds);
            else if (!startBackground)
                ShowMainWindow();
        }

        private async void RunCliUpdateAsync(bool silent)
        {
            // Run by the SYSTEM updater task (or by Intune): no window and no notification. When elevated, the result is
            // recorded in HKLM, where the app's Updates page reads it.
            bool record = UpdateService.IsCurrentProcessElevated();
            try
            {
                var check = await UpdateService.CheckForUpdatesAsync();
                if (check.Disabled)
                {
                    if (record) MachineUpdater.WriteStatus("disabled", AppVersion, check.ErrorMessage);
                    Console.WriteLine(check.ErrorMessage);
                    Shutdown(0);
                    return;
                }
                if (!string.IsNullOrEmpty(check.ErrorMessage))
                {
                    if (record) MachineUpdater.WriteStatus("failed", AppVersion, check.ErrorMessage);
                    Console.Error.WriteLine(check.ErrorMessage);
                    Shutdown(1);
                    return;
                }
                if (check.UpdateAvailable && check.LatestRelease != null)
                {
                    string target = check.LatestRelease.Version;
                    if (record && MachineUpdater.IsVersionBlocked(target))
                    {
                        string blocked = $"v{target} failed verification recently; it is not downloaded again before 24 hours.";
                        MachineUpdater.WriteStatus("skipped", target, blocked);
                        Console.Error.WriteLine(blocked);
                        Shutdown(1);
                        return;
                    }

                    var apply = await UpdateService.DownloadAndApplyUpdateAsync(check.LatestRelease, silent);
                    // A working MSI upgrade ends this process (the setup closes AtlasScreenShot.exe): reaching this line
                    // means it failed, or it finished before the previous version's cleanup ran.
                    if (record)
                    {
                        if (!apply.Success && !apply.Retryable) MachineUpdater.BlockVersion(target);
                        MachineUpdater.WriteStatus(apply.Success ? "installed" : "failed", target, apply.Message);
                    }
                    Console.WriteLine(apply.Message);
                    Shutdown(apply.Success ? 0 : 1);
                    return;
                }

                if (record) MachineUpdater.WriteStatus("up-to-date", AppVersion, $"Up to date (v{AppVersion}).");
                Console.WriteLine($"Up to date (v{AppVersion}).");
                Shutdown(0);
            }
            catch (Exception ex)
            {
                if (record) MachineUpdater.WriteStatus("failed", AppVersion, ex.Message);
                Console.Error.WriteLine(ex.Message);
                Shutdown(1);
            }
        }

        private void StartLivePolicyWatcher()
        {
            _policyWatchTimer = new DispatcherTimer { Interval = TimeSpan.FromSeconds(5) };
            _policyWatchTimer.Tick += (s, e) =>
            {
                SyncLivePoliciesIfChanged();
                _hotkeyManager?.EnsureHealthy();
                _trayService?.EnsureHealthy();
            };
            _policyWatchTimer.Start();
        }

        private void SyncLivePoliciesIfChanged()
        {
            try
            {
                if (!PolicyManager.RefreshIfChanged()) return;
                Loc.SetLanguage(ConfigStore.Effective.Language);
                ThemeManager.Apply();
                StartupManager.SyncWithSettings();
                WatchdogService.SyncGuardianFromMainProcess();
                _hotkeyManager?.ReloadBindings();
                _trayService?.RebuildMenu();
                _mainWindow?.LoadSettingsIntoUi();
            }
            catch { }
        }

        private void StartBackgroundUpdateScheduler()
        {
            _updateTimer = new DispatcherTimer { Interval = TimeSpan.FromMinutes(30) };
            _updateTimer.Tick += async (s, e) => await CheckBackgroundUpdateIfDueAsync();
            _updateTimer.Start();

            // Keep the previous binaries (*.old) until this version has run healthily for two minutes, so a broken
            // update can still be rolled back by hand; only then remove them and stale update staging folders.
            Task.Run(async () =>
            {
                await Task.Delay(TimeSpan.FromMinutes(2));
                UpdateService.CleanupOldBinaries();
                UpdateService.CleanupStaleStagingFolders();
            });

            // Non-blocking check 8 seconds after startup if due
            Task.Run(async () =>
            {
                await Task.Delay(8000);
                await Dispatcher.InvokeAsync(async () => await CheckBackgroundUpdateIfDueAsync());
            });
        }

        private async Task CheckBackgroundUpdateIfDueAsync()
        {
            if (!UpdateService.ShouldCheckNow()) return;
            var eff = ConfigStore.Effective;
            var check = await UpdateService.CheckForUpdatesAsync();
            if (!check.UpdateAvailable || check.LatestRelease == null) return;

            PendingUpdateRelease = check.LatestRelease;

            if (eff.AutoUpdateMode == "AutoInstall")
            {
                // One attempt per version, again after 12 hours if the app is still on the old version.
                if (!IsAutoUpdateAttemptDue(check.LatestRelease.Version))
                    return;

                // Installed silently, with no UAC prompt, installer window or notification, as soon as no capture,
                // editor or other window of the app is open (an update closes the app).
                StartAutoUpdateWhenIdle();
            }
            else if (eff.AutoUpdateMode == "NotifyOnly")
            {
                _trayService?.ShowNotification("Atlas ScreenShot",
                    Loc.Format("Updates_StatusAvailable", check.LatestRelease.Version));
            }
        }

        private static bool IsAutoUpdateAttemptDue(string version)
        {
            var user = ConfigStore.UserSettings;
            return UpdateService.IsAutoUpdateAttemptDue(user.LastAttemptedAutoUpdateVersion, user.LastAttemptedAutoUpdateUtc, version, DateTime.UtcNow);
        }

        private static void RecordAutoUpdateAttempt(string version)
        {
            ConfigStore.UserSettings.LastAttemptedAutoUpdateVersion = version;
            ConfigStore.UserSettings.LastAttemptedAutoUpdateUtc = DateTime.UtcNow.ToString("O");
            ConfigStore.Save(raiseEvent: false);
        }

        /// <summary>True when the app is in use: updating now would close a capture, the editor or another window.</summary>
        public bool IsBusyForUpdate()
        {
            foreach (Window window in Windows)
            {
                if (window.IsVisible) return true;
            }
            return false;
        }

        private void StartAutoUpdateWhenIdle()
        {
            if (_autoUpdateTimer == null)
            {
                _autoUpdateTimer = new DispatcherTimer { Interval = TimeSpan.FromSeconds(30) };
                _autoUpdateTimer.Tick += async (s, e) => await TryStartAutoUpdateAsync();
            }
            _autoUpdateTimer.Start();
            _ = TryStartAutoUpdateAsync();
        }

        private async Task TryStartAutoUpdateAsync()
        {
            var release = PendingUpdateRelease;
            if (release == null)
            {
                _autoUpdateTimer?.Stop();
                return;
            }
            if (_autoUpdateStarting || _captureInProgress || IsBusyForUpdate()) return;

            _autoUpdateStarting = true;
            _autoUpdateTimer?.Stop();
            try
            {
                RecordAutoUpdateAttempt(release.Version);

                // Per-machine (MSI) installs: the SYSTEM updater task installs without asking for administrator rights
                if (SelfInstallerService.IsMachineMsiInstalled() && !UpdateService.IsCurrentProcessElevated())
                {
                    MachineUpdater.RequestRelaunchAfterSetup();
                    var (started, error) = await MachineUpdater.TryStartAsync();
                    if (!started)
                    {
                        SilentMachineUpdateUnavailable = true;
                        Atlas.ScreenShot.Shared.ResilienceLog.Write("update", $"Silent update to v{release.Version} could not start the updater task: {error}");
                    }
                    return;
                }

                // Portable and per-user copies (and an elevated session): this process applies the update itself
                var apply = await UpdateService.DownloadAndApplyUpdateAsync(release, silent: true);
                if (apply.Success)
                {
                    ExitApplication(internalAuthorized: true);
                }
                else if (apply.Retryable)
                {
                    // Transient failure (network, installer busy): allow a new attempt at the next scheduled check.
                    // Verification failures (hash/signature) stay blocked for this version.
                    ConfigStore.UserSettings.LastAttemptedAutoUpdateVersion = string.Empty;
                    ConfigStore.Save(raiseEvent: false);
                }
            }
            finally
            {
                _autoUpdateStarting = false;
            }
        }

        private static CaptureMode? ParseCaptureArg(string[] args)
        {
            int idx = Array.FindIndex(args, a => a.Equals("--capture", StringComparison.OrdinalIgnoreCase));
            if (idx < 0) return null;
            if (idx + 1 < args.Length) return AppSettings.ParseCaptureMode(args[idx + 1]);
            return ConfigStore.Effective.GetCaptureModeEnum();
        }

        private void HandleIpcCommand(string cmd)
        {
            Dispatcher.BeginInvoke(new Action(() =>
            {
                if (cmd.Equals("QUIT", StringComparison.OrdinalIgnoreCase))
                    ExitApplication(internalAuthorized: false);
                else if (cmd.Equals("ACTIVATE", StringComparison.OrdinalIgnoreCase))
                    ShowMainWindow();
                else if (cmd.StartsWith("CAPTURE:", StringComparison.OrdinalIgnoreCase))
                    StartCapture(AppSettings.ParseCaptureMode(cmd.Substring("CAPTURE:".Length)), ConfigStore.Effective.DefaultDelaySeconds);
            }));
        }

        private void HandleHotkeyAction(HotkeyAction action)
        {
            var eff = ConfigStore.Effective;
            switch (action)
            {
                case HotkeyAction.PrimaryPrint: StartCapture(eff.GetCaptureModeEnum(), eff.DefaultDelaySeconds); break;
                case HotkeyAction.RegionCapture: StartCapture(CaptureMode.Region, 0); break;
                case HotkeyAction.CircularCapture: StartCapture(CaptureMode.Circular, 0); break;
                case HotkeyAction.FreeformCapture: StartCapture(CaptureMode.Freeform, 0); break;
                case HotkeyAction.RepeatLastRegion: RepeatLastRegionCapture(); break;
                case HotkeyAction.WindowCapture: StartCapture(CaptureMode.Window, 0); break;
                case HotkeyAction.MonitorCapture: StartCapture(CaptureMode.Monitor, 0); break;
                case HotkeyAction.FullScreenCapture: StartCapture(CaptureMode.FullScreen, 0); break;
                case HotkeyAction.DelayedCapture: StartCapture(eff.GetCaptureModeEnum(), Math.Max(3, eff.DefaultDelaySeconds)); break;
                case HotkeyAction.QuickOcrCapture:
                    if (!eff.DisableOcr) StartCapture(CaptureMode.Region, 0, quickOcrOnly: true);
                    break;
                case HotkeyAction.ColorPicker: StartColorPicker(); break;
                case HotkeyAction.OpenApp: ShowMainWindow(); break;
            }
        }

        public static void SuspendHotkeys(bool suspend)
        {
            if (CurrentApp?._hotkeyManager != null)
                CurrentApp._hotkeyManager.IsSuspended = suspend;
        }

        public void ShowMainWindow(string section = null)
        {
            if (_mainWindow == null)
            {
                _mainWindow = new MainWindow();
                _mainWindow.Closed += (s, e) => _mainWindow = null;
            }
            if (!string.IsNullOrEmpty(section))
                _mainWindow.NavigateToSection(section);

            if (!_mainWindow.IsVisible) _mainWindow.Show();
            if (_mainWindow.WindowState == WindowState.Minimized) _mainWindow.WindowState = WindowState.Normal;
            _mainWindow.Activate();
            _mainWindow.Focus();
        }

        public async void StartColorPicker()
        {
            if (_captureInProgress) return;
            _captureInProgress = true;
            bool restoreMain = false;
            try
            {
                if (_mainWindow != null && _mainWindow.IsVisible && _mainWindow.WindowState != WindowState.Minimized)
                {
                    restoreMain = true;
                    _mainWindow.Hide();
                    await Task.Delay(140);
                }
                using (var screen = ScreenCaptureService.CaptureVirtualScreen(includeCursor: false))
                {
                    var picker = new ColorPickerWindow(screen);
                    picker.ShowDialog();
                    if (!string.IsNullOrEmpty(picker.CopiedValue))
                        _trayService?.ShowNotification("Atlas ScreenShot", Loc.Format("ColorPicker_Copied", picker.CopiedValue));
                }
            }
            finally
            {
                _captureInProgress = false;
                if (restoreMain && _mainWindow != null && !_mainWindow.IsVisible) _mainWindow.Show();
            }
        }

        public void RepeatLastRegionCapture()
        {
            StartCapture(CaptureMode.Region, 0, autoLockLastRegion: !LastCapturedLogicalRect.IsEmpty);
        }

        public async void StartCapture(CaptureMode mode, int delaySeconds, int? stepStartOverride = null, bool quickOcrOnly = false, bool autoLockLastRegion = false)
        {
            if (_captureInProgress) return;
            _captureInProgress = true;

            bool restoreMain = false;
            try
            {
                if (_mainWindow != null && _mainWindow.IsVisible && _mainWindow.WindowState != WindowState.Minimized)
                {
                    restoreMain = true;
                    _mainWindow.Hide();
                    await Task.Delay(160);
                }

                if (delaySeconds > 0)
                {
                    var countdown = new CountdownOverlayWindow(delaySeconds);
                    bool completed = await countdown.RunCountdownAsync();
                    if (!completed) return;
                    await Task.Delay(120);
                }

                var screenData = ScreenCaptureService.CaptureVirtualScreen(ConfigStore.Effective.IncludeCursor);
                int stepStart = stepStartOverride ?? ConfigStore.Effective.DefaultStepStartNumber;

                var overlay = new CaptureOverlayWindow(screenData, mode, stepStart, isDemoSnapshot: false, quickOcrMode: quickOcrOnly, autoLockLastRegion: autoLockLastRegion);
                overlay.ShowDialog();

                if (overlay.ResultBitmap != null)
                {
                    if (!overlay.FinalSelectedLogicalRect.IsEmpty && overlay.FinalSelectedLogicalRect.Width >= 10 && overlay.FinalSelectedLogicalRect.Height >= 10)
                        LastCapturedLogicalRect = overlay.FinalSelectedLogicalRect;

                    if (overlay.ResultAction == CaptureResultAction.QuickOcr)
                    {
                        await RunQuickOcrOutputAsync(overlay.ResultBitmap);
                    }
                    else
                    {
                        HandleCaptureOutput(overlay.ResultBitmap, overlay.FinalCaptureMode, overlay.ResultAction, overlay.SavedPath);
                    }
                }
                screenData.Dispose();
            }
            finally
            {
                _captureInProgress = false;
                if (restoreMain && _mainWindow != null && !_mainWindow.IsVisible)
                    _mainWindow.Show();
            }
        }

        private async Task RunQuickOcrOutputAsync(BitmapSource bitmap)
        {
            if (bitmap == null) return;
            try
            {
                string text = await OcrService.ExtractTextAsync(bitmap);
                if (string.IsNullOrWhiteSpace(text))
                {
                    _trayService?.ShowNotification("Atlas ScreenShot · OCR", Loc.Get("Editor_OcrEmpty"));
                }
                else
                {
                    ClipboardHelper.TrySetText(text);
                    string preview = text.Replace("\r", " ").Replace("\n", " ").Trim();
                    if (preview.Length > 120) preview = preview.Substring(0, 117) + "...";
                    _trayService?.ShowNotification("Atlas ScreenShot · OCR", $"{Loc.Get("Editor_OcrCopied")}\n{preview}");
                }
            }
            catch { }
        }

        public void HandleCaptureOutput(BitmapSource bitmap, CaptureMode mode, CaptureResultAction action, string existingPath = null)
        {
            if (bitmap == null) return;
            var eff = ConfigStore.Effective;
            string savedPath = existingPath;

            if (action == CaptureResultAction.Copy || action == CaptureResultAction.SaveAndCopy || eff.AutoCopyToClipboard)
                ScreenCaptureService.CopyToClipboard(bitmap);

            if (!eff.DisableSaveToDisk && string.IsNullOrEmpty(savedPath) && (action == CaptureResultAction.Save || action == CaptureResultAction.SaveAndCopy || eff.AutoSaveCaptures))
                savedPath = ScreenCaptureService.SaveBitmap(bitmap);

            int maxItems = eff.MaxHistoryItems;
            if (maxItems > 0)
            {
                var historyItem = new CaptureHistoryItem
                {
                    CapturedAt = DateTime.Now,
                    Mode = mode.ToString(),
                    Width = bitmap.PixelWidth,
                    Height = bitmap.PixelHeight,
                    FilePath = savedPath
                };
                historyItem.SetFullImage(bitmap);
                RecentCaptures.Insert(0, historyItem);
                while (RecentCaptures.Count > maxItems)
                    RecentCaptures.RemoveAt(RecentCaptures.Count - 1);
            }

            if (eff.PlayCaptureSound)
            {
                try { SystemSounds.Asterisk.Play(); } catch { }
            }

            if (action == CaptureResultAction.Pin && !eff.DisablePinToScreen)
                new PinWindow(bitmap).Show();
            else if (action == CaptureResultAction.OpenEditor)
                new EditorWindow(bitmap, mode, eff.DefaultStepStartNumber).Show();
            else if (!string.IsNullOrEmpty(savedPath))
                _trayService?.ShowNotification("Atlas ScreenShot", Loc.Format("Editor_Saved", Path.GetFileName(savedPath)));
            else if (action == CaptureResultAction.Copy)
                _trayService?.ShowNotification("Atlas ScreenShot", Loc.Get("Editor_Copied"));
        }

        private void RegisterGlobalExceptionGuards()
        {
            DispatcherUnhandledException += (s, exArgs) =>
            {
                LogCrashSafe("Dispatcher", exArgs.Exception);
                exArgs.Handled = true;
            };
            AppDomain.CurrentDomain.UnhandledException += (s, exArgs) =>
            {
                LogCrashSafe("AppDomain", exArgs.ExceptionObject as Exception);
            };
            TaskScheduler.UnobservedTaskException += (s, exArgs) =>
            {
                LogCrashSafe("TaskScheduler", exArgs.Exception);
                exArgs.SetObserved();
            };
        }

        private static void LogCrashSafe(string source, Exception ex)
        {
            if (ex == null) return;
            try
            {
                Directory.CreateDirectory(ConfigStore.DataDirectory);
                string logPath = Path.Combine(ConfigStore.DataDirectory, "error.log");
                var info = new FileInfo(logPath);
                if (info.Exists && info.Length > 512 * 1024)
                {
                    string oldPath = logPath + ".1";
                    try { File.Move(logPath, oldPath, overwrite: true); } catch { }
                }
                File.AppendAllText(logPath, $"[{DateTime.Now:O}] [{source}] {ex}{Environment.NewLine}");
            }
            catch { }
        }

        public void ExitApplication(bool internalAuthorized = false)
        {
            if (!internalAuthorized && ConfigStore.Effective.PreventUserExit && !WatchdogService.IsAuthorizedShutdownAllowed())
            {
                _mainWindow?.Hide();
                return;
            }

            if (internalAuthorized)
                WatchdogService.NotifyAuthorizedInternalExit();

            WatchdogService.StopGuardianFromMainProcess();
            _policyWatchTimer?.Stop();
            _updateTimer?.Stop();
            _hotkeyManager?.Dispose();
            _trayService?.Dispose();
            _singleInstance?.Dispose();
            Shutdown(0);
        }
    }
}
