<#
.SYNOPSIS
    Installs the package with the scripts of Intune, checks what it left on the computer, and removes it.
#>
param([Parameter(Mandatory)][string]$Release, [Parameter(Mandatory)][string]$Version)
. "$PSScriptRoot\common.ps1"
$intune = Join-Path $Repository "packaging\intune"

try {
    & "$intune\Install-AtlasScreenShot.ps1" -MsiPath (Resolve-Path "$Release\Atlas-ScreenShot-$Version-x64.msi").Path -Language pt-BR `
        -Theme Dark -Accent "#3B82F6" -PreventExit 1 -CompanyName 'CI "Corp"' -LogPath (Join-Path $Logs "install.log")
    Assert ($LASTEXITCODE -eq 0) "the script of Intune installs it"
    Assert-Settled $Version
    & "$intune\Detect-AtlasScreenShot.ps1" -MinVersion $Version
    Assert ($LASTEXITCODE -eq 0) "Intune detects it"
    & "$intune\Detect-AtlasScreenShotHealth.ps1" -MinVersion $Version
    Assert ($LASTEXITCODE -eq 0) "the health check is satisfied"

    $d = Get-ItemProperty "$Key\Defaults"
    $values = "$($d.DefaultLanguage) $($d.ThemeMode) $($d.AccentColor) $($d.PreventUserExit) $($d.CompanyName) $($d.JpegQuality)"
    Assert ($values -eq 'pt-BR Dark 3B82F6 1 CI "Corp" 94') "the options were written ($values)"
    $run = (Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run").AtlasScreenShot
    Assert ($run -eq "`"$Exe`" --background --at-logon") "it starts with Windows ($run)"

    # Anybody may ask for a repair, which runs as the system. It fixes the files, and that is all.
    $elsewhere = Join-Path $Work "elsewhere"
    Set-Content (Join-Path (Split-Path $Exe) "LICENSE") "changed"
    Invoke-Msi "repair" @("/i", "`"$((Resolve-Path "$Release\Atlas-ScreenShot-$Version-x64.msi").Path)`"", "REINSTALL=ALL", "REINSTALLMODE=amus",
        "THEME=Light", "PREVENTEXIT=0", "INSTALLFOLDER=`"$elsewhere`"", "AtlasFolder=`"$elsewhere`"")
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
    & "$intune\Remediate-AtlasScreenShot.ps1" -TimeoutMinutes 3
    Assert ($LASTEXITCODE -eq 0) "the remediation of Intune agrees"

    # Whoever deletes a task gets it back.
    & "$intune\Register-AtlasGuardianScheduledTask.ps1" -Unregister
    Assert (-not (Get-Task "Guardian")) "the task can be deleted"
    & "$intune\Register-AtlasGuardianScheduledTask.ps1"
    Assert-Settled $Version

    Remove-Everything
}
catch { Show-Evidence; throw }
finally { Stop-Releases }
Write-Host "Installation of ${Version}: ok"
