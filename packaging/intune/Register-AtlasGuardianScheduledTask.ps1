<#
.SYNOPSIS
    Creates again the scheduled tasks of Atlas ScreenShot, in case somebody deleted them.
.DESCRIPTION
    The installer already does this. The task \AtlasScreenShot\AtlasScreenShot-Guardian opens the program when somebody
    signs in and, only where a policy or an option of the installer asks for protection (ProtectionProfile,
    PreventUserExit or EnableWatchdogGuardian), checks every minute that it is running. Whoever has no administrator
    rights can neither disable nor delete it. AtlasScreenShot-Updater installs the new versions.
.PARAMETER Unregister
    Deletes the guardian task instead. An upgrade creates it again, unless GUARDIANTASK=0 is given to the installer.
#>
[CmdletBinding()]
param(
    [switch]$Unregister
)

# The same folder in 32 and in 64 bits. ProgramFiles is not.
$exe = Join-Path $env:ProgramW6432 "Atlas ScreenShot\AtlasScreenShot.exe"

if ($Unregister) {
    Unregister-ScheduledTask -TaskPath "\AtlasScreenShot\" -TaskName "AtlasScreenShot-Guardian" -Confirm:$false -ErrorAction SilentlyContinue
    Write-Output "The guardian task was deleted."
    exit 0
}

if (-not (Test-Path $exe)) {
    Write-Error "Atlas ScreenShot is not installed in $exe. Deploy the MSI first."
    exit 1
}
$p = Start-Process -FilePath $exe -ArgumentList "--setup-finish" -Wait -PassThru -WindowStyle Hidden
if ($p.ExitCode -ne 0) {
    Write-Error "The tasks were not created (code $($p.ExitCode)). Run this script as the system or as an administrator."
    exit $p.ExitCode
}
Write-Output "The scheduled tasks of Atlas ScreenShot are in place."
exit 0
