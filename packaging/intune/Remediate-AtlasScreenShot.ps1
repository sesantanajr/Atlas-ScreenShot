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

$exe = Join-Path $env:ProgramFiles "Atlas ScreenShot\AtlasScreenShot.exe"
if (-not (Test-Path $exe)) {
    Write-Error "Atlas ScreenShot is not installed. Deploy the MSI first."
    exit 1
}

function Get-AtlasVersion {
    try { [version](Get-Item $exe -ErrorAction Stop).VersionInfo.ProductVersion } catch { $null }
}

function Get-UpdaterStatus {
    Get-ItemProperty -Path "HKLM:\Software\AtlasScreenShot\Updater" -ErrorAction SilentlyContinue
}

$before = Get-AtlasVersion
$started = (Get-Date).ToUniversalTime().AddSeconds(-2)
$p = Start-Process -FilePath $exe -ArgumentList "--update", "--silent" -Wait -PassThru -WindowStyle Hidden

$limit = (Get-Date).AddMinutes($TimeoutMinutes)
do {
    $status = Get-UpdaterStatus
    $ran = [datetime]::MinValue
    if ($status) {
        [void][datetime]::TryParse("$($status.LastRunUtc)", [cultureinfo]::InvariantCulture, [System.Globalization.DateTimeStyles]::RoundtripKind, [ref]$ran)
    }
    $answered = $status -and $ran.ToUniversalTime() -ge $started
    $working = -not $answered -or $status.State -in @("checking", "downloading", "installing")
    # Without administrator rights nothing is written there: the answer is the exit code.
    if (-not $answered -and $p.ExitCode -ne 0) { break }
    if ($working) { Start-Sleep -Seconds 3 }
} while ($working -and (Get-Date) -lt $limit)

$after = Get-AtlasVersion
if ($before -and $after -and $after -gt $before) {
    Write-Output "Atlas ScreenShot updated from $before to $after."
    exit 0
}
if ($status.State -eq "up-to-date") {
    Write-Output "Atlas ScreenShot $after is already up to date."
    exit 0
}

$logs = Join-Path $env:WINDIR "System32\config\systemprofile\AppData\Local\AtlasScreenShot\Logs"
Write-Output "The update did not finish (before=$before, after=$after, exit code $($p.ExitCode)). Updater: $($status.State) $($status.Version) - $($status.Message). Logs: $logs"
exit 1
