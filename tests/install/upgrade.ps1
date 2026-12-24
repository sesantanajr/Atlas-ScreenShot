<#
.SYNOPSIS
    A published version 1.x updates itself to the new release, with its own code, as it will on everybody's computer.
.PARAMETER How
    Task: the task of the system that 1.2.7 installs (silent). Command: "--update --silent" with administrator rights, for
    the versions without the task. Click: what these do when a person accepts the update and lets it change the computer.
    For 1.0.0, which did not update itself: Msi, the installer in silence, and Pages, with the mouse and the program open.
#>
param(
    [Parameter(Mandatory)][string]$From,
    # The MSI of that version, from the page of the releases.
    [Parameter(Mandatory)][string]$OldMsi,
    [Parameter(Mandatory)][string]$Release,
    [Parameter(Mandatory)][string]$Version,
    # The same version in a package that breaks at the end.
    [string]$Broken,
    [ValidateSet("Task", "Command", "Click", "Pages", "Msi")][string]$How = "Task"
)
. "$PSScriptRoot\common.ps1"
. "$PSScriptRoot\pages.ps1"

# 1.2.6 does not say that it was open, as 1.2.7 does. What brings it back there is that it starts with Windows.
$autoStart = [int]($How -in "Command", "Click", "Pages")
# The one of the computer. The person had chosen Spanish in the program, and what they choose in the pages is worth more.
$language = $How -eq "Pages" ? "en-US" : "es-ES"

# What the person had in their folder, written by the code of that version.
function Set-OldChoices {
    $folder = New-Item -ItemType Directory -Path (Join-Path $env:APPDATA "AtlasScreenShot") -Force
    Copy-Item "$Repository\crates\core\tests\settings-$From.json" (Join-Path $folder "settings.json") -Force
}

function Use-Pages([string]$msi) {
    $wizard = Start-Wizard $msi "update"
    # The first button is the language that the computer had, and Enter is enough to choose it.
    [void](Wait-Page "English")
    [SetupPages]::Enter()
    $page = Wait-Page "Update"
    foreach ($o in "[x] Open when Windows starts", "[x] Desktop shortcut") { Assert ($page -contains $o) "the options are the ones of before: $o" }
    Push-Button "Update"
    # With any other page, such as the one of the files in use, this one does not come.
    Assert ((Wait-Page "Finish" -Seconds 60) -contains "[x] Show the Atlas window") "its window is going to open"
    Push-Button "Finish"
    Assert-Closed $wizard
}

function Update-ByItself([int]$expected = 0) {
    $msi = Join-Path $script:Served "Atlas-ScreenShot-$Version-x64.msi"
    $byHand = "/i", "`"$msi`"", "/norestart", "/l*v", "`"$(Join-Path $Logs "update.log")`""
    $since = Get-Date
    switch ($How) {
        "Task" { Start-ScheduledTask -TaskPath $Tasks -TaskName "AtlasScreenShot-Updater" }
        "Command" { Start-Process $Exe -ArgumentList "--update", "--silent" }
        "Click" { Start-Process msiexec.exe -ArgumentList ($byHand + "/passive") }
        "Pages" { Use-Pages $msi }
        "Msi" { Start-Process msiexec.exe -ArgumentList ($byHand + "/qn") }
    }
    Write-Host (Wait-Setup $since $expected)
}

try {
    Invoke-Msi "install-$From" @("/i", "`"$((Resolve-Path $OldMsi).Path)`"", "AUTOSTART=$autoStart", "DEFAULTLANG=$language", "THEME=Dark", "JPEGQUALITY=80", 'COMPANYNAME="CI Corp"')
    Assert ((Get-Installed).DisplayVersion -eq $From) "$From is installed"

    if ($Broken) {
        $script:Served = (Resolve-Path $Broken).Path
        Start-Releases $Broken $Version
        Update-ByItself 1603
        # 1.x used to leave the computer without the program when this happened.
        Assert-Installed $From
    }

    $script:Served = (Resolve-Path $Release).Path
    Start-Releases $Release $Version
    $program = 0
    if ($How -eq "Task") {
        # It is open, and has just asked the task for the update. Whoever is signed in here is always an administrator,
        # and then 1.2.7 would not use the task: so the test asks in its place, with the same mark.
        $program = Open-Program ('{"EnableAutoUpdate":false,"AutoUpdateMode":"ManualOnly","Language":"en-US",' +
            '"ThemeMode":"Light","AccentColor":"#10B981","DefaultCaptureMode":"Circular"}')
        $mark = "HKCU:\Software\AtlasScreenShot"
        if (-not (Test-Path $mark)) { New-Item $mark -Force | Out-Null }
        Set-ItemProperty $mark -Name "RelaunchAfterSetupUtcTicks" -Value "$((Get-Date).ToUniversalTime().Ticks)"
    }
    else {
        if ($How -ne "Msi") { $program = Open-Program '{"EnableAutoUpdate":false,"AutoUpdateMode":"ManualOnly"}' }
        Set-OldChoices
    }
    # An inventory of the company is reading the program. In 1.x it has to be closed: the old program does not open without
    # the other files of its folder, and nobody would have any until Windows starts again. Windows only closes what is in the
    # same session as whoever called the installer.
    $others = if ($How -in "Task", "Msi") { Open-OthersWindow -share "Read" -asSystem:($How -eq "Task") }
    Update-ByItself
    Assert-Settled $Version
    foreach ($p in $others) { Assert $p.WaitForExit(10000) "$($p.Name), in the window of who was reading the program, was closed" }
    if ($How -eq "Pages") { Assert-Window } elseif ($program) { Assert-Reopened $program $Version }
    if ($How -eq "Task") {
        $s = Get-Updater
        Assert ($s.State -eq "installed" -and $s.Version -eq $Version) "the result was written ($($s.State) $($s.Version))"
    }
    if ($How -in "Task", "Pages") { Assert-Choices "en-US Light #10B981 Circular" }
    else {
        if ($How -ne "Msi") {
            # It cannot read the file that it writes, and puts the defaults there each time it opens. The installer opens
            # it to ask it to close. docs/MIGRACAO-1X-PARA-2X.md says so.
            $found = Get-Choices
            Assert ($found -like "es-ES Dark * Region") "the old version put the defaults back while it was leaving ($found)"
            Close-Program
        }
        if ($How -ne "Msi") { Set-OldChoices }
        Assert-Choices "es-ES Light #10B981 Circular"
        Remove-Item (Join-Path $env:APPDATA "AtlasScreenShot") -Recurse -Force
    }
    $d = Get-ItemProperty "$Key\Defaults"
    $values = "$($d.AutoStart) $($d.DefaultLanguage) $($d.ThemeMode)"
    Assert ($values -eq "$autoStart $language Dark") "the options were kept ($values)"
    $run = Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run"
    Assert ([bool]$run.PSObject.Properties["AtlasScreenShot"] -eq [bool]$autoStart) "AUTOSTART=$autoStart was kept"
    # The first versions did not have these.
    if ([version]$From -ge [version]"1.2.6") {
        Assert ("$($d.JpegQuality) $($d.CompanyName)" -eq "80 CI Corp") "the newer options were kept"
    }
    Remove-Everything
}
catch { Show-Evidence; Show-Pages; throw }
finally { Stop-Releases }
Write-Host "From $From to ${Version}: ok"
