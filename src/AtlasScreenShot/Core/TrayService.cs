using System;
using System.Diagnostics;
using System.IO;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Interop;
using Atlas.ScreenShot.Localization;
using Microsoft.Win32;
using Drawing = System.Drawing;
using WinForms = System.Windows.Forms;

namespace Atlas.ScreenShot.Core
{
    /// <summary>
    /// Self-healing Windows System Tray service with Explorer restart recovery (TaskbarCreated),
    /// early-logon Shell_TrayWnd readiness retries, RDP/SessionSwitch recovery, and automatic
    /// Windows 11 NotifyIconSettings IsPromoted=1 enforcement so the icon never disappears into Hidden Icons.
    /// </summary>
    public sealed class TrayService : IDisposable
    {
        private const string NotifyIconSettingsRegPath = @"Control Panel\NotifyIconSettings";

        private WinForms.NotifyIcon _notifyIcon;
        private WinForms.Timer _singleClickTimer;
        private HwndSource _broadcastSink;
        private uint _taskbarCreatedMsg;
        private string _loadedCustomLogoPath = string.Empty;
        private bool _eventsSubscribed;
        private bool _disposed;

        private readonly Action<CaptureMode, int> _onCaptureRequested;
        private readonly Action _onRepeatLastRegionRequested;
        private readonly Action _onQuickOcrRequested;
        private readonly Action _onColorPickerRequested;
        private readonly Action _onOpenMainWindow;
        private readonly Action _onOpenSettings;
        private readonly Action _onCheckUpdates;
        private readonly Action _onExitRequested;

        public static int PromotedRegistryCount { get; private set; }

        public TrayService(
            Action<CaptureMode, int> onCaptureRequested,
            Action onRepeatLastRegionRequested,
            Action onQuickOcrRequested,
            Action onColorPickerRequested,
            Action onOpenMainWindow,
            Action onOpenSettings,
            Action onCheckUpdates,
            Action onExitRequested)
        {
            _onCaptureRequested = onCaptureRequested;
            _onRepeatLastRegionRequested = onRepeatLastRegionRequested;
            _onQuickOcrRequested = onQuickOcrRequested;
            _onColorPickerRequested = onColorPickerRequested;
            _onOpenMainWindow = onOpenMainWindow;
            _onOpenSettings = onOpenSettings;
            _onCheckUpdates = onCheckUpdates;
            _onExitRequested = onExitRequested;
        }

        public void Initialize()
        {
            if (_disposed) return;

            EnsureBroadcastSink();
            EnsureNotifyIconCreated();
            RebuildMenu();

            if (!_eventsSubscribed)
            {
                _eventsSubscribed = true;
                Loc.LanguageChanged += RebuildMenu;
                try
                {
                    SystemEvents.SessionSwitch += OnSessionSwitch;
                    SystemEvents.DisplaySettingsChanged += OnDisplaySettingsChanged;
                }
                catch { }
            }

            EnforceWindowsTrayPromotionIfEnabled();
            ScheduleEarlyLogonVerification();
        }

        private void ScheduleEarlyLogonVerification()
        {
            // At early Windows logon, explorer.exe may finish creating Shell_TrayWnd and writing
            // HKCU\Control Panel\NotifyIconSettings several hundred milliseconds after Run / Scheduled Task launch.
            Task.Run(async () =>
            {
                foreach (int delayMs in new[] { 700, 2200, 5000, 11000 })
                {
                    if (_disposed) return;
                    await Task.Delay(delayMs);
                    if (_disposed) return;
                    Application.Current?.Dispatcher.BeginInvoke(new Action(() =>
                    {
                        if (_disposed) return;
                        EnsureHealthy(forceReassert: !IsExplorerTrayReady());
                    }));
                }
            });
        }

        private static bool IsExplorerTrayReady()
        {
            try
            {
                return NativeMethods.FindWindow("Shell_TrayWnd", null) != IntPtr.Zero;
            }
            catch
            {
                return true;
            }
        }

