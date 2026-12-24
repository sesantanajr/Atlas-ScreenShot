<#
.SYNOPSIS
    Draws pages of the wizard in the three languages, as PNG files, without installing anything.
.DESCRIPTION
    Uses the preview of Windows Installer (MsiEnableUIPreview). Its buttons do nothing, and every check box is empty. The
    pages are opened by a thread of Windows Installer, so the script starts itself again, once for each language, on a
    desktop that nobody sees. Changing pages takes two seconds.
.EXAMPLE
    pwsh packaging/msi/preview.ps1 -Msi dist\Atlas-ScreenShot-2.0.2-x64.msi -Out pages
.EXAMPLE
    pwsh packaging/msi/preview.ps1 -Msi dist\Atlas-ScreenShot-2.0.2-x64.msi -Out pages -Page DoneDlg -Mode Removing
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Msi,
    [Parameter(Mandatory)][string]$Out,
    # One page. Without it, every page for a new installation. LanguageDlg is the one of each language.
    [string]$Page,
    [ValidateSet("Installing", "Updating", "Repairing", "Removing")][string]$Mode = "Installing",
    # Only for the script itself, when it is already on the other desktop.
    [string]$Language
)

$ErrorActionPreference = "Stop"
$Msi = (Resolve-Path $Msi).Path
$Out = (New-Item -ItemType Directory -Path $Out -Force).FullName

