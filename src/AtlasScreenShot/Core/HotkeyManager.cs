using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text.RegularExpressions;
using System.Threading;
using System.Threading.Tasks;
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
        FreeformCapture,
        RepeatLastRegion,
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

            // Pre-normalize common multi-word PrintScreen & special key names entered via ADMX / GPO / Intune
            string normalized = text.Trim();
            normalized = Regex.Replace(normalized, @"print[\s\-_]*screen", "PrintScreen", RegexOptions.IgnoreCase);
            normalized = Regex.Replace(normalized, @"prtsc[\s\-/_]*sysrq", "PrintScreen", RegexOptions.IgnoreCase);
            normalized = Regex.Replace(normalized, @"impr[\s\-_]*pant(?:\s*pet\s*sis)?", "PrintScreen", RegexOptions.IgnoreCase);
            normalized = Regex.Replace(normalized, @"imp[\s\-_]*pnt", "PrintScreen", RegexOptions.IgnoreCase);
            normalized = Regex.Replace(normalized, @"capturar[\s\-_]*tela", "PrintScreen", RegexOptions.IgnoreCase);
            normalized = Regex.Replace(normalized, @"page[\s\-_]*up", "PageUp", RegexOptions.IgnoreCase);
            normalized = Regex.Replace(normalized, @"page[\s\-_]*down", "PageDown", RegexOptions.IgnoreCase);

            uint mods = 0;
            uint vk = 0;
            var tokens = normalized.Split(new[] { '+' }, StringSplitOptions.RemoveEmptyEntries);
            foreach (var raw in tokens)
            {
                var token = raw.Trim();
                if (string.IsNullOrEmpty(token)) continue;

                // Hardware Fn key has no Win32 virtual modifier; ignore gracefully so "Fn+Print" / "Ctrl+Fn+Print" parse cleanly
                if (token.Equals("Fn", StringComparison.OrdinalIgnoreCase) ||
                    token.Equals("FnLk", StringComparison.OrdinalIgnoreCase) ||
                    token.Equals("Function", StringComparison.OrdinalIgnoreCase))
                    continue;

                if (token.Equals("Ctrl", StringComparison.OrdinalIgnoreCase) || token.Equals("Control", StringComparison.OrdinalIgnoreCase) || token.Equals("Ctl", StringComparison.OrdinalIgnoreCase))
                    mods |= NativeMethods.MOD_CONTROL;
                else if (token.Equals("Alt", StringComparison.OrdinalIgnoreCase) || token.Equals("Menu", StringComparison.OrdinalIgnoreCase))
                    mods |= NativeMethods.MOD_ALT;
                else if (token.Equals("AltGr", StringComparison.OrdinalIgnoreCase))
                    mods |= NativeMethods.MOD_CONTROL | NativeMethods.MOD_ALT;
                else if (token.Equals("Shift", StringComparison.OrdinalIgnoreCase) || token.Equals("Mayus", StringComparison.OrdinalIgnoreCase))
                    mods |= NativeMethods.MOD_SHIFT;
                else if (token.Equals("Win", StringComparison.OrdinalIgnoreCase) || token.Equals("Windows", StringComparison.OrdinalIgnoreCase) || token.Equals("Meta", StringComparison.OrdinalIgnoreCase) || token.Equals("Super", StringComparison.OrdinalIgnoreCase))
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
                t.Equals("PrintScr", StringComparison.OrdinalIgnoreCase) ||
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

            if (t.Equals("Ins", StringComparison.OrdinalIgnoreCase) || t.Equals("Insert", StringComparison.OrdinalIgnoreCase))
                return NativeMethods.VK_INSERT;
            if (t.Equals("Pause", StringComparison.OrdinalIgnoreCase) || t.Equals("Break", StringComparison.OrdinalIgnoreCase))
                return NativeMethods.VK_PAUSE;
            if (t.Equals("PgUp", StringComparison.OrdinalIgnoreCase) || t.Equals("PageUp", StringComparison.OrdinalIgnoreCase))
                return 0x21; // VK_PRIOR
            if (t.Equals("PgDn", StringComparison.OrdinalIgnoreCase) || t.Equals("PageDown", StringComparison.OrdinalIgnoreCase))
                return 0x22; // VK_NEXT
            if (t.Equals("Espaco", StringComparison.OrdinalIgnoreCase) || t.Equals("Espaço", StringComparison.OrdinalIgnoreCase) || t.Equals("Spacebar", StringComparison.OrdinalIgnoreCase))
                return 0x20; // VK_SPACE
            if (t == "`" || t == "~" || t.Equals("Tilde", StringComparison.OrdinalIgnoreCase) || t.Equals("Backquote", StringComparison.OrdinalIgnoreCase))
                return 0xC0; // VK_OEM_3
            if (t == "-" || t.Equals("Minus", StringComparison.OrdinalIgnoreCase))
                return 0xBD; // VK_OEM_MINUS
            if (t == "=" || t.Equals("Plus", StringComparison.OrdinalIgnoreCase))
                return 0xBB; // VK_OEM_PLUS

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
            if (vk == NativeMethods.VK_INSERT) return "Insert";
            if (vk == NativeMethods.VK_PAUSE) return "Pause";
            if (vk == 0x21) return "PageUp";
            if (vk == 0x22) return "PageDown";
            if (vk == 0x20) return "Space";
            if (vk == 0xC0) return "OemTilde";
            if (vk == 0xBD) return "OemMinus";
            if (vk == 0xBB) return "OemPlus";
            if (vk >= 'A' && vk <= 'Z') return ((char)vk).ToString();
            if (vk >= '0' && vk <= '9') return ((char)vk).ToString();
            if (vk >= 0x70 && vk <= 0x87) return "F" + (vk - 0x70 + 1);
            var key = KeyInterop.KeyFromVirtualKey((int)vk);
            if (key == Key.Snapshot || key == Key.Print) return "PrintScreen";
            return key.ToString();
        }
    }

    /// <summary>
    /// Hybrid dual-layer global hotkey engine (v1.2.3):
    /// Layer 1: Native Win32 RegisterHotKey on a hidden HWND_MESSAGE sink with automatic post-WM_SETTINGCHANGE
    ///          re-claim (works across UIPI even when elevated admin windows like gpedit.msc, regedit, or Task Manager are focused).
    /// Layer 2: Dedicated high-priority STA message-pump thread running WH_KEYBOARD_LL (immune to UI-thread stalls and
    ///          Windows LowLevelHooksTimeout eviction), handling WM_KEYDOWN, WM_SYSKEYDOWN, WM_KEYUP &amp; WM_SYSKEYUP
    ///          for VK_SNAPSHOT / VK_PRINT / SysRq scan codes, notebook Fn+Win+Print / Shift+Print fallbacks,
    ///          and modern Windows 11 laptop EC firmware Win+Shift+S interception.
    /// </summary>
    public sealed class HotkeyManager : IDisposable
    {
        private const string KeyboardRegPath = @"Control Panel\Keyboard";
        private const string SnippingRegValue = "PrintScreenKeyForSnippingEnabled";
        private const int SnippingValueAbsent = -1;

        public static string LastEngineSummary { get; private set; } = "Win32 HotKey + Hook";
        public static int LastOsRegisteredCount { get; private set; }
        public static int LastTotalBindingsCount { get; private set; }
        public static bool LastPrimaryPrintActive { get; private set; } = true;

        public static volatile bool IsDiagnosticListening;
        public static event Action<string> DiagnosticKeyObserved;

        private HwndSource _hwndSource;
        private Thread _hookThread;
        private volatile uint _hookThreadId;
        private IntPtr _hookId = IntPtr.Zero;
        private NativeMethods.LowLevelKeyboardProc _hookProc;
        private readonly ManualResetEventSlim _hookReadyEvent = new ManualResetEventSlim(false);

        private readonly object _bindingsLock = new object();
        private Dictionary<HotkeyBinding, HotkeyAction> _bindingsSnapshot = new Dictionary<HotkeyBinding, HotkeyAction>();
        private HashSet<HotkeyBinding> _osClaimedSnapshot = new HashSet<HotkeyBinding>();
        private readonly Dictionary<HotkeyBinding, HotkeyAction> _bindings = new Dictionary<HotkeyBinding, HotkeyAction>();
        private readonly Dictionary<int, HotkeyAction> _idToAction = new Dictionary<int, HotkeyAction>();
        private readonly HashSet<HotkeyBinding> _osClaimedBindings = new HashSet<HotkeyBinding>();
        private readonly List<int> _registeredIds = new List<int>();
        private const int FirstHotkeyId = 0x4100;
        private int _nextHotkeyId = FirstHotkeyId;

        private volatile bool _effectiveReplacePrintScreen = true;
        private volatile bool _effectiveAllowPrintFallbacks = true;
        private volatile bool _effectiveForcePrintScreen;
        private volatile bool _effectiveInterceptWinShiftS;

        private long _lastTriggerTick;
        private int _bindingConflicts;
        private long _lastSettingBroadcastTick;
        private volatile bool _snapshotHandledOnKeyDown;
        private bool _powerEventsSubscribed;
        private volatile bool _disposed;

        public volatile bool IsSuspended;
        public event Action<HotkeyAction> HotkeyTriggered;
        public event Action ExternalPolicyOrSettingChanged;

        /// <summary>
        /// Inspects an AppSettings profile and returns any normalized shortcut strings assigned to more than one action.
        /// </summary>
        public static HashSet<string> FindDuplicateShortcuts(AppSettings s)
        {
            var duplicates = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
            if (s == null) return duplicates;

            var seen = new HashSet<HotkeyBinding>();
            var rawSlots = new[]
            {
                s.PrimaryPrintHotkey,
                s.RegionHotkey,
                s.CircularHotkey,
                s.FreeformHotkey,
                s.RepeatLastRegionHotkey,
                s.WindowHotkey,
                s.MonitorHotkey,
                s.FullScreenHotkey,
                s.DelayedCaptureHotkey,
                s.DisableOcr ? string.Empty : s.QuickOcrHotkey,
                s.ColorPickerHotkey,
                s.OpenAppHotkey
            };

            foreach (var raw in rawSlots)
            {
                if (string.IsNullOrWhiteSpace(raw)) continue;
                if (HotkeyBinding.TryParse(raw, out var b) && b.IsValid)
                {
                    if (!seen.Add(b))
                        duplicates.Add(b.Format());
                }
            }
            return duplicates;
        }

        public void Start()
        {
            EnsureMessageWindow();
            EnsureDedicatedHookThread(forceRestart: false);
            ReloadBindings();

            if (!_powerEventsSubscribed)
            {
                _powerEventsSubscribed = true;
                try
                {
                    SystemEvents.PowerModeChanged += OnPowerModeChanged;
                    SystemEvents.DisplaySettingsChanged += OnDisplaySettingsChanged;
                    SystemEvents.SessionSwitch += OnSessionSwitch;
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
                    EnsureDedicatedHookThread(forceRestart: true);
                    ReloadBindings();
                }));
            }
        }

        private void OnSessionSwitch(object sender, SessionSwitchEventArgs e)
        {
            if (e.Reason == SessionSwitchReason.SessionUnlock || e.Reason == SessionSwitchReason.RemoteConnect)
            {
                Application.Current?.Dispatcher.BeginInvoke(new Action(() =>
                {
                    if (_disposed) return;
                    EnsureDedicatedHookThread(forceRestart: true);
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
            if (_hookId == IntPtr.Zero || _hookThread == null || !_hookThread.IsAlive)
                EnsureDedicatedHookThread(forceRestart: true);

            // The RegisterHotKey registrations belonged to the lost sink window: register every binding again.
            if (sinkLost && _bindings.Count > 0 && _hwndSource != null && !_hwndSource.IsDisposed)
            {
                ReloadBindings();
                return;
            }

            // Re-attempt Win32 RegisterHotKey for any binding that Explorer/OneDrive hadn't released yet at startup
            if (_osClaimedBindings.Count < _bindings.Count)
                TryClaimMissingOsHotkeys();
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

        private void EnsureDedicatedHookThread(bool forceRestart)
        {
            if (forceRestart)
                StopDedicatedHookThread();

            if (_hookThread != null && _hookThread.IsAlive && _hookId != IntPtr.Zero)
                return;

            _hookReadyEvent.Reset();
            _hookThread = new Thread(HookThreadMain)
            {
                Name = "AtlasScreenShot_LLKeyboardPump",
                IsBackground = true,
                Priority = ThreadPriority.Highest
            };
            _hookThread.SetApartmentState(ApartmentState.STA);
            _hookThread.Start();
            _hookReadyEvent.Wait(450);
        }

        private void HookThreadMain()
        {
            _hookThreadId = NativeMethods.GetCurrentThreadId();
            _hookProc = HookCallback;
            IntPtr localHook = IntPtr.Zero;

            try
            {
                using (var curProcess = Process.GetCurrentProcess())
                using (var curModule = curProcess.MainModule)
                {
                    IntPtr hMod = curModule != null ? NativeMethods.GetModuleHandle(curModule.ModuleName) : IntPtr.Zero;
                    localHook = NativeMethods.SetWindowsHookEx(NativeMethods.WH_KEYBOARD_LL, _hookProc, hMod, 0);
                }
            }
            catch { }

            if (localHook == IntPtr.Zero)
            {
                try { localHook = NativeMethods.SetWindowsHookEx(NativeMethods.WH_KEYBOARD_LL, _hookProc, IntPtr.Zero, 0); }
                catch { }
            }

            _hookId = localHook;
            _hookReadyEvent.Set();

            if (localHook == IntPtr.Zero) return;

            try
            {
                while (!_disposed && NativeMethods.GetMessage(out var msg, IntPtr.Zero, 0, 0) > 0)
                {
                    if (msg.message == NativeMethods.WM_QUIT) break;
                    NativeMethods.TranslateMessage(ref msg);
                    NativeMethods.DispatchMessage(ref msg);
                }
            }
            catch { }
            finally
            {
                if (localHook != IntPtr.Zero)
                {
                    try { NativeMethods.UnhookWindowsHookEx(localHook); } catch { }
                }
                if (_hookId == localHook) _hookId = IntPtr.Zero;
            }
        }

        private void StopDedicatedHookThread()
        {
            uint tid = _hookThreadId;
            _hookThreadId = 0;
            if (tid != 0)
            {
                try { NativeMethods.PostThreadMessage(tid, NativeMethods.WM_QUIT, IntPtr.Zero, IntPtr.Zero); } catch { }
            }
            if (_hookThread != null)
            {
                try { _hookThread.Join(250); } catch { }
                _hookThread = null;
            }
            if (_hookId != IntPtr.Zero)
            {
                try { NativeMethods.UnhookWindowsHookEx(_hookId); } catch { }
                _hookId = IntPtr.Zero;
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
            _nextHotkeyId = FirstHotkeyId; // every id was unregistered above, so the range is free again
            _osClaimedBindings.Clear();
        }

        public void ReloadBindings()
        {
            var s = ConfigStore.Effective;
            EnsureMessageWindow();
            UnregisterAllOsHotkeys();
            _bindings.Clear();
            _bindingConflicts = 0;

            bool replacePrint = s.ReplacePrintScreen || s.ForcePrintScreenKey;
            _effectiveReplacePrintScreen = replacePrint;
            _effectiveAllowPrintFallbacks = s.AllowPrintScreenFallbacks;
            _effectiveForcePrintScreen = s.ForcePrintScreenKey;
            _effectiveInterceptWinShiftS = s.InterceptWinShiftS;

            // Sync Windows 11 PrintScreen Snipping Tool registry & broadcast WM_SETTINGCHANGE BEFORE RegisterHotKey!
            bool regChanged = SyncWindowsPrintScreenSetting(replacePrint);

            bool primaryIsBarePrint = HotkeyBinding.TryParse(s.PrimaryPrintHotkey, out var parsedPrimary) &&
                                      parsedPrimary.Modifiers == 0 &&
                                      parsedPrimary.VirtualKey == NativeMethods.VK_SNAPSHOT;

            if (replacePrint)
            {
                RegisterBinding(s.PrimaryPrintHotkey, HotkeyAction.PrimaryPrint);
                // Always bind bare PrintScreen when ReplacePrintScreen or ForcePrintScreenKey is active,
                // even if PrimaryPrintHotkey is a custom combination like Ctrl+Shift+S or F12!
                if (!primaryIsBarePrint)
                    RegisterBinding("PrintScreen", HotkeyAction.PrimaryPrint);
            }
            else if (!primaryIsBarePrint)
            {
                RegisterBinding(s.PrimaryPrintHotkey, HotkeyAction.PrimaryPrint);
            }

            RegisterBinding(s.RegionHotkey, HotkeyAction.RegionCapture);
            RegisterBinding(s.CircularHotkey, HotkeyAction.CircularCapture);
            RegisterBinding(s.FreeformHotkey, HotkeyAction.FreeformCapture);
            RegisterBinding(s.RepeatLastRegionHotkey, HotkeyAction.RepeatLastRegion);
            RegisterBinding(s.WindowHotkey, HotkeyAction.WindowCapture);
            RegisterBinding(s.MonitorHotkey, HotkeyAction.MonitorCapture);
            RegisterBinding(s.FullScreenHotkey, HotkeyAction.FullScreenCapture);
            RegisterBinding(s.DelayedCaptureHotkey, HotkeyAction.DelayedCapture);
            if (!s.DisableOcr)
                RegisterBinding(s.QuickOcrHotkey, HotkeyAction.QuickOcrCapture);
            RegisterBinding(s.ColorPickerHotkey, HotkeyAction.ColorPicker);
            RegisterBinding(s.OpenAppHotkey, HotkeyAction.OpenApp);

            // Notebook keyboard resilience: ensure Shift+PrintScreen, Ctrl+PrintScreen, and Win+PrintScreen (Dell/HP Fn+Win+PrtSc)
            // trigger PrimaryPrint when unbound
            if (replacePrint && (s.AllowPrintScreenFallbacks || s.ForcePrintScreenKey))
            {
                var shiftPrint = new HotkeyBinding(NativeMethods.MOD_SHIFT, NativeMethods.VK_SNAPSHOT);
                if (!_bindings.ContainsKey(shiftPrint))
                    _bindings[shiftPrint] = HotkeyAction.PrimaryPrint;

                var ctrlPrint = new HotkeyBinding(NativeMethods.MOD_CONTROL, NativeMethods.VK_SNAPSHOT);
                if (!_bindings.ContainsKey(ctrlPrint))
                    _bindings[ctrlPrint] = HotkeyAction.PrimaryPrint;

                var winPrint = new HotkeyBinding(NativeMethods.MOD_WIN, NativeMethods.VK_SNAPSHOT);
                if (!_bindings.ContainsKey(winPrint))
                    _bindings[winPrint] = HotkeyAction.PrimaryPrint;
            }

            // Modern Windows 11 laptop Fn+Print EC firmware compatibility (many laptops emit Win+Shift+S on Fn+PrtSc)
            if (s.InterceptWinShiftS)
            {
                var winShiftS = new HotkeyBinding(NativeMethods.MOD_WIN | NativeMethods.MOD_SHIFT, 'S');
                if (!_bindings.ContainsKey(winShiftS))
                    _bindings[winShiftS] = HotkeyAction.PrimaryPrint;
            }

            EnsureDedicatedHookThread(forceRestart: false);
            TryClaimMissingOsHotkeys();

            // Explorer releases VK_SNAPSHOT asynchronously (~200-500ms) after WM_SETTINGCHANGE; schedule a follow-up claim
            if (regChanged || _osClaimedBindings.Count < _bindings.Count)
            {
                Task.Run(async () =>
                {
                    await Task.Delay(650);
                    if (_disposed) return;
                    Application.Current?.Dispatcher.BeginInvoke(new Action(() =>
                    {
                        if (_disposed) return;
                        TryClaimMissingOsHotkeys();
                    }));
                });
            }
        }

        private void TryClaimMissingOsHotkeys()
        {
            IntPtr hwnd = (_hwndSource != null && !_hwndSource.IsDisposed) ? _hwndSource.Handle : IntPtr.Zero;
            if (hwnd != IntPtr.Zero)
            {
                foreach (var kv in _bindings)
                {
                    if (_osClaimedBindings.Contains(kv.Key)) continue;

                    // Win+PrintScreen and Win+Shift+S are reserved by explorer.exe in RegisterHotKey and handled cleanly by Layer 2 Hook
                    if ((kv.Key.Modifiers & NativeMethods.MOD_WIN) != 0 &&
                        (kv.Key.VirtualKey == NativeMethods.VK_SNAPSHOT || kv.Key.VirtualKey == 'S'))
                        continue;

                    // The candidate id only advances after a SUCCESSFUL registration. The old code advanced it on
                    // failure too, so a retry (e.g. PrintScreen still held by Explorer at logon) reused the id of
                    // another live hotkey: one registration then leaked until the process exited.
                    int id = _nextHotkeyId;
                    bool ok = NativeMethods.RegisterHotKey(hwnd, id, kv.Key.Modifiers | NativeMethods.MOD_NOREPEAT, kv.Key.VirtualKey);
                    if (!ok)
                        ok = NativeMethods.RegisterHotKey(hwnd, id, kv.Key.Modifiers, kv.Key.VirtualKey);

                    if (ok)
                    {
                        _nextHotkeyId++;
                        _registeredIds.Add(id);
                        _idToAction[id] = kv.Value;
                        _osClaimedBindings.Add(kv.Key);
                    }
                }
            }

            PublishHookSnapshots();
            UpdateEngineSummary();
        }

        private void PublishHookSnapshots()
        {
            var bCopy = new Dictionary<HotkeyBinding, HotkeyAction>(_bindings);
            var osCopy = new HashSet<HotkeyBinding>(_osClaimedBindings);
            lock (_bindingsLock)
            {
                _bindingsSnapshot = bCopy;
                _osClaimedSnapshot = osCopy;
            }
        }

        private void UpdateEngineSummary()
        {
            LastOsRegisteredCount = _osClaimedBindings.Count;
            LastTotalBindingsCount = _bindings.Count;
            bool hookActive = _hookId != IntPtr.Zero;
            // Active only when a PrintScreen-capture binding can really fire: registered with Windows or seen by the hook.
            bool primaryActive = false;
            foreach (var kv in _bindings)
            {
                if (kv.Value == HotkeyAction.PrimaryPrint && (hookActive || _osClaimedBindings.Contains(kv.Key)))
                {
                    primaryActive = true;
                    break;
                }
            }
            LastPrimaryPrintActive = primaryActive;
            if (_osClaimedBindings.Count > 0 && hookActive)
                LastEngineSummary = $"Win32 HotKey ({_osClaimedBindings.Count}/{_bindings.Count}) + Dedicated Hook";
            else if (_osClaimedBindings.Count > 0)
                LastEngineSummary = $"Win32 HotKey ({_osClaimedBindings.Count}/{_bindings.Count})";
            else if (hookActive)
                LastEngineSummary = "Dedicated LowLevelHook";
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
                {
                    _bindings[binding] = action;
                }
                else if (existing != action)
                {
                    // Two actions share one key combination. The first one keeps it unless only the later one is
                    // managed by policy: a managed shortcut always wins over a local one. Either way it is reported.
                    _bindingConflicts++;
                    if (PolicyManager.IsSettingLocked(PolicyKeyOf(action)) && !PolicyManager.IsSettingLocked(PolicyKeyOf(existing)))
                        _bindings[binding] = action;
                }
            }
        }

        internal static string PolicyKeyOf(HotkeyAction action)
        {
            switch (action)
            {
                case HotkeyAction.PrimaryPrint: return "PrimaryPrintHotkey";
                case HotkeyAction.RegionCapture: return "RegionHotkey";
                case HotkeyAction.CircularCapture: return "CircularHotkey";
                case HotkeyAction.FreeformCapture: return "FreeformHotkey";
                case HotkeyAction.RepeatLastRegion: return "RepeatLastRegionHotkey";
                case HotkeyAction.WindowCapture: return "WindowHotkey";
                case HotkeyAction.MonitorCapture: return "MonitorHotkey";
                case HotkeyAction.FullScreenCapture: return "FullScreenHotkey";
                case HotkeyAction.DelayedCapture: return "DelayedCaptureHotkey";
                case HotkeyAction.QuickOcrCapture: return "QuickOcrHotkey";
                case HotkeyAction.ColorPicker: return "ColorPickerHotkey";
                case HotkeyAction.OpenApp: return "OpenAppHotkey";
                default: return string.Empty;
            }
        }

        public static bool SyncWindowsPrintScreenSetting(bool replacePrintScreen)
        {
            bool changed = false;
            try
            {
                using (var key = Registry.CurrentUser.CreateSubKey(KeyboardRegPath))
                {
                    if (key == null) return false;
                    var currentVal = key.GetValue(SnippingRegValue);
                    if (replacePrintScreen)
                    {
                        if (!ConfigStore.UserSettings.PreviousWindowsSnippingSetting.HasValue)
                        {
                            // Absent value (the Windows 11 default, Print Screen opens the Snipping Tool) is kept as -1,
                            // so turning the option off later gives the key back to Windows instead of leaving it disabled.
                            ConfigStore.UserSettings.PreviousWindowsSnippingSetting = currentVal is int curInt ? curInt : SnippingValueAbsent;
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
                        if (restore == SnippingValueAbsent)
                        {
                            if (currentVal != null)
                            {
                                key.DeleteValue(SnippingRegValue, throwOnMissingValue: false);
                                changed = true;
                            }
                        }
                        else if (!(currentVal is int v) || v != restore)
                        {
                            key.SetValue(SnippingRegValue, restore, RegistryValueKind.DWord);
                            changed = true;
                        }
                        // Restored: a later takeover records whatever Windows has then
                        ConfigStore.UserSettings.PreviousWindowsSnippingSetting = null;
                        ConfigStore.Save(raiseEvent: false);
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
            return changed;
        }

        private IntPtr WndProc(IntPtr hwnd, int msg, IntPtr wParam, IntPtr lParam, ref bool handled)
        {
            if (msg == NativeMethods.WM_HOTKEY && !IsSuspended && !IsDiagnosticListening)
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
                (kb.scanCode == 0x37 && (kb.flags & NativeMethods.LLKHF_EXTENDED) != 0))
            {
                return NativeMethods.VK_SNAPSHOT;
            }
            return vk;
        }

        private static bool IsModifierVirtualKey(uint vk)
        {
            return vk == NativeMethods.VK_CONTROL || vk == NativeMethods.VK_LCONTROL || vk == NativeMethods.VK_RCONTROL ||
                   vk == NativeMethods.VK_SHIFT || vk == NativeMethods.VK_LSHIFT || vk == NativeMethods.VK_RSHIFT ||
                   vk == NativeMethods.VK_MENU || vk == NativeMethods.VK_LMENU || vk == NativeMethods.VK_RMENU ||
                   vk == NativeMethods.VK_LWIN || vk == NativeMethods.VK_RWIN;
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
                bool isDown = msg == NativeMethods.WM_KEYDOWN || msg == NativeMethods.WM_SYSKEYDOWN;
                bool isUp = msg == NativeMethods.WM_KEYUP || msg == NativeMethods.WM_SYSKEYUP;

                if (isDown || isUp)
                {
                    var kb = (NativeMethods.KBDLLHOOKSTRUCT)Marshal.PtrToStructure(lParam, typeof(NativeMethods.KBDLLHOOKSTRUCT));
                    uint vk = NormalizeHookVirtualKey(kb);

                    // Interactive Fn+Print & Custom Hotkey diagnostic mode in Settings -> Hotkeys
                    if (IsDiagnosticListening && !IsModifierVirtualKey(vk) && (isDown || vk == NativeMethods.VK_SNAPSHOT))
                    {
                        uint diagMods = ReadCurrentModifiers();
                        var diagBind = new HotkeyBinding(diagMods, vk);
                        string evName = isDown ? "KeyDown" : "KeyUp (Fn+Print EC)";
                        string report = $"{diagBind.Format()}  [VK=0x{vk:X2}, Scan=0x{kb.scanCode:X2}, {evName}]";
                        Application.Current?.Dispatcher.BeginInvoke(new Action(() => DiagnosticKeyObserved?.Invoke(report)));
                        if (vk == NativeMethods.VK_SNAPSHOT) return (IntPtr)1;
                        return NativeMethods.CallNextHookEx(_hookId, nCode, wParam, lParam);
                    }

                    Dictionary<HotkeyBinding, HotkeyAction> activeBindings;
                    HashSet<HotkeyBinding> osClaimed;
                    lock (_bindingsLock)
                    {
                        activeBindings = _bindingsSnapshot;
                        osClaimed = _osClaimedSnapshot;
                    }

                    if (isDown)
                    {
                        uint mods = ReadCurrentModifiers();
                        var candidate = new HotkeyBinding(mods, vk);

                        // Modern laptop Fn+Print -> Win+Shift+S firmware interception
                        if (_effectiveInterceptWinShiftS && vk == 'S' &&
                            (mods & (NativeMethods.MOD_WIN | NativeMethods.MOD_SHIFT)) == (NativeMethods.MOD_WIN | NativeMethods.MOD_SHIFT))
                        {
                            TriggerAction(HotkeyAction.PrimaryPrint);
                            return (IntPtr)1;
                        }

                        if (activeBindings.TryGetValue(candidate, out var action))
                        {
                            // A shortcut registered with Windows (other than PrintScreen and Win combinations) is
                            // dispatched by WM_HOTKEY only; firing it here too also fired it on every auto-repeat
                            // while the keys were held (RegisterHotKey uses MOD_NOREPEAT).
                            if (vk == NativeMethods.VK_SNAPSHOT || (mods & NativeMethods.MOD_WIN) != 0 || !osClaimed.Contains(candidate))
                            {
                                if (vk == NativeMethods.VK_SNAPSHOT)
                                    _snapshotHandledOnKeyDown = true;

                                TriggerAction(action);
                                return (IntPtr)1;
                            }
                        }
                        else if (vk == NativeMethods.VK_SNAPSHOT && _effectiveReplacePrintScreen && (_effectiveAllowPrintFallbacks || _effectiveForcePrintScreen))
                        {
                            // Catch unbound modifier+PrintScreen combos (e.g. Fn+Win+Print, Ctrl+Shift+Print, AltGr+Print) on KeyDown too
                            var bare = new HotkeyBinding(0, NativeMethods.VK_SNAPSHOT);
                            if (activeBindings.TryGetValue(bare, out var bareAction))
                            {
                                _snapshotHandledOnKeyDown = true;
                                TriggerAction(bareAction);
                                return (IntPtr)1;
                            }
                        }
                    }
                    else if (isUp && vk == NativeMethods.VK_SNAPSHOT)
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
                        if (activeBindings.TryGetValue(candidate, out var action))
                        {
                            TriggerAction(action);
                            return (IntPtr)1;
                        }
                        if (_effectiveReplacePrintScreen && (_effectiveAllowPrintFallbacks || _effectiveForcePrintScreen))
                        {
                            var bare = new HotkeyBinding(0, NativeMethods.VK_SNAPSHOT);
                            if (activeBindings.TryGetValue(bare, out var bareAction))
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
            IsDiagnosticListening = false;
            if (_powerEventsSubscribed)
            {
                _powerEventsSubscribed = false;
                try
                {
                    SystemEvents.PowerModeChanged -= OnPowerModeChanged;
                    SystemEvents.DisplaySettingsChanged -= OnDisplaySettingsChanged;
                    SystemEvents.SessionSwitch -= OnSessionSwitch;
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

            StopDedicatedHookThread();
            try { _hookReadyEvent.Dispose(); } catch { }
        }
    }
}
