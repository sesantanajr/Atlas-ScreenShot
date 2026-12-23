<#
.SYNOPSIS
    Somebody installs and removes the program with the mouse: chooses Spanish, does not want the shortcut, and opens it in
    the last page.
#>
param([Parameter(Mandatory)][string]$Release, [Parameter(Mandatory)][string]$Version)
. "$PSScriptRoot\common.ps1"
. "$PSScriptRoot\pages.ps1"

$msi = (Resolve-Path "$Release\Atlas-ScreenShot-$Version-x64.msi").Path
function Start-Wizard([string]$name) {
    Start-Process msiexec.exe -ArgumentList "/i", "`"$msi`"", "/l*v", "`"$(Join-Path $Logs "$name.log")`"" -PassThru
}
function Assert-Closed($wizard) {
    Assert ($wizard.WaitForExit(60000) -and $wizard.ExitCode -eq 0) "the setup closes without errors (code $($wizard.ExitCode))"
}

if ($Session -eq 0) {
    Write-Host "::notice::Nobody is signed in on this computer, so the pages of the setup were not tested."
    exit 0
}

try {
    # ---- Install ----------------------------------------------------------------------------------------------------
    $wizard = Start-Wizard "install-wizard"
    $page = Wait-Page "Español"
    foreach ($l in "English", "Português (Brasil)", "Español") { Assert ($page -contains $l) "the first page offers $l" }
    Push-Button "Español"

    $page = Wait-Page "Instalar"
    Assert ($page -contains "[x] Abrir al iniciar Windows") "it is going to start with Windows"
    Assert ($page -contains "[x] Acceso directo en el escritorio") "it is going to have a shortcut"
    Push-Button "Acceso directo en el escritorio"
    Assert ((Wait-Page "Instalar") -contains "[ ] Acceso directo en el escritorio") "the shortcut was refused"
    $start = Get-Date
    Push-Button "Instalar"

    $page = Wait-Page "Finalizar" -Seconds 180
    Write-Host "  installed in $([int]((Get-Date) - $start).TotalSeconds) s"
    Assert ($page -contains "[x] Abrir Atlas ahora") "it is going to open"
    Push-Button "Finalizar"
    Assert-Closed $wizard

    # ---- What was chosen --------------------------------------------------------------------------------------------
    Assert-Settled $Version
    $d = Get-ItemProperty "$Key\Defaults"
    Assert ("$($d.DefaultLanguage) $($d.AutoStart)" -eq "es-ES 1") "the choices are the ones of the computer ($($d.DefaultLanguage) $($d.AutoStart))"
    Assert (-not (Test-Path "$env:PUBLIC\Desktop\Atlas ScreenShot.lnk")) "there is no shortcut on the desktop"
    Assert (Test-Path "$env:ProgramData\Microsoft\Windows\Start Menu\Programs\Atlas ScreenShot\Atlas ScreenShot.lnk") "it is in the Start menu"
    $end = (Get-Date).AddSeconds(30)
    while (-not ($window = Get-Process AtlasScreenShot -ErrorAction SilentlyContinue | Where-Object MainWindowTitle) -and (Get-Date) -lt $end) { Start-Sleep -Milliseconds 300 }
    Assert $window "the window of the program is open"
    Assert ((Get-Status).language -eq "es-ES") "the program speaks Spanish"

    # ---- Remove, with the program open ------------------------------------------------------------------------------
    $wizard = Start-Wizard "uninstall-wizard"
    # The setup remembers the language.
    Assert ((Wait-Page "Quitar Atlas") -contains "Reparar Atlas") "the program can also be repaired"
    Push-Button "Quitar Atlas"
    Push-Button "Quitar"
    Push-Button "Finalizar" -Seconds 180
    Assert-Closed $wizard
    Assert-Removed
}
catch { Show-Evidence; Show-Pages; throw }
Write-Host "Pages of the setup of ${Version}: ok"
