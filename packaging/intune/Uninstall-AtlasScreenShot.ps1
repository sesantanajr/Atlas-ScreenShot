<#
.SYNOPSIS
    Silent Microsoft Intune uninstaller wrapper for Atlas ScreenShot.
#>
[CmdletBinding()]
param(
    [string]$LogPath = "$env:ProgramData\Microsoft\IntuneManagementExtension\Logs\AtlasScreenShot-Uninstall.log"
)

$ErrorActionPreference = "Stop"
$exe = Join-Path $env:ProgramFiles "Atlas ScreenShot\AtlasScreenShot.exe"
if (Test-Path $exe) {
    Start-Process -FilePath $exe -ArgumentList "--quit" -Wait -WindowStyle Hidden -ErrorAction SilentlyContinue
}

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
exit $proc.ExitCode
