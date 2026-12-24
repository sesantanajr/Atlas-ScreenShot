<#
.SYNOPSIS
    Remediation script of Microsoft Intune: updates Atlas ScreenShot now, without windows.
.NOTES
    Runs as the system. The program downloads the new version, checks it and hands the installer to a helper, so the
    process started here ends before the installation does. How it went is written in
    HKLM\Software\AtlasScreenShot\Updater, and the version of the program says the rest.
#>
[CmdletBinding()]
param(
    [ValidateRange(1, 60)]
    [int]$TimeoutMinutes = 20
)

# The same folder in 32 and in 64 bits. ProgramFiles is not.
$exe = Join-Path $env:ProgramW6432 "Atlas ScreenShot\AtlasScreenShot.exe"
if (-not (Test-Path $exe)) {
    Write-Error "Atlas ScreenShot is not installed. Deploy the MSI first."
    exit 1
}

function Get-AtlasVersion {
    try { [version](Get-Item $exe -ErrorAction Stop).VersionInfo.ProductVersion } catch { $null }
}

# A 32-bit PowerShell only sees what the program wrote when it asks for the registry of 64 bits.
function Get-UpdaterStatus {
    $key = [Microsoft.Win32.RegistryKey]::OpenBaseKey("LocalMachine", "Registry64").OpenSubKey("Software\AtlasScreenShot\Updater")
    if (-not $key) { return }
    $status = @{}
    foreach ($name in $key.GetValueNames()) { $status[$name] = $key.GetValue($name) }
    $status
}

$before = Get-AtlasVersion
$started = (Get-Date).ToUniversalTime().AddSeconds(-2)
$limit = (Get-Date).AddMinutes($TimeoutMinutes)
$p = Start-Process -FilePath $exe -ArgumentList "--update", "--silent" -PassThru -WindowStyle Hidden
# With -Wait, Windows PowerShell also waits for the helper, for as long as Windows takes to install something else. The exit
# code is only kept for whoever has the handle.
[void]$p.Handle
[void]$p.WaitForExit($TimeoutMinutes * 60000)
do {
    $status = Get-UpdaterStatus
    $ran = [datetime]::MinValue
    if ($status) {
        [void][datetime]::TryParse("$($status.LastRunUtc)", [cultureinfo]::InvariantCulture, [System.Globalization.DateTimeStyles]::RoundtripKind, [ref]$ran)
    }
    $answered = $status -and $ran.ToUniversalTime() -ge $started
    $working = -not $answered -or $status.State -in @("checking", "downloading", "waiting", "installing")
    # Without administrator rights nothing is written there: the answer is the exit code.
    if (-not $answered -and $p.ExitCode -ne 0) { break }
    if ($working) { Start-Sleep -Seconds 3 }
} while ($working -and (Get-Date) -lt $limit)

# What is there was written before, and says nothing about now.
if (-not $answered) { $status = @{ State = "no answer" } }

$after = Get-AtlasVersion
if ($before -and $after -and $after -gt $before) {
    Write-Output "Atlas ScreenShot updated from $before to $after."
    exit 0
}
if ($status.State -eq "up-to-date") {
    Write-Output "Atlas ScreenShot $after is already up to date."
    exit 0
}
# With the same file as before: another program was reading it, and the message says that Windows has to restart.
if ($status.State -eq "installed") {
    Write-Output "Atlas ScreenShot $($status.Version) is installed. $($status.Message)"
    exit 0
}

$logs = Join-Path $env:WINDIR "System32\config\systemprofile\AppData\Local\AtlasScreenShot\Logs"
$said = @("$($status.State) $($status.Version)".Trim(), "$($status.Message)".TrimEnd(".")) -ne "" -join " - "
Write-Output "The update did not finish (before=$before, after=$after, exit code $($p.ExitCode)). Updater: $said. Logs: $logs"
exit 1
