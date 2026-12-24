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
# 1.0.0 is a package in English and the others are in Portuguese: all of them are replaced.
Get-Rows 'SELECT `Language`, `ActionProperty` FROM `Upgrade`' 2 | Where-Object { $_[0] } |
    ForEach-Object { Assert $false "$($_[1]) only looks at the versions in the language $($_[0]): the others would stay installed" }
Assert ($property.ProductName -eq "Atlas ScreenShot") "name $($property.ProductName)"
Assert ($property.ALLUSERS -eq "1") "it is not for the whole computer"
# Whoever is working does not lose anything to an installation without windows.
Assert ($property.REBOOT -eq "ReallySuppress") "Windows may restart the computer by itself at the end (REBOOT is '$($property.REBOOT)')"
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
$order = "RepairThis", "CostInitialize", "LeaveOthersOpen", "AskToClose", "AskAgain", "InstallValidate", "InstallInitialize", "RemoveExistingProducts", "UndoMaintenance", "SetupRollback",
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

# With an action that nobody waits for, Windows 11 and Server 2022 end the setup and never open the program.
$opens = Get-Rows 'SELECT `Dialog_`, `Argument` FROM `ControlEvent` WHERE `Event` = ''MsiLaunchApp''' 2 | ForEach-Object { $_ -join " " } | Sort-Object
$again = "[#AtlasScreenShotExe] --ensure-running --reopen --gave-up"
Assert (($opens -join "; ") -eq "CanceledDlg $again; DoneDlg [#AtlasScreenShotExe]; FailedDlg $again") "what the last pages open: $($opens -join "; ")"
# 192 = msidbCustomActionTypeContinue + msidbCustomActionTypeAsync.
foreach ($a in $actions.Values) { Assert (([int]$a[1] -band 192) -ne 192) "nobody waits for $($a[0]), and Windows may never start it" }

# The program closes itself when it is asked to. Without the Restart Manager, Windows would still look for who has the
# files, in the old way: two minutes in a computer with many programs open. MSIRMSHUTDOWN is not for everybody: with the
# pages, somebody decides. See LeaveOthersOpen.
foreach ($name in "MSIRESTARTMANAGERCONTROL", "MSIDISABLERMRESTART", "MSIRMSHUTDOWN") {
    Assert (-not $property.ContainsKey($name)) "$name = $($property[$name]) changes how Windows deals with the files in use"
}
$when = Get-Rows 'SELECT `Action`, `Condition` FROM `InstallExecuteSequence`' 2 | Where-Object { $_[0] -eq "LeaveOthersOpen" } | ForEach-Object { $_[1] }
$leave = $actions.Values | Where-Object { $_[2] -eq "MSIRMSHUTDOWN" } | ForEach-Object { "$($_[0]) = $($_[3]) when $when" }
Assert ($leave -eq "LeaveOthersOpen = 2 when (UILevel = 2 OR MsiUIProgressOnly) AND NOT FROM_1X") "an installation without windows closes the programs of others ($leave)"
# Except for whoever leaves 1.x, which would not open until Windows starts again. 256 = msidbUpgradeAttributesVersionMinInclusive, 2 = OnlyDetect.
$from = Get-Rows 'SELECT `VersionMin`, `VersionMax`, `Attributes`, `ActionProperty` FROM `Upgrade`' 4 | Where-Object { $_[3] -eq "FROM_1X" } | ForEach-Object { $_ -join " " }
Assert ($from -eq "1.0.0 2.0.0 258 FROM_1X") "the versions 1.x are not recognized ($from)"

# The updater asks for this version again when it is in the list of programs and the old program is still there. See RepairThis.
$when = Get-Rows 'SELECT `Action`, `Condition` FROM `InstallExecuteSequence`' 2 | Where-Object { $_[0] -eq "RepairThis" } | ForEach-Object { $_[1] }
$repair = $actions.Values | Where-Object { $_[2] -eq "REINSTALL" } | ForEach-Object { "$($_[0]) = $($_[3]) when $when" }
Assert ($repair -eq "RepairThis = ALL when AGAIN AND Installed" -and $secure -contains "AGAIN") "this version is not repaired when the updater asks for it again ($repair)"

# ---- Pages ----------------------------------------------------------------------------------------------------------

Add-Type -AssemblyName System.Drawing, System.Windows.Forms

