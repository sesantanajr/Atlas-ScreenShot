<#
.SYNOPSIS
    Checks an MSI before anybody receives it: what the versions 1.x and Intune expect to find in it, the order of its
    steps and its files. Installs nothing.
.NOTES
    The files are taken out with "msiexec /a". The event log of Windows calls that an installation, but it is only a copy
    to a temporary folder.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Msi,
    [Parameter(Mandatory)][string]$Version,
    # The program that should be inside, to compare.
    [string]$Program
)

$ErrorActionPreference = "Stop"
$Msi = (Resolve-Path $Msi).Path
$script:bad = 0
function Assert($ok, $what) {
    if (-not $ok) { $script:bad++; Write-Host "FAIL  $what" }
}

# ---- Tables ---------------------------------------------------------------------------------------------------------

$installer = New-Object -ComObject WindowsInstaller.Installer
$db = $installer.GetType().InvokeMember("OpenDatabase", "InvokeMethod", $null, $installer, @($Msi, 0))
function Get-Rows([string]$sql, [int]$columns) {
    $view = $db.GetType().InvokeMember("OpenView", "InvokeMethod", $null, $db, @($sql))
    [void]$view.GetType().InvokeMember("Execute", "InvokeMethod", $null, $view, $null)
    while ($row = $view.GetType().InvokeMember("Fetch", "InvokeMethod", $null, $view, $null)) {
        , @(1..$columns | ForEach-Object { $row.GetType().InvokeMember("StringData", "GetProperty", $null, $row, [object[]]@([int]$_)) })
    }
    [void]$view.GetType().InvokeMember("Close", "InvokeMethod", $null, $view, $null)
}

$property = @{}
Get-Rows 'SELECT `Property`, `Value` FROM `Property`' 2 | ForEach-Object { $property[$_[0]] = $_[1] }
Assert ($property.ProductVersion -eq $Version) "version $($property.ProductVersion), expected $Version"
Assert ($property.UpgradeCode -eq "{8A365F40-7C91-4E2B-9A15-365A71A50001}") "UpgradeCode $($property.UpgradeCode): Windows would not replace the 1.x versions"
Assert ($property.ProductName -eq "Atlas ScreenShot") "name $($property.ProductName)"
Assert ($property.ALLUSERS -eq "1") "it is not for the whole computer"
Assert ([System.IO.Path]::GetFileName($Msi) -eq "Atlas-ScreenShot-$Version-x64.msi") "the 1.x versions look for the file Atlas-ScreenShot-$Version-x64.msi"

# Every option of 1.x, with the value that it writes and its default.
$options = [ordered]@{
    AUTOSTART = "AutoStart", "1"; REPLACEPRINTSCREEN = "ReplacePrintScreen", "1"; DEFAULTLANG = "DefaultLanguage", "Auto"
    THEME = "ThemeMode", "System"; ACCENT = "AccentColor", "4F6BF6"; CAPTUREMODE = "DefaultCaptureMode", "Region"
    DELAYSECONDS = "DefaultDelaySeconds", "0"; ENABLEAUTOUPDATE = "EnableAutoUpdate", "1"
    AUTOUPDATEMODE = "AutoUpdateMode", "AutoInstall"; PROTECTIONPROFILE = "ProtectionProfile", "0"
    PREVENTEXIT = "PreventUserExit", "0"; ENABLEWATCHDOG = "EnableWatchdogGuardian", "0"
    PROTECTDACL = "ProtectProcessDacl", "0"; ALWAYSSHOWTRAY = "AlwaysShowTrayIcon", "1"
    FORCEPRINTSCREEN = "ForcePrintScreenKey", "0"; INTERCEPTWINSHIFTS = "InterceptWinShiftS", "0"
    LOCKHOTKEYS = "LockHotkeys", "0"; TRAYCLICKACTION = "TrayClickAction", "StartCapture"
    DISABLESAVETODISK = "DisableSaveToDisk", "0"; DISABLEQR = "DisableQrScanner", "0"; JPEGQUALITY = "JpegQuality", "94"
    WORKFLOW = "PostCaptureWorkflow", "Annotate"; COMPANYNAME = "CompanyName", ""; SUPPORTLABEL = "CustomSupportLabel", ""
    SUPPORTURL = "CustomSupportUrl", ""; GUARDIANTASK = "GuardianTask", "1"
}
$secure = $property.SecureCustomProperties -split ";"
$written = @{}
Get-Rows 'SELECT `Name`, `Value`, `Key` FROM `Registry`' 3 | Where-Object { $_[2] -eq "Software\AtlasScreenShot\Defaults" } |
    ForEach-Object { $written[$_[0]] = $_[1] }
$actions = @{}
Get-Rows 'SELECT `Action`, `Type`, `Source`, `Target` FROM `CustomAction`' 4 | ForEach-Object { $actions[$_[0]] = $_ }
foreach ($name in $options.Keys) {
    $value, $default = $options[$name]
    Assert ($secure -contains $name) "$name does not reach the installation of a person without administrator rights"
    Assert ($written[$value] -eq "[$name]") "$name does not write $value"
    $set = $actions.Values | Where-Object { $_[2] -eq $name -and $_[3] -eq $default }
    Assert ($default -eq "" -or $set) "the default of $name is not $default"
    Assert ($actions.Values | Where-Object { $_[2] -eq $name -and $_[3] -like "[[]REMEMBERED_*" }) "$name is forgotten in an upgrade"
}

