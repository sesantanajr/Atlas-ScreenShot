<#
.SYNOPSIS
    The policies, from the engine of Intune and from Group Policy to what a person finds in the program that is open.
#>
param([Parameter(Mandatory)][string]$Release, [Parameter(Mandatory)][string]$Version)
. "$PSScriptRoot\common.ps1"
. "$PSScriptRoot\engines.ps1"
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms
Add-Type -TypeDefinition @'
using System;
using System.Collections.Concurrent;
using System.Collections.Generic;
using System.Linq;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

public static class Desk
{
    delegate bool Each(IntPtr w, IntPtr data);
    [DllImport("user32.dll")] static extern bool EnumWindows(Each each, IntPtr data);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr w);
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr w);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassNameW(IntPtr w, StringBuilder s, int n);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowTextW(IntPtr w, StringBuilder s, int n);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr w, out int process);
    [DllImport("user32.dll")] static extern void keybd_event(byte key, byte scan, uint flags, UIntPtr extra);

    /// The program of a window and the kind of window.
    static string Name(IntPtr w)
    {
        var kind = new StringBuilder(128);
        GetClassNameW(w, kind, 128);
        GetWindowThreadProcessId(w, out var process);
        try { return System.Diagnostics.Process.GetProcessById(process).ProcessName + ":" + kind; }
        catch (ArgumentException) { return ""; }
    }

    /// The windows that somebody can see now.
    public static string[] Windows()
    {
        var found = new List<string>();
        EnumWindows((w, _) => { if (IsWindowVisible(w)) found.Add(Name(w)); return true; }, IntPtr.Zero);
        return found.ToArray();
    }

    /// The window that has the keyboard.
    public static string Front() { return Name(GetForegroundWindow()); }

    static readonly ConcurrentDictionary<string, bool> seen = new ConcurrentDictionary<string, bool>();

    /// From now on, it notes every window that has the keyboard, for however little time, and its title.
    public static void Watch()
    {
        var eyes = new Thread(() =>
        {
            for (; ; Thread.Sleep(15))
            {
                var w = GetForegroundWindow();
                var title = new StringBuilder(128);
                GetWindowTextW(w, title, 128);
                seen[Name(w) + ":" + title] = true;
            }
        });
        eyes.IsBackground = true;
        eyes.Start();
    }
    public static string[] Seen() { return seen.Keys.ToArray(); }
    public static void Forget() { seen.Clear(); }

    /// Brings a window to the front. Windows only lets whoever sent the last key do it.
    public static bool Take(IntPtr w) { Press(0x7E); return SetForegroundWindow(w) && GetForegroundWindow() == w; }

    /// A person presses these keys together.
    public static void Press(params byte[] keys)
    {
        foreach (var k in keys) keybd_event(k, 0, 0, UIntPtr.Zero);
        Array.Reverse(keys);
        foreach (var k in keys) keybd_event(k, 0, 2, UIntPtr.Zero);
    }
}
'@

$Capture = "AtlasScreenShot:AtlasScreenShot.Overlay"
$PrintScreen, $WinShiftS, $Escape, $F15 = @(0x2C), @(0x5B, 0x10, 0x53), @(0x1B), @(0x7E)
$Enter, $SaveAs = @(0x0D), @(0x11, 0x53)
# Windows 11 has a shortcut of its own for the notifications: N instead of A.
$Letter = [Environment]::OSVersion.Version.Build -ge 22000 ? 0x4E : 0x41
$Start, $Search, $Notifications = @(0x5B), @(0x5B, 0x53), @(0x5B, $Letter)
$Keyboard = "HKCU:\Control Panel\Keyboard"
$SnippingTool = "PrintScreenKeyForSnippingEnabled"

# ---- What the administrator does ------------------------------------------------------------------------------------

$Examples = node "$Repository\tools\policies\generate.mjs" --examples | ConvertFrom-Json
function Get-Uri([string]$name) { ($Examples | Where-Object name -eq $name).uri }

function Set-Intune([string]$name, [string]$data = "<enabled/>") {
    $answer = Send-Mdm "Replace" (Get-Uri $name) $data
    Assert ($answer -eq 200) "Windows accepts $name ($answer)"
}
function Clear-Intune([string]$name) {
    $answer = Send-Mdm "Delete" (Get-Uri $name)
    Assert ($answer -eq 200) "Windows takes $name away ($answer)"
}

# ---- What a person sees ---------------------------------------------------------------------------------------------

