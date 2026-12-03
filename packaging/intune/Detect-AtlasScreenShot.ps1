<#
.SYNOPSIS
    Microsoft Intune Win32 App detection script for Atlas ScreenShot.
#>
[CmdletBinding()]
param(
    [version]$MinVersion = [version]"1.0.0"
)

$exe = Join-Path $env:ProgramFiles "Atlas ScreenShot\AtlasScreenShot.exe"
if (-not (Test-Path $exe)) { exit 1 }

try {
    $fileVer = [version](Get-Item $exe).VersionInfo.ProductVersion
    if ($fileVer -ge $MinVersion) {
        Write-Output "Detected Atlas ScreenShot $fileVer"
        exit 0
    }
} catch { }

exit 1
