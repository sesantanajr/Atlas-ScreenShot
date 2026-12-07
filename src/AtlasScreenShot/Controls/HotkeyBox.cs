using System;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using Atlas.ScreenShot.Core;

namespace Atlas.ScreenShot.Controls
{
    /// <summary>
    /// Interactive shortcut recorder box. Supports bare PrintScreen, notebook Fn+Print (KeyUp-only VK_SNAPSHOT),
    /// Alt+PrintScreen, Ctrl+Shift+S, F1–F24, Insert/Pause/Home/End, and custom combinations.
    /// Suspends global keyboard hook while focused so the user can record PrintScreen cleanly.
    /// </summary>
    public sealed class HotkeyBox : TextBox
    {
        public static readonly DependencyProperty ShortcutTextProperty = DependencyProperty.Register(
            nameof(ShortcutText),
            typeof(string),
            typeof(HotkeyBox),
            new FrameworkPropertyMetadata(string.Empty, FrameworkPropertyMetadataOptions.BindsTwoWayByDefault, OnShortcutChanged));

        public static readonly DependencyProperty AllowEmptyProperty = DependencyProperty.Register(
            nameof(AllowEmpty),
            typeof(bool),
            typeof(HotkeyBox),
            new PropertyMetadata(true));

        public static readonly DependencyProperty HasConflictProperty = DependencyProperty.Register(
            nameof(HasConflict),
            typeof(bool),
            typeof(HotkeyBox),
            new PropertyMetadata(false));

        public string ShortcutText
        {
            get => (string)GetValue(ShortcutTextProperty);
            set => SetValue(ShortcutTextProperty, value);
        }

        public bool AllowEmpty
        {
            get => (bool)GetValue(AllowEmptyProperty);
            set => SetValue(AllowEmptyProperty, value);
        }

        public bool HasConflict
        {
            get => (bool)GetValue(HasConflictProperty);
            set => SetValue(HasConflictProperty, value);
        }

        public event Action<string> ShortcutRecorded;
        private bool _recordedPrintOnDown;

        public HotkeyBox()
        {
            IsReadOnly = true;
            Cursor = Cursors.Hand;
            HorizontalContentAlignment = HorizontalAlignment.Center;
            VerticalContentAlignment = VerticalAlignment.Center;
            FontWeight = FontWeights.SemiBold;
        }

        private static void OnShortcutChanged(DependencyObject d, DependencyPropertyChangedEventArgs e)
        {
            if (d is HotkeyBox box)
                box.Text = e.NewValue as string ?? string.Empty;
        }

        protected override void OnGotKeyboardFocus(KeyboardFocusChangedEventArgs e)
        {
            base.OnGotKeyboardFocus(e);
            App.SuspendHotkeys(true);
            SelectAll();
        }

        protected override void OnLostKeyboardFocus(KeyboardFocusChangedEventArgs e)
        {
            base.OnLostKeyboardFocus(e);
            App.SuspendHotkeys(false);
            Text = ShortcutText ?? string.Empty;
        }

        protected override void OnMouseRightButtonUp(MouseButtonEventArgs e)
        {
            if (IsEnabled && AllowEmpty)
            {
                e.Handled = true;
                ShortcutText = string.Empty;
                ShortcutRecorded?.Invoke(string.Empty);
                return;
            }
            base.OnMouseRightButtonUp(e);
        }

        protected override void OnPreviewKeyDown(KeyEventArgs e)
        {
            e.Handled = true;
            Key key = e.Key == Key.System ? e.SystemKey : e.Key;

            if (key == Key.Escape)
            {
                Keyboard.ClearFocus();
                return;
            }

            if (key == Key.Back || key == Key.Delete)
            {
                string cleared = AllowEmpty ? string.Empty : "PrintScreen";
                ShortcutText = cleared;
                ShortcutRecorded?.Invoke(cleared);
                return;
            }

            if (key == Key.LeftCtrl || key == Key.RightCtrl ||
                key == Key.LeftAlt || key == Key.RightAlt ||
                key == Key.LeftShift || key == Key.RightShift ||
                key == Key.LWin || key == Key.RWin)
                return;

            uint mods = ReadModifiers();
            uint vk = (key == Key.Snapshot || key == Key.Print) ? NativeMethods.VK_SNAPSHOT : (uint)KeyInterop.VirtualKeyFromKey(key);
            if (vk == 0) return;

            if (vk == NativeMethods.VK_SNAPSHOT)
                _recordedPrintOnDown = true;

            var binding = new HotkeyBinding(mods, vk);
            string formatted = binding.Format();
            ShortcutText = formatted;
            ShortcutRecorded?.Invoke(formatted);
        }

        protected override void OnPreviewKeyUp(KeyEventArgs e)
        {
            Key key = e.Key == Key.System ? e.SystemKey : e.Key;
            if (key == Key.Snapshot || key == Key.Print)
            {
                e.Handled = true;
                if (_recordedPrintOnDown)
                {
                    _recordedPrintOnDown = false;
                    return;
                }

                uint mods = ReadModifiers();
                var binding = new HotkeyBinding(mods, NativeMethods.VK_SNAPSHOT);
                string formatted = binding.Format();
                ShortcutText = formatted;
                ShortcutRecorded?.Invoke(formatted);
                return;
            }
            base.OnPreviewKeyUp(e);
        }

        private static uint ReadModifiers()
        {
            uint mods = 0;
            if ((Keyboard.Modifiers & ModifierKeys.Control) != 0) mods |= NativeMethods.MOD_CONTROL;
            if ((Keyboard.Modifiers & ModifierKeys.Alt) != 0) mods |= NativeMethods.MOD_ALT;
            if ((Keyboard.Modifiers & ModifierKeys.Shift) != 0) mods |= NativeMethods.MOD_SHIFT;
            if ((Keyboard.Modifiers & ModifierKeys.Windows) != 0) mods |= NativeMethods.MOD_WIN;
            return mods;
        }
    }
}
