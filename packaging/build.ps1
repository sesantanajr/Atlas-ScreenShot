<#
.SYNOPSIS
    Makes every file of a release: the installer, the portable package, the policies, the source and the list of SHA-256.
.DESCRIPTION
    Needs Rust and WiX 5:
        dotnet tool install --global wix --version 5.0.2
        wix extension add --global WixToolset.UI.wixext/5.0.2
    The names of the files are part of the agreement with the versions that are already installed: see
    docs/MIGRACAO-1X-PARA-2X.md before changing them.
.EXAMPLE
    pwsh packaging/build.ps1
.EXAMPLE
    pwsh packaging/build.ps1 -Program signed\AtlasScreenShot.exe -Only Msi
#>
[CmdletBinding()]
param(
    # A program that is already compiled (and signed). Without it, cargo compiles one.
    [string]$Program,
    # In two steps, so that somebody can sign the installer between them.
    [ValidateSet("All", "Msi", "Rest")][string]$Only = "All",
    [string]$Out = "dist",
    # Only the tests of the installation use another number.
    [string]$Version,
    [string]$Wix = "wix",
    [string]$WixUi = "WixToolset.UI.wixext/5.0.2",
    # Other definitions for the installer, for the tests.
    [string[]]$Define = @()
)

$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent
Push-Location $root
try {
    function Invoke-Tool([string]$tool, [string[]]$arguments) {
        & $tool @arguments
        if ($LASTEXITCODE -ne 0) { throw "$tool $($arguments[0]) ended with code $LASTEXITCODE" }
    }

    if (-not $Version) {
        $packages = (cargo metadata --no-deps --format-version 1 --locked | ConvertFrom-Json).packages
        $Version = ($packages | Where-Object name -eq "atlas-screenshot").version
    }
    if (-not $Program) {
        Invoke-Tool cargo @("build", "--release", "--locked", "--package", "atlas-screenshot", "--bin", "AtlasScreenShot")
        $target = (cargo metadata --no-deps --format-version 1 --locked | ConvertFrom-Json).target_directory
        $Program = Join-Path $target "release\AtlasScreenShot.exe"
    }
    $Program = (Resolve-Path $Program).Path
    New-Item -ItemType Directory -Path $Out -Force | Out-Null
    $Out = (Resolve-Path $Out).Path
    $name = Join-Path $Out "Atlas-ScreenShot-$Version"
    $stage = Join-Path ([System.IO.Path]::GetTempPath()) "atlas-stage-$PID"
    New-Item -ItemType Directory -Path $stage -Force | Out-Null

    if ($Only -ne "Rest") {
        Copy-Item $Program (Join-Path $stage "AtlasScreenShot.exe")
        $arguments = @("build", "packaging/msi/AtlasScreenShot.wxs", "-ext", $WixUi, "-culture", "pt-BR", "-arch", "x64",
            "-pdbtype", "none", "-b", "Program=$stage", "-d", "Version=$Version", "-o", "$name-x64.msi")
        foreach ($d in $Define) { $arguments += @("-d", $d) }
        Invoke-Tool $Wix $arguments
    }

    if ($Only -ne "Msi") {
        $files = @($Program, "LICENSE", "NOTICE.md", "THIRD-PARTY-NOTICES.md", "README.md")
        Invoke-Tool cargo (@("xtask", "zip", "$name-portable-x64.zip") + $files)

        $policies = Join-Path $stage "policies"
        New-Item -ItemType Directory -Path $policies | Out-Null
        Copy-Item packaging/admx, packaging/intune -Destination $policies -Recurse
        Copy-Item docs/INTUNE-DEPLOYMENT.md, docs/GROUP-POLICY-ADMX.md -Destination $policies
        Compress-Archive -Path "$policies\*" -DestinationPath "$name-admx-policies.zip" -Force

        Invoke-Tool git @("archive", "--format=zip", "--prefix=Atlas-ScreenShot-$Version/", "-o", "$name-source.zip", "HEAD")
        Invoke-Tool cargo @("xtask", "sums", $Out)
    }
    Remove-Item $stage -Recurse -Force
    Get-ChildItem $Out -File | Sort-Object Name | ForEach-Object { "{0,12:N0}  {1}" -f $_.Length, $_.Name }
}
finally {
    Pop-Location
}
