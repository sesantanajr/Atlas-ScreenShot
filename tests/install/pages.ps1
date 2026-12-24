# Reads and uses the pages of the setup, as somebody with a mouse or a keyboard would.

Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Diagnostics;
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
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr w, out uint process);
    [DllImport("user32.dll")] static extern void keybd_event(byte key, byte scan, uint flags, UIntPtr extra);

    static List<IntPtr> Visible(Action<Each> list)
    {
        var found = new List<IntPtr>();
        list((w, _) => { if (IsWindowVisible(w)) found.Add(w); return true; });
        return found;
    }
    static string Class(IntPtr w) { var s = new StringBuilder(128); GetClassNameW(w, s, 128); return s.ToString(); }
    static string Text(IntPtr w) { var s = new StringBuilder(1024); SendMessageTimeoutW(w, 0x0D, (IntPtr)1024, s, 2, 1000, out _); return s.ToString(); }
    /// What a person reads: the & only marks the letter that works with Alt.
    static string Shown(IntPtr w) { return Class(w) == "Button" ? Text(w).Replace("&", "") : Text(w); }
    static bool IsBox(IntPtr w) { return Class(w) == "Button" && (GetWindowLong(w, -16) & 0xF) is 2 or 3; }
    static bool IsTicked(IntPtr w) { SendMessageTimeoutW(w, 0xF0, IntPtr.Zero, null, 2, 1000, out var r); return r == (IntPtr)1; }

    /// Our pages and the boxes that Windows Installer shows by itself.
    static bool IsPage(IntPtr w)
    {
        if (!Class(w).StartsWith("MsiDialog") && Class(w) != "#32770") return false;
        GetWindowThreadProcessId(w, out var process);
        try { return Process.GetProcessById((int)process).ProcessName == "msiexec"; } catch (ArgumentException) { return false; }
    }

    /// The page in front, and what it has.
    static (IntPtr page, List<IntPtr> parts) Front()
    {
        foreach (var w in Visible(e => EnumWindows(e, IntPtr.Zero)))
            if (IsWindowEnabled(w) && IsPage(w)) return (w, Visible(e => EnumChildWindows(w, e, IntPtr.Zero)));
        return (IntPtr.Zero, new List<IntPtr>());
    }

    /// Every text of the page. The check boxes begin with [x] or [ ], and what is in a list with "- ".
    public static string[] Read()
    {
        return Front().parts.SelectMany(w => Class(w) == "ListBox" ? Items(w)
            : Text(w) == "" ? new string[0] : new[] { (IsBox(w) ? IsTicked(w) ? "[x] " : "[ ] " : "") + Shown(w) }).ToArray();
    }
    static IEnumerable<string> Items(IntPtr list)
    {
        SendMessageTimeoutW(list, 0x18B, IntPtr.Zero, null, 2, 1000, out var count);
        for (var i = 0; i < (int)count; i++)
        {
            var s = new StringBuilder(1024);
            SendMessageTimeoutW(list, 0x189, (IntPtr)i, s, 2, 1000, out _);
            yield return "- " + s;
        }
    }

    /// Presses a button or a check box. False when it is not there, or does not answer now.
    public static bool Press(string text)
    {
        var (page, parts) = Front();
        var button = parts.Find(w => Class(w) == "Button" && Shown(w) == text && IsWindowEnabled(w));
        if (button == IntPtr.Zero) return false;
        // A button of a window that is not active ignores BM_CLICK.
        SetForegroundWindow(page);
        return PostMessageW(button, 0xF5, IntPtr.Zero, IntPtr.Zero);
    }

    /// Presses Enter in the page in front, without choosing anything first.
    public static void Enter()
    {
        SetForegroundWindow(Front().page);
        keybd_event(0x0D, 0, 0, UIntPtr.Zero);
        keybd_event(0x0D, 0, 2, UIntPtr.Zero);
    }
}
'@

function Start-Wizard([string]$msi, [string]$name) {
    $log = Join-Path $Logs "$name.log"
    Start-Process msiexec.exe -ArgumentList "/i", "`"$((Resolve-Path $msi).Path)`"", "/l*v", "`"$log`"" -PassThru
}

# 0 = done. 1602 = the person gave up. 1603 = it failed.
function Assert-Closed($wizard, [int[]]$good = 0) {
    $closed = $wizard.WaitForExit(60000)
    if (-not $closed) { Show-Pages }
    Assert ($closed -and (Test-Code $wizard.ExitCode $good)) "the setup closes with the code $($good -join " or ") ($($wizard.ExitCode))"
}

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

# The same, after the setup had to close the program. On Windows for Arm, what translates the programs for Intel and AMD may
# still have it, and going on is enough. Its service (XtaCache) is in our page of the files in use. Its compiler works for a
# moment after a program opens for the first time, and nobody can close it: Windows Installer asks about it in a box of its
# own, with these two buttons.
# An agent of GitHub (provjobd) reads for a moment each program that has just started. The setup says so, as it has to, but
# going on would close it, and the test with it. Then this gives up, as the page also offers, and answers false: try again.
function Wait-LastPage($wizard, [string]$button, [string]$goOn, [string[]]$box, [string]$close) {
    $end = (Get-Date).AddMinutes(1)
    while ((Get-Date) -lt $end) {
        $page = [SetupPages]::Read()
        if ($page -contains $button) { return $true }
        if ($page -contains $goOn) {
            $who = @($page -like "- *") -join ", "
            if ($who -like "*provjobd*") {
                Assert (++$script:Agent -le 5) "the agent of GitHub lets go of the files some time ($who)"
                Push-Button $box[1]
                Push-Button $close
                Assert-Closed $wizard 1602
                Start-Sleep -Seconds 5
                return $false
            }
            Assert ($who -eq "- XtaCache") "nobody else has the files ($who)"
            Push-Button $goOn
        }
        if ($Translates -and $page -contains $box[0] -and $page -contains $box[1]) {
            Write-Host "  Windows Installer asks: $($page -join ' | ')"
            Push-Button $box[0]
        }
        Start-Sleep -Milliseconds 200
    }
    throw "The setup did not end in a minute. There is: $($page -join ' | ')"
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
