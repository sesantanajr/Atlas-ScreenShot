<#
.SYNOPSIS
    The new version updates itself in silence, started by somebody without administrator rights, and survives a package
    that breaks halfway.
#>
param(
    [Parameter(Mandatory)][string]$Release,
    [Parameter(Mandatory)][string]$Version,
    # Folders with the next version: one that works and one that breaks at the end.
    [Parameter(Mandatory)][string]$Next,
    [Parameter(Mandatory)][string]$Broken,
    [Parameter(Mandatory)][string]$NextVersion
)
. "$PSScriptRoot\common.ps1"

try {
    Invoke-Msi "install-$Version" @("/i", "`"$((Resolve-Path "$Release\Atlas-ScreenShot-$Version-x64.msi").Path)`"", "THEME=Light", "PROTECTIONPROFILE=1")
    Assert-Settled $Version

    Start-Releases $Broken $NextVersion
    $since = Get-Date
    Start-UpdaterAsStandardUser
    Write-Host (Wait-Setup $since)
    $end = (Get-Date).AddMinutes(3)
    do { Start-Sleep -Seconds 1; $s = Get-Updater } while ($s.State -ne "failed" -and (Get-Date) -lt $end)
    Assert ($s.State -eq "failed" -and $s.Version -eq $NextVersion) "the failure was written ($($s.State) $($s.Message))"
    Assert-Settled $Version

    Start-Releases $Next $NextVersion
    $since = Get-Date
    Start-UpdaterAsStandardUser
    Write-Host (Wait-Setup $since)
    $end = (Get-Date).AddMinutes(3)
    do { Start-Sleep -Seconds 1; $s = Get-Updater } while ($s.State -ne "installed" -and (Get-Date) -lt $end)
    Assert ($s.State -eq "installed" -and $s.Version -eq $NextVersion) "the update was written ($($s.State) $($s.Message))"
    Assert-Settled $NextVersion
    $d = Get-ItemProperty "$Key\Defaults"
    Assert ("$($d.ThemeMode) $($d.ProtectionProfile)" -eq "Light 1") "the options were kept"
    Remove-Everything
}
finally { Stop-Releases }
Write-Host "From $Version to $NextVersion in silence: ok"
