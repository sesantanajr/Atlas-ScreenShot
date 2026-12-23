# What the tests of the installation share. They install, update and remove Atlas ScreenShot for real, create a user and
# trust a certificate, so they only run on a computer that is thrown away afterwards, such as the ones of GitHub.
$ErrorActionPreference = "Stop"
if ($env:CI -ne "true") { throw "These tests change the whole computer. They only run where CI=true." }

$Repository = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent
$Exe = Join-Path $env:ProgramFiles "Atlas ScreenShot\AtlasScreenShot.exe"
$Key = "HKLM:\Software\AtlasScreenShot"
$Policies = "HKLM:\Software\Policies\AtlasScreenShot"
$Tasks = "\AtlasScreenShot\"
# The setup only opens the program where somebody is signed in, which is never the session of the services.
$Session = (Get-Process -Id $PID).SessionId
$Work = Join-Path ($env:RUNNER_TEMP ?? [System.IO.Path]::GetTempPath()) "atlas-install-tests"
$Logs = Join-Path $Work "logs"
New-Item -ItemType Directory -Path $Logs -Force | Out-Null

function Assert($ok, [string]$fact) {
    if (-not $ok) { throw "It is not true that $fact" }
    Write-Host "  ok  $fact"
}

# ---- Installer ------------------------------------------------------------------------------------------------------

function Get-Installed {
    Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*" -ErrorAction SilentlyContinue |
        Where-Object { $_.PSObject.Properties["DisplayName"] -and $_.DisplayName -eq "Atlas ScreenShot" }
}

function Invoke-Msi([string]$name, [string[]]$arguments) {
    $log = Join-Path $Logs "$name.log"
    $p = Start-Process msiexec.exe -ArgumentList ($arguments + @("/qn", "/norestart", "/l*v", "`"$log`"")) -Wait -PassThru
    if ($p.ExitCode -notin 0, 3010) {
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

# Windows Installer may still be working after whoever called it is gone.
function Wait-Setup([datetime]$since, [int]$minutes = 12) {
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
    Assert ($seconds -le 60) "Windows Installer did not need more than a minute ($seconds s)"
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

# The one that was open takes a moment to leave after it is asked to.
function Close-Program {
    Start-Process $Exe -ArgumentList "--quit" -Wait
    Wait-Process -Name AtlasScreenShot -Timeout 20 -ErrorAction SilentlyContinue
}

# Opens the program as if this person had never used it. Returns its number, or 0 where nobody is signed in.
function Open-Program([string]$settings = "{}") {
    if ($Session -eq 0) {
        Write-Host "::notice::Nobody is signed in on this computer, so what happens to an open program was not tested."
        return 0
    }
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

function Assert-Reopened([int]$before, [string]$version) {
    if (-not $before) { return }
    $end = (Get-Date).AddMinutes(1)
    while (-not ($p = Get-Program $before) -and (Get-Date) -lt $end) { Start-Sleep -Milliseconds 500 }
    Assert $p "the program is open again, without anybody opening it"
    # What somebody waits for. It also appears in the page of the run.
    $away = [int]($p.CreationDate - $script:Began).TotalSeconds
    Write-Host "::notice::$version was open $away s after Windows Installer began."
    Assert ($away -le 60) "nobody was without the program for more than a minute ($away s)"
    Start-Sleep -Seconds 3
    $now = Get-Process -Id $p.ProcessId -ErrorAction SilentlyContinue
    Assert ($now -and $now.MainModule.FileVersionInfo.ProductVersion -eq $version) "it stays open, and it is $version"
}

# ---- Releases -------------------------------------------------------------------------------------------------------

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
    $script:Server = Start-Process node -PassThru -WindowStyle Hidden -RedirectStandardOutput $out -ArgumentList @(
        "`"$PSScriptRoot\server.mjs`"", "`"$((Resolve-Path $folder).Path)`"", $version, "`"$pfx`"", $script:Password)
    $end = (Get-Date).AddSeconds(30)
    while (-not (Select-String -Path $out -Pattern "ready" -Quiet) -and (Get-Date) -lt $end) { Start-Sleep -Milliseconds 300 }
    New-Item -Path $Policies -Force | Out-Null
    Set-ItemProperty -Path $Policies -Name "CustomUpdateUrl" -Value "https://localhost:8443/atlas"
    Write-Host "Serving $version from $folder"
}

function Stop-Releases {
    if ($script:Server) { Stop-Process -Id $script:Server.Id -Force -ErrorAction SilentlyContinue }
    $script:Server = $null
}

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

# What somebody would look for after a failure. tools/ci.mjs takes it to the page of the run.
function Show-Evidence {
    Write-Host "---- Session $Session. Installed: $((Get-Installed).DisplayVersion -join ', ')"
    Write-Host "updater: $(Get-Updater | Select-Object * -ExcludeProperty PS* | ConvertTo-Json -Compress)"
    Get-ScheduledTask -TaskPath $Tasks -ErrorAction SilentlyContinue | ForEach-Object {
        Write-Host "$($_.TaskName): $($_.State), last result $(($_ | Get-ScheduledTaskInfo).LastTaskResult)"
    }
    Get-CimInstance Win32_Process -Filter "Name = 'AtlasScreenShot.exe' OR Name = 'AtlasGuardian.exe' OR Name = 'msiexec.exe'" |
        ForEach-Object { Write-Host "open: $($_.ProcessId) in session $($_.SessionId): $($_.CommandLine)" }
    # Of the system and of this person: what the program wrote, and where the installations stopped.
    $profiles = "$env:WINDIR\System32\config\systemprofile\AppData\Local", $env:LOCALAPPDATA
    $written = $profiles | ForEach-Object { Get-ChildItem "$_\AtlasScreenShot\Logs" -File -ErrorAction SilentlyContinue }
    foreach ($f in @($written) + @(Get-ChildItem $Logs -File) | Sort-Object LastWriteTime) {
        Write-Host "---- $($f.FullName)"
        if ($f.Name -match "^(msi-update|install|repair|uninstall)") {
            Select-String -Path $f.FullName -Pattern "Return value 3|: Error \d+|-- .*(failed|successfully)" -Context 6 |
                Select-Object -Last 3 | ForEach-Object { Write-Host (($_.Context.PreContext + $_.Line) -join "`n") }
        } else {
            Get-Content $f.FullName -Tail 25 | ForEach-Object { Write-Host $_ }
        }
    }
    Write-Host "----"
}

