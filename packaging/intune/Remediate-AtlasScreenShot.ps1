<#
.SYNOPSIS
    Microsoft Intune Proactive Remediation - Remediation Script for Atlas ScreenShot.

.DESCRIPTION
    Default behaviour (recommended): repairs the installation WITHOUT downloading anything.
      - installs nothing from the internet;
      - restarts the Guardian scheduled task so the tray agent comes back for the signed-in user;
      - if the installed version is below -MinVersion, reports it so the administrator publishes the new MSI as a
        new Win32 app version in Intune (supersedence keeps rings, pilots and detection rules consistent).

    Updating from the internet as SYSTEM bypasses Intune rings and changes the MSI ProductCode behind Intune's back
    (the app is then reported as "not detected" and Intune tries to reinstall the old version). That path is only
    available as an explicit opt-in with -AllowInternetUpdate, and its result is verified by re-reading the
    installed version instead of trusting the exit code of a process that the MSI upgrade itself terminates.

.PARAMETER MinVersion
    Minimum compliant version (keep in sync with Detect-AtlasScreenShotHealth.ps1).

.PARAMETER AllowInternetUpdate
    Opt-in: run the built-in updater (SHA-256 + Authenticode publisher verified) as SYSTEM.
#>
[CmdletBinding()]
param(
    [version]$MinVersion = [version]"1.2.3",
    [switch]$AllowInternetUpdate
)

$ErrorActionPreference = "Stop"
$exe = Join-Path $env:ProgramFiles "Atlas ScreenShot\AtlasScreenShot.exe"

function Get-AtlasInstalledVersion {
    param([string]$Path)
    $tmpOut = [System.IO.Path]::GetTempFileName()
    try {
        $p = Start-Process -FilePath $Path -ArgumentList "--status" -Wait -PassThru -WindowStyle Hidden -RedirectStandardOutput $tmpOut
        if ($p.ExitCode -ne 0) { return $null }
        $status = Get-Content -Path $tmpOut -Raw | ConvertFrom-Json
        if (-not $status -or [string]::IsNullOrWhiteSpace($status.version)) { return $null }
        return [version]$status.version
    }
    catch { return $null }
    finally { Remove-Item -Path $tmpOut -Force -ErrorAction SilentlyContinue }
}

function Start-AtlasGuardianTask {
    try {
        $task = Get-ScheduledTask -TaskPath "\AtlasScreenShot\" -TaskName "AtlasScreenShot-Guardian" -ErrorAction SilentlyContinue
        if ($task) {
            Start-ScheduledTask -TaskPath "\AtlasScreenShot\" -TaskName "AtlasScreenShot-Guardian" -ErrorAction SilentlyContinue
            return $true
        }
    }
    catch { }
    return $false
}

if (-not (Test-Path $exe)) {
    Write-Output "Atlas ScreenShot is not installed in Program Files. Deploy the MSI as a Win32/LOB app via Intune."
    exit 1
}

$before = Get-AtlasInstalledVersion -Path $exe
if (-not $before) {
    Write-Output "Atlas ScreenShot --status did not answer; reinstall the Win32 app from Intune."
    exit 1
}

if ($before -ge $MinVersion) {
    $started = Start-AtlasGuardianTask
    Write-Output "Atlas ScreenShot $before is compliant. Guardian task restarted: $started."
    exit 0
}

if (-not $AllowInternetUpdate) {
    Write-Output "Atlas ScreenShot $before is below $MinVersion. Publish the new MSI as a new Win32 app version in Intune (supersedence); internet self-update from SYSTEM is disabled by default."
    exit 1
}

# Opt-in path. The MSI upgrade terminates AtlasScreenShot.exe (including this --update process), so its exit code
# is not meaningful: the result is decided by the version that is installed afterwards.
$p = Start-Process -FilePath $exe -ArgumentList "--update", "--silent" -Wait -PassThru -WindowStyle Hidden
Start-Sleep -Seconds 5
$after = Get-AtlasInstalledVersion -Path $exe

if ($after -and $after -ge $MinVersion) {
    $null = Start-AtlasGuardianTask
    Write-Output "Atlas ScreenShot updated from $before to $after."
    exit 0
}

$logDir = Join-Path $env:ProgramData "AtlasScreenShot\Logs"
Write-Output "Atlas ScreenShot update did not reach $MinVersion (still $after, updater exit $($p.ExitCode)). See msiexec logs in $logDir."
exit 1
