<#
.SYNOPSIS
    Detection script of the Win32 app of Microsoft Intune for Atlas ScreenShot.
#>
[CmdletBinding()]
param(
    [version]$MinVersion = [version]"2.0.2"
)

# The same folder in 32 and in 64 bits. ProgramFiles is not.
$exe = Join-Path $env:ProgramW6432 "Atlas ScreenShot\AtlasScreenShot.exe"
if (-not (Test-Path $exe)) { exit 1 }

try {
    $version = [version](Get-Item $exe).VersionInfo.ProductVersion
    if ($version -ge $MinVersion) {
        Write-Output "Detected Atlas ScreenShot $version"
        exit 0
    }
} catch { }

exit 1
