using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Input;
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

        public static bool TryParse(string text, out HotkeyBinding binding)
        {
            binding = default;
            if (string.IsNullOrWhiteSpace(text)) return false;

            uint mods = 0;
            uint vk = 0;
            var tokens = text.Split(new[] { '+' }, StringSplitOptions.RemoveEmptyEntries);
            foreach (var raw in tokens)
            {
                var token = raw.Trim();
                if (token.Equals("Ctrl", StringComparison.OrdinalIgnoreCase) || token.Equals("Control", StringComparison.OrdinalIgnoreCase))
                    mods |= NativeMethods.MOD_CONTROL;
                else if (token.Equals("Alt", StringComparison.OrdinalIgnoreCase))
                    mods |= NativeMethods.MOD_ALT;
                else if (token.Equals("Shift", StringComparison.OrdinalIgnoreCase))
                    mods |= NativeMethods.MOD_SHIFT;
                else if (token.Equals("Win", StringComparison.OrdinalIgnoreCase) || token.Equals("Windows", StringComparison.OrdinalIgnoreCase))
                    mods |= NativeMethods.MOD_WIN;
                else
                    vk = ParseVirtualKey(token);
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
                t.Equals("PrtSc", StringComparison.OrdinalIgnoreCase) ||
                t.Equals("PrtScr", StringComparison.OrdinalIgnoreCase) ||
                t.Equals("Snapshot", StringComparison.OrdinalIgnoreCase))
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
                int vk = KeyInterop.VirtualKeyFromKey(wpfKey);
                return vk > 0 ? (uint)vk : 0;
            }
            return 0;
        }

        public static string FormatVirtualKey(uint vk)
        {
            if (vk == NativeMethods.VK_SNAPSHOT) return "PrintScreen";
            if (vk >= 'A' && vk <= 'Z') return ((char)vk).ToString();
            if (vk >= '0' && vk <= '9') return ((char)vk).ToString();
            if (vk >= 0x70 && vk <= 0x87) return "F" + (vk - 0x70 + 1);
            var key = KeyInterop.KeyFromVirtualKey((int)vk);
            if (key == Key.Snapshot) return "PrintScreen";
            return key.ToString();
        }
    }

    /// <summary>
    /// Dual-layer global keyboard hook: intercepts PrintScreen (VK_SNAPSHOT) at the low-level input queue
    /// before Windows Snipping Tool claims it, and handles all custom shortcuts cleanly in < 1ms.
    /// </summary>
    public sealed class HotkeyManager : IDisposable
    {
        private const string KeyboardRegPath = @"Control Panel\Keyboard";
        private const string SnippingRegValue = "PrintScreenKeyForSnippingEnabled";

        private IntPtr _hookId = IntPtr.Zero;
        private NativeMethods.LowLevelKeyboardProc _hookProc;
        private readonly Dictionary<HotkeyBinding, HotkeyAction> _bindings = new Dictionary<HotkeyBinding, HotkeyAction>();
        private DateTime _lastTriggerUtc = DateTime.MinValue;

        public bool IsSuspended { get; set; }
        public event Action<HotkeyAction> HotkeyTriggered;

        public void Start()
        {
            ReloadBindings();
            if (_hookId != IntPtr.Zero) return;

            _hookProc = HookCallback;
            using (var curProcess = Process.GetCurrentProcess())
            using (var curModule = curProcess.MainModule)
            {
                IntPtr hMod = curModule != null ? NativeMethods.GetModuleHandle(curModule.ModuleName) : IntPtr.Zero;
                _hookId = NativeMethods.SetWindowsHookEx(NativeMethods.WH_KEYBOARD_LL, _hookProc, hMod, 0);
            }
        }

        public void ReloadBindings()
        {
            var s = ConfigStore.Effective;
            _bindings.Clear();

            if (s.ReplacePrintScreen)
                RegisterBinding(s.PrimaryPrintHotkey, HotkeyAction.PrimaryPrint);
            else if (!string.Equals(s.PrimaryPrintHotkey, "PrintScreen", StringComparison.OrdinalIgnoreCase))
                RegisterBinding(s.PrimaryPrintHotkey, HotkeyAction.PrimaryPrint);

            RegisterBinding(s.RegionHotkey, HotkeyAction.RegionCapture);
            RegisterBinding(s.CircularHotkey, HotkeyAction.CircularCapture);
            RegisterBinding(s.WindowHotkey, HotkeyAction.WindowCapture);
            RegisterBinding(s.MonitorHotkey, HotkeyAction.MonitorCapture);
            RegisterBinding(s.FullScreenHotkey, HotkeyAction.FullScreenCapture);
            RegisterBinding(s.DelayedCaptureHotkey, HotkeyAction.DelayedCapture);
            RegisterBinding(s.ColorPickerHotkey, HotkeyAction.ColorPicker);
            RegisterBinding(s.OpenAppHotkey, HotkeyAction.OpenApp);

            SyncWindowsPrintScreenSetting(s.ReplacePrintScreen);
        }

        private void RegisterBinding(string shortcut, HotkeyAction action)
        {
            if (HotkeyBinding.TryParse(shortcut, out var binding) && binding.IsValid)
            {
                if (!_bindings.ContainsKey(binding))
                    _bindings[binding] = action;
            }
        }

        public static void SyncWindowsPrintScreenSetting(bool replacePrintScreen)
        {
            try
            {
                using (var key = Registry.CurrentUser.OpenSubKey(KeyboardRegPath, writable: true))
                {
                    if (key == null) return;
                    var currentVal = key.GetValue(SnippingRegValue);
                    if (replacePrintScreen)
                    {
                        if (!ConfigStore.UserSettings.PreviousWindowsSnippingSetting.HasValue && currentVal is int curInt)
                        {
                            ConfigStore.UserSettings.PreviousWindowsSnippingSetting = curInt;
                            ConfigStore.Save(raiseEvent: false);
                        }
                        if (!(currentVal is int v) || v != 0)
                            key.SetValue(SnippingRegValue, 0, RegistryValueKind.DWord);
                    }
                    else if (ConfigStore.UserSettings.PreviousWindowsSnippingSetting.HasValue)
                    {
                        key.SetValue(SnippingRegValue, ConfigStore.UserSettings.PreviousWindowsSnippingSetting.Value, RegistryValueKind.DWord);
                    }
                }
            }
            catch { }
        }

        private IntPtr HookCallback(int nCode, IntPtr wParam, IntPtr lParam)
        {
            if (nCode >= 0 && !IsSuspended)
            {
                int msg = wParam.ToInt32();
                if (msg == NativeMethods.WM_KEYDOWN || msg == NativeMethods.WM_SYSKEYDOWN)
                {
                    var kb = (NativeMethods.KBDLLHOOKSTRUCT)Marshal.PtrToStructure(lParam, typeof(NativeMethods.KBDLLHOOKSTRUCT));
                    uint vk = kb.vkCode;

                    uint mods = 0;
                    if (NativeMethods.IsKeyPressed(NativeMethods.VK_CONTROL) || NativeMethods.IsKeyPressed(NativeMethods.VK_LCONTROL) || NativeMethods.IsKeyPressed(NativeMethods.VK_RCONTROL))
                        mods |= NativeMethods.MOD_CONTROL;
                    if (NativeMethods.IsKeyPressed(NativeMethods.VK_MENU) || NativeMethods.IsKeyPressed(NativeMethods.VK_LMENU) || NativeMethods.IsKeyPressed(NativeMethods.VK_RMENU))
                        mods |= NativeMethods.MOD_ALT;
                    if (NativeMethods.IsKeyPressed(NativeMethods.VK_SHIFT) || NativeMethods.IsKeyPressed(NativeMethods.VK_LSHIFT) || NativeMethods.IsKeyPressed(NativeMethods.VK_RSHIFT))
                        mods |= NativeMethods.MOD_SHIFT;
                    if (NativeMethods.IsKeyPressed(NativeMethods.VK_LWIN) || NativeMethods.IsKeyPressed(NativeMethods.VK_RWIN))
                        mods |= NativeMethods.MOD_WIN;

                    var candidate = new HotkeyBinding(mods, vk);
                    if (_bindings.TryGetValue(candidate, out var action))
                    {
                        var now = DateTime.UtcNow;
                        if ((now - _lastTriggerUtc).TotalMilliseconds > 220)
                        {
                            _lastTriggerUtc = now;
                            Application.Current?.Dispatcher.BeginInvoke(new Action(() => HotkeyTriggered?.Invoke(action)));
                        }
                        // Suppress default Windows handler (e.g. PrintScreen / Snipping Tool)
                        return (IntPtr)1;
                    }
                }
            }
            return NativeMethods.CallNextHookEx(_hookId, nCode, wParam, lParam);
        }

        public void Dispose()
        {
            if (_hookId != IntPtr.Zero)
            {
                NativeMethods.UnhookWindowsHookEx(_hookId);
                _hookId = IntPtr.Zero;
            }
        }
    }
}
