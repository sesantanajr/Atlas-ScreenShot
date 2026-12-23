<#
.SYNOPSIS
    Removes Atlas ScreenShot (any version) without questions, from Microsoft Intune or any other management tool.
.NOTES
    The installer closes the program, gives Print Screen back to Windows and deletes the scheduled tasks. The settings of
    each person stay in their profile.
#>
[CmdletBinding()]
param(
    [string]$LogPath = "$env:ProgramData\Microsoft\IntuneManagementExtension\Logs\AtlasScreenShot-Uninstall.log"
)

$ErrorActionPreference = "Stop"

$keys = @(
    "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*",
    "HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*"
)
$installed = @(Get-ItemProperty $keys -ErrorAction SilentlyContinue |
    Where-Object { $_.DisplayName -eq "Atlas ScreenShot" -and $_.PSChildName -like "{*}" })
if ($installed.Count -eq 0) { exit 0 }

$logFolder = Split-Path -Path $LogPath -Parent
if ($logFolder -and -not (Test-Path $logFolder)) { New-Item -ItemType Directory -Path $logFolder -Force | Out-Null }

$code = 0
foreach ($product in $installed) {
    $p = Start-Process -FilePath "msiexec.exe" -ArgumentList @("/x", $product.PSChildName, "/qn", "/norestart", "/l*v", "`"$LogPath`"") -Wait -PassThru
    if ($p.ExitCode -ne 0) { $code = $p.ExitCode }
}
exit $code