        private void EnsureBroadcastSink()
        {
            if (_broadcastSink != null && !_broadcastSink.IsDisposed) return;
            try
            {
                _taskbarCreatedMsg = NativeMethods.RegisterWindowMessage("TaskbarCreated");
                // Must be a top-level hidden tool window (ParentWindow = IntPtr.Zero, NOT HWND_MESSAGE)
                // so Windows delivers HWND_BROADCAST messages like Explorer's "TaskbarCreated".
                var p = new HwndSourceParameters("AtlasScreenShot_TrayWatchSink")
                {
                    Width = 0,
                    Height = 0,
                    PositionX = -32000,
                    PositionY = -32000,
                    WindowStyle = 0,
                    ExtendedWindowStyle = NativeMethods.WS_EX_TOOLWINDOW,
                    ParentWindow = IntPtr.Zero
                };
                _broadcastSink = new HwndSource(p);
                _broadcastSink.AddHook(TraySinkWndProc);
            }
            catch
            {
                _broadcastSink = null;
            }
        }

        private IntPtr TraySinkWndProc(IntPtr hwnd, int msg, IntPtr wParam, IntPtr lParam, ref bool handled)
        {
            if (_taskbarCreatedMsg != 0 && (uint)msg == _taskbarCreatedMsg)
            {
                Application.Current?.Dispatcher.BeginInvoke(new Action(() =>
                {
                    if (_disposed) return;
                    RecreateNotifyIcon();
                }));
            }
            else if (msg == NativeMethods.WM_QUERYENDSESSION)
            {
                WatchdogService.NotifySessionEnding();
            }
            else if (msg == NativeMethods.WM_CLOSE && !WatchdogService.IsAuthorizedShutdownAllowed())
            {
                // Prevent unprivileged taskkill (without /F) from destroying the hidden TaskbarCreated listener window
                handled = true;
            }
            return IntPtr.Zero;
        }

        private void OnSessionSwitch(object sender, SessionSwitchEventArgs e)
        {
            if (e.Reason == SessionSwitchReason.SessionUnlock ||
                e.Reason == SessionSwitchReason.RemoteConnect ||
                e.Reason == SessionSwitchReason.ConsoleConnect)
            {
                Application.Current?.Dispatcher.BeginInvoke(new Action(() =>
                {
                    if (_disposed) return;
                    EnsureHealthy(forceReassert: true);
                }));
            }
        }

        private void OnDisplaySettingsChanged(object sender, EventArgs e)
        {
            Application.Current?.Dispatcher.BeginInvoke(new Action(() =>
            {
                if (_disposed) return;
                EnsureHealthy(forceReassert: false);
            }));
        }

        public void EnsureHealthy(bool forceReassert = false)
        {
            if (_disposed) return;
            EnsureBroadcastSink();

            if (_notifyIcon == null)
            {
                EnsureNotifyIconCreated();
                RebuildMenu();
            }
            else
            {
                string desiredLogo = ConfigStore.Effective.CustomLogoPath ?? string.Empty;
                if (!string.Equals(desiredLogo, _loadedCustomLogoPath, StringComparison.OrdinalIgnoreCase))
                {
                    var prevIcon = _notifyIcon.Icon;
                    _notifyIcon.Icon = LoadTrayIcon(desiredLogo);
                    if (prevIcon != null && !ReferenceEquals(prevIcon, Drawing.SystemIcons.Application))
                    {
                        try { prevIcon.Dispose(); } catch { }
                    }
                }

                if (!_notifyIcon.Visible)
                {
                    _notifyIcon.Visible = true;
                }
                else if (forceReassert && IsExplorerTrayReady())
                {
                    try
                    {
                        _notifyIcon.Visible = false;
                        _notifyIcon.Visible = true;
                    }
                    catch { }
                }
            }

            EnforceWindowsTrayPromotionIfEnabled();
        }

        private void RecreateNotifyIcon()
        {
            if (_disposed) return;
            try
            {
                if (_notifyIcon != null)
                {
                    _notifyIcon.Visible = false;
                    _notifyIcon.Dispose();
                    _notifyIcon = null;
                }
            }
            catch { }

            EnsureNotifyIconCreated();
            RebuildMenu();
            EnforceWindowsTrayPromotionIfEnabled();
        }

