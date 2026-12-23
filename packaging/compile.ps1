<#
.SYNOPSIS
    Compiles the program that goes into a release. The folders of the computer that compiles do not stay inside it.
.PARAMETER Out
    Folder for AtlasScreenShot.exe.
#>
param([string]$Out = "program")

$ErrorActionPreference = "Stop"
$cargo = [System.IO.Path]::GetFullPath($(if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME ".cargo" }))
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    $flags = "target.'cfg(windows)'.rustflags=['--remap-path-prefix=$cargo\registry\src=crates']"
    cargo build --release --locked --package atlas-screenshot --bin AtlasScreenShot --config $flags
    if ($LASTEXITCODE -ne 0) { throw "The program was not compiled." }
    $target = (cargo metadata --format-version 1 --no-deps --locked | ConvertFrom-Json).target_directory
}
finally { Pop-Location }

New-Item -ItemType Directory -Path $Out -Force | Out-Null
$exe = Join-Path $Out "AtlasScreenShot.exe"
Copy-Item (Join-Path $target "release\AtlasScreenShot.exe") $exe -Force
$text = [System.Text.Encoding]::Latin1.GetString([System.IO.File]::ReadAllBytes((Resolve-Path $exe).Path))
if ($text -match "[A-Za-z]:[\\/]Users[\\/][\w. \\/-]+") { throw "The program has a folder of this computer inside it: $($Matches[0])" }
Write-Host ("{0:N0} bytes  {1}" -f (Get-Item $exe).Length, $exe)