# Every text of the window that is open, as a screen reader finds it. Nothing if it changes meanwhile.
function Read-Window {
    $p = Get-Process AtlasScreenShot -ErrorAction SilentlyContinue | Where-Object MainWindowTitle | Select-Object -First 1
    if (-not $p) { return }
    $all = [System.Windows.Automation.Condition]::TrueCondition
    try { [System.Windows.Automation.AutomationElement]::FromHandle($p.MainWindowHandle).FindAll("Descendants", $all) | ForEach-Object { $_.Current.Name } }
    catch [System.Windows.Automation.ElementNotAvailableException], [System.Management.Automation.MethodInvocationException] { }
}
$Preferences = @{ "en-US" = "Preferences"; "es-ES" = "Preferencias"; "pt-BR" = "Preferências" }
function Assert-Language([string]$language, [string]$why) {
    $ok = Wait-For { (Read-Window) -ccontains $Preferences[$language] }
    Assert $ok "the window that is open speaks ${language}: $why"
}
function Set-MyLanguage([string]$language) {
    (Start-Process $Exe -ArgumentList "--language", $language -Wait -PassThru).ExitCode
}
function Get-SnippingTool { (Get-ItemProperty $Keyboard).$SnippingTool }

# Who has the keyboard now, and who still has it after two seconds.
function Assert-Front([string]$pattern, [string]$fact, [int]$seconds = 6) {
    Assert (Wait-For { [Desk]::Front() -match $pattern } $seconds) "$fact ($([Desk]::Front()))"
}
function Assert-Stays([string]$pattern, [string]$fact) {
    Start-Sleep -Seconds 2
    Assert ([Desk]::Front() -match $pattern) "$fact ($([Desk]::Front()))"
}
$OfCapture = "^$([regex]::Escape($Capture))$"

function Close-Capture {
    [Desk]::Press($Escape)
    Assert (Wait-For { [Desk]::Windows() -notcontains $Capture }) "Esc closes the capture"
}

# The computers of GitHub with Windows 11 open windows by themselves: every minute and a half a terminal that offers WSL,
# because their agent looks for it, and the first questions of Windows. With one of them in front, what follows says
# nothing about Atlas. It is closed, and that part begins again. In the other ones the agent itself lives in a terminal.
$Intruder = "^(WWAHost:|WindowsTerminal:.*\\wsl\.exe$)"
function Stop-Intruder {
    Get-Process WWAHost, WindowsTerminal -ErrorAction SilentlyContinue |
        Where-Object { "$($_.Name):$($_.MainWindowTitle)" -match $Intruder } | Stop-Process -Force
}
function Invoke-Undisturbed([scriptblock]$part) {
    foreach ($i in 1..3) {
        [Desk]::Forget()
        try { return & $part }
        catch {
            $who = [Desk]::Seen() -match $Intruder
            if (-not $who -or $i -eq 3) { throw }
            Write-Host "  --  $who came to the front by itself, and this part begins again. $_"
            Stop-Intruder
            foreach ($k in 1..8) {
                Start-Sleep -Seconds 1
                if ([Desk]::Windows() -contains $Capture -or [Desk]::Front() -match $OfMenu) { [Desk]::Press($Escape) }
            }
        }
    }
}

# The keys open the capture of Atlas, and only that one, even for somebody who goes on typing: Windows prefers to leave
# the keyboard with whoever had the last key.
function Assert-Capture([byte[]]$keys, [string]$fact) {
    [Desk]::Press($keys)
    foreach ($i in 1..40) { [Desk]::Press($F15); Start-Sleep -Milliseconds 50 }
    Assert (Wait-For { [Desk]::Windows() -contains $Capture }) $fact
    Assert (Wait-For {
        foreach ($i in 1..5) { [Desk]::Press($F15); Start-Sleep -Milliseconds 50 }
        [Desk]::Front() -eq $Capture
    } 3) "the capture has the keyboard while somebody types ($([Desk]::Front()))"
    Assert (-not ([Desk]::Windows() -match "^(SnippingTool|ScreenClippingHost):")) "the tool of Windows stays closed"
    Close-Capture
}

# The menus of Windows stay over every window, and Windows does not let anybody take the keyboard from them.
$OfMenu = ":(Windows\.UI\.Core\.CoreWindow|ControlCenterWindow|XamlExplorerHostIslandWindow)$"
function Open-Menu([byte[]]$keys, [string]$name) {
    [Desk]::Press($keys)
    Assert-Front $OfMenu "$name is open" 20
    Start-Sleep -Seconds 1
}

function Open-Capture {
    [Desk]::Press($PrintScreen)
    Assert-Front $OfCapture "a capture is open"
    Start-Sleep -Milliseconds 1500
}

