using System;
using System.Diagnostics;
using System.IO;
using System.Windows;
using Atlas.ScreenShot.Localization;
using Drawing = System.Drawing;
using WinForms = System.Windows.Forms;

namespace Atlas.ScreenShot.Core
{
    public sealed class TrayService : IDisposable
    {
        private WinForms.NotifyIcon _notifyIcon;
        private WinForms.Timer _singleClickTimer;
        private readonly Action<CaptureMode, int> _onCaptureRequested;
        private readonly Action _onQuickOcrRequested;
        private readonly Action _onColorPickerRequested;
        private readonly Action _onOpenMainWindow;
        private readonly Action _onOpenSettings;
        private readonly Action _onCheckUpdates;
        private readonly Action _onExitRequested;

        public TrayService(
            Action<CaptureMode, int> onCaptureRequested,
            Action onQuickOcrRequested,
            Action onColorPickerRequested,
            Action onOpenMainWindow,
            Action onOpenSettings,
            Action onCheckUpdates,
            Action onExitRequested)
        {
            _onCaptureRequested = onCaptureRequested;
            _onQuickOcrRequested = onQuickOcrRequested;
            _onColorPickerRequested = onColorPickerRequested;
            _onOpenMainWindow = onOpenMainWindow;
            _onOpenSettings = onOpenSettings;
            _onCheckUpdates = onCheckUpdates;
            _onExitRequested = onExitRequested;
        }

        public void Initialize()
        {
            if (_notifyIcon != null) return;
            _notifyIcon = new WinForms.NotifyIcon
            {
                Icon = LoadAppIcon(),
                Text = "Atlas ScreenShot",
                Visible = true
            };
            _singleClickTimer = new WinForms.Timer { Interval = 220 };
            _singleClickTimer.Tick += (s, e) =>
            {
                _singleClickTimer.Stop();
                Application.Current?.Dispatcher.BeginInvoke(new Action(() =>
                    _onCaptureRequested(ConfigStore.Effective.GetCaptureModeEnum(), ConfigStore.Effective.DefaultDelaySeconds)));
            };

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
                Application.Current?.Dispatcher.BeginInvoke(new Action(() => _onOpenMainWindow()));
            };

            RebuildMenu();
            Loc.LanguageChanged += RebuildMenu;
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
            menu.Items.Add(CreateItem(Loc.Get("Tray_Settings"), _onOpenSettings));
            if (!eff.HideUpdateSettings)
                menu.Items.Add(CreateItem(Loc.Get("Tray_CheckUpdates"), _onCheckUpdates));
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

            _notifyIcon.ContextMenuStrip = menu;
            string rawTip = string.IsNullOrWhiteSpace(eff.CompanyName)
                ? $"Atlas ScreenShot ({eff.PrimaryPrintHotkey})"
                : $"Atlas ScreenShot · {eff.CompanyName} ({eff.PrimaryPrintHotkey})";
            _notifyIcon.Text = rawTip.Length > 63 ? rawTip.Substring(0, 62) + "…" : rawTip;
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
                _notifyIcon.ShowBalloonTip(2500, title, message, WinForms.ToolTipIcon.Info);
            }
            catch { }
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
            Loc.LanguageChanged -= RebuildMenu;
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
