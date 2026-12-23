<#
.SYNOPSIS
    A version 2.x updates itself in silence, open beside the clock and without anybody asking, and survives a package that
    breaks halfway. Where nobody is signed in, somebody without administrator rights starts the updater.
#>
param(
    [Parameter(Mandatory)][string]$Release,
    [Parameter(Mandatory)][string]$Version,
    # Folders with the version that comes after it: one that works and one that breaks at the end.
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
    $program = Open-Program
    if (-not $program) { Start-UpdaterAsStandardUser }
    Write-Host (Wait-Setup $since)
    $end = (Get-Date).AddMinutes(3)
    do { Start-Sleep -Seconds 1; $s = Get-Updater } while ($s.State -ne "failed" -and (Get-Date) -lt $end)
    Assert ($s.State -eq "failed" -and $s.Version -eq $NextVersion) "the failure was written ($($s.State) $($s.Message))"
    Assert-Settled $Version
    Assert-Reopened $program $Version

    # A company that made the list again on its own server: the PowerShell of Windows writes it in UTF-16.
    $list = Join-Path (Resolve-Path $Next).Path "SHA256SUMS.txt"
    [System.IO.File]::WriteAllText($list, [System.IO.File]::ReadAllText($list), [System.Text.Encoding]::Unicode)
    Start-Releases $Next $NextVersion
    $since = Get-Date
    $program = Open-Program
    if (-not $program) { Start-UpdaterAsStandardUser }
    Write-Host (Wait-Setup $since)
    $end = (Get-Date).AddMinutes(3)
    do { Start-Sleep -Seconds 1; $s = Get-Updater } while ($s.State -ne "installed" -and (Get-Date) -lt $end)
    Assert ($s.State -eq "installed" -and $s.Version -eq $NextVersion) "the update was written ($($s.State) $($s.Message))"
    Assert-Settled $NextVersion
    Assert-Reopened $program $NextVersion
    $d = Get-ItemProperty "$Key\Defaults"
    Assert ("$($d.ThemeMode) $($d.ProtectionProfile)" -eq "Light 1") "the options were kept"
    Remove-Everything
}
catch { Show-Evidence; throw }
finally { Stop-Releases }
Write-Host "From $Version to $NextVersion in silence: ok"