# A page asks for [[Lang]_Name]. A name that one of the languages does not have would leave a hole on it.
$languages = "Pt", "Es", "En"
$modes = "Installing", "Updating", "Repairing", "Removing"
$texts = @{}
foreach ($l in $languages) {
    $texts[$l] = @($property.Keys | Where-Object { $_ -clike "${l}_*" } | ForEach-Object { $_.Substring($l.Length + 1) } | Sort-Object)
}
foreach ($l in "Es", "En") {
    $only = Compare-Object $texts.Pt $texts[$l] | ForEach-Object { $_.InputObject }
    Assert ($texts[$l] -and -not $only) "texts that Portuguese and $l do not share: $only"
}
$used = [System.Collections.Generic.HashSet[string]]@("Tag")
function Get-Names([string]$where, [string]$text) {
    $names = if ($text -cmatch '^\[\[Lang\]_(\w+)\]$') {
        $Matches[1]
    } elseif ($text -cmatch '^\[\[Lang\]_\[Mode\](\w*)\]$') {
        $modes | ForEach-Object { "$_$($Matches[1])" }
    } elseif ($text -cmatch '^\[(Pt|Es|En)_(Name)\]$') {
        $Matches[2]
    }
    Assert $names "$where does not change with the language: $text"
    foreach ($n in $names) {
        Assert ($texts.Pt -ccontains $n) "$where asks for $n, which does not exist"
        [void]$used.Add($n)
        $n
    }
}
Get-Rows 'SELECT `Condition`, `Description` FROM `LaunchCondition`' 2 | ForEach-Object { [void](Get-Names $_[0] $_[1]) }

$parts = Get-Rows 'SELECT `Dialog_`, `Control`, `X`, `Y`, `Width`, `Height`, `Type` FROM `Control`' 7 |
    ForEach-Object { [pscustomobject]@{ Page = $_[0]; Name = $_[1]; Type = $_[6]; Place = [System.Drawing.Rectangle]::new($_[2], $_[3], $_[4], $_[5]) } }
foreach ($page in $parts | Group-Object Page) {
    # Windows puts the buttons of the errors in their places, and the last page shows one of its two texts.
    $still = @($page.Group | Where-Object { $page.Name -ne "ErrorDlg" -and "$($page.Name).$($_.Name)" -ne "DoneDlg.Removed" })
    for ($i = 1; $i -lt $still.Count; $i++) {
        $still[0..($i - 1)] | Where-Object { $_.Place.IntersectsWith($still[$i].Place) } |
            ForEach-Object { Assert $false "$($page.Name).$($_.Name) and $($page.Name).$($still[$i].Name) are in the same place" }
    }
}
# A double click on a button that changes the page would also press whatever is in the same place of the next one.
foreach ($e in Get-Rows 'SELECT `Dialog_`, `Control_`, `Argument` FROM `ControlEvent` WHERE `Event` = ''NewDialog''' 3) {
    $button = $parts | Where-Object { $_.Page -eq $e[0] -and $_.Name -eq $e[1] }
    $parts | Where-Object { $_.Page -eq $e[2] -and $_.Type -in "PushButton", "CheckBox", "Hyperlink" -and $_.Place.IntersectsWith($button.Place) } |
        ForEach-Object { Assert $false "$($_.Page).$($_.Name) is in the place of $($e[0]).$($e[1]), which leads to it" }
}

# Every button and check box works with Alt and a letter that no other of the same page has. Enter and Esc are enough for
# the others.
$escape = @{}
Get-Rows 'SELECT `Dialog`, `Control_Cancel` FROM `Dialog`' 2 | ForEach-Object { $escape[$_[0]] = $_[1] }
$letters = @{}
foreach ($c in Get-Rows 'SELECT `Dialog_`, `Control`, `Type`, `Text` FROM `Control`' 4) {
    if ($c[2] -notin "PushButton", "CheckBox" -or $c[1] -eq $escape[$c[0]] -or $c[3] -match "_(Ok|Cancel)\]$") { continue }
    foreach ($l in $languages) {
        foreach ($m in $modes) {
            $words = $property[($c[3] -replace "\[Lang\]", $l -replace "\[Mode\]", $m).Trim("[", "]")]
            if ($words -notmatch "&(\w)") { Assert $false "$($c[0]).$($c[1]) has no letter for Alt in: $words"; continue }
            $place = "$($c[0]) in $l, $m, with Alt+$($Matches[1].ToUpper())"
            Assert (-not $letters[$place]) "$place is $($c[1]) and also $($letters[$place])"
            $letters[$place] = $c[1]
        }
    }
}

