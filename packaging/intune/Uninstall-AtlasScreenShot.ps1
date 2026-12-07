<#
.SYNOPSIS
    Silent Microsoft Intune uninstaller wrapper for Atlas ScreenShot (including AtlasGuardian & Scheduled Tasks).
#>
[CmdletBinding()]
param(
    [string]$LogPath = "$env:ProgramData\Microsoft\IntuneManagementExtension\Logs\AtlasScreenShot-Uninstall.log"
)

$ErrorActionPreference = "Stop"

try {
    New-Item -Path "HKLM:\Software\AtlasScreenShot" -Force | Out-Null
    Set-ItemProperty -Path "HKLM:\Software\AtlasScreenShot" -Name "MaintenanceMode" -Value 1 -Force
} catch { }

Unregister-ScheduledTask -TaskPath "\AtlasScreenShot\" -TaskName "AtlasScreenShot-Guardian" -Confirm:$false -ErrorAction SilentlyContinue
Unregister-ScheduledTask -TaskPath "\AtlasScreenShot\" -TaskName "AtlasScreenShot-UserGuardian" -Confirm:$false -ErrorAction SilentlyContinue

& taskkill.exe /F /IM AtlasGuardian.exe /IM AtlasScreenShot.exe /T 2>$null | Out-Null

$uninstallKeys = @(
    "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*",
    "HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*"
)
$app = Get-ItemProperty $uninstallKeys -ErrorAction SilentlyContinue |
    Where-Object { $_.DisplayName -eq "Atlas ScreenShot" } |
    Select-Object -First 1

if (-not $app) { exit 0 }

$productCode = $app.PSChildName
$logDir = Split-Path -Path $LogPath -Parent
if ($logDir -and -not (Test-Path $logDir)) { New-Item -ItemType Directory -Path $logDir -Force | Out-Null }

$proc = Start-Process -FilePath "msiexec.exe" -ArgumentList @("/x", $productCode, "/qn", "/norestart", "/l*v", "`"$LogPath`"") -Wait -PassThru
Remove-Item -Path "HKLM:\Software\AtlasScreenShot" -Recurse -Force -ErrorAction SilentlyContinue
exit $proc.ExitCode
