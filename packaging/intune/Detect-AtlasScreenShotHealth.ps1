<#
.SYNOPSIS
    Microsoft Intune Proactive Remediation — Detection Script for Atlas ScreenShot health & version compliance.
    Exits 0 if compliant, 1 if remediation is needed.
#>
[CmdletBinding()]
param(
    [version]$MinVersion = [version]"1.1.0"
)

$exe = Join-Path $env:ProgramFiles "Atlas ScreenShot\AtlasScreenShot.exe"
if (-not (Test-Path $exe)) {
    Write-Output "Non-compliant: Atlas ScreenShot not installed in Program Files."
    exit 1
}

try {
    $statusJson = & $exe --status 2>$null
    $status = $statusJson | ConvertFrom-Json
    $ver = [version]$status.version
    if ($ver -lt $MinVersion) {
        Write-Output "Non-compliant: Installed version $ver is below $MinVersion."
        exit 1
    }
    Write-Output "Compliant: Atlas ScreenShot $ver (AutoUpdate=$($status.autoUpdateMode), Policies=$($status.activePolicyCount))"
    exit 0
}
catch {
    Write-Output "Non-compliant: Could not query Atlas ScreenShot --status ($($_.Exception.Message))."
    exit 1
}