# Every text has to fit in its place. The unit of Windows Installer is the point: 96 pixels are 72 units.
$fonts = @{}
Get-Rows 'SELECT `TextStyle`, `FaceName`, `Size` FROM `TextStyle`' 3 | ForEach-Object { $fonts[$_[0]] = [System.Drawing.Font]::new($_[1], [int]$_[2]) }
foreach ($c in Get-Rows 'SELECT `Dialog_`, `Control`, `Type`, `Text`, `Width`, `Height`, `Attributes` FROM `Control`' 7) {
    $where, $type, $text = "$($c[0]).$($c[1])", $c[2], $c[3]
    if (-not $text -or $type -in "Bitmap", "Icon") { continue }
    $font = $fonts[$property.DefaultUIFont]
    if ($text -match '^\{\\(\w+)\}(.*)$') { $font, $text = $fonts[$Matches[1]], $Matches[2] }
    $names = @(Get-Names $where $text)
    if ($type -eq "ProgressBar") { continue }
    $place = [System.Drawing.Size]::new([int]$c[4] * 96 / 72, [int]$c[5] * 96 / 72)
    # A button has its margins and maybe a shield (msidbControlAttributesElevationShield), and a check box has its box.
    $place.Width -= @{ PushButton = [int]$c[6] -band 0x800000 ? 36 : 16; CheckBox = 18; Text = 0; Hyperlink = 0 }[$type]
    $flags = [System.Windows.Forms.TextFormatFlags]"NoPrefix, NoPadding, $($type -eq "Text" ? "WordBreak" : "SingleLine")"
    foreach ($l in $languages) {
        foreach ($n in $names) {
            $words = $property["${l}_$n"] -replace '<[^>]*>', ''
            if ($type -in "PushButton", "CheckBox") { $words = $words -replace "&", "" }
            Assert ($words -notmatch "&") "$where would show the & of: $words"
            $need = [System.Windows.Forms.TextRenderer]::MeasureText($words, $font, $place, $flags)
            Assert ($need.Width -le $place.Width -and $need.Height -le $place.Height) "$where has $($place.Width)x$($place.Height) and needs $($need.Width)x$($need.Height) for: $words"
        }
    }
}
$idle = $texts.Pt | Where-Object { -not $used.Contains($_) }
Assert (-not $idle) "texts that no page shows: $idle"

[void][System.Runtime.InteropServices.Marshal]::ReleaseComObject($db)

# The first page is already in the language of the person. The steps that only choose a value run here for real, with the
# properties that Windows would have in each case. Nothing is installed.
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;

public static class MsiPlan
{
    const string Msi = "msi.dll";
    [DllImport(Msi, CharSet = CharSet.Unicode)] static extern uint MsiOpenPackageExW(string path, uint options, out uint package);
    [DllImport(Msi)] static extern int MsiSetInternalUI(int level, IntPtr window);
    [DllImport(Msi)] static extern uint MsiGetActiveDatabase(uint package);
    [DllImport(Msi, CharSet = CharSet.Unicode)] static extern uint MsiSetPropertyW(uint package, string name, string value);
    [DllImport(Msi, CharSet = CharSet.Unicode)] static extern uint MsiGetPropertyW(uint package, string name, StringBuilder value, ref uint n);
    [DllImport(Msi, CharSet = CharSet.Unicode)] static extern int MsiEvaluateConditionW(uint package, string condition);
    [DllImport(Msi, CharSet = CharSet.Unicode)] static extern uint MsiDoActionW(uint package, string action);
    [DllImport(Msi, CharSet = CharSet.Unicode)] static extern uint MsiDatabaseOpenViewW(uint db, string sql, out uint view);
    [DllImport(Msi)] static extern uint MsiViewExecute(uint view, uint record);
    [DllImport(Msi)] static extern uint MsiViewFetch(uint view, out uint record);
    [DllImport(Msi, CharSet = CharSet.Unicode)] static extern uint MsiRecordGetStringW(uint record, uint field, StringBuilder value, ref uint n);
    [DllImport(Msi)] static extern uint MsiCloseHandle(uint h);

