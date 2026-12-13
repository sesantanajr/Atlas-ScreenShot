<#
.SYNOPSIS
    Microsoft Intune Proactive Remediation - Remediation Script.
    Triggers a silent SHA-256 verified update from GitHub Releases (or configured ADMX mirror).

.NOTES
    The MSI upgrade closes AtlasScreenShot.exe (including the --update process started here), so the exit code of
    that process is not reliable. Success is decided by reading the installed version before and after.
#>
[CmdletBinding()]
param()

$exe = Join-Path $env:ProgramFiles "Atlas ScreenShot\AtlasScreenShot.exe"
if (-not (Test-Path $exe)) {
    Write-Error "Atlas ScreenShot is not installed. Deploy the MSI package via Intune first."
    exit 1
}

function Get-AtlasVersion {
    $tmpOut = [System.IO.Path]::GetTempFileName()
    try {
        $s = Start-Process -FilePath $exe -ArgumentList "--status" -Wait -PassThru -WindowStyle Hidden -RedirectStandardOutput $tmpOut
        if ($s.ExitCode -ne 0) { return $null }
        $status = Get-Content -Path $tmpOut -Raw | ConvertFrom-Json
        if (-not $status -or [string]::IsNullOrWhiteSpace($status.version)) { return $null }
        return [version]$status.version
    }
    catch { return $null }
    finally { Remove-Item -Path $tmpOut -Force -ErrorAction SilentlyContinue }
}

$before = Get-AtlasVersion

$p = Start-Process -FilePath $exe -ArgumentList "--update", "--silent" -Wait -PassThru -WindowStyle Hidden

# Give Windows Installer a moment to finish replacing the files before reading the version again.
Start-Sleep -Seconds 5
$after = Get-AtlasVersion

$updated = ($before -and $after -and $after -gt $before)
$upToDate = ($p.ExitCode -eq 0 -and $after -and $before -and $after -eq $before)

if ($updated -or $upToDate) {
    try {
        $guardian = Get-ScheduledTask -TaskPath "\AtlasScreenShot\" -TaskName "AtlasScreenShot-Guardian" -ErrorAction SilentlyContinue
        if ($guardian) {
            Start-ScheduledTask -TaskPath "\AtlasScreenShot\" -TaskName "AtlasScreenShot-Guardian" -ErrorAction SilentlyContinue
        }
    } catch { }
    if ($updated) { Write-Output "Atlas ScreenShot updated from $before to $after." }
    else { Write-Output "Atlas ScreenShot $after is already up to date." }
    exit 0
}

$logDir = Join-Path $env:ProgramData "AtlasScreenShot\Logs"
Write-Output "Silent update did not complete (before=$before, after=$after, updater exit $($p.ExitCode)). msiexec logs: $logDir"
exit 1
