<#
.SYNOPSIS
    Another program reads the file of Atlas while it is updated and removed in silence, and does not let it be replaced.
    Windows does that when it starts again (code 3010). What matters is what Atlas and the scripts of Intune say until then,
    that nothing of before stays there to undo what is installed later, and that all is well when Windows has done it.
#>
param(
    [Parameter(Mandatory)][string]$Release,
    [Parameter(Mandatory)][string]$Version,
    # Folders with the version that comes after it, with the same number in another package, and with one that fails at the
    # end.
    [Parameter(Mandatory)][string]$Next,
    [Parameter(Mandatory)][string]$Again,
    [Parameter(Mandatory)][string]$Broken,
    [Parameter(Mandatory)][string]$NextVersion
)
. "$PSScriptRoot\common.ps1"

$first = (Resolve-Path "$Release\Atlas-ScreenShot-$Version-x64.msi").Path
$msi = (Resolve-Path "$Next\Atlas-ScreenShot-$NextVersion-x64.msi").Path
$breaks = (Resolve-Path "$Broken\Atlas-ScreenShot-$NextVersion-x64.msi").Path
$old = Join-Path $Work "old.exe"

# This computer is thrown away without ever starting again, so the test does with the files of Atlas what Windows would do.
function Invoke-Moves {
    foreach ($move in Get-Moves) {
        $from, $to = $move -split " > " -replace "^.*\\\?\?\\"
        if ((Split-Path $from) -ne (Split-Path $Exe) -or -not (Test-Path $from)) { continue }
        if ($to) { Move-File $from $to } else { Remove-Item $from -Force }
    }
    Remove-ItemProperty $Manager -Name $Moves
}

function Assert-OthersWait {
    Assert (@(Get-Moves) -contains "\??\C:\atlas-ci-other.tmp > ") "what another program had there is still there"
}

# The new version is installed while somebody reads the program, so it waits. Gives back the ones who read it.
function Install-Waiting([string]$name) {
    $readers = Open-OthersWindow -share "Read"
    Invoke-Msi $name @("/i", "`"$msi`"") -good 3010
    foreach ($p in $readers) { Assert (-not $p.HasExited) "$($p.Name), in the window of who reads the program, is still open" }
    $s = Get-Status
    Assert ("$($s.version) $($s.versionAfterRestart)" -eq "$Version $NextVersion") "it knows which version is used after the restart ($($s.version) $($s.versionAfterRestart))"
    $readers
}

try {
    Invoke-Msi "install-$Version" @("/i", "`"$first`"")
    Assert-Settled $Version
    Copy-Item $Exe $old
    # Another program waits for the same moment. This file does not exist.
    $others = @((Get-ItemProperty $Manager).$Moves | Where-Object { $null -ne $_ })
    Set-ItemProperty $Manager -Name $Moves -Value ([string[]]($others + "\??\C:\atlas-ci-other.tmp" + "")) -Type MultiString

    # ---- An update that fails while somebody reads it ---------------------------------------------------------------
    $program = Open-Program '{"EnableAutoUpdate":false,"AutoUpdateMode":"ManualOnly"}'
    $readers = Open-OthersWindow -share "Read"
    Invoke-Msi "update-broken" @("/i", "`"$breaks`"") -good 1603
    Assert-Settled $Version
    Assert-OthersWait
    Stop-Process -InputObject $readers -Force

    # ---- Updated while somebody reads it ----------------------------------------------------------------------------
    $program = (Wait-Program $program).ProcessId
    Assert $program "the program is open again"
    $readers = Install-Waiting "update-read"
    Assert (Wait-Program $program) "the program is open again"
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
    Assert-OthersWait

    # ---- Removed while somebody reads it, and installed again -------------------------------------------------------
    $readers = Open-OthersWindow -share "Read"
    Invoke-Msi "uninstall-read" @("/x", "`"$msi`"") -good 3010
    foreach ($p in $readers) { Assert (-not $p.HasExited) "$($p.Name), in the window of who reads the program, is still open" }
    Assert (Test-Path $Exe) "the file is still there"
    Assert-Detected "1 " $NextVersion "for Intune it was removed"
    Stop-Process -InputObject $readers -Force
    Invoke-Msi "install-again" @("/i", "`"$msi`"")
    Assert-Installed $NextVersion
    Assert-OthersWait

    # ---- What waited never took its place ---------------------------------------------------------------------------
    # The number is the new one and the program is the old one. Windows Installer alone would find nothing to do.
    Close-Program
    Move-File $old $Exe
    Remove-Item "$Key\Updater" -Recurse -ErrorAction SilentlyContinue
    Start-ScheduledTask -TaskPath $Tasks -TaskName "AtlasScreenShot-Updater"
    Assert (Wait-For { (Get-Updater).State -in "installed", "failed" -and -not (Get-Process AtlasUpdate -ErrorAction SilentlyContinue) } 180) "the update ended"
    Assert-Settled $NextVersion
    Remove-Everything

    # ---- Another one fails over the one that waits --------------------------------------------------------------------
    # Windows Installer puts the program of before back, and last in the list. The new version would never arrive.
    Invoke-Msi "install-under" @("/i", "`"$first`"")
    $readers = Install-Waiting "update-under"
    Invoke-Msi "broken-over" @("/i", "`"$breaks`"") -good 1603
    Stop-Process -InputObject $readers -Force
    $s = Get-Status
    Assert ("$($s.version) $($s.versionAfterRestart)" -eq "$Version ") "it knows that nothing comes with the restart ($($s.version) $($s.versionAfterRestart))"
    Assert (-not (@(Get-Moves) -match "Atlas ScreenShot\\AtlasScreenShot\.exe")) "Windows is not going to delete the program when it starts"
    Assert-OthersWait
    foreach ($bits in 64, 32) {
        $a = Invoke-Intune "Detect-AtlasScreenShotHealth" "-MinVersion", $NextVersion $bits
        Assert ($a.Code -eq 1 -and $a.Said -eq "Non-compliant: version $Version is older than $NextVersion.") "the health check asks for the remediation, in $bits bits"
    }
    # The release that comes after a pilot has the same number and is another package. For Windows Installer it is new here.
    $pilot = (Get-Installed).PSChildName
    Start-Releases $Again $NextVersion
    $a = Invoke-Intune "Remediate-AtlasScreenShot" "-TimeoutMinutes", "5"
    Assert ($a.Code -eq 0 -and $a.Said -eq "Atlas ScreenShot updated from $Version to $NextVersion.") "the remediation installs it"
    Assert (Wait-For { -not (Get-Process AtlasUpdate -ErrorAction SilentlyContinue) } 60) "the update ended"
    Assert-Settled $NextVersion
    Assert ((Get-Installed).PSChildName -ne $pilot) "it is the other package"
    Remove-Everything

    # ---- Windows starts again ---------------------------------------------------------------------------------------
    Invoke-Msi "install-first" @("/i", "`"$first`"")
    $readers = Install-Waiting "update-before"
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
