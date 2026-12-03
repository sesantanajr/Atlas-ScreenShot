<#
.SYNOPSIS
    Microsoft Intune Proactive Remediation — Remediation Script.
    Triggers a silent SHA-256 verified update from GitHub Releases (or configured ADMX mirror).
#>
[CmdletBinding()]
param()

$exe = Join-Path $env:ProgramFiles "Atlas ScreenShot\AtlasScreenShot.exe"
if (-not (Test-Path $exe)) {
    Write-Error "Atlas ScreenShot is not installed. Deploy the MSI package via Intune first."
    exit 1
}

$p = Start-Process -FilePath $exe -ArgumentList "--update", "--silent" -Wait -PassThru -WindowStyle Hidden
Write-Output "Silent update finished with exit code $($p.ExitCode)."
exit $p.ExitCode