    static void Check(uint code, string what) { if (code != 0) throw new Exception(what + ": " + code); }
    static string Property(uint package, string name) { var b = new StringBuilder(1024); uint n = 1024; Check(MsiGetPropertyW(package, name, b, ref n), name); return b.ToString(); }
    static string Field(uint record, uint i) { var b = new StringBuilder(1024); uint n = 1024; Check(MsiRecordGetStringW(record, i, b, ref n), "field"); return b.ToString(); }

    /// Language of the first message, mode and first page, separated by spaces. "given" has names and values. Any page that
    /// would come after that one, whatever the language that is chosen on it, is also there.
    public static string Of(string msi, string[] given)
    {
        MsiSetInternalUI(2, IntPtr.Zero);
        // MSIOPENPACKAGEFLAGS_IGNOREMACHINESTATE
        Check(MsiOpenPackageExW(msi, 1, out var package), msi);
        for (int i = 0; i < given.Length; i += 2) Check(MsiSetPropertyW(package, given[i], given[i + 1]), given[i]);
        string message = null, page = null;
        var db = MsiGetActiveDatabase(package);
        Check(MsiDatabaseOpenViewW(db, "SELECT `Action`, `Condition` FROM `InstallUISequence` WHERE `Sequence` > 0 ORDER BY `Sequence`", out var view), "sequence");
        Check(MsiViewExecute(view, 0), "sequence");
        for (; MsiViewFetch(view, out var row) == 0; MsiCloseHandle(row))
        {
            string action = Field(row, 1), condition = Field(row, 2);
            // From here on it works.
            if (action == "ProgressDlg") break;
            if (action == "LaunchConditions") message = Property(package, "Lang");
            bool chooses = action.StartsWith("Speak") || action.StartsWith("Mode") || action.StartsWith("AtlasUseRemembered_");
            if (!chooses && !action.EndsWith("Dlg")) continue;
            foreach (var language in page != null && page.StartsWith("Language") ? new[] { "Pt", "Es", "En" } : new[] { "" })
            {
                if (language != "")
                {
                    MsiSetPropertyW(package, "Lang", language);
                    MsiSetPropertyW(package, "LanguageChosen", "1");
                }
                if (condition != "" && MsiEvaluateConditionW(package, condition) != 1) continue;
                if (chooses) Check(MsiDoActionW(package, action), action); else page += (page == null ? "" : ", and then ") + action;
            }
        }
        var plan = message + " " + Property(package, "Mode") + " " + page;
        MsiCloseHandle(view);
        MsiCloseHandle(db);
        MsiCloseHandle(package);
        return plan;
    }
}
'@
$plans = [ordered]@{
    # 1046 = Brazil, 2070 = Portugal, 3082 = Spain, 2058 = Mexico, 1033 = United States, 1031 = Germany
    "UserLanguageID=1046" = "Pt Installing LanguagePtDlg"
    "UserLanguageID=2070" = "Pt Installing LanguagePtDlg"
    "UserLanguageID=3082" = "Es Installing LanguageEsDlg"
    "UserLanguageID=2058" = "Es Installing LanguageEsDlg"
    "UserLanguageID=1033" = "En Installing LanguageEnDlg"
    "UserLanguageID=1031" = "En Installing LanguageEnDlg"
    "UserLanguageID=1033 DEFAULTLANG=pt-BR" = "Pt Installing LanguagePtDlg"
    "UserLanguageID=1046 DEFAULTLANG=en" = "En Installing LanguageEnDlg"
    "UserLanguageID=3082 DEFAULTLANG=Auto" = "Es Installing LanguageEsDlg"
    "UserLanguageID=3082 REMEMBERED_DEFAULTLANG=en-US" = "En Installing LanguageEnDlg"
    "UserLanguageID=1046 WIX_UPGRADE_DETECTED=x" = "Pt Updating LanguagePtDlg"
    "UserLanguageID=3082 Installed=1" = "Es Repairing InstalledDlg"
    "UserLanguageID=1033 Installed=1 Preselected=1 REMOVE=ALL" = "En Removing ConfirmDlg"
}
foreach ($given in $plans.Keys) {
    $plan = [MsiPlan]::Of($Msi, [string[]]($given -split "[ =]"))
    Assert ($plan -ceq $plans[$given]) "with $given the setup starts with $plan, and not with $($plans[$given])"
}

# ---- Files ----------------------------------------------------------------------------------------------------------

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
