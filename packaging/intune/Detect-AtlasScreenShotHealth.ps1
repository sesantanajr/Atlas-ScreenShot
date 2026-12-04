<#
.SYNOPSIS
    Microsoft Intune Proactive Remediation — Detection Script for Atlas ScreenShot health & version compliance.
    Exits 0 if compliant, 1 if remediation is needed.
#>
[CmdletBinding()]
param(
    [version]$MinVersion = [version]"1.2.2"
)

$exe = Join-Path $env:ProgramFiles "Atlas ScreenShot\AtlasScreenShot.exe"
if (-not (Test-Path $exe)) {
    Write-Output "Non-compliant: Atlas ScreenShot not installed in Program Files."
    exit 1
}

$tmpOut = [System.IO.Path]::GetTempFileName()
try {
    $proc = Start-Process -FilePath $exe -ArgumentList "--status" -Wait -PassThru -WindowStyle Hidden -RedirectStandardOutput $tmpOut
    if ($proc.ExitCode -ne 0) {
        Write-Output "Non-compliant: Atlas ScreenShot --status exited with code $($proc.ExitCode)."
        exit 1
    }
    $statusJson = Get-Content -Path $tmpOut -Raw
    $status = $statusJson | ConvertFrom-Json
    if (-not $status -or [string]::IsNullOrWhiteSpace($status.version)) {
        Write-Output "Non-compliant: Empty --status output from Atlas ScreenShot."
        exit 1
    }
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
finally {
    Remove-Item -Path $tmpOut -Force -ErrorAction SilentlyContinue
}
