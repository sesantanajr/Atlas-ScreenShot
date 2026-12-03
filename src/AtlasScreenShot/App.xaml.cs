using System;
using System.Collections.ObjectModel;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Media.Imaging;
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
                return ver != null ? $"{ver.Major}.{ver.Minor}.{ver.Build}" : "1.0.0";
            }
        }

        public ObservableCollection<CaptureHistoryItem> RecentCaptures { get; } = new ObservableCollection<CaptureHistoryItem>();

        private SingleInstanceManager _singleInstance;
        private HotkeyManager _hotkeyManager;
        private TrayService _trayService;
        private MainWindow _mainWindow;
        private bool _captureInProgress;

        protected override void OnStartup(StartupEventArgs e)
        {
            base.OnStartup(e);
            var args = e.Args ?? Array.Empty<string>();

            // Fast CLI utilities (used by MSI silent upgrades, Intune scripts, and CI verification)
            if (args.Any(a => a.Equals("--version", StringComparison.OrdinalIgnoreCase)))
            {
                Console.WriteLine(AppVersion);
                Shutdown(0);
                return;
            }

            if (args.Any(a => a.Equals("--quit", StringComparison.OrdinalIgnoreCase)))
            {
                SingleInstanceManager.SignalQuit();
                Shutdown(0);
                return;
            }

            ConfigStore.Load();
            Loc.Initialize(ConfigStore.Effective.Language);
            ThemeManager.Initialize();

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
            if (!_singleInstance.TryAcquire())
            {
                if (immediateCapture.HasValue)
                    SingleInstanceManager.TrySendCommand("CAPTURE:" + immediateCapture.Value);
                else if (!startBackground)
                    SingleInstanceManager.TrySendCommand("ACTIVATE");
                Shutdown(0);
                return;
            }

            _singleInstance.CommandReceived += HandleIpcCommand;

            StartupManager.SyncWithSettings();

            _hotkeyManager = new HotkeyManager();
            _hotkeyManager.HotkeyTriggered += HandleHotkeyAction;
            _hotkeyManager.Start();

            _trayService = new TrayService(
                onCaptureRequested: (mode, delay) => StartCapture(mode, delay),
                onOpenMainWindow: () => ShowMainWindow(),
                onOpenSettings: () => ShowMainWindow("capture"),
                onExitRequested: () => ExitApplication());
            _trayService.Initialize();

            ConfigStore.SettingsChanged += () =>
            {
                PolicyManager.Refresh();
                Loc.SetLanguage(ConfigStore.Effective.Language);
                ThemeManager.Apply();
                StartupManager.SyncWithSettings();
                _hotkeyManager?.ReloadBindings();
                _trayService?.RebuildMenu();
            };

            if (immediateCapture.HasValue)
            {
                StartCapture(immediateCapture.Value, ConfigStore.Effective.DefaultDelaySeconds);
            }
            else if (!startBackground)
            {
                ShowMainWindow();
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
                {
                    ExitApplication();
                }
                else if (cmd.Equals("ACTIVATE", StringComparison.OrdinalIgnoreCase))
                {
                    ShowMainWindow();
                }
                else if (cmd.StartsWith("CAPTURE:", StringComparison.OrdinalIgnoreCase))
                {
                    var mode = AppSettings.ParseCaptureMode(cmd.Substring("CAPTURE:".Length));
                    StartCapture(mode, ConfigStore.Effective.DefaultDelaySeconds);
                }
            }));
        }

        private void HandleHotkeyAction(HotkeyAction action)
        {
            var eff = ConfigStore.Effective;
            switch (action)
            {
                case HotkeyAction.PrimaryPrint:
                    StartCapture(eff.GetCaptureModeEnum(), eff.DefaultDelaySeconds);
                    break;
                case HotkeyAction.RegionCapture:
                    StartCapture(CaptureMode.Region, 0);
                    break;
                case HotkeyAction.CircularCapture:
                    StartCapture(CaptureMode.Circular, 0);
                    break;
                case HotkeyAction.WindowCapture:
                    StartCapture(CaptureMode.Window, 0);
                    break;
                case HotkeyAction.MonitorCapture:
                    StartCapture(CaptureMode.Monitor, 0);
                    break;
                case HotkeyAction.FullScreenCapture:
                    StartCapture(CaptureMode.FullScreen, 0);
                    break;
                case HotkeyAction.DelayedCapture:
                    StartCapture(eff.GetCaptureModeEnum(), Math.Max(3, eff.DefaultDelaySeconds));
                    break;
                case HotkeyAction.OpenApp:
                    ShowMainWindow();
                    break;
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

            if (!_mainWindow.IsVisible)
                _mainWindow.Show();
            if (_mainWindow.WindowState == WindowState.Minimized)
                _mainWindow.WindowState = WindowState.Normal;
            _mainWindow.Activate();
            _mainWindow.Focus();
        }

        public async void StartCapture(CaptureMode mode, int delaySeconds, int? stepStartOverride = null)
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
                    await Task.Delay(120); // Ensure pill is fully dismissed before BitBlt
                }

                var screenData = ScreenCaptureService.CaptureVirtualScreen(ConfigStore.Effective.IncludeCursor);
                int stepStart = stepStartOverride ?? ConfigStore.Effective.DefaultStepStartNumber;

                var overlay = new CaptureOverlayWindow(screenData, mode, stepStart);
                overlay.ShowDialog();

                if (overlay.ResultBitmap != null)
                {
                    HandleCaptureOutput(overlay.ResultBitmap, overlay.FinalCaptureMode, overlay.ResultAction, overlay.SavedPath);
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

        public void HandleCaptureOutput(BitmapSource bitmap, CaptureMode mode, CaptureResultAction action, string existingPath = null)
        {
            if (bitmap == null) return;
            var eff = ConfigStore.Effective;
            string savedPath = existingPath;

            if (action == CaptureResultAction.Copy || eff.AutoCopyToClipboard)
                ScreenCaptureService.CopyToClipboard(bitmap);

            if (string.IsNullOrEmpty(savedPath) && (action == CaptureResultAction.Save || eff.AutoSaveCaptures))
                savedPath = ScreenCaptureService.SaveBitmap(bitmap);

            var entry = new CaptureHistoryItem
            {
                CapturedAt = DateTime.Now,
                Mode = mode.ToString(),
                Width = bitmap.PixelWidth,
                Height = bitmap.PixelHeight,
                FilePath = savedPath,
                Preview = bitmap
            };
            RecentCaptures.Insert(0, entry);
            while (RecentCaptures.Count > 24)
                RecentCaptures.RemoveAt(RecentCaptures.Count - 1);

            if (action == CaptureResultAction.Pin && !eff.DisablePinToScreen)
            {
                var pin = new PinWindow(bitmap);
                pin.Show();
            }
            else if (action == CaptureResultAction.OpenEditor)
            {
                var editor = new EditorWindow(bitmap, mode, eff.DefaultStepStartNumber);
                editor.Show();
            }
            else if (!string.IsNullOrEmpty(savedPath))
            {
                _trayService?.ShowNotification("Atlas ScreenShot", Loc.Format("Editor_Saved", Path.GetFileName(savedPath)));
            }
            else if (action == CaptureResultAction.Copy)
            {
                _trayService?.ShowNotification("Atlas ScreenShot", Loc.Get("Editor_Copied"));
            }
        }

        public void ExitApplication()
        {
            _hotkeyManager?.Dispose();
            _trayService?.Dispose();
            _singleInstance?.Dispose();
            Shutdown(0);
        }
    }
}