if (-not $Language) {
    Add-Type -TypeDefinition @'
using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
using System.Text;

public static class HiddenDesktop
{
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    struct Start { public int Size; public string A, Desktop, Title; public int X, Y, W, H, CX, CY, Fill, Flags; public short Show, More; public IntPtr B, In, Out, Error; }
    [StructLayout(LayoutKind.Sequential)] struct Made { public IntPtr Process, Thread; public int Id, ThreadId; }
    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)] static extern IntPtr CreateDesktopW(string name, IntPtr device, IntPtr mode, uint flags, uint access, IntPtr sa);
    [DllImport("user32.dll")] static extern bool CloseDesktop(IntPtr desktop);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)] static extern bool CreateProcessW(string file, StringBuilder line, IntPtr a, IntPtr b, bool inherit, uint flags, IntPtr environment, string folder, ref Start start, out Made made);
    [DllImport("kernel32.dll")] static extern uint WaitForSingleObject(IntPtr h, int ms);
    [DllImport("kernel32.dll")] static extern bool TerminateProcess(IntPtr h, int code);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);

    /// Runs the commands at the same time, each one on its own desktop.
    public static void Run(string[] lines, int ms)
    {
        int n = 0, end = Environment.TickCount + ms;
        var all = Array.ConvertAll(lines, line =>
        {
            string name = "AtlasPreview" + Environment.ProcessId + "_" + n++;
            var desktop = CreateDesktopW(name, IntPtr.Zero, IntPtr.Zero, 0, 0x10000000, IntPtr.Zero);
            if (desktop == IntPtr.Zero) throw new Win32Exception();
            var start = new Start { Desktop = name };
            start.Size = Marshal.SizeOf(start);
            // CREATE_NO_WINDOW
            if (!CreateProcessW(null, new StringBuilder(line), IntPtr.Zero, IntPtr.Zero, false, 0x08000000, IntPtr.Zero, null, ref start, out var made)) throw new Win32Exception();
            CloseHandle(made.Thread);
            return new[] { made.Process, desktop };
        });
        foreach (var p in all)
        {
            if (WaitForSingleObject(p[0], Math.Max(0, end - Environment.TickCount)) != 0) TerminateProcess(p[0], 9);
            CloseHandle(p[0]);
            CloseDesktop(p[1]);
        }
    }
}
'@
    $copies = foreach ($l in "Pt", "Es", "En") {
        # Each one changes its own copy.
        $copy = Join-Path $Out "$l.msi"
        Copy-Item $Msi $copy
        $copy
    }
    $lines = foreach ($copy in $copies) {
        $more = if ($Page) { "-Page $Page" }
        "`"$([Environment]::ProcessPath)`" -NoProfile -File `"$PSCommandPath`" -Msi `"$copy`" -Out `"$Out`" -Language $([System.IO.Path]::GetFileNameWithoutExtension($copy)) -Mode $Mode $more"
    }
    $begin = Get-Date
    [HiddenDesktop]::Run([string[]]$lines, 90000)
    Remove-Item $copies
    foreach ($e in Get-ChildItem $Out -Filter "*.error.txt") {
        Write-Host "$($e.BaseName): $(Get-Content $e -Raw)"
        Remove-Item $e
        $bad = $true
    }
    $made = @(Get-ChildItem $Out -Filter "*.png" | Where-Object LastWriteTime -ge $begin)
    Write-Host "$($made.Count) pictures in $Out"
    exit [int]($bad -or -not $made)
}

Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

public static class MsiPages
{
    const string Msi = "msi.dll", User = "user32.dll", Gdi = "gdi32.dll";
    [DllImport(Msi, CharSet = CharSet.Unicode)] static extern uint MsiOpenDatabaseW(string path, IntPtr mode, out uint db);
    [DllImport(Msi, CharSet = CharSet.Unicode)] static extern uint MsiDatabaseOpenViewW(uint db, string sql, out uint view);
    [DllImport(Msi)] static extern uint MsiViewExecute(uint view, uint record);
    [DllImport(Msi)] static extern uint MsiViewFetch(uint view, out uint record);
    [DllImport(Msi)] static extern uint MsiEnableUIPreview(uint db, out uint preview);
    [DllImport(Msi, CharSet = CharSet.Unicode)] static extern uint MsiPreviewDialogW(uint preview, string dialog);
    [DllImport(Msi)] static extern uint MsiCloseHandle(uint h);
    [DllImport(User)] static extern bool SetProcessDpiAwarenessContext(IntPtr context);
    delegate bool Each(IntPtr w, IntPtr data);
    [DllImport(User)] static extern bool EnumWindows(Each each, IntPtr data);
    [DllImport(User)] static extern bool EnumChildWindows(IntPtr parent, Each each, IntPtr data);
    [DllImport(User, CharSet = CharSet.Unicode)] static extern int GetClassNameW(IntPtr w, StringBuilder s, int n);
    [DllImport(User)] static extern bool GetClientRect(IntPtr w, out Box r);
    [DllImport(User)] static extern bool PrintWindow(IntPtr w, IntPtr dc, uint flags);
    [DllImport(Gdi)] static extern IntPtr SelectObject(IntPtr dc, IntPtr o);
    [DllImport(Gdi)] static extern IntPtr CreateCompatibleDC(IntPtr dc);
    [DllImport(Gdi)] static extern IntPtr CreateDIBSection(IntPtr dc, int[] header, uint usage, out IntPtr bits, IntPtr section, uint offset);
    [DllImport("kernel32.dll")] static extern bool TerminateProcess(IntPtr process, int code);
    [StructLayout(LayoutKind.Sequential)] struct Box { public int L, T, R, B; }

    static uint db, preview;
    static IntPtr before;
    public static int Width, Height;

    static void Check(uint code, string what) { if (code != 0) throw new Exception(what + ": " + code); }

    /// Opens the package with these values in its properties. Nothing is saved.
    public static void Open(string msi, string language, string mode)
    {
        // As msiexec does: its pages have the scale of the main screen.
        SetProcessDpiAwarenessContext((IntPtr)(-2));
        Check(MsiOpenDatabaseW(msi, (IntPtr)1, out db), msi);
        Rows("UPDATE `Property` SET `Value` = '" + language + "' WHERE `Property` = 'Lang'");
        Rows("UPDATE `Property` SET `Value` = '" + mode + "' WHERE `Property` = 'Mode'");
        Check(MsiEnableUIPreview(db, out preview), "preview");
    }

    /// Runs it and counts the rows.
    static int Rows(string sql)
    {
        int n = 0;
        Check(MsiDatabaseOpenViewW(db, sql, out var view), sql);
        Check(MsiViewExecute(view, 0), sql);
        while (sql[0] == 'S' && MsiViewFetch(view, out var row) == 0) { n++; MsiCloseHandle(row); }
        MsiCloseHandle(view);
        return n;
    }

    static List<IntPtr> Windows(Action<Each> list)
    {
        var found = new List<IntPtr>();
        list((w, _) => { found.Add(w); return true; });
        return found;
    }

    static bool IsPage(IntPtr w, int controls)
    {
        var name = new StringBuilder(256);
        GetClassNameW(w, name, name.Capacity);
        return w != before && name.ToString().StartsWith("MsiDialog") && Windows(e => EnumChildWindows(w, e, IntPtr.Zero)).Count >= controls;
    }

    /// Picture of a page: the address of its pixels.
    public static IntPtr Draw(string page)
    {
        int controls = Rows("SELECT `Control` FROM `Control` WHERE `Dialog_` = '" + page + "'");
        Check(MsiPreviewDialogW(preview, page), page);
        // Another thread puts the controls in their places, one by one.
        var w = IntPtr.Zero;
        var end = DateTime.Now.AddSeconds(10);
        for (; w == IntPtr.Zero; Thread.Sleep(20))
        {
            w = Windows(e => EnumWindows(e, IntPtr.Zero)).Find(x => IsPage(x, controls));
            if (w == IntPtr.Zero && DateTime.Now > end) throw new Exception(page + " did not open with its " + controls + " controls");
        }
        before = w;
        GetClientRect(w, out var r);
        Width = r.R;
        Height = r.B;
        var dc = CreateCompatibleDC(IntPtr.Zero);
        SelectObject(dc, CreateDIBSection(dc, new[] { 40, Width, -Height, 1 | 32 << 16, 0, 0, 0, 0, 0, 0, 0 }, 0, out var bits, IntPtr.Zero, 0));
        // The art on the left comes last. Until then, the first corner has the colour of the last one.
        bool art = Rows("SELECT `Control` FROM `Control` WHERE `Dialog_` = '" + page + "' AND `Type` = 'Bitmap'") != 0;
        do PrintWindow(w, dc, 1);
        while (art && Marshal.ReadInt32(bits) == Marshal.ReadInt32(bits, (Width - 1) * 4) && DateTime.Now < end);
        return bits;
    }

    /// Without waiting for the thread of Windows Installer, which never ends.
    public static void Leave() { TerminateProcess((IntPtr)(-1), 0); }
}
'@
Add-Type -AssemblyName System.Drawing

try {
    $pages = $Page ? @($Page) : "LanguageDlg", "OptionsDlg", "InstalledDlg", "ConfirmDlg", "ProgressDlg", "DoneDlg", "WaitDlg", "CancelDlg",
        "CanceledDlg", "FailedDlg", "ErrorDlg", "FilesInUse", "MsiRMFilesInUse"
    [MsiPages]::Open($Msi, $Language, $Mode)
    foreach ($p in $pages) {
        $pixels = [MsiPages]::Draw($p -eq "LanguageDlg" ? "Language${Language}Dlg" : $p)
        $w, $h = [MsiPages]::Width, [MsiPages]::Height
        $picture = [System.Drawing.Bitmap]::new($w, $h, $w * 4, [System.Drawing.Imaging.PixelFormat]::Format32bppRgb, $pixels)
        $picture.Save((Join-Path $Out "$Language-$p-$Mode.png"), [System.Drawing.Imaging.ImageFormat]::Png)
    }
} catch {
    Set-Content (Join-Path $Out "$Language.error.txt") "$_"
}
[MsiPages]::Leave()
