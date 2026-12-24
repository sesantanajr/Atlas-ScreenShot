<#
.SYNOPSIS
    Detection script for a remediation of Microsoft Intune: is Atlas ScreenShot installed, answering and recent enough?
    Exits with 0 when everything is fine and with 1 when Remediate-AtlasScreenShot.ps1 should run.
#>
[CmdletBinding()]
param(
    [version]$MinVersion = [version]"2.0.2"
)

# The same folder in 32 and in 64 bits. ProgramFiles is not.
$exe = Join-Path $env:ProgramW6432 "Atlas ScreenShot\AtlasScreenShot.exe"
if (-not (Test-Path $exe)) {
    Write-Output "Non-compliant: Atlas ScreenShot is not installed in Program Files."
    exit 1
}

$out = [System.IO.Path]::GetTempFileName()
try {
    $p = Start-Process -FilePath $exe -ArgumentList "--status" -Wait -PassThru -WindowStyle Hidden -RedirectStandardOutput $out
    if ($p.ExitCode -ne 0) {
        Write-Output "Non-compliant: --status ended with code $($p.ExitCode)."
        exit 1
    }
    $status = Get-Content -Path $out -Raw | ConvertFrom-Json
    if (-not $status -or [string]::IsNullOrWhiteSpace($status.version)) {
        Write-Output "Non-compliant: --status gave no answer."
        exit 1
    }
    $version = [version]$status.version
    if ($version -lt $MinVersion) {
        # Another program was reading the file while the new version was installed (code 3010). Windows replaces it when it
        # starts again, and there is nothing else to do until then. If Windows no longer has it in its list, the remediation
        # installs it again.
        $key = [Microsoft.Win32.RegistryKey]::OpenBaseKey("LocalMachine", "Registry64").OpenSubKey("Software\AtlasScreenShot\Defaults")
        $installed = if ($key) { [version]$key.GetValue("InstalledVersion") }
        $list = (Get-ItemProperty "HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager").PendingFileRenameOperations
        if ($installed -ge $MinVersion -and $list -like "*\$exe") {
            Write-Output "Compliant: Atlas ScreenShot $installed is installed. Until Windows restarts, $version is in use."
            exit 0
        }
        Write-Output "Non-compliant: version $version is older than $MinVersion."
        exit 1
    }
    Write-Output "Compliant: Atlas ScreenShot $version (AutoUpdate=$($status.autoUpdateMode), Policies=$($status.activePolicyCount))"
    exit 0
}
catch {
    Write-Output "Non-compliant: --status could not be read ($($_.Exception.Message))."
    exit 1
}
finally {
    Remove-Item -Path $out -Force -ErrorAction SilentlyContinue
}
