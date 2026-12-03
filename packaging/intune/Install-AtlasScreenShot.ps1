<#
.SYNOPSIS
    Silent Microsoft Intune installer wrapper for Atlas ScreenShot MSI.
.EXAMPLE
    powershell.exe -ExecutionPolicy Bypass -File Install-AtlasScreenShot.ps1 -Language pt-BR -Theme Dark -Accent "#3B82F6" -AutoStart 1 -ReplacePrintScreen 1
#>
[CmdletBinding()]
param(
    [string]$MsiPath = "",
    [ValidateSet("Auto", "pt-BR", "es-ES", "en-US")]
    [string]$Language = "Auto",
    [ValidateSet("System", "Dark", "Light")]
    [string]$Theme = "System",
    [string]$Accent = "#3B82F6",
    [ValidateSet("Region", "Circular", "Window", "Monitor", "FullScreen", "Freeform")]
    [string]$CaptureMode = "Region",
    [ValidateRange(0, 30)]
    [int]$DelaySeconds = 0,
    [ValidateSet(0, 1)]
    [int]$AutoStart = 1,
    [ValidateSet(0, 1)]
    [int]$ReplacePrintScreen = 1,
    [string]$LogPath = "$env:ProgramData\Microsoft\IntuneManagementExtension\Logs\AtlasScreenShot-Install.log"
)

$ErrorActionPreference = "Stop"

if ([string]::IsNullOrWhiteSpace($MsiPath)) {
    $found = Get-ChildItem -Path $PSScriptRoot -Filter "Atlas-ScreenShot-*.msi" | Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if (-not $found) { throw "Atlas-ScreenShot-*.msi not found next to Install-AtlasScreenShot.ps1." }
    $MsiPath = $found.FullName
}

$logDir = Split-Path -Path $LogPath -Parent
if ($logDir -and -not (Test-Path $logDir)) { New-Item -ItemType Directory -Path $logDir -Force | Out-Null }

$cleanAccent = $Accent.Trim().TrimStart('#')
$argsList = @(
    "/i", "`"$MsiPath`"",
    "/qn",
    "/norestart",
    "/l*v", "`"$LogPath`"",
    "AUTOSTART=$AutoStart",
    "REPLACEPRINTSCREEN=$ReplacePrintScreen",
    "DEFAULTLANG=$Language",
    "THEME=$Theme",
    "ACCENT=$cleanAccent",
    "CAPTUREMODE=$CaptureMode",
    "DELAYSECONDS=$DelaySeconds"
)

$proc = Start-Process -FilePath "msiexec.exe" -ArgumentList $argsList -Wait -PassThru
exit $proc.ExitCode
