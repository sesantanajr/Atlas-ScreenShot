<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Implantacao-Corporativa-Intune-e-ADMX">🇧🇷 Português (Brasil)</a> · <a href="Despliegue-Corporativo-Intune-y-ADMX">🇪🇸 Español</a>
</p>

> [Wiki Home](Home) › **Enterprise: Intune and ADMX policies**

# Enterprise: Intune and ADMX policies

Deploy Atlas ScreenShot to many PCs, configure it, and lock down what you need. Everything here works with Intune, Group Policy or any tool that can install an MSI and write registry values.

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-x64.msi">
    <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-msi-en.svg" alt="Download MSI 1.2.7" height="54">
  </a>
  &nbsp;&nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-admx-policies.zip">
    <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-admx-en.svg" alt="Download ADMX 1.2.7 (49 policies ZIP)" height="54">
  </a>
</p>

![Corporate branding and active policies](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/corporate-branding.png)

## What you get

| Piece | What it is |
| --- | --- |
| MSI | Per-machine install in `C:\Program Files\Atlas ScreenShot`. Self-contained: no .NET runtime to deploy. Works with silent install and with the options in [Updates and silent install](Updates-and-Silent-Install#silent-install) |
| ADMX templates | 49 policies in 7 categories, in English, Portuguese and Spanish. Revision 1.26 |
| Updater task | Silent updates with no UAC, as SYSTEM, for MSI installs. See [Updates and silent install](Updates-and-Silent-Install) |
| Guardian | `AtlasGuardian.exe`, a small companion that brings the app back if someone kills it, plus a scheduled task that starts the app at sign-in |
| Intune scripts | Install, uninstall, detection, health check, remediation and Guardian task scripts in [`packaging/intune`](https://github.com/sesantanajr/Atlas-ScreenShot/tree/main/packaging/intune) |

The release page also has `SHA256SUMS.txt` and a build attestation. See [Getting started](Getting-Started-and-Installation#check-the-download-optional).

## How settings are resolved

Atlas reads settings from several places. When two disagree, the higher one wins:

| Order | Source | Where | Notes |
| --- | --- | --- | --- |
| 1 | Device policy | `HKLM\Software\Policies\AtlasScreenShot` | Wins over everything |
| 2 | User policy | `HKCU\Software\Policies\AtlasScreenShot` | Used only for settings the device policy does not set |
| 3 | The user's own settings | `%APPDATA%\AtlasScreenShot\settings.json` | What users change in the app |
| 4 | MSI defaults | `HKLM\Software\AtlasScreenShot\Defaults` | The starting point for a user who has no `settings.json` yet. Written by the MSI properties |
| 5 | Built-in defaults | In the app | Used when nothing above sets a value |

Policies are read every 5 seconds while the app runs. A change from Intune or `gpupdate /force` applies without a restart.

Two things to know:

- MSI defaults are **not** a policy. They are copied into a new user's first settings. After that, the user's own choices win. To force a value, use a policy.
- The primary capture shortcut is two policy values (the preset and the custom text). A device value for either one replaces both user values.

### Enforcement mode

Set `PolicyEnforcementMode` (at the top of the ADMX tree) to decide what a policy means for the user:

| Value | Name | What happens |
| --- | --- | --- |
| `0` | Enforced (default) | Every configured policy is locked. The setting shows a "Managed by your organization" banner and cannot be changed |
| `1` | Seed defaults | Policies are only starting values. Users may change them later |
| `2` | Enforced, locked UI (kiosk) | Same as `0`, and the navigation bar is hidden: users only see the Home page. The tray menu loses Settings and Check for updates. It applies only while at least one policy is active |

Even in seed mode these are always enforced, because they protect the app itself: the primary shortcut (and its preset), Replace PrintScreen, extended PrintScreen compatibility, Force PrintScreen, Intercept Win+Shift+S, Lock shortcuts, the 11 secondary shortcuts, the protection profile, Prevent exit, the watchdog and the process DACL.

## Intune deployment options

### Option 1: line-of-business MSI

The fastest way.

1. Download `Atlas-ScreenShot-1.2.7-x64.msi` from the [release page](https://github.com/sesantanajr/Atlas-ScreenShot/releases/tag/v1.2.7).
2. In the Intune admin center: **Apps › Windows › Add › Line-of-business app**. Upload the MSI.
3. Set the **command-line arguments**. Example:
   ```text
   /qn /norestart PROTECTIONPROFILE=2 FORCEPRINTSCREEN=1 INTERCEPTWINSHIFTS=1 DEFAULTLANG=en-US THEME=Dark COMPANYNAME="Contoso" SUPPORTLABEL="IT Support" SUPPORTURL="https://support.contoso.com"
   ```
4. Assign it to devices as **Required**.

The properties are listed in [Updates and silent install](Updates-and-Silent-Install#public-properties). Intune upgrades run the same command line. Keep only the options you really want to push, because anything on the command line wins over the options remembered from the first install.

### Option 2: Win32 app with the wrapper script

Use it when you want Autopilot, dependencies or detection rules. Put the MSI, `Install-AtlasScreenShot.ps1` and `Uninstall-AtlasScreenShot.ps1` in one folder and package it with `IntuneWinAppUtil.exe`.

| Field | Value |
| --- | --- |
| Install command | `powershell.exe -ExecutionPolicy Bypass -File Install-AtlasScreenShot.ps1 -Language en-US -Theme Dark -CompanyName "Contoso"` |
| Uninstall command | `powershell.exe -ExecutionPolicy Bypass -File Uninstall-AtlasScreenShot.ps1` |
| Install behavior | System |
| Detection rule | `Detect-AtlasScreenShot.ps1`, or the MSI product code, or the file `C:\Program Files\Atlas ScreenShot\AtlasScreenShot.exe` |

What the scripts do:

| Script | Purpose |
| --- | --- |
| `Install-AtlasScreenShot.ps1` | Runs `msiexec /i /qn /norestart` with 17 properties (parameters such as `-Language`, `-Theme`, `-Accent`, `-ProtectionProfile`, `-CompanyName`). Then starts the Guardian task so the app appears without a restart. Log: `%ProgramData%\Microsoft\IntuneManagementExtension\Logs\AtlasScreenShot-Install.log` |
| `Uninstall-AtlasScreenShot.ps1` | Sets maintenance mode so the Guardian does not restart the app, removes the Guardian tasks, closes the app, finds the product code in the Uninstall registry keys and runs `msiexec /x /qn /norestart`. Then deletes `HKLM\Software\AtlasScreenShot` |
| `Detect-AtlasScreenShot.ps1` | Detection rule. Checks that the app is installed and at least at `-MinVersion` (1.2.7 by default. Intune runs detection scripts without parameters, so to accept older installs change the default in the script) |

> [!NOTE]
> The wrapper passes its own defaults on every run, so it overrides options remembered by the MSI. Use it for the first install, or give it the same parameters each time. For upgrades, the silent updater (below) or a plain `msiexec /i` keeps the stored options.

### Intune remediations

Use a remediation to check the health of the fleet and to update PCs that cannot reach GitHub often, or to force an update now.

1. **Devices › Scripts and remediations › Remediations › Create**.
2. Detection script: `Detect-AtlasScreenShotHealth.ps1`. It runs `AtlasScreenShot.exe --status`, reads the JSON and checks the version (`-MinVersion`, default 1.2.7).
3. Remediation script: `Remediate-AtlasScreenShot.ps1`. It runs `AtlasScreenShot.exe --update --silent`, compares the version before and after, and starts the Guardian task.
4. Run them with the **64-bit PowerShell** host, in the **System** context.

Remediation updates are logged under `C:\Windows\System32\config\systemprofile\AppData\Local\AtlasScreenShot\Logs`, and the result is in `HKLM\Software\AtlasScreenShot\Updater`.

### Platform script for the Guardian task

The MSI already registers `\AtlasScreenShot\AtlasScreenShot-Guardian`. Use `Register-AtlasGuardianScheduledTask.ps1` (**Devices › Scripts and remediations › Platform scripts**, 64-bit, System) only to repair it or to set it up on a portable deployment. It also sets restart-on-failure (`RestartCount` 999, every minute). Run it with `-Unregister` to remove the task.

## Import the ADMX templates

Download `Atlas-ScreenShot-1.2.7-admx-policies.zip`. It contains the `admx` folder (`AtlasScreenShot.admx` and the `AtlasScreenShot.adml` of the three languages), the Intune scripts and the two guides. The MSI also copies the templates to `C:\Program Files\Atlas ScreenShot\Policies`.

| Tool | Steps |
| --- | --- |
| Intune | **Devices › Manage devices › Configuration › Import ADMX › Import**. Upload `AtlasScreenShot.admx` and `en-US\AtlasScreenShot.adml`. Then create a profile: **Windows 10 and later › Templates › Imported Administrative templates**, and open **Atlas ScreenShot (Jornada 365)** |
| Group Policy (domain) | Copy `AtlasScreenShot.admx` to `\\<domain>\SYSVOL\<domain>\Policies\PolicyDefinitions` and the `.adml` files to the matching language folders (`en-US`, `pt-BR`, `es-ES`) |
| Group Policy (one PC) | Copy to `C:\Windows\PolicyDefinitions` and its language folders |

Policies are available for the computer and for the user, and are stored under `Software\Policies\AtlasScreenShot`. A boolean policy writes `1` when enabled and `0` when disabled. Not configured removes the value, and the user's choice applies again.

> [!IMPORTANT]
> The silent updater runs as SYSTEM and reads only the **device** side (HKLM). Set the update policies (`EnableAutoUpdate`, `AutoUpdateMode`, `UpdateCheckIntervalHours`, `CustomUpdateUrl`) as computer policies.

## Policy catalog

The full registry reference, with every value name and type, is in the [Group Policy guide](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/docs/GROUP-POLICY-ADMX.md). This is the overview. Names in `code` are registry value names.

### Capture and Hotkeys

| Policy | Values and notes |
| --- | --- |
| Replace default Windows PrintScreen key | `ReplacePrintScreen` |
| Primary capture hotkey | `PrimaryPrintHotkeyPreset`: `PrintScreen`, `Fn+PrintScreen`, `Ctrl+Shift+S`, `Ctrl+Shift+P`, `F12`, `F10`, `Alt+PrintScreen`, `Ctrl+PrintScreen`, `Shift+PrintScreen` or `Custom`. For `Custom`, `PrimaryPrintHotkey` holds the text, for example `Ctrl+Alt+K` |
| Secondary hotkeys per capture mode | `RegionHotkey`, `CircularHotkey`, `FreeformHotkey`, `RepeatLastRegionHotkey`, `WindowHotkey`, `MonitorHotkey`, `FullScreenHotkey`, `DelayedCaptureHotkey`, `QuickOcrHotkey`, `ColorPickerHotkey`, `OpenAppHotkey` |
| Default capture mode | `DefaultCaptureMode`: `Region`, `Circular`, `Window`, `Monitor`, `FullScreen`, `Freeform` |
| Default capture delay | `DefaultDelaySeconds`: 0 to 30 |
| Default post-capture workflow | `PostCaptureWorkflow`: `Annotate`, `QuickCopy`, `QuickSaveAndCopy`, `OpenStudio` |
| Extended laptop PrintScreen compatibility | `AllowPrintScreenFallbacks` (`Fn+Print`, `Shift+Print`) |
| Force PrintScreen | `ForcePrintScreenKey` |
| Intercept Win+Shift+S | `InterceptWinShiftS`, for laptops whose `Fn+Print` sends `Win+Shift+S` |
| Lock all shortcuts | `LockHotkeys`. Users cannot edit any shortcut |

### Appearance and Language

| Policy | Values and notes |
| --- | --- |
| Theme | `AppThemeMode`: `System`, `Dark`, `Light` |
| Accent color | `ThemeAccentPreset`: one of ten colors (`#3B82F6`, `#06B6D4`, `#D99B26`, `#10B981`, `#8B5CF6`, `#EF4444`, `#F43F5E`, `#6366F1`, `#F97316`, `#64748B`). `ThemeAccentColor` takes any `#RRGGBB` |
| Interface language | `AppLanguage`: `Auto`, `pt-BR`, `es-ES`, `en-US` |
| Default Studio backdrop | `DefaultStudioBackdrop`: `None`, `Obsidian`, `Aurora`, `Oceanic`, `Emerald`, `Sunset`, `Slate` |
| Magnifier loupe, alignment guides, capture sound | `ShowMagnifierLoupe`, `ShowCrosshairGuides`, `PlayCaptureSound` |

### Startup and Storage

| Policy | Values and notes |
| --- | --- |
| Start with Windows | `StartWithWindows` |
| Copy captures to the clipboard | `AutoCopyToClipboard` |
| Save captures to disk | `AutoSaveCaptures` |
| Save folder | `DefaultSaveFolder`. Environment variables such as `%OneDriveCommercial%` work |
| Image format | `DefaultImageFormat`: `PNG`, `WEBP`, `JPEG`, `BMP` |
| File name pattern | `DefaultFileNamePattern`. Tokens `{company}`, `{user}`, `{machine}`, `{date}`, `{time}`, `{seq}` |
| WebP and JPEG quality | `JpegQuality`: 50 to 100 (default 94) |

### Annotations and Governance

| Policy | Values and notes |
| --- | --- |
| Disable OCR | `DisableOcr`. Removes the OCR buttons, shortcut and tray entry |
| Disable QR and barcode scanner | `DisableQrScanner` |
| Disable pin to screen | `DisablePinToScreen` |
| Disable saving to disk (DLP) | `DisableSaveToDisk`. See [Data loss prevention](#data-loss-prevention-and-watermark) |
| Enforce watermark | `EnforceWatermark`, with `WatermarkTemplate` (default `{user} · {machine} · {date} {time}`) |
| Capture history size | `MaxHistoryItems`: 0 to 100 (default 24) |
| First step number | `DefaultStepStartNumber`: 1 to 999 |
| Annotation style | `DefaultStrokeColor` (`#RRGGBB`), `DefaultStrokeThickness` (1 to 12), `BeautyFrameByDefault` |
| Redaction defaults | `BlurStrength` (4 to 28), `DimOpacityPercent` (20 to 85) |

### Automatic Updates (GitHub)

| Policy | Values and notes |
| --- | --- |
| Enable automatic updates | `EnableAutoUpdate`. Off also forces the mode to `Disabled` |
| Update behavior | `AutoUpdateMode`: `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` |
| Check interval | `UpdateCheckIntervalHours`: 1 to 720 (default 24) |
| Update source | `CustomUpdateUrl`: `owner/repo` or an HTTPS URL. See [Updates and silent install](Updates-and-Silent-Install#update-settings) |

### Security and Persistence

| Policy | Values and notes |
| --- | --- |
| Protection profile | `ProtectionProfile`: 0, 1 or 2. See [Protection profiles](#protection-profiles) |
| Prevent users from exiting | `PreventUserExit` |
| Watchdog Guardian | `EnableWatchdogGuardian` |
| Process DACL | `ProtectProcessDacl` |
| Tray icon always visible | `AlwaysShowTrayIcon`. Keeps the icon out of the hidden-icons flyout |

### Enterprise Branding and Customization

| Policy | Values and notes |
| --- | --- |
| Company branding | `CompanyName`, `CustomAppSubtitle`, `CustomLogoPath`. See [Branding](#branding) |
| IT support link | `CustomSupportLabel`, `CustomSupportUrl` (`https:`, `http:` or `mailto:`) |
| Tray single-click action | `TrayClickAction`: `StartCapture`, `OpenHub`, `QuickOcr`, `RepeatLastRegion` |
| Hide update settings | `HideUpdateSettings`. The System tab shows "Updates managed by your organization" |
| Hide the About tab | `HideAboutSection` |

## Protection profiles

One setting, `ProtectionProfile`, turns on a set of protections. Higher profiles include the lower ones.

| Profile | Name in the policy | What it does |
| --- | --- | --- |
| `0` | Standard | Nothing extra. Users can exit the app |
| `1` | Managed Tray | Users cannot exit: the tray menu shows "Protected by corporate policy" instead of Exit, and closing the window sends it to the tray. The app starts with Windows and the tray icon stays visible. `AtlasScreenShot.exe --quit` and `--uninstall` are refused unless run elevated |
| `2` | Maximum Resilience | Profile 1, plus the **watchdog** (`AtlasGuardian.exe` restarts the app in under a second if it is killed) and the **process DACL** (standard users lose the right to terminate or suspend the process) |

Details:

- **Guardian.** It runs detached from the app (outside its job object), so ending the app's process tree does not end the Guardian. If the app keeps dying, the Guardian slows down instead of looping: at most 8 restarts in 5 minutes, then a growing pause up to 5 minutes. Events go to `%LOCALAPPDATA%\AtlasScreenShot\Logs\resilience.log`.
- **DACL.** Only standard users are restricted. SYSTEM and administrators keep full access, so tools such as the Intune agent and administrators can still stop the process.
- **Authorized stops.** Windows shutdown, sign-out and the MSI setup are not treated as attacks. The Guardian pauses while a setup runs.
- **Single settings.** `PreventUserExit`, `EnableWatchdogGuardian` and `ProtectProcessDacl` can be set one by one, and a single policy beats the profile. Setting `PreventUserExit` to enabled, with no profile or with profile 2, also turns on the watchdog and the DACL. Choose profile 1 to keep it without the Guardian.
- **The MSI properties** `PROTECTIONPROFILE`, `PREVENTEXIT`, `ENABLEWATCHDOG` and `PROTECTDACL` only seed the starting values, and a profile can raise them but never lower them. Use the policies to enforce.
- **Scheduled task.** The MSI always registers `\AtlasScreenShot\AtlasScreenShot-Guardian` (runs `AtlasGuardian.exe --ensure-running` at sign-in and every minute, for the Users group). With the watchdog off the Guardian exits at once. The task also brings the app back after a setup.
- **Shared PCs.** Each signed-in user has their own copy of the app and their own Guardian. They act only on their own session.

## Data loss prevention and watermark

`DisableSaveToDisk` turns Atlas into a clipboard-only tool:

- The Save button disappears (capture bar, editor, pin menu), and **Open save folder** is hidden.
- The drag shelf is blocked and **Save every capture** is forced off.
- A workflow that saves (`QuickSaveAndCopy`) becomes copy only.

`EnforceWatermark` stamps every capture with `WatermarkTemplate` (`{user}`, `{machine}`, `{date}`, `{time}`, `{company}`). Combine it with `DisableOcr`, `DisableQrScanner` and `DisablePinToScreen` to cut the other ways a screenshot can leave the app.

## Branding

| Value | Rule |
| --- | --- |
| `CompanyName` | Shown in the header and tray, and used by the `{company}` file-name and watermark token |
| `CustomAppSubtitle` | Replaces the line under the app name |
| `CustomLogoPath` | PNG, ICO or JPG on a local drive. Environment variables are expanded. UNC paths, `http:` and `file:` addresses are ignored. The file must exist, be under 5 MB and not be empty |
| `CustomSupportLabel`, `CustomSupportUrl` | A link button in the header and tray. The address must start with `https:`, `http:` or `mailto:` |

Put the logo in a folder that standard users can only read, for example `C:\ProgramData\Contoso\logo.png` with read-only rights, or `C:\Program Files\Contoso\`. The MSI properties `COMPANYNAME`, `SUPPORTLABEL` and `SUPPORTURL` set the company name and the support link as defaults. The MSI has no property for the logo and the subtitle: use the policy, or write `CustomLogoPath` and `CustomAppSubtitle` under `HKLM\Software\AtlasScreenShot\Defaults` yourself. Users can also set a logo and subtitle in **Settings › Identity, Tray & HUD** unless a policy locks them.

## Command line for automation

| Command | What it does |
| --- | --- |
| `AtlasScreenShot.exe --version` | Prints the version |
| `AtlasScreenShot.exe --status` | JSON health report: version, install scope, update mode, protection profile, number of active policies, hotkey engine state |
| `AtlasScreenShot.exe --background` | Starts hidden in the tray |
| `AtlasScreenShot.exe --capture [Region\|Circular\|Window\|Monitor\|FullScreen\|Freeform]` | Starts a capture in the running app (default mode if you leave it out) |
| `AtlasScreenShot.exe --update [--silent]` | Checks and installs an update. See [Updates and silent install](Updates-and-Silent-Install#check-or-update-by-hand) |
| `AtlasScreenShot.exe --quit` | Closes the running app. Refused while `PreventUserExit` is active, unless elevated |
| `AtlasScreenShot.exe --install [--silent]` and `--uninstall` | Per-user install and uninstall. See [Updates and silent install](Updates-and-Silent-Install#per-user-install-and-uninstall) |

## Limits to know

- **Not tamper-proof.** `PreventUserExit` and the profiles stop ordinary exits and ordinary users. Administrators, SYSTEM, Windows shutdown and sign-out, and the MSI setup still work on purpose.
- **Shortcut conflicts.** If a policy shortcut and a local shortcut use the same keys, the policy one wins. Two policy shortcuts with the same keys are a configuration error, and the first one wins. The count appears as `Conflicts` in the hotkey engine status of `--status` and **Copy Diagnostics**.
- **Keys Atlas cannot promise.** Windows-reserved shortcuts, the secure desktop (UAC, sign-in) and keys handled only by laptop firmware may not reach any app. Test each model.
- **Managed values do not overwrite user values.** A policy locks a setting while it applies. When you remove it, the user's own value is back.

## Pilot first

Test on a small group before a wide rollout. The [enterprise hardening notes](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/docs/ENTERPRISE-HARDENING.md) list what is tested before each release: shortcuts as a standard user, exit and Guardian recovery, upgrade, update mirror, logo, languages, policy removal. Reuse that list as your pilot checklist. The [Intune deployment guide](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/docs/INTUNE-DEPLOYMENT.md) repeats the deployment options in a shorter form.

---

| Previous | Home | Next |
| :--- | :---: | ---: |
| [← Updates and silent install](Updates-and-Silent-Install) | [Wiki Home](Home) | [Troubleshooting and FAQ →](Troubleshooting-and-FAQ) |