        private void EnsureNotifyIconCreated()
        {
            if (_notifyIcon != null) return;

            string customLogo = ConfigStore.Effective.CustomLogoPath ?? string.Empty;
            _notifyIcon = new WinForms.NotifyIcon
            {
                Icon = LoadTrayIcon(customLogo),
                Text = "Atlas ScreenShot",
                Visible = true
            };

            if (_singleClickTimer == null)
            {
                _singleClickTimer = new WinForms.Timer { Interval = 220 };
                _singleClickTimer.Tick += (s, e) =>
                {
                    _singleClickTimer.Stop();
                    Application.Current?.Dispatcher.BeginInvoke(new Action(ExecuteConfiguredLeftClick));
                };
            }

            _notifyIcon.MouseClick += (s, e) =>
            {
                if (e.Button == WinForms.MouseButtons.Left)
                {
                    _singleClickTimer.Stop();
                    _singleClickTimer.Start();
                }
            };
            _notifyIcon.DoubleClick += (s, e) =>
            {
                _singleClickTimer?.Stop();
                Application.Current?.Dispatcher.BeginInvoke(new Action(() => _onOpenMainWindow?.Invoke()));
            };
        }

        private void ExecuteConfiguredLeftClick()
        {
            var eff = ConfigStore.Effective;
            switch (AppSettings.ParseTrayClickAction(eff.TrayClickAction))
            {
                case TrayClickActionMode.OpenHub:
                    _onOpenMainWindow?.Invoke();
                    break;
                case TrayClickActionMode.QuickOcr:
                    if (!eff.DisableOcr && _onQuickOcrRequested != null)
                        _onQuickOcrRequested();
                    else
                        _onCaptureRequested?.Invoke(eff.GetCaptureModeEnum(), eff.DefaultDelaySeconds);
                    break;
                case TrayClickActionMode.RepeatLastRegion:
                    if (_onRepeatLastRegionRequested != null)
                        _onRepeatLastRegionRequested();
                    else
                        _onCaptureRequested?.Invoke(eff.GetCaptureModeEnum(), eff.DefaultDelaySeconds);
                    break;
                default:
                    _onCaptureRequested?.Invoke(eff.GetCaptureModeEnum(), eff.DefaultDelaySeconds);
                    break;
            }
        }

        /// <summary>
        /// Ensures Windows 11 promotes the Atlas ScreenShot icon directly onto the taskbar notification area
        /// (IsPromoted = 1) rather than burying it inside the "Hidden Icons" (Ícones ocultos) overflow flyout.
        /// </summary>
        public static int EnforceWindowsTrayPromotionIfEnabled()
        {
            if (!ConfigStore.Effective.AlwaysShowTrayIcon) return 0;
            int count = PromoteAtlasIconsInRegistry();
            if (count > 0) PromotedRegistryCount = count;
            return count;
        }

