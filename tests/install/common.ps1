# What the tests of the installation share. They install, update and remove Atlas ScreenShot for real, create a user and
# trust a certificate, so they only run on a computer that is thrown away afterwards, such as the ones of GitHub.
$ErrorActionPreference = "Stop"
if ($env:CI -ne "true") { throw "These tests change the whole computer. They only run where CI=true." }

$Repository = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$Exe = Join-Path $env:ProgramFiles "Atlas ScreenShot\AtlasScreenShot.exe"
$Key = "HKLM:\Software\AtlasScreenShot"
$Policies = "HKLM:\Software\Policies\AtlasScreenShot"
$Tasks = "\AtlasScreenShot\"
# The setup only opens the program where somebody is signed in, which is never the session of the services. Without anybody
# there, most of these tests would pass and say nothing.
$Session = (Get-Process -Id $PID).SessionId
if ($Session -eq 0) { throw "Nobody is signed in on this computer: what happens to an open program cannot be tested." }
$Work = Join-Path ($env:RUNNER_TEMP ?? [System.IO.Path]::GetTempPath()) "atlas-install-tests"
$Logs = Join-Path $Work "logs"
New-Item -ItemType Directory -Path $Logs -Force | Out-Null

function Assert($ok, [string]$fact) {
    if (-not $ok) { throw "It is not true that $fact" }
    Write-Host "  ok  $fact"
}

# True as soon as it is true, for as long as a person would wait.
function Wait-For([scriptblock]$fact, [int]$seconds = 15) {
    $end = (Get-Date).AddSeconds($seconds)
    while (-not ($r = & $fact) -and (Get-Date) -lt $end) { Start-Sleep -Milliseconds 250 }
    [bool]$r
}

# An antivirus reads what has just been written, and for a moment nobody can change its name.
function Move-File([string]$from, [string]$to) {
    Assert (Wait-For { try { [System.IO.File]::Move($from, $to, $true); $true } catch { $false } }) "$(Split-Path $to -Leaf) is in its place"
}

# ---- Installer ------------------------------------------------------------------------------------------------------

function Get-Installed {
    Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*" -ErrorAction SilentlyContinue |
        Where-Object { $_.PSObject.Properties["DisplayName"] -and $_.DisplayName -eq "Atlas ScreenShot" }
}

# On Windows for Arm, what translates the programs for Intel and AMD reads each one for a moment after it ran for the first
# time. If the setup replaces it right then, the new one takes its place all the same, and the code is 3010 instead of 0.
$Translates = [bool](Get-Service XtaCache -ErrorAction SilentlyContinue)
function Test-Code([int]$code, [int[]]$good) { $code -in $good -or ($Translates -and $code -eq 3010 -and 0 -in $good) }

