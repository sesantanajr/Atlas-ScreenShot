<#
.SYNOPSIS
    Microsoft Intune Platform Script — Registers an OS-level Windows Scheduled Task guardian for Atlas ScreenShot.
.DESCRIPTION
    Creates the Scheduled Task "\AtlasScreenShot\AtlasScreenShot-Guardian" running in the interactive Users session
    (Well-known SID S-1-5-32-545, language-independent across PT-BR/ES-ES/EN-US Windows) at logon and repeating
    every 1 minute with "--ensure-running". Standard users cannot disable or delete this task, guaranteeing
    OS-level resurrection even if an entire process tree is forcibly terminated simultaneously.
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

$exe = Join-Path $env:ProgramFiles "Atlas ScreenShot\AtlasGuardian.exe"
if (-not (Test-Path $exe)) {
    $exe = Join-Path $env:ProgramFiles "Atlas ScreenShot\AtlasScreenShot.exe"
}
if (-not (Test-Path $exe)) {
    Write-Error "Atlas ScreenShot is not installed at $exe. Deploy the MSI package first."
    exit 1
}

$action = New-ScheduledTaskAction -Execute $exe -Argument "--ensure-running" -WorkingDirectory (Split-Path $exe)
$triggerLogon = New-ScheduledTaskTrigger -AtLogOn
$triggerPeriodic = New-ScheduledTaskTrigger -Once -At (Get-Date).Date -RepetitionInterval (New-TimeSpan -Minutes 1) -RepetitionDuration (New-TimeSpan -Days 3650)
$principal = New-ScheduledTaskPrincipal -GroupId "S-1-5-32-545" -RunLevel Limited
$settings = New-ScheduledTaskSettingsSet `
    -AllowStartIfOnBatteries `
    -DontStopIfGoingOnBatteries `
    -ExecutionTimeLimit ([TimeSpan]::Zero) `
    -MultipleInstances IgnoreNew `
    -RestartCount 999 `
    -RestartInterval (New-TimeSpan -Minutes 1) `
    -StartWhenAvailable

Register-ScheduledTask -TaskPath $taskPath -TaskName $taskName -Action $action -Trigger @($triggerLogon, $triggerPeriodic) -Principal $principal -Settings $settings -Force | Out-Null
Write-Output "Registered OS-level guardian scheduled task $taskPath$taskName (--ensure-running every 1 min) for $exe."
exit 0
