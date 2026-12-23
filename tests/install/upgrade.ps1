<#
.SYNOPSIS
    A published version 1.x updates itself to the new release, with its own code, as it will on everybody's computer.
.PARAMETER How
    Task: the task of the system that 1.2.7 installs (silent). Command: "--update --silent" with administrator rights, for
    the versions without the task. Msi: the installer by hand, for 1.0.0, which did not update itself.
#>
param(
    [Parameter(Mandatory)][string]$From,
    # The MSI of that version, from the page of the releases.
    [Parameter(Mandatory)][string]$OldMsi,
    [Parameter(Mandatory)][string]$Release,
    [Parameter(Mandatory)][string]$Version,
    # The same version in a package that breaks at the end.
    [string]$Broken,
    [ValidateSet("Task", "Command", "Msi")][string]$How = "Task"
)
. "$PSScriptRoot\common.ps1"

# What the person had in their folder, written by the code of that version.
function Set-OldChoices {
    $folder = New-Item -ItemType Directory -Path (Join-Path $env:APPDATA "AtlasScreenShot") -Force
    Copy-Item "$Repository\crates\core\tests\settings-$From.json" (Join-Path $folder "settings.json") -Force
}

function Update-ByItself {
    $since = Get-Date
    switch ($How) {
        "Task" { Start-ScheduledTask -TaskPath $Tasks -TaskName "AtlasScreenShot-Updater" }
        "Command" { Start-Process $Exe -ArgumentList "--update", "--silent" }
        "Msi" { Start-Process msiexec.exe -ArgumentList "/i", "`"$(Join-Path $script:Served "Atlas-ScreenShot-$Version-x64.msi")`"", "/qn", "/norestart" }
    }
    Write-Host (Wait-Setup $since)
}

try {
    Invoke-Msi "install-$From" @("/i", "`"$((Resolve-Path $OldMsi).Path)`"", "AUTOSTART=0", "DEFAULTLANG=es-ES", "THEME=Dark", "JPEGQUALITY=80", 'COMPANYNAME="CI Corp"')
    Assert ((Get-Installed).DisplayVersion -eq $From) "$From is installed"

    if ($Broken) {
        $script:Served = (Resolve-Path $Broken).Path
        Start-Releases $Broken $Version
        Update-ByItself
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
    if ($How -eq "Msi") { Set-OldChoices }
    Update-ByItself
    Assert-Settled $Version
    Assert-Reopened $program $Version
    if ($How -eq "Task") {
        $s = Get-Updater
        Assert ($s.State -eq "installed" -and $s.Version -eq $Version) "the result was written ($($s.State) $($s.Version))"
    }
    if ($program) { Assert-Choices "en-US Light #10B981 Circular" }
    else {
        # 1.2.6 cannot read its own file, and puts the defaults in it each time it opens, "--update" included: so what the
        # new version reads comes from a file placed afterwards.
        if ($How -ne "Msi") { Set-OldChoices }
        Assert-Choices "es-ES Light #10B981 Circular"
        Remove-Item (Join-Path $env:APPDATA "AtlasScreenShot") -Recurse -Force
    }
    $d = Get-ItemProperty "$Key\Defaults"
    $values = "$($d.AutoStart) $($d.DefaultLanguage) $($d.ThemeMode)"
    Assert ($values -eq "0 es-ES Dark") "the options were kept ($values)"
    $run = Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run"
    Assert (-not $run.PSObject.Properties["AtlasScreenShot"]) "AUTOSTART=0 was kept"
    # The first versions did not have these.
    if ([version]$From -ge [version]"1.2.6") {
        Assert ("$($d.JpegQuality) $($d.CompanyName)" -eq "80 CI Corp") "the newer options were kept"
    }
    Remove-Everything
}
catch { Show-Evidence; throw }
finally { Stop-Releases }
Write-Host "From $From to ${Version}: ok"
