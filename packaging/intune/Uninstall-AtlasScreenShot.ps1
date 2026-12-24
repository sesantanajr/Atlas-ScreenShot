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

# Intune runs this in the 32-bit PowerShell, which only sees the programs of 64 bits when it asks for them.
$installed = @(foreach ($view in "Registry64", "Registry32") {
    $programs = [Microsoft.Win32.RegistryKey]::OpenBaseKey("LocalMachine", $view).OpenSubKey("SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall")
    foreach ($id in $programs.GetSubKeyNames() -like "{*}") {
        if ($programs.OpenSubKey($id).GetValue("DisplayName") -eq "Atlas ScreenShot") { $id }
    }
})
if ($installed.Count -eq 0) { exit 0 }

$logFolder = Split-Path -Path $LogPath -Parent
if ($logFolder -and -not (Test-Path $logFolder)) { New-Item -ItemType Directory -Path $logFolder -Force | Out-Null }

$code = 0
foreach ($id in $installed) {
    $p = Start-Process -FilePath "msiexec.exe" -ArgumentList @("/x", $id, "/qn", "/norestart", "/l*v", "`"$LogPath`"") -Wait -PassThru
    if ($p.ExitCode -ne 0) { $code = $p.ExitCode }
}
exit $code
