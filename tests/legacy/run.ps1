<#
.SYNOPSIS
    Proves that the versions 1.x already installed out there find, check and install a new release.
.DESCRIPTION
    Takes the source of the updater of each version from its tag, compiles it without any change beside stand-ins for the
    network, the processes and the folders, and lets it update to the files in -Release. Nothing is installed.
    Version 1.0.0 is not here because it did not update itself.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Release,
    [string]$Version,
    [string[]]$From = @("1.1.0", "1.2.0", "1.2.1", "1.2.2", "1.2.3", "1.2.4", "1.2.5", "1.2.6", "1.2.7")
)

$ErrorActionPreference = "Stop"
$here = $PSScriptRoot
# No compiler stays running after the test, and .NET does not look for updates of its own.
$env:MSBUILDDISABLENODEREUSE = "1"
$env:DOTNET_CLI_WORKLOAD_UPDATE_NOTIFY_DISABLE = "true"
$Release = (Resolve-Path $Release).Path
if (-not $Version) {
    $msi = Get-ChildItem $Release -Filter "Atlas-ScreenShot-*-x64.msi" | Select-Object -First 1
    if (-not $msi) { throw "There is no MSI in $Release." }
    $Version = $msi.Name -replace '^Atlas-ScreenShot-(.+)-x64\.msi$', '$1'
}

$work = Join-Path ([System.IO.Path]::GetTempPath()) "atlas-legacy-build-$PID"
$temp = $env:TEMP, $env:TMP
try {
    # What .NET forgets there goes away with the rest.
    $env:TEMP = $env:TMP = (New-Item -ItemType Directory -Path (Join-Path $work "temp") -Force).FullName
    $answers = $From | ForEach-Object -ThrottleLimit 4 -Parallel {
        $old = $_
        $folder = Join-Path $using:work $old
        New-Item -ItemType Directory -Path $folder -Force | Out-Null
        Copy-Item (Join-Path $using:here "LegacyUpdate.csproj"), (Join-Path $using:here "*.cs") $folder
        foreach ($file in "UpdateService.cs", "UpdateRules.cs") {
            $path = "src/AtlasScreenShot/Core/$file"
            if (git -C $using:here ls-tree -r --name-only "v$old" --full-tree $path) {
                $text = git -C $using:here show "v${old}:$path"
                Set-Content -Path (Join-Path $folder $file) -Value $text -Encoding utf8
            }
        }
        $build = dotnet build $folder -c Release -o (Join-Path $folder "out") --nologo -v quiet -p:UseSharedCompilation=false 2>&1
        if ($LASTEXITCODE -ne 0) {
            [pscustomobject]@{ Version = $old; Code = 99; Text = ($build | Select-String "error" | Select-Object -First 5) -join "`n" }
            return
        }
        $text = & (Join-Path $folder "out\LegacyUpdate.exe") $old $using:Release $using:Version 2>&1
        [pscustomobject]@{ Version = $old; Code = $LASTEXITCODE; Text = $text -join "`n" }
    }
}
finally {
    $env:TEMP, $env:TMP = $temp
    Remove-Item $work -Recurse -Force -ErrorAction SilentlyContinue
}

$answers | Sort-Object { [version]$_.Version } | ForEach-Object { $_.Text }
$bad = @($answers | Where-Object Code -ne 0)
if ($answers.Count -ne $From.Count -or $bad.Count) {
    Write-Host "Versions that could not update to ${Version}: $(($bad.Version | Sort-Object) -join ', ')"
    exit 1
}
Write-Host "The $($From.Count) versions update to $Version."
exit 0
