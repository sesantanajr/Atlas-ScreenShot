<#
.SYNOPSIS
    Installs the package with the scripts of Intune, checks what it left on the computer, updates it, and removes it.
#>
param(
    [Parameter(Mandatory)][string]$Release,
    [Parameter(Mandatory)][string]$Version,
    # A folder with the version that comes after it.
    [Parameter(Mandatory)][string]$Next,
    [Parameter(Mandatory)][string]$NextVersion
)
. "$PSScriptRoot\common.ps1"
Add-Type -Namespace Atlas -Name Pause -MemberDefinition @'
[DllImport("ntdll.dll")] public static extern int NtSuspendProcess(IntPtr process);
[DllImport("ntdll.dll")] public static extern int NtResumeProcess(IntPtr process);
'@

# Starts the updater the way the program does for somebody without administrator rights.
function Start-UpdaterAsStandardUser {
    $user = "atlasci"
    # With more than 14 characters, net user stops to ask whether that is really what one wants.
    $password = "Aa1!" + [guid]::NewGuid().ToString("N").Substring(0, 10)
    $name = { param($sid) (New-Object System.Security.Principal.SecurityIdentifier($sid)).Translate([System.Security.Principal.NTAccount]).Value.Split("\")[-1] }
    net user $user $password /add | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "the test user could not be created" }
    try {
        # Whoever is in Performance Log Users may run tasks without being signed in.
        net localgroup (& $name "S-1-5-32-559") $user /add | Out-Null
        Assert ((net localgroup (& $name "S-1-5-32-544")) -notcontains $user) "$user is not an administrator"
        $action = New-ScheduledTaskAction -Execute "$env:WINDIR\System32\schtasks.exe" -Argument "/run /tn ${Tasks}AtlasScreenShot-Updater"
        Register-ScheduledTask -TaskName "AtlasCiStart" -Action $action -User "$env:COMPUTERNAME\$user" -Password $password -RunLevel Limited | Out-Null
        Start-ScheduledTask -TaskName "AtlasCiStart"
        $end = (Get-Date).AddMinutes(2)
        do {
            Start-Sleep -Seconds 1
            $result = (Get-ScheduledTaskInfo -TaskName "AtlasCiStart").LastTaskResult
        } while ($result -in 267009, 267011 -and (Get-Date) -lt $end)
        Assert ($result -eq 0) "somebody without administrator rights can start the updater (result $result)"
    }
    finally {
        Unregister-ScheduledTask -TaskName "AtlasCiStart" -Confirm:$false -ErrorAction SilentlyContinue
        net user $user /delete | Out-Null
    }
}

try {
    Assert-Detected "1 " $Version "Intune knows that it is not there yet"
    $a = Invoke-Intune "Install-AtlasScreenShot" "-MsiPath", (Resolve-Path "$Release\Atlas-ScreenShot-$Version-x64.msi").Path, "-Language", "pt-BR",
        "-Theme", "Dark", "-Accent", "#3B82F6", "-PreventExit", "1", "-CompanyName", 'CI "Corp"', "-LogPath", (Join-Path $Logs "install.log")
    Assert (Test-Code $a.Code 0) "the script of Intune installs it"
    Assert-Settled $Version
    Assert-Detected "0 Detected Atlas ScreenShot $Version" $Version "Intune detects it"
    Assert-Detected "1 " "99.0.0" "an older version than the wanted one is not detected"
    foreach ($bits in 64, 32) {
        $a = Invoke-Intune "Detect-AtlasScreenShotHealth" "-MinVersion", $Version $bits
        Assert ($a.Code -eq 0 -and $a.Said -like "Compliant:*") "the health check is satisfied, in $bits bits"
    }

    $d = Get-ItemProperty "$Key\Defaults"
    $values = "$($d.DefaultLanguage) $($d.ThemeMode) $($d.AccentColor) $($d.PreventUserExit) $($d.CompanyName) $($d.JpegQuality)"
    Assert ($values -eq 'pt-BR Dark 3B82F6 1 CI "Corp" 94') "the options were written ($values)"
    $run = (Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run").AtlasScreenShot
    Assert ($run -eq "`"$Exe`" --background --at-logon") "it starts with Windows ($run)"

    # Anybody may ask for a repair, which runs as the system. It fixes the files, and that is all. Once in sixty times,
    # something of Windows was still reading the program that had just been installed.
    $elsewhere = Join-Path $Work "elsewhere"
    Set-Content (Join-Path (Split-Path $Exe) "LICENSE") "changed"
    Invoke-Msi "repair" @("/i", "`"$((Resolve-Path "$Release\Atlas-ScreenShot-$Version-x64.msi").Path)`"", "REINSTALL=ALL", "REINSTALLMODE=amus",
        "THEME=Light", "PREVENTEXIT=0", "INSTALLFOLDER=`"$elsewhere`"", "AtlasFolder=`"$elsewhere`"") -good 0, 3010
    Assert-Settled $Version
    Assert (-not (Test-Path $elsewhere)) "a repair cannot take the program to another folder"
    Assert ((Get-Content (Join-Path (Split-Path $Exe) "LICENSE") -Raw) -match "MIT") "a repair brings the files back"
    $d = Get-ItemProperty "$Key\Defaults"
    Assert ("$($d.ThemeMode) $($d.PreventUserExit)" -eq "Dark 1") "a repair does not change the options"

    # The newest version is the one that is installed.
    Start-Releases $Release $Version
    Start-UpdaterAsStandardUser
    $end = (Get-Date).AddMinutes(3)
    do { Start-Sleep -Seconds 1; $s = Get-Updater } while ((-not $s -or $s.State -in "checking", "") -and (Get-Date) -lt $end)
    Assert ($s.State -eq "up-to-date") "the updater says that there is nothing to do ($($s.State) $($s.Message))"
    foreach ($bits in 64, 32) {
        $a = Invoke-Intune "Remediate-AtlasScreenShot" "-TimeoutMinutes", "1" $bits
        Assert ($a.Code -eq 0 -and $a.Said -match "already up to date") "the remediation of Intune agrees, in $bits bits"
    }

    # A program that cannot do its work writes nothing, and what is there was written by the one of before.
    Start-Sleep -Seconds 3
    Move-File $Exe "$Exe.aside"
    try {
        Copy-Item "$env:WINDIR\System32\where.exe" $Exe
        $a = Invoke-Intune "Remediate-AtlasScreenShot" "-TimeoutMinutes", "1"
        Assert ($a.Code -eq 1 -and $a.Said -match "Updater: no answer") "the remediation does not believe an old answer"
    }
    finally { Move-File "$Exe.aside" $Exe }

    # Whoever deletes a task gets it back.
    [void](Invoke-Intune "Register-AtlasGuardianScheduledTask" "-Unregister")
    Assert (-not (Get-Task "Guardian")) "the task can be deleted"
    [void](Invoke-Intune "Register-AtlasGuardianScheduledTask")
    Assert-Settled $Version

    $others = Open-OthersWindow
    # This other one does not let the program be replaced while it reads it. The update waits, with Atlas open.
    $held = [System.IO.File]::Open($Exe, "Open", "Read", "Read")
    $reader = Start-ThreadJob -ArgumentList $held, "$Key\Updater" {
        param($held, $key)
        $end = (Get-Date).AddMinutes(4)
        do { Start-Sleep -Milliseconds 300; $s = Get-ItemProperty $key } while ($s.State -ne "waiting" -and (Get-Date) -lt $end)
        Start-Sleep -Seconds 3
        $held.Dispose()
        "$($s.State) $($s.Version) $($s.Message)"
    }
    Start-Releases $Next $NextVersion
    $a = Invoke-Intune "Remediate-AtlasScreenShot" "-TimeoutMinutes", "5"
    $waited = $reader | Receive-Job -Wait -AutoRemoveJob
    Assert ($waited -like "waiting $NextVersion Another program is reading*") "the update waited for who was reading the program ($waited)"
    Assert ($a.Code -eq 0 -and $a.Said -match "updated from $Version to $NextVersion") "the remediation of Intune updates it"
    Assert-Settled $NextVersion
    foreach ($p in $others) { Assert (-not $p.HasExited) "$($p.Name), in the window of somebody else, is still open" }
    Stop-Process -InputObject $others

    # Windows is installing something else, for as long as that takes. The remediation has its own limit, and says so.
    $later = (New-Item (Join-Path $Work "later") -ItemType Directory -Force).FullName
    $package = Join-Path $later "Atlas-ScreenShot-99.0.0-x64.msi"
    Copy-Item "$Next\Atlas-ScreenShot-$NextVersion-x64.msi" $package
    Set-Content (Join-Path $later "SHA256SUMS.txt") "$((Get-FileHash $package).Hash.ToLower())  $(Split-Path $package -Leaf)"
    Start-Releases $later "99.0.0"
    $turn = [System.Threading.Mutex]::new($false, "Global\_MSIExecute")
    Assert ($turn.WaitOne(60000)) "nobody is installing anything"
    try {
        $start = Get-Date
        $a = Invoke-Intune "Remediate-AtlasScreenShot" "-TimeoutMinutes", "1"
        $minutes = ((Get-Date) - $start).TotalMinutes
        Assert ($a.Code -eq 1 -and $a.Said -match "Updater: waiting 99.0.0") "the remediation says that the update waits for its turn"
        # Without a limit of its own it would wait for as long as this test does. Windows PowerShell needs more than a minute
        # only to open on a Windows 11 that has just started.
        Assert ($minutes -lt 5) "it did not take much longer than it was told to ($minutes minutes)"
        # Now somebody removes the program, and does not want it back.
        $helper = Get-Process AtlasUpdate
        [System.Diagnostics.Process]::EnterDebugMode()
        Assert ([Atlas.Pause]::NtSuspendProcess($helper.Handle) -eq 0) "the update does not look again for now"
    }
    finally { $turn.ReleaseMutex(); $turn.Dispose() }
    Remove-Everything
    [void][Atlas.Pause]::NtResumeProcess($helper.Handle)
    Assert ($helper.WaitForExit(120000)) "the update that was waiting gives up"
    Assert-Removed
}
catch { Show-Evidence; throw }
finally { Stop-Releases }
Write-Host "Installation of ${Version}: ok"