# 3010 = done, and the old file goes away when Windows starts again.
function Invoke-Msi([string]$name, [string[]]$arguments, [int[]]$good = 0) {
    $log = Join-Path $Logs "$name.log"
    $p = Start-Process msiexec.exe -ArgumentList ($arguments + @("/qn", "/norestart", "/l*v", "`"$log`"")) -Wait -PassThru
    if ($p.ExitCode -ne 0) { Write-Host "  $name ended with code $($p.ExitCode)" }
    if (-not (Test-Code $p.ExitCode $good)) {
        Select-String -Path $log -Pattern "Return value 3|Error " -Context 2, 2 | Select-Object -First 30 | Out-Host
        throw "$name ended with code $($p.ExitCode)"
    }
}

function Get-Task([string]$name) {
    Get-ScheduledTask -TaskPath $Tasks -TaskName "AtlasScreenShot-$name" -ErrorAction SilentlyContinue
}

# The answer of the program to --status, or nothing.
function Get-Status {
    $out = Join-Path $Work "status.json"
    $p = Start-Process $Exe -ArgumentList "--status" -Wait -PassThru -RedirectStandardOutput $out
    if ($p.ExitCode -eq 0) { Get-Content $out -Raw | ConvertFrom-Json }
}

# What the person had chosen, as the installed program reads it. The options of the computer are others.
function Get-Choices {
    $s = Get-Status
    "$($s.language) $($s.themeMode) $($s.accentColor) $($s.defaultCaptureMode)"
}

function Assert-Choices([string]$expected) {
    $found = Get-Choices
    Assert ($found -eq $expected) "the choices of the person were kept ($found)"
}

function Get-Updater { Get-ItemProperty "$Key\Updater" -ErrorAction SilentlyContinue }

# New-Item -Force would empty a key that already exists.
function Set-Policy([string]$name, $value) {
    if (-not (Test-Path $Policies)) { New-Item -Path $Policies -Force | Out-Null }
    Set-ItemProperty -Path $Policies -Name $name -Value $value -Type ($value -is [int] ? "DWord" : "String")
}

# What the program and Windows Installer wrote: in these tests, as the system and as this person.
function Get-Logs {
    # The ones of the system, of the person and, up to 1.2.6, of an administrator.
    $homes = "$env:WINDIR\System32\config\systemprofile\AppData\Local", $env:LOCALAPPDATA, $env:ProgramData
    $folders = @($Logs) + ($homes | ForEach-Object { "$_\AtlasScreenShot\Logs" })
    Get-ChildItem $folders -File -ErrorAction SilentlyContinue | Sort-Object LastWriteTime
}
function Test-OfSetup($log) { $log.Name -match "^(msi-update|install|update|repair|uninstall)" }
# What the program writes when it is asked to close and does not. policies.ps1 makes it happen.
$Refusal = "a request to close was refused"

# What Windows Installer did about the files in use, and when. It goes to the page of the run, which everybody can read.
# $InUse says whether it found any.
function Show-FilesInUse([datetime]$since) {
    $script:InUse = $false
    $steps = "AskToClose|AskAgain|InstallValidate|InstallInitialize|InstallFinalize"
    foreach ($log in Get-Logs | Where-Object { (Test-OfSetup $_) -and $_.LastWriteTime -ge $since }) {
        $found = Select-String -Path $log.FullName -Pattern "RESTART MANAGER|Info 1603|critical application|is returning|Doing action: ($steps)\s*$"
        $lines = $found | ForEach-Object { $_.Line.Trim() -replace "^MSI \((.)\) \(\S+\) \[(.+?)\]:", '$1 $2' -replace "RESTART MANAGER", "RM" }
        if ($lines -match "RM: Will attempt to shut down|Info 1603") { $script:InUse = $true }
        $text = (@($log.Name) + @($lines)) -join "`n" -replace "%", "%25" -replace "`n", "%0A"
        Write-Host "::notice::$text"
    }
}

# For how long Windows Installer looked for programs that use the files, in milliseconds: the longest time, since the
# version that leaves looks too. If one of them is still open, it asks every program of the computer, one by one.
function Get-LongestLook([datetime]$since) {
    $looks = foreach ($log in Get-Logs | Where-Object { (Test-OfSetup $_) -and $_.LastWriteTime -ge $since }) {
        $steps = @(Select-String -Path $log.FullName -Pattern "\[(\d+):(\d+):(\d+):(\d+)\]: Doing action: (\w+)" | ForEach-Object {
            $g = $_.Matches[0].Groups
            @{ Name = $g[5].Value; At = [timespan]::new(0, $g[1].Value, $g[2].Value, $g[3].Value, $g[4].Value).TotalMilliseconds }
        })
        for ($i = 0; $i -lt $steps.Count - 1; $i++) {
            if ($steps[$i].Name -ne "InstallValidate") { continue }
            $took = $steps[$i + 1].At - $steps[$i].At
            # Past midnight.
            $took -lt 0 ? $took + 86400000 : $took
        }
    }
    if ($null -eq $looks) { throw "No log says for how long Windows Installer looked at the files." }
    [int]($looks | Measure-Object -Maximum).Maximum
}

# What Windows Installer answered to whoever called it. Its event says 0 also when Windows has to start again (3010), and
# then everything seems fine. Intune would tell the person to do it.
function Get-Answer([datetime]$since) {
    $log = Get-Logs | Where-Object { (Test-OfSetup $_) -and $_.LastWriteTime -ge $since } | Select-Object -Last 1
    if ($log) {
        Select-String -Path $log.FullName -Pattern "MainEngineThread is returning (\d+)" | Select-Object -Last 1 |
            ForEach-Object { $_.Matches[0].Groups[1].Value }
    }
}

# Windows Installer may still be working after whoever called it is gone. 0 = it worked. 1603 = it failed.
function Wait-Setup([datetime]$since, [int]$expected = 0, [int]$minutes = 5) {
    $end = (Get-Date).AddMinutes($minutes)
    do {
        Start-Sleep -Seconds 2
        # 1033 = installed, with its result; 1034 = removed.
        $done = Get-WinEvent -FilterHashtable @{ LogName = "Application"; ProviderName = "MsiInstaller"; Id = 1033; StartTime = $since } -ErrorAction SilentlyContinue |
            Select-Object -First 1
    } while (-not $done -and (Get-Date) -lt $end)
    if (-not $done) { throw "No installation ended in $minutes minutes. Updater: $((Get-Updater) | Out-String)" }
    # While Windows Installer works, the person is without the program. 1040 = it began.
    $began = Get-WinEvent -FilterHashtable @{ LogName = "Application"; ProviderName = "MsiInstaller"; Id = 1040; StartTime = $since } |
        Sort-Object TimeCreated | Select-Object -First 1
    $script:Began = $began.TimeCreated
    $seconds = [int]($done.TimeCreated - $script:Began).TotalSeconds
    # The last line comes after the event.
    Assert (Wait-For { Get-Answer $since } 30) "a log says how it ended"
    Show-FilesInUse $since
    $answer = Get-Answer $since
    Assert ($answer -and (Test-Code $answer $expected)) "Windows Installer answered $expected ($answer)"
    Assert ($seconds -le 30) "Windows Installer did not need more than half a minute ($seconds s)"
    # The last steps of the program that started it.
    Start-Sleep -Seconds 5
    $done.Message -replace "\s+", " "
}

# ---- Program that is open --------------------------------------------------------------------------------------------

# The copy that is beside the clock, but not this one. The setup starts others, which end in a moment.
function Get-Program([int]$except) {
    Get-CimInstance Win32_Process -Filter "Name = 'AtlasScreenShot.exe'" |
        Where-Object { $_.SessionId -eq $Session -and $_.ProcessId -ne $except -and $_.CommandLine -match "--background" } |
        Select-Object -First 1
}

# Another copy, if one opens in a minute.
function Wait-Program([int]$except) {
    $end = (Get-Date).AddMinutes(1)
    while (-not ($p = Get-Program $except) -and (Get-Date) -lt $end) { Start-Sleep -Milliseconds 500 }
    $p
}

# The one that was open takes a moment to leave after it is asked to. Where a policy does not let it close, it does so
# because of the mark of the setup. An administrator who closes it lets everybody do the same for a moment, and what comes
# next would be easier than it is for the people who use it.
function Close-Program {
    Set-ItemProperty $Key -Name "MaintenanceMode" -Value "1"
    Start-Process $Exe -ArgumentList "--quit" -Wait
    Wait-Process -Name AtlasScreenShot -Timeout 20 -ErrorAction SilentlyContinue
    Remove-ItemProperty $Key -Name "MaintenanceMode", "MaintenanceUntilUtcTicks" -ErrorAction SilentlyContinue
}

# Opens the program as if this person had never used it. Returns its number.
function Open-Program([string]$settings = "{}") {
    Close-Program
    $folder = Join-Path $env:APPDATA "AtlasScreenShot"
    Remove-Item $folder -Recurse -Force -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Path $folder -Force | Out-Null
    Set-Content (Join-Path $folder "settings.json") $settings
    $p = Start-Process $Exe -ArgumentList "--background" -PassThru
    Start-Sleep -Seconds 4
    Assert (-not $p.HasExited) "the program opens beside the clock"
    $p.Id
}

# What somebody sees after asking for it.
function Assert-Window {
    $end = (Get-Date).AddSeconds(30)
    while (-not ($p = Get-Process AtlasScreenShot -ErrorAction SilentlyContinue | Where-Object MainWindowTitle) -and (Get-Date) -lt $end) { Start-Sleep -Milliseconds 300 }
    Assert $p "the window of the program is open"
}

function Assert-Reopened([int]$before, [string]$version) {
    $p = Wait-Program $before
    Assert $p "the program is open again, without anybody opening it"
    # What somebody waits for. It also appears in the page of the run.
    $away = [int]($p.CreationDate - $script:Began).TotalSeconds
    Write-Host "::notice::$version was open $away s after Windows Installer began."
    Assert ($away -le 30) "nobody was without the program for more than half a minute ($away s)"
    Start-Sleep -Seconds 3
    $now = Get-Process -Id $p.ProcessId -ErrorAction SilentlyContinue
    Assert ($now -and $now.MainModule.FileVersionInfo.ProductVersion -eq $version) "it stays open, and it is $version"
}

# ---- Others ---------------------------------------------------------------------------------------------------------

# The window of commands of somebody else. One program is reading a file of Atlas, as an inventory or a script of the
# company would, and the other one has nothing to do with it. When Windows closes the first, everything in the window goes.
# With "Read", which is what Get-FileHash and most programs ask for, the file cannot be replaced while they read it. With
# -asSystem it is an agent of the company, where nobody is signed in and there is no window.
function Open-OthersWindow([string]$file = $Exe, [string]$share = "ReadWrite, Delete", [switch]$asSystem) {
    $ids = Join-Path $Work "others.txt"
    Remove-Item $ids -ErrorAction SilentlyContinue
    $commands = @"
`$file = [System.IO.File]::Open('$file', 'Open', 'Read', '$share')
`$other = Start-Process ping.exe -NoNewWindow -PassThru -ArgumentList '-n', '1800', '127.0.0.1'
Set-Content '$ids.new' `$PID, `$other.Id
Move-Item '$ids.new' '$ids'
Start-Sleep -Seconds 1800
"@
    $code = [Convert]::ToBase64String([System.Text.Encoding]::Unicode.GetBytes($commands))
    if ($asSystem) {
        $action = New-ScheduledTaskAction -Execute (Get-Command pwsh).Source -Argument "-NoProfile -EncodedCommand $code"
        Register-ScheduledTask -TaskName "AtlasCiReader" -Action $action -User "SYSTEM" -Force | Out-Null
        Start-ScheduledTask -TaskName "AtlasCiReader"
    }
    else { Start-Process pwsh -ArgumentList "-NoProfile", "-EncodedCommand", $code -WindowStyle Minimized }
    Assert (Wait-For { Test-Path $ids } 90) "somebody else is reading $(Split-Path $file -Leaf)"
    Get-Process -Id (Get-Content $ids)
}

# ---- Releases -------------------------------------------------------------------------------------------------------

$Address = "https://localhost:8443/atlas"

# Serves a folder as if it were the latest release, to the installed version, whatever it is.
function Start-Releases([string]$folder, [string]$version) {
    Stop-Releases
    $pfx = Join-Path $Work "server.pfx"
    if (-not (Test-Path $pfx)) {
        $script:Password = [guid]::NewGuid().ToString("N")
        $c = New-SelfSignedCertificate -DnsName "localhost" -CertStoreLocation "Cert:\LocalMachine\My"
        [void](Export-PfxCertificate -Cert $c -FilePath $pfx -Password (ConvertTo-SecureString $script:Password -AsPlainText -Force))
        $cer = Join-Path $Work "server.cer"
        [void](Export-Certificate -Cert $c -FilePath $cer)
        [void](Import-Certificate -FilePath $cer -CertStoreLocation "Cert:\LocalMachine\Root")
    }
    $out = Join-Path $Logs "server-$version-$([guid]::NewGuid().ToString('N').Substring(0, 6)).log"
    $script:ServerLog = $out
    $script:Server = Start-Process node -PassThru -WindowStyle Hidden -RedirectStandardOutput $out -ArgumentList @(
        "`"$PSScriptRoot\server.mjs`"", "`"$((Resolve-Path $folder).Path)`"", $version, "`"$pfx`"", $script:Password)
    $end = (Get-Date).AddSeconds(30)
    while (-not (Select-String -Path $out -Pattern "ready" -Quiet) -and (Get-Date) -lt $end) { Start-Sleep -Milliseconds 300 }
    Set-Policy "CustomUpdateUrl" $Address
    Write-Host "Serving $version from $folder"
}

function Stop-Releases {
    if ($script:Server) { Stop-Process -Id $script:Server.Id -Force -ErrorAction SilentlyContinue }
    $script:Server = $null
}

# What somebody would look for after a failure. tools/ci.mjs takes it to the page of the run.
function Show-Evidence {
    Write-Host "---- Session $Session. Installed: $((Get-Installed).DisplayVersion -join ', ')"
    foreach ($k in $Key, "$Key\Updater", "HKCU:\Software\AtlasScreenShot") {
        Write-Host "${k}: $(Get-ItemProperty $k -ErrorAction SilentlyContinue | Select-Object * -ExcludeProperty PS* | ConvertTo-Json -Compress)"
    }
    Get-ScheduledTask -TaskPath $Tasks -ErrorAction SilentlyContinue | ForEach-Object {
        Write-Host "$($_.TaskName): $($_.State), last result $(($_ | Get-ScheduledTaskInfo).LastTaskResult)"
    }
    Get-CimInstance Win32_Process -Filter "Name = 'AtlasScreenShot.exe' OR Name = 'AtlasGuardian.exe' OR Name = 'msiexec.exe'" |
        ForEach-Object { Write-Host "open: $($_.ProcessId) in session $($_.SessionId): $($_.CommandLine)" }
    # What the program wrote, and where the installations stopped.
    foreach ($f in Get-Logs) {
        Write-Host "---- $($f.FullName)"
        if (Test-OfSetup $f) {
            Select-String -Path $f.FullName -Pattern "Return value 3|: Error \d+|-- .*(failed|successfully)" -Context 6 |
                Select-Object -Last 3 | ForEach-Object { Write-Host (($_.Context.PreContext + $_.Line) -join "`n") }
        } else {
            Get-Content $f.FullName -Tail 25 | ForEach-Object { Write-Host $_ }
        }
    }
    Write-Host "----"
}