# ---- What has to be true --------------------------------------------------------------------------------------------

function Assert-Installed([string]$version) {
    $all = @(Get-Installed)
    Assert ($all.Count -eq 1 -and $all[0].DisplayVersion -eq $version) "only $version is installed (found: $($all.DisplayVersion -join ', '))"
    Assert ((Get-Item $Exe).VersionInfo.ProductVersion -eq $version) "the program is $version"
    Assert ((Get-Status).version -eq $version) "the program answers"
    $root = Get-ItemProperty $Key
    Assert ("$($root.PSObject.Properties['MaintenanceMode'].Value)" -ne "1") "the computer is not in maintenance"
}

# What 2.x leaves in place.
function Assert-Settled([string]$version) {
    Assert-Installed $version
    Assert ($null -ne (Get-ItemProperty $Key).LastSetupUtcTicks) "the time of the installation was written"
    $u = Get-Task "Updater"
    Assert ($u -and $u.Principal.UserId -in "SYSTEM", "S-1-5-18", "NT AUTHORITY\SYSTEM") "the task of the updates runs as the system"
    Assert ($u.Actions[0].Arguments -eq "--update --silent") "the task of the updates has the expected command"
    $g = Get-Task "Guardian"
    Assert ($g -and $g.Actions[0].Execute.Trim('"') -eq $Exe) "the task that opens the program is there"
    $files = Get-ChildItem (Split-Path $Exe) -Recurse -File | ForEach-Object { $_.FullName.Substring((Split-Path $Exe).Length + 1) }
    Assert ($files.Count -eq 8) "nothing of the previous version stayed in the folder ($($files -join ', '))"
}

function Remove-Everything {
    & "$Repository\packaging\intune\Uninstall-AtlasScreenShot.ps1" -LogPath (Join-Path $Logs "uninstall.log")
    Assert ($LASTEXITCODE -eq 0) "it can be removed"
    Assert-Removed
}

function Assert-Removed {
    Assert (-not (Get-Installed) -and -not (Test-Path $Exe)) "nothing is installed"
    Assert (-not (Get-Process AtlasScreenShot -ErrorAction SilentlyContinue)) "nothing stayed open"
    Assert (-not (Get-ScheduledTask -TaskPath $Tasks -ErrorAction SilentlyContinue)) "no task stayed behind"
    $run = Get-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run"
    Assert (-not $run.PSObject.Properties["AtlasScreenShot"]) "it does not start with Windows anymore"
}