# What appears by itself in the middle of a capture does not take the keyboard from it.
function Assert-CaptureKeepsKeyboard {
    Open-Capture
    $late = [System.Windows.Forms.Form]::new()
    try {
        $late.Show()
        Assert ([Desk]::Take($late.Handle)) "a program that takes long to open comes to the front"
        Assert-Front $OfCapture "the capture has the keyboard again"
        Close-Capture
    }
    finally { $late.Dispose() }
}

# What the person opens over a capture stays there for as long as they want.
function Assert-CaptureWaits {
    Open-Capture
    Open-Menu $Start "over the capture, the Start menu"
    Assert-Stays $OfMenu "it stays open"
    [Desk]::Press($Notifications)
    Assert-Front "^ShellExperienceHost:" "the list of notifications opens after it" 20
    Assert-Stays "^ShellExperienceHost:" "and stays open too"
    # Start is still open below it, with or without Atlas: each Esc closes one of them.
    foreach ($i in 1..2) { if ([Desk]::Front() -match $OfMenu) { [Desk]::Press($Escape); Start-Sleep -Seconds 2 } }
    Assert-Front $OfCapture "when they are closed the capture has the keyboard again"
    Open-Menu $Start "the Start menu, once more,"
    [Desk]::Press($PrintScreen)
    Assert-Front $OfCapture "Print Screen takes it away"
    # Until half a second after that key, what comes to the front is part of the menu that is leaving.
    Start-Sleep -Milliseconds 1500

    # What nobody asked for, Windows opens below every window of the program in use. This one goes up there by itself, and
    # on a slow computer the capture may have the keyboard again before that.
    $over = [System.Windows.Forms.Form]::new()
    try {
        $over.Show()
        [void][Desk]::Take($over.Handle)
        $over.TopMost = $true
        Assert ([Desk]::Take($over.Handle)) "a program that stays on top of everything comes to the front"
        Assert-Stays "^pwsh:" "it can be used"
    }
    finally { $over.Dispose() }
    Assert-Front $OfCapture "when it is closed the capture has the keyboard again"

    # The whole screen, and the window that asks where to save it. The first time, Windows can take ten seconds to open it
    # on a computer that emulates another processor. Somebody who gives up meanwhile must not end the program.
    [Desk]::Press($Enter)
    Start-Sleep -Milliseconds 700
    [Desk]::Forget()
    [Desk]::Press($SaveAs)
    Start-Sleep -Milliseconds 100
    [Desk]::Press($Escape)
    Assert (Wait-For { [Desk]::Seen() -match "^AtlasScreenShot:#32770:" } 40) "the window that saves the picture opens"
    Start-Sleep -Seconds 1
    Assert ([Desk]::Windows() -contains $Capture) "Esc while it was opening did not take the capture away"
    if ([Desk]::Front() -match $OfCapture) { [Desk]::Press($SaveAs) }
    Assert-Front "^AtlasScreenShot:#32770$" "the window that saves the picture is in front" 40
    Assert-Stays "^AtlasScreenShot:#32770$" "it can be used"
    [Desk]::Press($Escape)
    Assert-Front $OfCapture "without saving, the capture has the keyboard again"
    Close-Capture
}

function Get-Guardian { (Get-Task "Guardian").Triggers.Repetition.Interval -contains "PT1M" }

# ---- Somebody of the company, without administrator rights ------------------------------------------------------------

$Person = $null
function New-Person {
    $password = "Aa1!" + [guid]::NewGuid().ToString("N").Substring(0, 10)
    net user atlasperson $password /add | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "the test user could not be created" }
    $script:Person = [pscredential]::new("$env:COMPUTERNAME\atlasperson", (ConvertTo-SecureString $password -AsPlainText -Force))
}
function Remove-Person { if ($script:Person) { net user atlasperson /delete | Out-Null } }
function Start-AsPerson([string]$file, [string[]]$arguments, [switch]$Wait) {
    Start-Process $file -ArgumentList $arguments -Credential $Person -LoadUserProfile -WorkingDirectory $env:WINDIR -WindowStyle Hidden -PassThru -Wait:$Wait
}

function Open-AsPerson {
    $p = Start-AsPerson $Exe "--background"
    Start-Sleep -Seconds 4
    Assert (-not $p.HasExited) "the program opens for somebody without administrator rights"
    $p
}
# What that person can do about it: ask it to close, and end it as the Task Manager does. True when it is gone.
function Test-Quit($p) {
    [void](Start-AsPerson $Exe "--quit" -Wait)
    Start-Sleep -Seconds 2
    $p.HasExited
}
function Test-End($p) {
    [void](Start-AsPerson "$env:WINDIR\System32\taskkill.exe" "/f", "/pid", "$($p.Id)" -Wait)
    Start-Sleep -Seconds 1
    $p.HasExited
}

