<#
.SYNOPSIS
    Installs the package with the scripts of Intune, checks what it left on the computer, and removes it.
#>
param([Parameter(Mandatory)][string]$Release, [Parameter(Mandatory)][string]$Version)
. "$PSScriptRoot\common.ps1"

# Starts the updater the way the program does for somebody without administrator rights.
function Start-UpdaterAsStandardUser {
    $user = "atlasci"
    # With more than 14 characters, net user stops to ask whether that is really what one wants.
    $password = "Aa1!" + [guid]::NewGuid().ToString("N").Substring(0, 10)
    $name = { param($sid) (New-Object System.Security.Principal.SecurityIdentifier($sid)).Translate([System.Security.Principal.NTAccount]).Value.Split("\")[-1] }
    net user $user $password /add | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "the test user could not be created" }
    try {
        # Whoever is in Performance Log Users may run tasks without being signed in.
        net localgroup (& $name "S-1-5-32-559") $user /add | Out-Null
        Assert ((net localgroup (& $name "S-1-5-32-544")) -notcontains $user) "$user is not an administrator"
        $action = New-ScheduledTaskAction -Execute "$env:WINDIR\System32\schtasks.exe" -Argument "/run /tn ${Tasks}AtlasScreenShot-Updater"
        Register-ScheduledTask -TaskName "AtlasCiStart" -Action $action -User "$env:COMPUTERNAME\$user" -Password $password -RunLevel Limited | Out-Null
        Start-ScheduledTask -TaskName "AtlasCiStart"
        $end = (Get-Date).AddMinutes(2)
        do {
            Start-Sleep -Seconds 1
            $result = (Get-ScheduledTaskInfo -TaskName "AtlasCiStart").LastTaskResult
        } while ($result -in 267009, 267011 -and (Get-Date) -lt $end)
        Assert ($result -eq 0) "somebody without administrator rights can start the updater (result $result)"
    }
    finally {
        Unregister-ScheduledTask -TaskName "AtlasCiStart" -Confirm:$false -ErrorAction SilentlyContinue
        net user $user /delete | Out-Null
    }
}

try {
    Invoke-Intune "Install-AtlasScreenShot" "-MsiPath", (Resolve-Path "$Release\Atlas-ScreenShot-$Version-x64.msi").Path, "-Language", "pt-BR",
        "-Theme", "Dark", "-Accent", "#3B82F6", "-PreventExit", "1", "-CompanyName", 'CI "Corp"', "-LogPath", (Join-Path $Logs "install.log")
    Assert ($LASTEXITCODE -eq 0) "the script of Intune installs it"
    Assert-Settled $Version
    foreach ($bits in 64, 32) {
        Invoke-Intune "Detect-AtlasScreenShot" "-MinVersion", $Version $bits
        Assert ($LASTEXITCODE -eq 0) "Intune detects it, in $bits bits"
        Invoke-Intune "Detect-AtlasScreenShotHealth" "-MinVersion", $Version $bits
        Assert ($LASTEXITCODE -eq 0) "the health check is satisfied, in $bits bits"
    }
    Invoke-Intune "Detect-AtlasScreenShot" "-MinVersion", "99.0.0" 64
    Assert ($LASTEXITCODE -eq 1) "an older version than the wanted one is not detected"

    $d = Get-ItemProperty "$Key\Defaults"
    $values = "$($d.DefaultLanguage) $($d.ThemeMode) $($d.AccentColor) $($d.PreventUserExit) $($d.CompanyName) $($d.JpegQuality)"
    Assert ($values -eq 'pt-BR Dark 3B82F6 1 CI "Corp" 94') "the options were written ($values)"
    $run = (Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run").AtlasScreenShot
    Assert ($run -eq "`"$Exe`" --background --at-logon") "it starts with Windows ($run)"

    # Anybody may ask for a repair, which runs as the system. It fixes the files, and that is all. Once in sixty times,
    # something of Windows was still reading the program that had just been installed.
    $elsewhere = Join-Path $Work "elsewhere"
    Set-Content (Join-Path (Split-Path $Exe) "LICENSE") "changed"
    Invoke-Msi "repair" @("/i", "`"$((Resolve-Path "$Release\Atlas-ScreenShot-$Version-x64.msi").Path)`"", "REINSTALL=ALL", "REINSTALLMODE=amus",
        "THEME=Light", "PREVENTEXIT=0", "INSTALLFOLDER=`"$elsewhere`"", "AtlasFolder=`"$elsewhere`"") -good 0, 3010
    Assert-Settled $Version
    Assert (-not (Test-Path $elsewhere)) "a repair cannot take the program to another folder"
    Assert ((Get-Content (Join-Path (Split-Path $Exe) "LICENSE") -Raw) -match "MIT") "a repair brings the files back"
    $d = Get-ItemProperty "$Key\Defaults"
    Assert ("$($d.ThemeMode) $($d.PreventUserExit)" -eq "Dark 1") "a repair does not change the options"

    # The newest version is the one that is installed.
    Start-Releases $Release $Version
    Start-UpdaterAsStandardUser
    $end = (Get-Date).AddMinutes(3)
    do { Start-Sleep -Seconds 1; $s = Get-Updater } while ((-not $s -or $s.State -in "checking", "") -and (Get-Date) -lt $end)
    Assert ($s.State -eq "up-to-date") "the updater says that there is nothing to do ($($s.State) $($s.Message))"
    foreach ($bits in 64, 32) {
        Invoke-Intune "Remediate-AtlasScreenShot" "-TimeoutMinutes", "1" $bits
        Assert ($LASTEXITCODE -eq 0) "the remediation of Intune agrees, in $bits bits"
    }

    # Whoever deletes a task gets it back.
    Invoke-Intune "Register-AtlasGuardianScheduledTask" "-Unregister"
    Assert (-not (Get-Task "Guardian")) "the task can be deleted"
    Invoke-Intune "Register-AtlasGuardianScheduledTask"
    Assert-Settled $Version

    Remove-Everything
}
catch { Show-Evidence; throw }
finally { Stop-Releases }
Write-Host "Installation of ${Version}: ok"
