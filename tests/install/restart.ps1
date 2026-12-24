<#
.SYNOPSIS
    Another program reads the file of Atlas while it is updated and removed in silence, and does not let it be replaced.
    Windows does that when it starts again (code 3010). What matters is what Atlas and the scripts of Intune say until then,
    that nothing of before stays there to undo what is installed later, and that all is well when Windows has done it.
#>
param(
    [Parameter(Mandatory)][string]$Release,
    [Parameter(Mandatory)][string]$Version,
    # Folders with the version that comes after it, and with the same one when it fails at the end.
    [Parameter(Mandatory)][string]$Next,
    [Parameter(Mandatory)][string]$Broken,
    [Parameter(Mandatory)][string]$NextVersion
)
. "$PSScriptRoot\common.ps1"

# Not $session, which is the one of this person in common.ps1.
$manager = "HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager"
$list = "PendingFileRenameOperations"
$msi = (Resolve-Path "$Next\Atlas-ScreenShot-$NextVersion-x64.msi").Path
$old = Join-Path $Work "old.exe"

# What Windows is going to do when it starts: each file and its new name, or a blank if it only goes away.
function Get-Moves {
    $all = @((Get-ItemProperty $manager).$list)
    for ($i = 0; $i -lt $all.Count - 1; $i += 2) { "$($all[$i]) > $($all[$i + 1])" }
}

# This computer is thrown away without ever starting again, so the test does with the files of Atlas what Windows would do.
function Invoke-Moves {
    foreach ($move in Get-Moves) {
        $from, $to = $move -split " > " -replace "^.*\\\?\?\\"
        if ((Split-Path $from) -ne (Split-Path $Exe) -or -not (Test-Path $from)) { continue }
        if ($to) { Move-File $from $to } else { Remove-Item $from -Force }
    }
    Remove-ItemProperty $manager -Name $list
}

# Whoever lets go of the file after Windows Installer has finished changes nothing.
function Assert-NothingOld {
    $moves = @(Get-Moves)
    Assert (-not ($moves -match "Atlas ScreenShot\\AtlasScreenShot\.exe")) "Windows is not going to delete or replace the program ($($moves -join '; '))"
    Assert ($moves -contains "\??\C:\atlas-ci-other.tmp > ") "what another program had there is still there"
}

try {
    Invoke-Msi "install-$Version" @("/i", "`"$((Resolve-Path "$Release\Atlas-ScreenShot-$Version-x64.msi").Path)`"")
    Assert-Settled $Version
    Copy-Item $Exe $old
    # Another program waits for the same moment. This file does not exist.
    $others = @((Get-ItemProperty $manager).$list | Where-Object { $null -ne $_ })
    Set-ItemProperty $manager -Name $list -Value ([string[]]($others + "\??\C:\atlas-ci-other.tmp" + "")) -Type MultiString

    # ---- An update that fails while somebody reads it ---------------------------------------------------------------
    $program = Open-Program '{"EnableAutoUpdate":false,"AutoUpdateMode":"ManualOnly"}'
    $readers = Open-OthersWindow -share "Read"
    Invoke-Msi "update-broken" @("/i", "`"$((Resolve-Path "$Broken\Atlas-ScreenShot-$NextVersion-x64.msi").Path)`"") -good 1603
    Assert-Settled $Version
    Assert-NothingOld

    # ---- Updated while somebody reads it ----------------------------------------------------------------------------
    $program = (Wait-Program $program).ProcessId
    Assert $program "the program is open again"
    Invoke-Msi "update-read" @("/i", "`"$msi`"") -good 3010
    foreach ($p in $readers) { Assert (-not $p.HasExited) "$($p.Name), in the window of who reads the program, is still open" }
    Assert (Wait-Program $program) "the program is open again"
    $s = Get-Status
    Assert ("$($s.version) $($s.versionAfterRestart)" -eq "$Version $NextVersion") "it knows which version is used after the restart ($($s.version) $($s.versionAfterRestart))"
    Assert-Detected "0 Detected Atlas ScreenShot $NextVersion" $NextVersion "Intune does not install it again"
    foreach ($bits in 64, 32) {
        $a = Invoke-Intune "Detect-AtlasScreenShotHealth" "-MinVersion", $NextVersion $bits
        Assert ($a.Code -eq 0 -and $a.Said -eq "Compliant: Atlas ScreenShot $NextVersion is installed. Until Windows restarts, $Version is in use.") "the health check says it, in $bits bits"
    }
    Start-Releases $Next $NextVersion
    $a = Invoke-Intune "Remediate-AtlasScreenShot" "-TimeoutMinutes", "1"
    Assert ($a.Code -eq 0 -and $a.Said -like "Atlas ScreenShot $NextVersion is installed.*when Windows restarts.") "the remediation has nothing else to do"
    Assert (-not (Select-String -Path $ServerLog -Pattern "/atlas/" -Quiet)) "nobody looked for it again"

    # ---- Installed again before Windows starts ----------------------------------------------------------------------
    Stop-Process -InputObject $readers -Force
    Invoke-Msi "repair-free" @("/i", "`"$msi`"", "REINSTALL=ALL", "REINSTALLMODE=amus")
    Assert-Installed $NextVersion
    Assert (-not (Get-Status).versionAfterRestart) "nothing waits for the restart"
    Assert-NothingOld

    # ---- Removed while somebody reads it, and installed again -------------------------------------------------------
    $readers = Open-OthersWindow -share "Read"
    Invoke-Msi "uninstall-read" @("/x", "`"$msi`"") -good 3010
    foreach ($p in $readers) { Assert (-not $p.HasExited) "$($p.Name), in the window of who reads the program, is still open" }
    Assert (Test-Path $Exe) "the file is still there"
    Assert-Detected "1 " $NextVersion "for Intune it was removed"
    Stop-Process -InputObject $readers -Force
    Invoke-Msi "install-again" @("/i", "`"$msi`"")
    Assert-Installed $NextVersion
    Assert-NothingOld

    # ---- What waited never took its place ---------------------------------------------------------------------------
    # The number is the new one and the program is the old one. Windows Installer alone would find nothing to do.
    Close-Program
    Move-File $old $Exe
    Remove-Item "$Key\Updater" -Recurse -ErrorAction SilentlyContinue
    Start-ScheduledTask -TaskPath $Tasks -TaskName "AtlasScreenShot-Updater"
    Assert (Wait-For { (Get-Updater).State -in "installed", "failed" -and -not (Get-Process AtlasUpdate -ErrorAction SilentlyContinue) } 180) "the update ended"
    Assert-Settled $NextVersion
    Remove-Everything

    # ---- Windows starts again ---------------------------------------------------------------------------------------
    Invoke-Msi "install-first" @("/i", "`"$((Resolve-Path "$Release\Atlas-ScreenShot-$Version-x64.msi").Path)`"")
    $readers = Open-OthersWindow -share "Read"
    Invoke-Msi "update-before" @("/i", "`"$msi`"") -good 3010
    Stop-Process -InputObject $readers -Force
    Close-Program
    Invoke-Moves
    Assert-Settled $NextVersion
    Assert (-not (Get-Status).versionAfterRestart) "nothing waits for the restart"
    Remove-Everything
}
catch { Show-Evidence; Write-Host (Get-Moves | Out-String); throw }
finally { Stop-Releases }
Write-Host "What waits for the restart, from $Version to ${NextVersion}: ok"
