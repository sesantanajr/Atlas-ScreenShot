<#
.SYNOPSIS
    Somebody uses the pages of the setup on a computer without the program: gives up, meets a failure, installs it,
    repairs it, removes it, and opens the installer of an older version.
#>
param(
    [Parameter(Mandatory)][string]$Release,
    [Parameter(Mandatory)][string]$Version,
    # Folders with this version in a package that breaks at the end, and with the version that comes after it.
    [Parameter(Mandatory)][string]$Broken,
    [Parameter(Mandatory)][string]$Next,
    [Parameter(Mandatory)][string]$NextVersion
)
. "$PSScriptRoot\common.ps1"
. "$PSScriptRoot\pages.ps1"

$msi = "$Release\Atlas-ScreenShot-$Version-x64.msi"

try {
    # ---- Gives up in the first page ---------------------------------------------------------------------------------
    $wizard = Start-Wizard $msi "install-canceled"
    # Windows shows a box of its own before the first page, and that one also has a button to cancel.
    $page = Wait-Page "English"
    foreach ($l in "Português (Brasil)", "Español") { Assert ($page -contains $l) "the first page also offers $l" }
    Push-Button "Cancel"
    # Nobody has to be told that nothing was done.
    Assert-Closed $wizard 1602
    Assert-Removed

    # ---- Something breaks at the end --------------------------------------------------------------------------------
    $wizard = Start-Wizard "$Broken\Atlas-ScreenShot-$Version-x64.msi" "install-broken"
    Push-Button "English"
    Push-Button "Install"
    # What Windows says about it, and then our last page.
    Push-Button "OK" -Seconds 60
    Assert ((Wait-Page "Close" -Seconds 60) -contains "It did not work") "the last page says that it did not work"
    Push-Button "Close"
    Assert-Closed $wizard 1603
    Assert-Removed

    # ---- Install ----------------------------------------------------------------------------------------------------
    $wizard = Start-Wizard $msi "install-wizard"
    Push-Button "Español"
    $page = Wait-Page "Instalar"
    Assert ($page -contains "[x] Abrir al iniciar Windows") "it is going to start with Windows"
    Assert ($page -contains "[x] Acceso directo en el escritorio") "it is going to have a shortcut"
    Push-Button "Acceso directo en el escritorio"
    Assert ((Wait-Page "Instalar") -contains "[ ] Acceso directo en el escritorio") "the shortcut was refused"
    $start = Get-Date
    Push-Button "Instalar"

    $page = Wait-Page "Finalizar" -Seconds 60
    Write-Host "  installed in $([int]((Get-Date) - $start).TotalSeconds) s"
    Assert ($page -contains "[x] Mostrar la ventana de Atlas") "its window is going to open"
    Push-Button "Finalizar"
    Assert-Closed $wizard

    Assert-Settled $Version -OnDesktop $false
    $d = Get-ItemProperty "$Key\Defaults"
    Assert ("$($d.DefaultLanguage) $($d.AutoStart)" -eq "es-ES 1") "the choices are the ones of the computer ($($d.DefaultLanguage) $($d.AutoStart))"
    Assert-Window
    Assert ((Get-Status).language -eq "es-ES") "the program speaks Spanish"

    # ---- Repair, with the program open ------------------------------------------------------------------------------
    Set-Content (Join-Path (Split-Path $Exe) "LICENSE") "changed"
    $program = (Get-Process AtlasScreenShot | Where-Object MainWindowTitle).Id
    $since = Get-Date
    do {
        $wizard = Start-Wizard $msi "repair-wizard"
        # The setup remembers the language.
        Assert ((Wait-Page "Reparar Atlas") -contains "Quitar Atlas") "the program can also be removed"
        Push-Button "Reparar Atlas"
    } until (Wait-LastPage $wizard "Finalizar" "Continuar" ("Aceptar", "Cancelar") "Cerrar")
    Push-Button "Mostrar la ventana de Atlas"
    Push-Button "Finalizar"
    # Something of Windows may still read the program that has just been installed: see install.ps1.
    Assert-Closed $wizard 0, 3010
    Show-FilesInUse $since
    Assert-Settled $Version -OnDesktop $false
    Assert ((Get-Content (Join-Path (Split-Path $Exe) "LICENSE") -Raw) -match "MIT") "a repair brings the files back"
    Assert (Get-Program $program) "the program that was open is open again"

    # ---- Gives up because another program has a file, with the program open and with it closed -----------------------
    $held = [System.IO.File]::Open((Join-Path (Split-Path $Exe) "LICENSE"), "Open", "Read", "Read")
    try {
        foreach ($open in $true, $false) {
            $program = (Get-Program).ProcessId
            if (-not $open) {
                Close-Program
                # That is how a setup closes it, and then it comes back. Here it was the person.
                Remove-ItemProperty "HKCU:\Software\AtlasScreenShot" -Name "RelaunchAfterSetupUtcTicks"
            }
            $since = Get-Date
            $wizard = Start-Wizard $msi "repair-canceled-$open"
            Push-Button "Reparar Atlas"
            Assert ((Wait-Page "Continuar" -Seconds 60) -contains "Archivos en uso") "a page says who has the files"
            Push-Button "Cancelar"
            Assert ((Wait-Page "Cerrar") -contains "Cancelado") "the last page says that nothing changed"
            Push-Button "Cerrar"
            Assert-Closed $wizard 1602
            Show-FilesInUse $since
            if ($open) {
                # By then the setup had already closed it.
                Assert (Wait-Program $program) "the program that was open is open again"
            } else {
                Start-Sleep -Seconds 5
                Assert (-not (Get-Program)) "the program that was closed stays closed"
            }
        }
    } finally { $held.Dispose() }
    Assert-Settled $Version -OnDesktop $false
    Start-Process $Exe -ArgumentList "--background"
    Assert (Wait-Program) "the program opens beside the clock"

    # ---- Goes on, and the other program is closed, as the page says --------------------------------------------------
    $others = Open-OthersWindow (Join-Path (Split-Path $Exe) "LICENSE")
    $wizard = Start-Wizard $msi "repair-others"
    Push-Button "Reparar Atlas"
    Assert ((Wait-Page "Continuar" -Seconds 60) -contains "Archivos en uso") "a page says who has the files"
    Push-Button "Continuar"
    Push-Button "Mostrar la ventana de Atlas" -Seconds 60
    Push-Button "Finalizar"
    Assert-Closed $wizard 0, 3010
    foreach ($p in $others) { Assert $p.WaitForExit(10000) "$($p.Name), in the window of who had the file, was closed" }
    Assert-Settled $Version -OnDesktop $false

    # ---- Remove, with the program open ------------------------------------------------------------------------------
    do {
        $wizard = Start-Wizard $msi "uninstall-wizard"
        Push-Button "Quitar Atlas"
        Push-Button "Quitar"
    } until (Wait-LastPage $wizard "Finalizar" "Continuar" ("Aceptar", "Cancelar") "Cerrar")
    Push-Button "Finalizar"
    Assert-Closed $wizard
    Assert-Removed

    # ---- An older version -------------------------------------------------------------------------------------------
    Invoke-Msi "install-$NextVersion" @("/i", "`"$((Resolve-Path "$Next\Atlas-ScreenShot-$NextVersion-x64.msi").Path)`"")
    $wizard = Start-Wizard $msi "install-older"
    Assert ((Wait-Page "OK") -contains "A newer version of Atlas ScreenShot is already installed.") "an older version is refused"
    Push-Button "OK"
    # Nothing broke: no page asks the person to tell us about it.
    Assert-Closed $wizard 1603
    Assert-Settled $NextVersion
    Remove-Everything
}
catch { Show-Evidence; Show-Pages; throw }
Write-Host "Pages of the setup of ${Version}: ok"