        internal static bool IsAtlasNotifyIconPath(string executablePath)
        {
            if (string.IsNullOrWhiteSpace(executablePath)) return false;
            return executablePath.IndexOf("AtlasScreenShot.exe", StringComparison.OrdinalIgnoreCase) >= 0 ||
                   executablePath.IndexOf(@"\Atlas ScreenShot\", StringComparison.OrdinalIgnoreCase) >= 0;
        }

        public static int PromoteAtlasIconsInRegistry()
        {
            int promoted = 0;
            try
            {
                using (var root = Registry.CurrentUser.OpenSubKey(NotifyIconSettingsRegPath, writable: false))
                {
                    if (root == null) return 0;
                    foreach (var subName in root.GetSubKeyNames())
                    {
                        try
                        {
                            using (var sub = Registry.CurrentUser.OpenSubKey(NotifyIconSettingsRegPath + @"\" + subName, writable: true))
                            {
                                if (sub == null) continue;
                                string execPath = sub.GetValue("ExecutablePath") as string;
                                if (!IsAtlasNotifyIconPath(execPath)) continue;

                                promoted++;
                                object cur = sub.GetValue("IsPromoted");
                                if (!(cur is int curInt && curInt == 1))
                                {
                                    sub.SetValue("IsPromoted", 1, RegistryValueKind.DWord);
                                }
                            }
                        }
                        catch { }
                    }
                }
            }
            catch { }

            return promoted;
        }

        public void RebuildMenu()
        {
            if (_notifyIcon == null) return;
            var menu = new WinForms.ContextMenuStrip();
            var eff = ConfigStore.Effective;

            menu.Items.Add(CreateItem(Loc.Get("Tray_CaptureRegion"), () => _onCaptureRequested(CaptureMode.Region, eff.DefaultDelaySeconds)));
            menu.Items.Add(CreateItem(Loc.Get("Tray_CaptureCircular"), () => _onCaptureRequested(CaptureMode.Circular, eff.DefaultDelaySeconds)));
            menu.Items.Add(CreateItem(Loc.Get("Tray_CaptureWindow"), () => _onCaptureRequested(CaptureMode.Window, eff.DefaultDelaySeconds)));
            menu.Items.Add(CreateItem(Loc.Get("Tray_CaptureMonitor"), () => _onCaptureRequested(CaptureMode.Monitor, eff.DefaultDelaySeconds)));
            menu.Items.Add(CreateItem(Loc.Get("Tray_CaptureFull"), () => _onCaptureRequested(CaptureMode.FullScreen, eff.DefaultDelaySeconds)));
            menu.Items.Add(CreateItem(Loc.Get("Tray_CaptureFreeform"), () => _onCaptureRequested(CaptureMode.Freeform, eff.DefaultDelaySeconds)));

            if (_onRepeatLastRegionRequested != null)
                menu.Items.Add(CreateItem(Loc.Get("Tray_RepeatLastRegion"), _onRepeatLastRegionRequested));

            var delayMenu = new WinForms.ToolStripMenuItem(Loc.Get("Tray_CaptureDelayed"));
            foreach (int sec in new[] { 2, 3, 5, 10 })
            {
                int capturedSec = sec;
                delayMenu.DropDownItems.Add(CreateItem($"{capturedSec}s", () => _onCaptureRequested(eff.GetCaptureModeEnum(), capturedSec)));
            }
            menu.Items.Add(delayMenu);
            if (!eff.DisableOcr && _onQuickOcrRequested != null)
                menu.Items.Add(CreateItem(Loc.Get("Tray_QuickOcr"), _onQuickOcrRequested));
            menu.Items.Add(CreateItem(Loc.Get("Tray_ColorPicker"), _onColorPickerRequested));

            menu.Items.Add(new WinForms.ToolStripSeparator());
            menu.Items.Add(CreateItem(Loc.Get("Tray_OpenApp"), _onOpenMainWindow));
            if (!PolicyManager.IsKioskLockedUi)
            {
                menu.Items.Add(CreateItem(Loc.Get("Tray_Settings"), _onOpenSettings));
                if (!eff.HideUpdateSettings)
                    menu.Items.Add(CreateItem(Loc.Get("Tray_CheckUpdates"), _onCheckUpdates));
            }
            if (!string.IsNullOrWhiteSpace(eff.CustomSupportUrl))
            {
                string supLabel = string.IsNullOrWhiteSpace(eff.CustomSupportLabel) ? Loc.Get("Header_SupportDefault") : eff.CustomSupportLabel;
                string supUrl = eff.CustomSupportUrl;
                menu.Items.Add(CreateItem(supLabel, () =>
                {
                    try { Process.Start(new ProcessStartInfo(supUrl) { UseShellExecute = true }); } catch { }
                }));
            }
            menu.Items.Add(new WinForms.ToolStripSeparator());
            if (eff.PreventUserExit)
            {
                var lockedItem = new WinForms.ToolStripMenuItem(Loc.Get("Tray_ProtectedByPolicy")) { Enabled = false };
                menu.Items.Add(lockedItem);
            }
            else
            {
                menu.Items.Add(CreateItem(Loc.Get("Tray_Exit"), _onExitRequested));
            }

            var oldMenu = _notifyIcon.ContextMenuStrip;
            _notifyIcon.ContextMenuStrip = menu;
            if (oldMenu != null)
            {
                try { oldMenu.Dispose(); } catch { }
            }
            string rawTip = string.IsNullOrWhiteSpace(eff.CompanyName)
                ? $"Atlas ScreenShot ({eff.PrimaryPrintHotkey})"
                : $"Atlas ScreenShot · {eff.CompanyName} ({eff.PrimaryPrintHotkey})";
            _notifyIcon.Text = rawTip.Length > 63 ? rawTip.Substring(0, 62) + "…" : rawTip;

            EnforceWindowsTrayPromotionIfEnabled();
        }

        private WinForms.ToolStripMenuItem CreateItem(string text, Action action)
        {
            var item = new WinForms.ToolStripMenuItem(text);
            item.Click += (s, e) => Application.Current?.Dispatcher.BeginInvoke(action);
            return item;
        }

        public void ShowNotification(string title, string message)
        {
            if (_notifyIcon == null || !ConfigStore.Effective.ShowNotifications) return;
            try
            {
                if (!_notifyIcon.Visible) _notifyIcon.Visible = true;
                _notifyIcon.ShowBalloonTip(2500, title, message, WinForms.ToolTipIcon.Info);
            }
            catch { }
        }

        private Drawing.Icon LoadTrayIcon(string rawCustomLogoPath)
        {
            _loadedCustomLogoPath = rawCustomLogoPath ?? string.Empty;
            string safePath = ClipboardHelper.NormalizeSafeLocalImagePath(rawCustomLogoPath);
            if (!string.IsNullOrEmpty(safePath))
            {
                try
                {
                    if (safePath.EndsWith(".ico", StringComparison.OrdinalIgnoreCase))
                        return new Drawing.Icon(safePath, 32, 32);

                    using (var bmp = new Drawing.Bitmap(safePath))
                    using (var resized = new Drawing.Bitmap(bmp, new Drawing.Size(32, 32)))
                    {
                        IntPtr hIcon = resized.GetHicon();
                        try
                        {
                            using (var temp = Drawing.Icon.FromHandle(hIcon))
                                return (Drawing.Icon)temp.Clone();
                        }
                        finally
                        {
                            NativeMethods.DestroyIcon(hIcon);
                        }
                    }
                }
                catch { }
            }

            return LoadAppIcon();
        }

        private static Drawing.Icon LoadAppIcon()
        {
            try
            {
                var uri = new Uri("pack://application:,,,/AtlasScreenShot;component/Assets/app.ico");
                var info = Application.GetResourceStream(uri);
                if (info?.Stream != null)
                {
                    using (var ms = new MemoryStream())
                    {
                        info.Stream.CopyTo(ms);
                        ms.Position = 0;
                        return new Drawing.Icon(ms);
                    }
                }
            }
            catch { }
            return Drawing.SystemIcons.Application;
        }

        public void Dispose()
        {
            _disposed = true;
            if (_eventsSubscribed)
            {
                _eventsSubscribed = false;
                Loc.LanguageChanged -= RebuildMenu;
                try
                {
                    SystemEvents.SessionSwitch -= OnSessionSwitch;
                    SystemEvents.DisplaySettingsChanged -= OnDisplaySettingsChanged;
                }
                catch { }
            }

            if (_broadcastSink != null)
            {
                try
                {
                    _broadcastSink.RemoveHook(TraySinkWndProc);
                    _broadcastSink.Dispose();
                }
                catch { }
                _broadcastSink = null;
            }

            if (_singleClickTimer != null)
            {
                _singleClickTimer.Stop();
                _singleClickTimer.Dispose();
                _singleClickTimer = null;
            }
            if (_notifyIcon != null)
            {
                _notifyIcon.Visible = false;
                _notifyIcon.Dispose();
                _notifyIcon = null;
            }
        }
    }
}