# ---- What has to be true --------------------------------------------------------------------------------------------

$Manager = "HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager"
$Moves = "PendingFileRenameOperations"

# What Windows is going to do when it starts: each file and its new name, or a blank if it only goes away.
function Get-Moves {
    $all = @((Get-ItemProperty $Manager).$Moves)
    for ($i = 0; $i -lt $all.Count - 1; $i += 2) { "$($all[$i]) > $($all[$i + 1])" }
}

function Assert-Installed([string]$version) {
    $all = @(Get-Installed)
    Assert ($all.Count -eq 1 -and $all[0].DisplayVersion -eq $version) "only $version is installed (found: $($all.DisplayVersion -join ', '))"
    Assert ((Get-Item $Exe).VersionInfo.ProductVersion -eq $version) "the program is $version"
    Assert ((Get-Status).version -eq $version) "the program answers"
    # Whoever lets go of the file after Windows Installer has finished changes nothing. The versions before 2.0.2 leave the
    # list as an installation that failed made it.
    $about = @(Get-Moves) -match "Atlas ScreenShot\\AtlasScreenShot\.exe"
    if ([version]$version -ge "2.0.2") { Assert (-not $about) "Windows is not going to delete or replace the program when it starts ($($about -join '; '))" }
    $root = Get-ItemProperty $Key
    Assert ("$($root.PSObject.Properties['MaintenanceMode'].Value)" -ne "1") "the computer is not in maintenance"
    Assert (-not $root.PSObject.Properties["MaintenanceUntilUtcTicks"]) "nobody else is let close the program"
}