try {
    Invoke-Msi "install" @("/i", "`"$((Resolve-Path "$Release\Atlas-ScreenShot-$Version-x64.msi").Path)`"")

    Write-Host "The engine of Intune writes what the reference says"
    Connect-Mdm
    $admx = Get-Content "$Repository\packaging\admx\AtlasScreenShot.admx" -Raw
    $answer = Send-Mdm "Replace" "./Device/Vendor/MSFT/Policy/ConfigOperations/ADMXInstall/AtlasScreenShot/Policy/AtlasScreenShotAdmx" $admx
    Assert ($answer -eq 200) "Windows accepts the template ($answer)"
    $wrong = foreach ($e in $Examples) {
        $answer = Send-Mdm "Replace" $e.uri $e.data
        if ($answer -ne 200) { "$($e.name): $answer" }
        foreach ($v in $e.registry) {
            $place = Get-Item "HKLM:\$($v.key)" -ErrorAction SilentlyContinue
            $found = "$($place.GetValue($v.name)) $($place.GetValueKind($v.name))"
            $expected = "$($v.data) $($v.type -eq 'REG_DWORD' ? 'DWord' : 'String')"
            if ($found -cne $expected) { "$($e.name): $($v.name) is $found instead of $expected" }
        }
    }
    Assert (-not $wrong) "each of the $($Examples.Count) examples writes its values ($($wrong -join '; '))"
    $s = Get-Status
    # One of the values is the rule about the others, which is not counted.
    $required, $suggested = ((Get-Item $Policies).ValueCount - 1), (Get-Item "$Policies\Recommended").ValueCount
    Assert ("$($s.activePolicyCount) $($s.recommendedPolicyCount)" -eq "$required 0") "what is required is worth more than its default ($required, $suggested; $($s.activePolicyCount) $($s.recommendedPolicyCount))"
    Assert (-not $s.unknownPolicies) "it understands every name ($($s.unknownPolicies))"
    foreach ($e in $Examples | Where-Object name -notlike "*_Recommended") { Clear-Intune $e.name 6>$null }
    $s = Get-Status
    Assert ("$($s.activePolicyCount) $($s.recommendedPolicyCount)" -eq "$suggested $suggested") "alone, every default counts ($($s.activePolicyCount) $($s.recommendedPolicyCount))"
    foreach ($e in $Examples | Where-Object name -like "*_Recommended") { Clear-Intune $e.name 6>$null }
    $left = Get-ChildItem $Policies -ErrorAction SilentlyContinue | ForEach-Object { $_.GetValueNames() }
    $left += (Get-Item $Policies -ErrorAction SilentlyContinue)?.GetValueNames()
    Assert (-not $left) "nothing stays behind when they are taken away ($left)"

    # What may stay empty has to be there all the same.
    Set-Intune "Pol_CompanyBranding" '<enabled/><data id="El_CompanyName" value="Contoso"/><data id="El_CustomAppSubtitle" value=""/><data id="El_CustomLogoPath" value=""/>'
    Assert ((Get-Status).companyName -eq "Contoso") "an optional field can be empty"
    Clear-Intune "Pol_CompanyBranding"

    Write-Host "The company decides the language"
    [void](Open-Program)
    Start-Process $Exe
    Assert-Window
    Assert-Language "en-US" "it is the one of Windows"
    Set-Intune "Pol_AppLanguage_Recommended" '<enabled/><data id="El_AppLanguage" value="pt-BR"/>'
    Assert-Language "pt-BR" "it is the default of the company"
    Assert ((Set-MyLanguage "en-US") -eq 0) "a default can be changed"
    Assert-Language "en-US" "it is what the person chose"
    Set-Intune "Pol_AppLanguage" '<enabled/><data id="El_AppLanguage" value="es-ES"/>'
    Assert-Language "es-ES" "the company requires it"
    Assert ((Set-MyLanguage "pt-BR") -eq 1) "nobody changes what the company requires"
    Assert-Language "es-ES" "and it stays"
    Clear-Intune "Pol_AppLanguage"
    Assert-Language "en-US" "the choice of the person was waiting"
    Clear-Intune "Pol_AppLanguage_Recommended"
    # For one person instead of the whole computer. The template is the same.
    $mine = (Get-Uri "Pol_AppLanguage") -replace "^\./Device", "./User"
    Assert ((Send-Mdm "Replace" $mine '<enabled/><data id="El_AppLanguage" value="pt-BR"/>') -eq 200) "Windows accepts a policy of this person"
    Assert-Language "pt-BR" "the company requires it of this person"
    Assert ((Send-Mdm "Delete" $mine) -eq 200) "Windows takes it away"
    Assert-Language "en-US" "without it, the person chooses again"

    Write-Host "Group Policy does the same"
    Set-GroupPolicy @{ AppLanguage = "es-ES" } @{ AppLanguage = "pt-BR"; AppThemeMode = "Dark" }
    Assert-Language "es-ES" "the computer is worth more than the person"
    Assert ((Get-Status).themeMode -eq "Dark") "and the policy of the person is worth more than nothing"
    Set-GroupPolicy @{} @{ AppLanguage = "pt-BR" }
    Assert-Language "pt-BR" "it is the policy of the person"
    Set-GroupPolicy
    Assert-Language "en-US" "without policies, the person chooses again"

    Write-Host "Print Screen belongs to Atlas"
    Stop-Intruder
    [Desk]::Watch()
    Set-ItemProperty $Keyboard -Name $SnippingTool -Value 1 -Type DWord
    Set-Intune "Pol_ForcePrintScreenKey"
    Assert (Wait-For { (Get-SnippingTool) -eq 0 }) "Windows does not open its own tool with the key"
    Invoke-Undisturbed { Assert-Capture $PrintScreen "Print Screen opens Atlas: the company requires it" }
    Set-ItemProperty $Keyboard -Name $SnippingTool -Value 1 -Type DWord
    Assert (Wait-For { (Get-SnippingTool) -eq 0 }) "somebody turned that option of Windows on, and it is off again"
    Invoke-Undisturbed { Assert-Capture $PrintScreen "Print Screen still opens Atlas" }
    Invoke-Undisturbed { Assert-CaptureKeepsKeyboard }
    Invoke-Undisturbed { Assert-CaptureWaits }
    Invoke-Undisturbed { Open-Menu $Start "the Start menu"; Assert-Capture $PrintScreen "Print Screen opens Atlas over it" }
    Invoke-Undisturbed { Open-Menu $Search "the search"; Assert-Capture $PrintScreen "and over this one" }
    Invoke-Undisturbed { Open-Menu $Notifications "the list of notifications"; Assert-Capture $PrintScreen "and over this one too" }
    Set-Intune "Pol_InterceptWinShiftS"
    Start-Sleep -Seconds 2
    Invoke-Undisturbed { Assert-Capture $WinShiftS "Win + Shift + S opens Atlas too" }
    Clear-Intune "Pol_InterceptWinShiftS"
    Clear-Intune "Pol_ForcePrintScreenKey"

    Write-Host "Nobody closes it"
    New-Person
    Close-Program
    Assert (Test-Quit (Open-AsPerson)) "without the policy, a person can close the program"
    Assert (Test-End (Open-AsPerson)) "and can end it too"
    $program = Open-Program
    Set-Intune "Pol_ProtectionProfile" '<enabled/><data id="El_ProtectionProfile" value="2"/>'
    Assert (Wait-For { Get-Guardian } 60) "the system looks after the program every minute, although the policy came after the setup"
    $theirs = Open-AsPerson
    Assert (-not (Test-Quit $theirs)) "a person without administrator rights cannot close it"
    Assert (-not (Test-End $theirs)) "and cannot end it either"
    # Without the command, the way that the setup does it.
    $before = @(Get-Logs | Select-String -Pattern $Refusal).Count
    [void][System.Threading.EventWaitHandle]::OpenExisting("Local\AtlasScreenShot_GracefulQuit").Set()
    Assert (Wait-For { @(Get-Logs | Select-String -Pattern $Refusal).Count -gt $before }) "asked by another program, it writes that it stays open"
    Assert (Get-Process -Id $program -ErrorAction SilentlyContinue) "and it does"
    # The program and its companion at the same time, which only an administrator can do.
    Stop-Process -Name AtlasScreenShot -Force
    Assert (Wait-For { Get-Program $program } 90) "it is open again after an administrator ended everything"
    Clear-Intune "Pol_ProtectionProfile"
    Close-Program
    [void](Open-Program)
    Assert (Wait-For { -not (Get-Guardian) } 60) "without the policy, the system only opens it when somebody signs in"
    Close-Program
    Assert-Settled $Version
    Remove-Everything
}
catch { Show-Evidence; Write-Host "windows: $([Desk]::Windows() -join ' ')"; Write-Host "texts: $((Read-Window) -join ' | ')"; throw }
finally { Remove-Person }
Write-Host "The policies of ${Version}: ok"
