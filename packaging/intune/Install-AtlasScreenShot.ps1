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
    [ValidateSet(0, 1, 2)]
    [int]$ProtectionProfile = 0,
    [ValidateSet(0, 1)]
    [int]$PreventExit = 0,
    [ValidateSet(0, 1)]
    [int]$AlwaysShowTray = 1,
    [ValidateSet(0, 1)]
    [int]$ForcePrintScreen = 0,
    [ValidateSet(0, 1)]
    [int]$InterceptWinShiftS = 0,
    [ValidateSet(0, 1)]
    [int]$LockHotkeys = 0,
    [ValidateSet(0, 1)]
    [int]$DisableSaveToDisk = 0,
    [ValidateSet(0, 1)]
    [int]$DisableQr = 0,
    [ValidateRange(50, 100)]
    [int]$JpegQuality = 94,
    [ValidateSet("Annotate", "QuickCopy", "QuickSaveAndCopy", "OpenStudio")]
    [string]$Workflow = "Annotate",
    [string]$CompanyName = "",
    [string]$SupportLabel = "",
    [string]$SupportUrl = "",
    # Intune owns the version lifecycle (rings, supersedence, detection): by default the app only NOTIFIES about
    # new releases instead of upgrading itself behind Intune's back. Use AutoInstall only for unmanaged devices.
    [ValidateSet(0, 1)]
    [int]$EnableAutoUpdate = 1,
    [ValidateSet("NotifyOnly", "ManualOnly", "AutoInstall", "Disabled")]
    [string]$AutoUpdateMode = "NotifyOnly",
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
    "DELAYSECONDS=$DelaySeconds",
    "PROTECTIONPROFILE=$ProtectionProfile",
    "PREVENTEXIT=$PreventExit",
    "ALWAYSSHOWTRAY=$AlwaysShowTray",
    "FORCEPRINTSCREEN=$ForcePrintScreen",
    "INTERCEPTWINSHIFTS=$InterceptWinShiftS",
    "LOCKHOTKEYS=$LockHotkeys",
    "DISABLESAVETODISK=$DisableSaveToDisk",
    "DISABLEQR=$DisableQr",
    "JPEGQUALITY=$JpegQuality",
    "WORKFLOW=$Workflow",
    "ENABLEAUTOUPDATE=$EnableAutoUpdate",
    "AUTOUPDATEMODE=$AutoUpdateMode"
)
if (-not [string]::IsNullOrWhiteSpace($CompanyName)) { $argsList += "COMPANYNAME=`"$CompanyName`"" }
if (-not [string]::IsNullOrWhiteSpace($SupportLabel)) { $argsList += "SUPPORTLABEL=`"$SupportLabel`"" }
if (-not [string]::IsNullOrWhiteSpace($SupportUrl)) { $argsList += "SUPPORTURL=`"$SupportUrl`"" }

$proc = Start-Process -FilePath "msiexec.exe" -ArgumentList $argsList -Wait -PassThru

# Ensure PrintScreen works immediately without reboot if an interactive user session is active
# 3010 = success, restart required (a valid result for Intune, which handles the restart prompt)
if (($proc.ExitCode -eq 0 -or $proc.ExitCode -eq 3010) -and $AutoStart -eq 1) {
    try {
        $guardian = Get-ScheduledTask -TaskPath "\AtlasScreenShot\" -TaskName "AtlasScreenShot-Guardian" -ErrorAction SilentlyContinue
        if ($guardian) {
            Start-ScheduledTask -TaskPath "\AtlasScreenShot\" -TaskName "AtlasScreenShot-Guardian" -ErrorAction SilentlyContinue
        } elseif ([Environment]::UserInteractive -and $env:USERNAME -notlike "*$") {
            $exe = Join-Path $env:ProgramFiles "Atlas ScreenShot\AtlasScreenShot.exe"
            if (Test-Path $exe) {
                Start-Process -FilePath $exe -ArgumentList "--background" -WindowStyle Hidden
            }
        }
    } catch { }
}
exit $proc.ExitCode