$StartMenu = "$env:ProgramData\Microsoft\Windows\Start Menu\Programs\Atlas ScreenShot"
$DesktopLink = "$env:PUBLIC\Desktop\Atlas ScreenShot.lnk"

# What 2.x leaves in place.
function Assert-Settled([string]$version, [bool]$onDesktop = $true) {
    Assert-Installed $version
    Assert (Test-Path "$StartMenu\Atlas ScreenShot.lnk") "it is in the Start menu"
    Assert ((Test-Path $DesktopLink) -eq $onDesktop) "the shortcut on the desktop is as it was chosen"
    Assert ($null -ne (Get-ItemProperty $Key).LastSetupUtcTicks) "the time of the installation was written"
    $u = Get-Task "Updater"
    Assert ($u -and $u.Principal.UserId -in "SYSTEM", "S-1-5-18", "NT AUTHORITY\SYSTEM") "the task of the updates runs as the system"
    # The versions before 2.0.2 did not say that it was the task.
    $command = [version]$version -ge [version]"2.0.2" ? "--update --silent --by-task" : "--update --silent"
    Assert ($u.Actions[0].Arguments -eq $command) "the task of the updates has the expected command"
    $g = Get-Task "Guardian"
    Assert ($g -and $g.Actions[0].Execute.Trim('"') -eq $Exe) "the task that opens the program is there"
    $files = Get-ChildItem (Split-Path $Exe) -Recurse -File | ForEach-Object { $_.FullName.Substring((Split-Path $Exe).Length + 1) }
    Assert ($files.Count -eq 8) "nothing of the previous version stayed in the folder ($($files -join ', '))"
}

