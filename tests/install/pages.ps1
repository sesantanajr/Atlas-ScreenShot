# Reads and uses the pages of the setup, as somebody with a mouse would.

Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Linq;
using System.Runtime.InteropServices;
using System.Text;

public static class SetupPages
{
    delegate bool Each(IntPtr w, IntPtr data);
    [DllImport("user32.dll")] static extern bool EnumWindows(Each each, IntPtr data);
    [DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr parent, Each each, IntPtr data);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassNameW(IntPtr w, StringBuilder s, int n);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr SendMessageTimeoutW(IntPtr w, uint m, IntPtr a, StringBuilder b, uint flags, uint ms, out IntPtr result);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern bool PostMessageW(IntPtr w, uint m, IntPtr a, IntPtr b);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr w);
    [DllImport("user32.dll")] static extern bool IsWindowEnabled(IntPtr w);
    [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr w);
    [DllImport("user32.dll", EntryPoint = "GetWindowLongW")] static extern int GetWindowLong(IntPtr w, int i);

    static List<IntPtr> Visible(Action<Each> list)
    {
        var found = new List<IntPtr>();
        list((w, _) => { if (IsWindowVisible(w)) found.Add(w); return true; });
        return found;
    }
    static string Class(IntPtr w) { var s = new StringBuilder(128); GetClassNameW(w, s, 128); return s.ToString(); }
    static string Text(IntPtr w) { var s = new StringBuilder(1024); SendMessageTimeoutW(w, 0x0D, (IntPtr)1024, s, 2, 1000, out _); return s.ToString(); }
    static bool IsBox(IntPtr w) { return Class(w) == "Button" && (GetWindowLong(w, -16) & 0xF) is 2 or 3; }
    static bool IsTicked(IntPtr w) { SendMessageTimeoutW(w, 0xF0, IntPtr.Zero, null, 2, 1000, out var r); return r == (IntPtr)1; }

    /// The page in front, and what it has.
    static (IntPtr page, List<IntPtr> parts) Front()
    {
        foreach (var w in Visible(e => EnumWindows(e, IntPtr.Zero)))
            if (Class(w).StartsWith("MsiDialog") && IsWindowEnabled(w)) return (w, Visible(e => EnumChildWindows(w, e, IntPtr.Zero)));
        return (IntPtr.Zero, new List<IntPtr>());
    }

    /// Every text of the page. The check boxes begin with [x] or [ ].
    public static string[] Read()
    {
        return Front().parts.Where(w => Text(w) != "").Select(w => (IsBox(w) ? IsTicked(w) ? "[x] " : "[ ] " : "") + Text(w)).ToArray();
    }

    /// Presses a button or a check box. False when it is not there, or does not answer now.
    public static bool Press(string text)
    {
        var (page, parts) = Front();
        var button = parts.Find(w => Class(w) == "Button" && Text(w) == text && IsWindowEnabled(w));
        if (button == IntPtr.Zero) return false;
        // A button of a window that is not active ignores BM_CLICK.
        SetForegroundWindow(page);
        return PostMessageW(button, 0xF5, IntPtr.Zero, IntPtr.Zero);
    }
}
'@

# What the page with this button has.
function Wait-Page([string]$button, [int]$seconds = 30) {
    $end = (Get-Date).AddSeconds($seconds)
    while ((Get-Date) -lt $end) {
        $page = [SetupPages]::Read()
        if ($page -contains $button) { return $page }
        Start-Sleep -Milliseconds 200
    }
    throw "The page with the button $button did not appear in $seconds s. There is: $($page -join ' | ')"
}

function Push-Button([string]$text, [int]$seconds = 30) {
    $end = (Get-Date).AddSeconds($seconds)
    while (-not [SetupPages]::Press($text)) {
        if ((Get-Date) -gt $end) { Show-Pages; throw "There was no button $text in $seconds s" }
        Start-Sleep -Milliseconds 200
    }
    Write-Host "  pressed $text"
    Start-Sleep -Milliseconds 400
}

function Show-Pages { Write-Host "page in front: $([SetupPages]::Read() -join ' | ')" }
