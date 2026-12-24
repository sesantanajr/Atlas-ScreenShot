<#
.SYNOPSIS
    Detection script of the Win32 app of Microsoft Intune for Atlas ScreenShot.
.NOTES
    The installer writes the version in the registry. The file of the program says the same, except when another program was
    reading it (code 3010): then Windows replaces it, or deletes it, the next time it starts.
#>
[CmdletBinding()]
param(
    [version]$MinVersion = [version]"2.0.2"
)

# The same folder and the same registry in 32 and in 64 bits.
$exe = Join-Path $env:ProgramW6432 "Atlas ScreenShot\AtlasScreenShot.exe"
try {
    $key = [Microsoft.Win32.RegistryKey]::OpenBaseKey("LocalMachine", "Registry64").OpenSubKey("Software\AtlasScreenShot\Defaults")
    if ($key -and (Test-Path $exe)) {
        $version = [version]$key.GetValue("InstalledVersion")
        if ($version -ge $MinVersion) {
            Write-Output "Detected Atlas ScreenShot $version"
            exit 0
        }
    }
} catch { }

exit 1
