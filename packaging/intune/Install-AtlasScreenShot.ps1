<#
.SYNOPSIS
    Installs the MSI of Atlas ScreenShot without questions, from Microsoft Intune or any other management tool.
.DESCRIPTION
    Only what is written in the command line is given to the installer. Everything else keeps the value of the previous
    installation or, the first time, the default. (Up to 1.2.7 this script imposed its own defaults in every upgrade.)
.EXAMPLE
    powershell.exe -ExecutionPolicy Bypass -File Install-AtlasScreenShot.ps1 -Language pt-BR -Theme Dark -Accent "#4F6BF6" -CompanyName "Contoso"
#>
[CmdletBinding()]
param(
    [string]$MsiPath = "",
    [ValidateSet("Auto", "pt-BR", "es-ES", "en-US")]
    [string]$Language,
    [ValidateSet("System", "Dark", "Light")]
    [string]$Theme,
    [string]$Accent,
    [ValidateSet("Region", "Circular", "Window", "Monitor", "FullScreen", "Freeform")]
    [string]$CaptureMode,
    [ValidateRange(0, 30)]
    [int]$DelaySeconds,
    [ValidateSet(0, 1)]
    [int]$AutoStart,
    [ValidateSet(0, 1)]
    [int]$ReplacePrintScreen,
    [ValidateSet("AutoInstall", "NotifyOnly", "ManualOnly", "Disabled")]
    [string]$AutoUpdateMode,
    [ValidateSet(0, 1, 2)]
    [int]$ProtectionProfile,
    [ValidateSet(0, 1)]
    [int]$PreventExit,
    [ValidateSet(0, 1)]
    [int]$AlwaysShowTray,
    [ValidateSet(0, 1)]
    [int]$ForcePrintScreen,
    [ValidateSet(0, 1)]
    [int]$InterceptWinShiftS,
    # Accepted for old commands, without effect: only the policy locks the shortcuts.
    [ValidateSet(0, 1)]
    [int]$LockHotkeys,
    [ValidateSet(0, 1)]
    [int]$DisableSaveToDisk,
    [ValidateSet(0, 1)]
    [int]$DisableQr,
    [ValidateRange(50, 100)]
    [int]$JpegQuality,
    [ValidateSet("Annotate", "QuickCopy", "QuickSaveAndCopy", "OpenStudio")]
    [string]$Workflow,
    [string]$CompanyName,
    [string]$SupportLabel,
    [string]$SupportUrl,
    [string]$LogPath = "$env:ProgramData\Microsoft\IntuneManagementExtension\Logs\AtlasScreenShot-Install.log"
)

$ErrorActionPreference = "Stop"

if ([string]::IsNullOrWhiteSpace($MsiPath)) {
    $found = Get-ChildItem -Path $PSScriptRoot -Filter "Atlas-ScreenShot-*.msi" | Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if (-not $found) { throw "Atlas-ScreenShot-*.msi was not found beside this script." }
    $MsiPath = $found.FullName
}

$logFolder = Split-Path -Path $LogPath -Parent
if ($logFolder -and -not (Test-Path $logFolder)) { New-Item -ItemType Directory -Path $logFolder -Force | Out-Null }

$properties = [ordered]@{
    Language           = "DEFAULTLANG"
    Theme              = "THEME"
    Accent             = "ACCENT"
    CaptureMode        = "CAPTUREMODE"
    DelaySeconds       = "DELAYSECONDS"
    AutoStart          = "AUTOSTART"
    ReplacePrintScreen = "REPLACEPRINTSCREEN"
    AutoUpdateMode     = "AUTOUPDATEMODE"
    ProtectionProfile  = "PROTECTIONPROFILE"
    PreventExit        = "PREVENTEXIT"
    AlwaysShowTray     = "ALWAYSSHOWTRAY"
    ForcePrintScreen   = "FORCEPRINTSCREEN"
    InterceptWinShiftS = "INTERCEPTWINSHIFTS"
    LockHotkeys        = "LOCKHOTKEYS"
    DisableSaveToDisk  = "DISABLESAVETODISK"
    DisableQr          = "DISABLEQR"
    JpegQuality        = "JPEGQUALITY"
    Workflow           = "WORKFLOW"
    CompanyName        = "COMPANYNAME"
    SupportLabel       = "SUPPORTLABEL"
    SupportUrl         = "SUPPORTURL"
}
$arguments = @("/i", "`"$MsiPath`"", "/qn", "/norestart", "/l*v", "`"$LogPath`"")
foreach ($name in $properties.Keys) {
    if (-not $PSBoundParameters.ContainsKey($name)) { continue }
    $value = "$($PSBoundParameters[$name])".Trim()
    # The registry of Windows Installer gives a leading # another meaning.
    if ($name -eq "Accent") { $value = $value.TrimStart("#") }
    # A quote inside a value is written twice in the command line of msiexec.
    $value = $value.Replace('"', '""')
    $arguments += "$($properties[$name])=`"$value`""
}

# The installer opens the program for whoever is signed in and wants it with Windows.
$p = Start-Process -FilePath "msiexec.exe" -ArgumentList $arguments -Wait -PassThru
# 3010 = installed, but Windows has to restart. Intune knows what to do with it.
exit $p.ExitCode
