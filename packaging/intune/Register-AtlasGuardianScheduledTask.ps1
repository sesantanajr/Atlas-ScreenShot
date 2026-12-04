<#
.SYNOPSIS
    Microsoft Intune Platform Script — Registers an OS-level Windows Scheduled Task guardian for Atlas ScreenShot.
.DESCRIPTION
    Creates the Scheduled Task "\AtlasScreenShot\AtlasScreenShot-Guardian" running in the interactive Users session
    at logon with RestartOnFailure (up to 999 retries every 1 minute) and no battery restriction.
    Standard users cannot disable or delete this task from Task Manager -> Startup, providing OS-level persistence
    in addition to the ADMX PreventUserExit and WatchdogGuardian policies.
#>
[CmdletBinding()]
param(
    [switch]$Unregister
)

$taskPath = "\AtlasScreenShot\"
$taskName = "AtlasScreenShot-Guardian"

if ($Unregister) {
    Unregister-ScheduledTask -TaskName $taskName -TaskPath $taskPath -Confirm:$false -ErrorAction SilentlyContinue
    Write-Output "Unregistered scheduled task $taskPath$taskName."
    exit 0
}

$exe = Join-Path $env:ProgramFiles "Atlas ScreenShot\AtlasScreenShot.exe"
if (-not (Test-Path $exe)) {
    Write-Error "Atlas ScreenShot is not installed at $exe. Deploy the MSI package first."
    exit 1
}

$action = New-ScheduledTaskAction -Execute $exe -Argument "--background" -WorkingDirectory (Split-Path $exe)
$trigger = New-ScheduledTaskTrigger -AtLogOn
$principal = New-ScheduledTaskPrincipal -GroupId "BUILTIN\Users" -RunLevel Limited
$settings = New-ScheduledTaskSettingsSet `
    -AllowStartIfOnBatteries `
    -DontStopIfGoingOnBatteries `
    -ExecutionTimeLimit ([TimeSpan]::Zero) `
    -MultipleInstances IgnoreNew `
    -RestartCount 999 `
    -RestartInterval (New-TimeSpan -Minutes 1) `
    -StartWhenAvailable

Register-ScheduledTask -TaskPath $taskPath -TaskName $taskName -Action $action -Trigger $trigger -Principal $principal -Settings $settings -Force | Out-Null
Write-Output "Registered OS-level guardian scheduled task $taskPath$taskName for $exe."
exit 0