# Intune has Windows PowerShell, and the commands of a Win32 app run in its 32-bit version. That one sees another Program Files
# and another registry. The answer is what Intune looks at: the code, what the script said and what it said of errors.
function Invoke-Intune([string]$script, [string[]]$arguments, [int]$bits = 32) {
    $folder = $bits -eq 32 ? "SysWOW64" : "System32"
    $errors = Join-Path $Work "errors.txt"
    $said = & "$env:WINDIR\$folder\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -ExecutionPolicy Bypass `
        -File "$Repository\packaging\intune\$script.ps1" @arguments 2> $errors
    $answer = [pscustomobject]@{ Code = $LASTEXITCODE; Said = $said -join "`n"; Errors = "$(Get-Content $errors -Raw)" }
    Write-Host "  $script, in $bits bits: $($answer.Code) $($answer.Said) $($answer.Errors)"
    $answer
}

# For Intune the program is there when the script ends with 0, says something and has no error to tell.
function Assert-Detected([string]$expected, [string]$wanted, [string]$fact) {
    foreach ($bits in 64, 32) {
        $a = Invoke-Intune "Detect-AtlasScreenShot" "-MinVersion", $wanted $bits
        Assert ("$($a.Code) $($a.Said)" -ceq $expected -and -not $a.Errors) "$fact, in $bits bits"
    }
}

function Remove-Everything {
    $a = Invoke-Intune "Uninstall-AtlasScreenShot" "-LogPath", (Join-Path $Logs "uninstall.log")
    Assert (Test-Code $a.Code 0) "it can be removed"
    Assert-Removed
}

function Assert-Removed {
    Assert (-not (Get-Installed) -and -not (Test-Path $Exe)) "nothing is installed"
    Assert (-not (Get-Process AtlasScreenShot -ErrorAction SilentlyContinue)) "nothing stayed open"
    Assert (-not (Get-ScheduledTask -TaskPath $Tasks -ErrorAction SilentlyContinue)) "no task stayed behind"
    Assert (-not (Test-Path $StartMenu) -and -not (Test-Path $DesktopLink)) "no shortcut stayed behind"
    $run = Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run"
    Assert (-not $run.PSObject.Properties["AtlasScreenShot"]) "it does not start with Windows anymore"
    Assert (-not (Test-Path $Key)) "nothing stayed in the registry of the computer"
}