# Anybody may ask for a repair, which runs as the system: the folder cannot come from the command line, and the options
# are written once by each package. 128 = msidbComponentAttributesNeverOverwrite.
$public = Get-Rows 'SELECT `Directory` FROM `Directory`' 1 | ForEach-Object { $_[0] } | Where-Object { $_ -ceq $_.ToUpperInvariant() -and $_ -ne "TARGETDIR" }
Assert (-not $public) "folders that the command line can change: $public"
$defaults = Get-Rows 'SELECT `Component`, `Attributes`, `KeyPath` FROM `Component`' 3 | Where-Object { $_[0] -eq "MachineDefaults" }
Assert ([int]$defaults[1] -band 128) "a repair would write the options again"
$mark = Get-Rows 'SELECT `Registry`, `Name` FROM `Registry`' 2 | Where-Object { $_[0] -eq $defaults[2] } | ForEach-Object { $_[1] }
Assert ($mark -eq "[ProductCode]") "the options would not be written by an upgrade (their mark is $mark)"

$features = Get-Rows 'SELECT `Feature` FROM `Feature`' 1 | ForEach-Object { $_[0] }
Assert (-not (Compare-Object $features @("MainFeature", "AutoStartFeature", "DesktopShortcutFeature"))) "features: $features"

# With a lower number, Windows would keep the file of 1.x and then remove it with that version.
$number = Get-Rows 'SELECT `File`, `Version` FROM `File`' 2 | Where-Object { $_[0] -eq "AtlasScreenShotExe" } | ForEach-Object { $_[1] }
Assert ($number -eq "$Version.0") "the file AtlasScreenShot.exe has the version $number"

# ---- Order of the steps ---------------------------------------------------------------------------------------------

$at = @{}
Get-Rows 'SELECT `Action`, `Sequence` FROM `InstallExecuteSequence`' 2 | ForEach-Object { $at[$_[0]] = [int]$_[1] }
$order = "AskToClose", "InstallValidate", "InstallInitialize", "RemoveExistingProducts", "UndoMaintenance", "SetupRollback",
    "SetupPrepare", "RemoveFiles", "InstallFiles", "WriteRegistryValues", "SetupFinish", "InstallFinalize"
for ($i = 1; $i -lt $order.Count; $i++) {
    Assert ($at[$order[$i - 1]] -lt $at[$order[$i]]) "$($order[$i - 1]) ($($at[$order[$i - 1]])) should come before $($order[$i]) ($($at[$order[$i]]))"
}
# Windows Installer refuses anything that writes to the script between these two.
$between = $at.Keys | Where-Object { $at[$_] -gt $at.InstallInitialize -and $at[$_] -lt $at.RemoveExistingProducts }
Assert (-not $between) "between InstallInitialize and RemoveExistingProducts: $between"
# No script as the system: everything is the program itself, reg.exe of Windows or a property.
foreach ($a in $actions.Values) {
    Assert ($a[3] -notmatch "powershell|cmd\.exe|wscript|cscript|taskkill") "$($a[0]) runs $($a[3])"
}

# ---- Files ----------------------------------------------------------------------------------------------------------

[void][System.Runtime.InteropServices.Marshal]::ReleaseComObject($db)
$image = Join-Path ([System.IO.Path]::GetTempPath()) "atlas-msi-$PID"
$p = Start-Process msiexec.exe -ArgumentList "/a", "`"$Msi`"", "/qn", "TARGETDIR=`"$image`"" -Wait -PassThru
Assert ($p.ExitCode -eq 0) "the files could not be taken out (code $($p.ExitCode))"
$exe = Get-ChildItem $image -Recurse -Filter "AtlasScreenShot.exe" -ErrorAction SilentlyContinue | Select-Object -First 1
if ($exe) {
    $files = Get-ChildItem $exe.Directory -Recurse -File | ForEach-Object { $_.FullName.Substring($exe.DirectoryName.Length + 1) } | Sort-Object
    $expected = "AtlasScreenShot.exe", "LICENSE", "NOTICE.md", "Policies\AtlasScreenShot.admx", "Policies\en-US\AtlasScreenShot.adml",
        "Policies\es-ES\AtlasScreenShot.adml", "Policies\pt-BR\AtlasScreenShot.adml", "THIRD-PARTY-NOTICES.md"
    Assert (-not (Compare-Object $files $expected)) "files: $files"
    Assert ($exe.VersionInfo.ProductVersion -eq $Version) "the program inside is $($exe.VersionInfo.ProductVersion)"
    if ($Program) {
        Assert ((Get-FileHash $exe.FullName).Hash -eq (Get-FileHash $Program).Hash) "the program inside is not $Program"
    }
} else {
    Assert $false "AtlasScreenShot.exe is not in the package"
}
Remove-Item $image -Recurse -Force -ErrorAction SilentlyContinue

if ($script:bad) { Write-Host "$script:bad problem(s) in $Msi"; exit 1 }
Write-Host "$([System.IO.Path]::GetFileName($Msi)) is in order ($([math]::Round((Get-Item $Msi).Length / 1MB, 2)) MB)."
exit 0
