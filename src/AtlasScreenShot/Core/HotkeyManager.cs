using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text.RegularExpressions;
using System.Windows;
using System.Windows.Input;
using System.Windows.Interop;
using Microsoft.Win32;

namespace Atlas.ScreenShot.Core
{
    public enum HotkeyAction
    {
        PrimaryPrint,
        RegionCapture,
        CircularCapture,
        WindowCapture,
        MonitorCapture,
        FullScreenCapture,
        DelayedCapture,
        QuickOcrCapture,
        ColorPicker,
        OpenApp
    }

    public readonly struct HotkeyBinding : IEquatable<HotkeyBinding>
    {
        public uint Modifiers { get; }
        public uint VirtualKey { get; }

        public bool IsValid => VirtualKey != 0;

        public HotkeyBinding(uint modifiers, uint virtualKey)
        {
            Modifiers = modifiers;
            VirtualKey = virtualKey;
        }

        public bool Equals(HotkeyBinding other) => Modifiers == other.Modifiers && VirtualKey == other.VirtualKey;
        public override bool Equals(object obj) => obj is HotkeyBinding other && Equals(other);
        public override int GetHashCode() => unchecked((int)((Modifiers * 397) ^ VirtualKey));

        public string Format()
        {
            if (!IsValid) return string.Empty;
            var parts = new List<string>();
            if ((Modifiers & NativeMethods.MOD_CONTROL) != 0) parts.Add("Ctrl");
            if ((Modifiers & NativeMethods.MOD_ALT) != 0) parts.Add("Alt");
            if ((Modifiers & NativeMethods.MOD_SHIFT) != 0) parts.Add("Shift");
            if ((Modifiers & NativeMethods.MOD_WIN) != 0) parts.Add("Win");
            parts.Add(FormatVirtualKey(VirtualKey));
            return string.Join("+", parts);
        }

        public static string NormalizeShortcutOrDefault(string raw, string fallback)
        {
            if (TryParse(raw, out var b)) return b.Format();
            return fallback;
        }

        public static string NormalizeOptionalShortcut(string raw)
        {
            if (string.IsNullOrWhiteSpace(raw)) return string.Empty;
            return TryParse(raw, out var b) ? b.Format() : string.Empty;
        }

        public static bool TryParse(string text, out HotkeyBinding binding)
        {
            binding = default;
            if (string.IsNullOrWhiteSpace(text)) return false;

            // Pre-normalize common multi-word PrintScreen names entered via ADMX / GPO
            string normalized = text.Trim();
            normalized = Regex.Replace(normalized, @"print[\s\-]+screen", "PrintScreen", RegexOptions.IgnoreCase);
            normalized = Regex.Replace(normalized, @"prtsc[\s\-/]+sysrq", "PrintScreen", RegexOptions.IgnoreCase);
            normalized = Regex.Replace(normalized, @"impr[\s\-]+pant", "PrintScreen", RegexOptions.IgnoreCase);
            normalized = Regex.Replace(normalized, @"imp[\s\-]+pnt", "PrintScreen", RegexOptions.IgnoreCase);

            uint mods = 0;
            uint vk = 0;
            var tokens = normalized.Split(new[] { '+' }, StringSplitOptions.RemoveEmptyEntries);
            foreach (var raw in tokens)
            {
                var token = raw.Trim();
                if (string.IsNullOrEmpty(token)) continue;

                // Hardware Fn key has no Win32 virtual modifier; ignore gracefully so "Fn+Print" / "Ctrl+Fn+Print" parse cleanly
                if (token.Equals("Fn", StringComparison.OrdinalIgnoreCase) ||
                    token.Equals("Function", StringComparison.OrdinalIgnoreCase))
                    continue;

                if (token.Equals("Ctrl", StringComparison.OrdinalIgnoreCase) || token.Equals("Control", StringComparison.OrdinalIgnoreCase))
                    mods |= NativeMethods.MOD_CONTROL;
                else if (token.Equals("Alt", StringComparison.OrdinalIgnoreCase) || token.Equals("Menu", StringComparison.OrdinalIgnoreCase))
                    mods |= NativeMethods.MOD_ALT;
                else if (token.Equals("Shift", StringComparison.OrdinalIgnoreCase))
                    mods |= NativeMethods.MOD_SHIFT;
                else if (token.Equals("Win", StringComparison.OrdinalIgnoreCase) || token.Equals("Windows", StringComparison.OrdinalIgnoreCase) || token.Equals("Meta", StringComparison.OrdinalIgnoreCase))
                    mods |= NativeMethods.MOD_WIN;
                else
                {
                    uint parsedVk = ParseVirtualKey(token);
                    if (parsedVk != 0) vk = parsedVk;
                    else return false;
                }
            }

            if (vk == 0) return false;
            binding = new HotkeyBinding(mods, vk);
            return true;
        }

        public static uint ParseVirtualKey(string token)
        {
            if (string.IsNullOrWhiteSpace(token)) return 0;
            var t = token.Trim();
            if (t.Equals("PrintScreen", StringComparison.OrdinalIgnoreCase) ||
                t.Equals("Print", StringComparison.OrdinalIgnoreCase) ||
                t.Equals("PrtSc", StringComparison.OrdinalIgnoreCase) ||
                t.Equals("PrtScn", StringComparison.OrdinalIgnoreCase) ||
                t.Equals("PrtScr", StringComparison.OrdinalIgnoreCase) ||
                t.Equals("PrtScSysRq", StringComparison.OrdinalIgnoreCase) ||
                t.Equals("SysRq", StringComparison.OrdinalIgnoreCase) ||
                t.Equals("Snapshot", StringComparison.OrdinalIgnoreCase) ||
                t.Equals("ImprPant", StringComparison.OrdinalIgnoreCase) ||
                t.Equals("ImpPnt", StringComparison.OrdinalIgnoreCase))
                return NativeMethods.VK_SNAPSHOT;

            if (t.Length == 1)
            {
                char c = char.ToUpperInvariant(t[0]);
                if ((c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9'))
                    return c;
            }

            if (t.StartsWith("F", StringComparison.OrdinalIgnoreCase) && int.TryParse(t.Substring(1), out int fNum) && fNum >= 1 && fNum <= 24)
                return (uint)(0x70 + (fNum - 1));

            if (Enum.TryParse<Key>(t, true, out var wpfKey))
            {
                if (wpfKey == Key.Snapshot || wpfKey == Key.Print)
                    return NativeMethods.VK_SNAPSHOT;
                int vk = KeyInterop.VirtualKeyFromKey(wpfKey);
                return vk > 0 ? (uint)vk : 0;
            }
            return 0;
        }

        public static string FormatVirtualKey(uint vk)
        {
            if (vk == NativeMethods.VK_SNAPSHOT || vk == NativeMethods.VK_PRINT) return "PrintScreen";
            if (vk >= 'A' && vk <= 'Z') return ((char)vk).ToString();
            if (vk >= '0' && vk <= '9') return ((char)vk).ToString();
            if (vk >= 0x70 && vk <= 0x87) return "F" + (vk - 0x70 + 1);
            var key = KeyInterop.KeyFromVirtualKey((int)vk);
            if (key == Key.Snapshot || key == Key.Print) return "PrintScreen";
            return key.ToString();
        }
    }

    /// <summary>
    /// Hybrid dual-layer global hotkey engine (v1.2.2):
    /// Layer 1: Native Win32 RegisterHotKey on a hidden HWND_MESSAGE sink (works across UIPI even when elevated
    ///          admin windows like gpedit.msc, regedit, or Task Manager are focused, and never suffers from hook timeouts).
    /// Layer 2: Self-healing WH_KEYBOARD_LL fallback handling WM_KEYDOWN, WM_SYSKEYDOWN, AND WM_KEYUP/WM_SYSKEYUP
    ///          for VK_SNAPSHOT / VK_PRINT / SysRq scan codes (solving notebook Fn+Print &amp; Ctrl+Fn+Print quirks).
    /// </summary>
    public sealed class HotkeyManager : IDisposable
    {
        private const string KeyboardRegPath = @"Control Panel\Keyboard";
        private const string SnippingRegValue = "PrintScreenKeyForSnippingEnabled";

        public static string LastEngineSummary { get; private set; } = "Win32 HotKey + Hook";
        public static int LastOsRegisteredCount { get; private set; }
        public static int LastTotalBindingsCount { get; private set; }
        public static bool LastPrimaryPrintActive { get; private set; } = true;

        private HwndSource _hwndSource;
        private IntPtr _hookId = IntPtr.Zero;
        private NativeMethods.LowLevelKeyboardProc _hookProc;

        private readonly Dictionary<HotkeyBinding, HotkeyAction> _bindings = new Dictionary<HotkeyBinding, HotkeyAction>();
        private readonly Dictionary<int, HotkeyAction> _idToAction = new Dictionary<int, HotkeyAction>();
        private readonly HashSet<HotkeyBinding> _osClaimedBindings = new HashSet<HotkeyBinding>();
        private readonly List<int> _registeredIds = new List<int>();

        private long _lastTriggerTick;
        private long _lastRegistrationAttempt;
        private int _bindingConflicts;
        private long _lastSettingBroadcastTick;
        private bool _snapshotHandledOnKeyDown;
        private bool _powerEventsSubscribed;
        private bool _disposed;

        public bool IsSuspended { get; set; }
        public event Action<HotkeyAction> HotkeyTriggered;
        public event Action ExternalPolicyOrSettingChanged;

        public void Start()
        {
            EnsureMessageWindow();
            InstallHookIfNeeded(forceReinstall: false);
            ReloadBindings();

            if (!_powerEventsSubscribed)
            {
                _powerEventsSubscribed = true;
                try
                {
                    SystemEvents.PowerModeChanged += OnPowerModeChanged;
                    SystemEvents.DisplaySettingsChanged += OnDisplaySettingsChanged;
                }
                catch { }
            }
        }

        private void OnPowerModeChanged(object sender, PowerModeChangedEventArgs e)
        {
            if (e.Mode == PowerModes.Resume)
            {
                Application.Current?.Dispatcher.BeginInvoke(new Action(() =>
                {
                    if (_disposed) return;
                    InstallHookIfNeeded(forceReinstall: true);
                    ReloadBindings();
                }));
            }
        }

        private void OnDisplaySettingsChanged(object sender, EventArgs e)
        {
            Application.Current?.Dispatcher.BeginInvoke(new Action(() =>
            {
                if (_disposed) return;
                EnsureHealthy();
            }));
        }

        public void EnsureHealthy()
        {
            if (_disposed) return;
            bool sinkLost = _hwndSource == null || _hwndSource.IsDisposed;
            EnsureMessageWindow();
            if (_hookId == IntPtr.Zero)
                InstallHookIfNeeded(forceReinstall: true);
            if (sinkLost || (_osClaimedBindings.Count < _bindings.Count &&
                Environment.TickCount64 - _lastRegistrationAttempt >= 30000))
                ReloadBindings();
        }

        private void EnsureMessageWindow()
        {
            if (_hwndSource != null && !_hwndSource.IsDisposed) return;
            try
            {
                var p = new HwndSourceParameters("AtlasScreenShot_HotkeySink")
                {
                    Width = 0,
                    Height = 0,
                    WindowStyle = 0,
                    ParentWindow = NativeMethods.HWND_MESSAGE
                };
                _hwndSource = new HwndSource(p);
                _hwndSource.AddHook(WndProc);
            }
            catch
            {
                _hwndSource = null;
            }
        }

        private void InstallHookIfNeeded(bool forceReinstall)
        {
            if (forceReinstall && _hookId != IntPtr.Zero)
            {
                try { NativeMethods.UnhookWindowsHookEx(_hookId); } catch { }
                _hookId = IntPtr.Zero;
            }
            if (_hookId != IntPtr.Zero) return;

            _hookProc = HookCallback;
            try
            {
                using (var curProcess = Process.GetCurrentProcess())
                using (var curModule = curProcess.MainModule)
                {
                    IntPtr hMod = curModule != null ? NativeMethods.GetModuleHandle(curModule.ModuleName) : IntPtr.Zero;
                    _hookId = NativeMethods.SetWindowsHookEx(NativeMethods.WH_KEYBOARD_LL, _hookProc, hMod, 0);
                }
            }
            catch { }

            if (_hookId == IntPtr.Zero)
            {
                try { _hookId = NativeMethods.SetWindowsHookEx(NativeMethods.WH_KEYBOARD_LL, _hookProc, IntPtr.Zero, 0); }
                catch { }
            }
        }

        private void UnregisterAllOsHotkeys()
        {
            if (_hwndSource != null && !_hwndSource.IsDisposed && _hwndSource.Handle != IntPtr.Zero)
            {
                foreach (int id in _registeredIds)
                {
                    try { NativeMethods.UnregisterHotKey(_hwndSource.Handle, id); } catch { }
                }
            }
            _registeredIds.Clear();
            _idToAction.Clear();
            _osClaimedBindings.Clear();
        }

        public void ReloadBindings()
        {
            var s = ConfigStore.Effective;
            EnsureMessageWindow();
            UnregisterAllOsHotkeys();
            _bindings.Clear();
            _bindingConflicts = 0;
            _lastRegistrationAttempt = Environment.TickCount64;

            // Sync Windows 11 PrintScreen Snipping Tool registry & broadcast WM_SETTINGCHANGE BEFORE RegisterHotKey!
            SyncWindowsPrintScreenSetting(s.ReplacePrintScreen);

            bool primaryIsBarePrint = HotkeyBinding.TryParse(s.PrimaryPrintHotkey, out var parsedPrimary) &&
                                      parsedPrimary.Modifiers == 0 &&
                                      parsedPrimary.VirtualKey == NativeMethods.VK_SNAPSHOT;

            if (s.ReplacePrintScreen)
            {
                RegisterBinding(s.PrimaryPrintHotkey, HotkeyAction.PrimaryPrint);

            }
            else if (!primaryIsBarePrint)
            {
                RegisterBinding(s.PrimaryPrintHotkey, HotkeyAction.PrimaryPrint);
            }

            RegisterBinding(s.RegionHotkey, HotkeyAction.RegionCapture);
            RegisterBinding(s.CircularHotkey, HotkeyAction.CircularCapture);
            RegisterBinding(s.WindowHotkey, HotkeyAction.WindowCapture);
            RegisterBinding(s.MonitorHotkey, HotkeyAction.MonitorCapture);
            RegisterBinding(s.FullScreenHotkey, HotkeyAction.FullScreenCapture);
            RegisterBinding(s.DelayedCaptureHotkey, HotkeyAction.DelayedCapture);
            if (!s.DisableOcr)
                RegisterBinding(s.QuickOcrHotkey, HotkeyAction.QuickOcrCapture);
            RegisterBinding(s.ColorPickerHotkey, HotkeyAction.ColorPicker);
            RegisterBinding(s.OpenAppHotkey, HotkeyAction.OpenApp);

            // Notebook keyboard resilience: ensure Shift+PrintScreen (and Ctrl+PrintScreen if unbound) also trigger PrimaryPrint
            if (s.ReplacePrintScreen && s.AllowPrintScreenFallbacks)
            {
                var barePrint = new HotkeyBinding(0, NativeMethods.VK_SNAPSHOT);
                if (!_bindings.ContainsKey(barePrint))
                    _bindings[barePrint] = HotkeyAction.PrimaryPrint;
                var shiftPrint = new HotkeyBinding(NativeMethods.MOD_SHIFT, NativeMethods.VK_SNAPSHOT);
                if (!_bindings.ContainsKey(shiftPrint))
                    _bindings[shiftPrint] = HotkeyAction.PrimaryPrint;

                var ctrlPrint = new HotkeyBinding(NativeMethods.MOD_CONTROL, NativeMethods.VK_SNAPSHOT);
                if (!_bindings.ContainsKey(ctrlPrint))
                    _bindings[ctrlPrint] = HotkeyAction.PrimaryPrint;
            }

            // Layer 1: Register every active binding directly with Win32 RegisterHotKey (works across UIPI!)
            int nextId = 0x4100;
            IntPtr hwnd = (_hwndSource != null && !_hwndSource.IsDisposed) ? _hwndSource.Handle : IntPtr.Zero;
            if (hwnd != IntPtr.Zero)
            {
                foreach (var kv in _bindings)
                {
                    int id = nextId++;
                    bool ok = NativeMethods.RegisterHotKey(hwnd, id, kv.Key.Modifiers | NativeMethods.MOD_NOREPEAT, kv.Key.VirtualKey);
                    if (!ok)
                        ok = NativeMethods.RegisterHotKey(hwnd, id, kv.Key.Modifiers, kv.Key.VirtualKey);

                    if (ok)
                    {
                        _registeredIds.Add(id);
                        _idToAction[id] = kv.Value;
                        _osClaimedBindings.Add(kv.Key);
                    }
                }
            }

            InstallHookIfNeeded(forceReinstall: false);

            LastOsRegisteredCount = _osClaimedBindings.Count;
            LastTotalBindingsCount = _bindings.Count;
            bool hookActive = _hookId != IntPtr.Zero;
            LastPrimaryPrintActive = false;
            foreach (var binding in _bindings)
                if (binding.Value == HotkeyAction.PrimaryPrint && (_osClaimedBindings.Contains(binding.Key) || hookActive))
                    LastPrimaryPrintActive = true;
            if (_osClaimedBindings.Count > 0 && hookActive)
                LastEngineSummary = $"Win32 HotKey ({_osClaimedBindings.Count}/{_bindings.Count}) + Hook";
            else if (_osClaimedBindings.Count > 0)
                LastEngineSummary = $"Win32 HotKey ({_osClaimedBindings.Count}/{_bindings.Count})";
            else if (hookActive)
                LastEngineSummary = "LowLevelHook (Fallback)";
            else
                LastEngineSummary = "Inactive";
            if (_bindingConflicts > 0)
                LastEngineSummary += $" | Conflicts: {_bindingConflicts}";
        }

        private void RegisterBinding(string shortcut, HotkeyAction action)
        {
            if (HotkeyBinding.TryParse(shortcut, out var binding) && binding.IsValid)
            {
                if (!_bindings.TryGetValue(binding, out var existing))
                    _bindings[binding] = action;
                else if (existing != action)
                {
                    _bindingConflicts++;
                    if (PolicyManager.IsSettingLocked(PolicyKey(action)) &&
                        !PolicyManager.IsSettingLocked(PolicyKey(existing)))
                        _bindings[binding] = action;
                }
            }
        }

        private static string PolicyKey(HotkeyAction action) => action switch
        {
            HotkeyAction.PrimaryPrint => "PrimaryPrintHotkey",
            HotkeyAction.RegionCapture => "RegionHotkey",
            HotkeyAction.CircularCapture => "CircularHotkey",
            HotkeyAction.WindowCapture => "WindowHotkey",
            HotkeyAction.MonitorCapture => "MonitorHotkey",
            HotkeyAction.FullScreenCapture => "FullScreenHotkey",
            HotkeyAction.DelayedCapture => "DelayedCaptureHotkey",
            HotkeyAction.QuickOcrCapture => "QuickOcrHotkey",
            HotkeyAction.ColorPicker => "ColorPickerHotkey",
            HotkeyAction.OpenApp => "OpenAppHotkey",
            _ => string.Empty
        };

        public static void SyncWindowsPrintScreenSetting(bool replacePrintScreen)
        {
            try
            {
                using (var key = Registry.CurrentUser.CreateSubKey(KeyboardRegPath))
                {
                    if (key == null) return;
                    var currentVal = key.GetValue(SnippingRegValue);
                    bool changed = false;
                    if (replacePrintScreen)
                    {
                        if (!ConfigStore.UserSettings.PreviousWindowsSnippingSetting.HasValue && currentVal is int curInt)
                        {
                            ConfigStore.UserSettings.PreviousWindowsSnippingSetting = curInt;
                            ConfigStore.Save(raiseEvent: false);
                        }
                        if (!(currentVal is int v) || v != 0)
                        {
                            key.SetValue(SnippingRegValue, 0, RegistryValueKind.DWord);
                            changed = true;
                        }
                    }
                    else if (ConfigStore.UserSettings.PreviousWindowsSnippingSetting.HasValue)
                    {
                        int restore = ConfigStore.UserSettings.PreviousWindowsSnippingSetting.Value;
                        if (!(currentVal is int v) || v != restore)
                        {
                            key.SetValue(SnippingRegValue, restore, RegistryValueKind.DWord);
                            changed = true;
                        }
                    }

                    if (changed)
                    {
                        // Notify Windows Explorer / Shell immediately so Windows 11 releases VK_SNAPSHOT without reboot
                        NativeMethods.SendMessageTimeout(
                            NativeMethods.HWND_BROADCAST,
                            NativeMethods.WM_SETTINGCHANGE,
                            UIntPtr.Zero,
                            KeyboardRegPath,
                            NativeMethods.SMTO_ABORTIFHUNG,
                            180,
                            out _);
                    }
                }
            }
            catch { }
        }

        private IntPtr WndProc(IntPtr hwnd, int msg, IntPtr wParam, IntPtr lParam, ref bool handled)
        {
            if (msg == NativeMethods.WM_HOTKEY && !IsSuspended)
            {
                int id = wParam.ToInt32();
                if (_idToAction.TryGetValue(id, out var action))
                {
                    TriggerAction(action);
                    handled = true;
                }
            }
            else if (msg == NativeMethods.WM_SETTINGCHANGE)
            {
                long now = Environment.TickCount64;
                if (now - _lastSettingBroadcastTick > 1500)
                {
                    _lastSettingBroadcastTick = now;
                    Application.Current?.Dispatcher.BeginInvoke(new Action(() => ExternalPolicyOrSettingChanged?.Invoke()));
                }
            }
            return IntPtr.Zero;
        }

        private void TriggerAction(HotkeyAction action)
        {
            long now = Environment.TickCount64;
            if (now - _lastTriggerTick <= 260) return;
            _lastTriggerTick = now;
            Application.Current?.Dispatcher.BeginInvoke(new Action(() => HotkeyTriggered?.Invoke(action)));
        }

        private static uint NormalizeHookVirtualKey(NativeMethods.KBDLLHOOKSTRUCT kb)
        {
            uint vk = kb.vkCode;
            if (vk == NativeMethods.VK_PRINT ||
                kb.scanCode == 0x54 ||
                (kb.scanCode == 0x37 && (kb.flags & NativeMethods.LLKHF_EXTENDED) != 0 && (vk == NativeMethods.VK_SNAPSHOT || vk == NativeMethods.VK_PRINT)))
            {
                return NativeMethods.VK_SNAPSHOT;
            }
            return vk;
        }

        private static uint ReadCurrentModifiers()
        {
            uint mods = 0;
            if (NativeMethods.IsKeyPressed(NativeMethods.VK_CONTROL) || NativeMethods.IsKeyPressed(NativeMethods.VK_LCONTROL) || NativeMethods.IsKeyPressed(NativeMethods.VK_RCONTROL))
                mods |= NativeMethods.MOD_CONTROL;
            if (NativeMethods.IsKeyPressed(NativeMethods.VK_MENU) || NativeMethods.IsKeyPressed(NativeMethods.VK_LMENU) || NativeMethods.IsKeyPressed(NativeMethods.VK_RMENU))
                mods |= NativeMethods.MOD_ALT;
            if (NativeMethods.IsKeyPressed(NativeMethods.VK_SHIFT) || NativeMethods.IsKeyPressed(NativeMethods.VK_LSHIFT) || NativeMethods.IsKeyPressed(NativeMethods.VK_RSHIFT))
                mods |= NativeMethods.MOD_SHIFT;
            if (NativeMethods.IsKeyPressed(NativeMethods.VK_LWIN) || NativeMethods.IsKeyPressed(NativeMethods.VK_RWIN))
                mods |= NativeMethods.MOD_WIN;
            return mods;
        }

        private IntPtr HookCallback(int nCode, IntPtr wParam, IntPtr lParam)
        {
            if (nCode >= 0 && !IsSuspended)
            {
                int msg = wParam.ToInt32();
                if (msg == NativeMethods.WM_KEYDOWN || msg == NativeMethods.WM_SYSKEYDOWN)
                {
                    var kb = (NativeMethods.KBDLLHOOKSTRUCT)Marshal.PtrToStructure(lParam, typeof(NativeMethods.KBDLLHOOKSTRUCT));
                    uint vk = NormalizeHookVirtualKey(kb);
                    uint mods = ReadCurrentModifiers();

                    var candidate = new HotkeyBinding(mods, vk);
                    if (_bindings.TryGetValue(candidate, out var action))
                    {
                        if (vk == NativeMethods.VK_SNAPSHOT)
                            _snapshotHandledOnKeyDown = true;

                        // An OS-registered non-PrintScreen shortcut is dispatched by WM_HOTKEY only.
                        if (vk == NativeMethods.VK_SNAPSHOT || !_osClaimedBindings.Contains(candidate))
                        {
                            TriggerAction(action);
                            return (IntPtr)1;
                        }
                    }
                }
                else if (msg == NativeMethods.WM_KEYUP || msg == NativeMethods.WM_SYSKEYUP)
                {
                    var kb = (NativeMethods.KBDLLHOOKSTRUCT)Marshal.PtrToStructure(lParam, typeof(NativeMethods.KBDLLHOOKSTRUCT));
                    uint vk = NormalizeHookVirtualKey(kb);
                    if (vk == NativeMethods.VK_SNAPSHOT)
                    {
                        if (_snapshotHandledOnKeyDown)
                        {
                            _snapshotHandledOnKeyDown = false;
                            return (IntPtr)1;
                        }

                        // Critical Notebook Fn+Print / OS KeyDown-Swallow fallback:
                        // Many laptop EC controllers & Windows Snipping states emit ONLY WM_KEYUP for VK_SNAPSHOT!
                        uint mods = ReadCurrentModifiers();
                        var candidate = new HotkeyBinding(mods, NativeMethods.VK_SNAPSHOT);
                        if (_bindings.TryGetValue(candidate, out var action))
                        {
                            TriggerAction(action);
                            return (IntPtr)1;
                        }
                        if (ConfigStore.Effective.ReplacePrintScreen && ConfigStore.Effective.AllowPrintScreenFallbacks)
                        {
                            var bare = new HotkeyBinding(0, NativeMethods.VK_SNAPSHOT);
                            if (_bindings.TryGetValue(bare, out var bareAction))
                            {
                                TriggerAction(bareAction);
                                return (IntPtr)1;
                            }
                        }
                    }
                }
            }
            return NativeMethods.CallNextHookEx(_hookId, nCode, wParam, lParam);
        }

        public void Dispose()
        {
            _disposed = true;
            if (_powerEventsSubscribed)
            {
                _powerEventsSubscribed = false;
                try
                {
                    SystemEvents.PowerModeChanged -= OnPowerModeChanged;
                    SystemEvents.DisplaySettingsChanged -= OnDisplaySettingsChanged;
                }
                catch { }
            }

            UnregisterAllOsHotkeys();

            if (_hwndSource != null)
            {
                try
                {
                    _hwndSource.RemoveHook(WndProc);
                    _hwndSource.Dispose();
                }
                catch { }
                _hwndSource = null;
            }

            if (_hookId != IntPtr.Zero)
            {
                try { NativeMethods.UnhookWindowsHookEx(_hookId); } catch { }
                _hookId = IntPtr.Zero;
            }
        }
    }
}
