<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Atualizacoes-e-Instalacao-Silenciosa">🇧🇷 Português (Brasil)</a> · <a href="Actualizaciones-e-Instalacion-Silenciosa">🇪🇸 Español</a>
</p>

> [Wiki Home](Home) › **Updates and silent install**

# Updates and silent install

How Atlas ScreenShot updates itself, and how to install it with no wizard.

## Summary

| Your install | How it updates | UAC prompt |
| --- | --- | --- |
| MSI (Program Files) | Silent, through a scheduled task that runs as SYSTEM (new in 1.2.7) | None |
| Portable ZIP or per-user install | The app replaces its own files in place, silently | None |
| From 1.2.6 or older to 1.2.7 | The old version does this one update | Possibly, once. See [the first jump](#the-first-jump-to-127) |

- Only **stable** releases are installed. Drafts, pre-releases and `-beta` or `-rc` tags are ignored. There is no update channel.
- Every package is checked against the SHA-256 in `SHA256SUMS.txt` of the same release before it is installed. Downloads use HTTPS only.
- Nothing is sent to GitHub except the request for the release files.

## How updates work

### MSI installs (1.2.7 and later)

```mermaid
flowchart LR
  A["App finds a new stable release<br/>and no window is open"] --> B["Starts the task<br/>AtlasScreenShot-Updater<br/>(runs as SYSTEM)"]
  B --> C["Downloads the MSI<br/>checks SHA-256"]
  C --> D["Setup closes the app<br/>msiexec /qn"]
  D --> E["App returns in the tray<br/>in about a minute"]
```

1. The app looks for a new release a few seconds after it starts, then every 24 hours by default.
2. When it finds a newer stable release and **nothing is open** (no capture, no editor, no main window), it starts the on-demand scheduled task `\AtlasScreenShot\AtlasScreenShot-Updater`. There is no UAC prompt, no installer window and no notification. If something is open, the app waits and checks again every 30 seconds.
3. The task runs as SYSTEM: `AtlasScreenShot.exe --update --silent`. It downloads the MSI and verifies its SHA-256 against `SHA256SUMS.txt`.
4. Setup closes the app and installs the new version with `msiexec /qn`.
5. The app comes back by itself in the tray within about a minute.

| Task detail | Value |
| --- | --- |
| Name | `\AtlasScreenShot\AtlasScreenShot-Updater` |
| Runs as | SYSTEM |
| Command | `"C:\Program Files\Atlas ScreenShot\AtlasScreenShot.exe" --update --silent` |
| Starts | On demand only. There is no schedule |
| Who may start it | Any signed-in user. Administrators and SYSTEM have full control |

**Why this is safe to leave open to every user.** The task only installs the latest stable release from the configured update source, after the SHA-256 check. It reads its settings only from HKLM (policies and the MSI defaults), never from the user who started it. A user cannot make it install another file or use another source.

A version that fails verification is not downloaded again for 24 hours (network errors and timeouts do not count). The app tries once per version, and again after 12 hours if it is still on the old version.

If the task was removed or cannot start, the **System** tab shows **Update now**, which asks for UAC (the way 1.2.6 worked).

**Result and logs.** The last result is written to `HKLM\Software\AtlasScreenShot\Updater` and shown on the **System** tab, under **GitHub Automatic Updates**.

| Value | Content |
| --- | --- |
| `State` | `up-to-date`, `disabled`, `skipped`, `installing`, `installed` or `failed`. `installing` is written when msiexec starts; since the setup ends the updater, it is usually the last state of an update that worked (check the installed version) |
| `Version`, `Message` | The version concerned and a short text |
| `LogPath` | The msiexec log of that run |
| `LastRunUtc` | When it ran |

Logs of the SYSTEM run are in `C:\Windows\System32\config\systemprofile\AppData\Local\AtlasScreenShot\Logs`.

To run an update now on one PC (as an administrator): `schtasks /run /tn "\AtlasScreenShot\AtlasScreenShot-Updater"`.

### Portable and per-user installs

These copies update themselves in place, silently, as before. Like an MSI update, it starts only when no Atlas window is open (the app checks every 30 seconds), because the update closes the app. The app downloads the ZIP, checks the SHA-256, then swaps `AtlasScreenShot.exe` and `AtlasGuardian.exe` in its own folder. If a step fails, both files are restored. The old files (`*.old`) are removed after the new version has run for two minutes. The folder must be writable by the user.

### The first jump to 1.2.7

Going from **1.2.6 or older** to 1.2.7, the **old** version does the update, because the silent task only exists once 1.2.7 is installed. The old updater may still show the UAC prompt and the installer progress window. This happens once. Every update after 1.2.7 is silent.

You can also skip the wait: install the 1.2.7 MSI by hand or push it with Intune.

## Update settings

| Setting | In the app (System tab) | Policy | MSI property |
| --- | --- | --- | --- |
| Automatic updates on or off | Enable automatic GitHub update checks & updates | `EnableAutoUpdate` | `ENABLEAUTOUPDATE` |
| Update mode | Update mode | `AutoUpdateMode` | `AUTOUPDATEMODE` |
| Hours between checks | Interval (hours) | `UpdateCheckIntervalHours` (1 to 720, default 24) | None |
| Update source | None | `CustomUpdateUrl` | None |
| Hide the update controls | None | `HideUpdateSettings` | None |

Update modes:

| `AutoUpdateMode` | Meaning |
| --- | --- |
| `AutoInstall` (default) | Checks and installs silently in the background |
| `NotifyOnly` | Checks and shows a notification. Nothing is installed |
| `ManualOnly` | No automatic checks. Use **Check for updates now** |
| `Disabled` | No update checks at all. For PCs updated through Intune |

**Update source.** By default the app uses `sesantanajr/Atlas-ScreenShot` on GitHub. `CustomUpdateUrl` accepts `owner/repo` or an `https://` URL: a GitHub repository, or an internal mirror. It cannot be set from the user's own settings file, only by policy. A mirror must answer `/releases/latest` with a redirect to `/releases/tag/v<version>` and serve `/releases/download/v<version>/` with `Atlas-ScreenShot-<version>-x64.msi`, `Atlas-ScreenShot-<version>-portable-x64.zip` and `SHA256SUMS.txt`.

## Check or update by hand

| Command | What it does |
| --- | --- |
| `AtlasScreenShot.exe --update` | Looks for a newer stable release and installs it |
| `AtlasScreenShot.exe --update --silent` | The same, with no window. Run it as SYSTEM or elevated for a fully silent MSI update. The SYSTEM task runs exactly this |
| `AtlasScreenShot.exe --status` | Prints the health report as JSON (version, install scope, update mode, policies) |

Intune can run the update as a remediation: see [Enterprise](Enterprise-Intune-and-ADMX-Policies#intune-remediations).

## Silent install

```text
msiexec /i Atlas-ScreenShot-1.2.7-x64.msi /qn /norestart /l*v "%TEMP%\atlas-install.log"
```

Run it from an elevated prompt or as SYSTEM. Add public properties (below) after the switches. Quote values that contain spaces:

```text
msiexec /i Atlas-ScreenShot-1.2.7-x64.msi /qn /norestart /l*v "%TEMP%\atlas-install.log" COMPANYNAME="Contoso" THEME=Dark PREVENTEXIT=1
```

Exit code `0` means success and `3010` means success with a restart pending.

### Public properties

These are the options of the MSI. They set **machine defaults** under `HKLM\Software\AtlasScreenShot\Defaults`: the starting values for each user who has no saved settings yet. A policy still overrides them. To enforce a value, use the [ADMX policies](Enterprise-Intune-and-ADMX-Policies#how-settings-are-resolved).

| Property | Default | Accepted values | Stored as |
| --- | --- | --- | --- |
| `AUTOSTART` | `1` | `1` or `0`. Start with Windows: adds the machine `Run` entry (`AtlasScreenShot.exe --background`) | `AutoStart` |
| `REPLACEPRINTSCREEN` | `1` | `1` or `0`. Atlas takes the `PrintScreen` key | `ReplacePrintScreen` |
| `DEFAULTLANG` | `Auto` | `Auto`, `en-US`, `pt-BR`, `es-ES` | `DefaultLanguage` |
| `THEME` | `System` | `System`, `Dark`, `Light` | `ThemeMode` |
| `ACCENT` | `4F6BF6` | Six hex digits, for example `3B82F6` | `AccentColor` |
| `CAPTUREMODE` | `Region` | `Region`, `Circular`, `Window`, `Monitor`, `FullScreen`, `Freeform` | `DefaultCaptureMode` |
| `DELAYSECONDS` | `0` | `0` to `30` | `DefaultDelaySeconds` |
| `WORKFLOW` | `Annotate` | `Annotate`, `QuickCopy`, `QuickSaveAndCopy`, `OpenStudio` | `PostCaptureWorkflow` |
| `JPEGQUALITY` | `94` | `50` to `100` (WebP and JPEG) | `JpegQuality` |
| `TRAYCLICKACTION` | `StartCapture` | `StartCapture`, `OpenHub`, `QuickOcr`, `RepeatLastRegion` | `TrayClickAction` |
| `ALWAYSSHOWTRAY` | `1` | `1` or `0`. Keep the tray icon out of the hidden-icons flyout | `AlwaysShowTrayIcon` |
| `FORCEPRINTSCREEN` | `0` | `1` or `0`. `PrintScreen` always captures | `ForcePrintScreenKey` |
| `INTERCEPTWINSHIFTS` | `0` | `1` or `0`. For laptops whose `Fn+Print` sends `Win+Shift+S` | `InterceptWinShiftS` |
| `LOCKHOTKEYS` | `0` | `1` or `0`. Users cannot change shortcuts | `LockHotkeys` |
| `DISABLESAVETODISK` | `0` | `1` or `0`. Clipboard-only (DLP) mode | `DisableSaveToDisk` |
| `DISABLEQR` | `0` | `1` or `0`. Turns off the QR scanner | `DisableQrScanner` |
| `ENABLEAUTOUPDATE` | `1` | `1` or `0` | `EnableAutoUpdate` |
| `AUTOUPDATEMODE` | `AutoInstall` | `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` | `AutoUpdateMode` |
| `PROTECTIONPROFILE` | `0` | `0` Standard, `1` Managed Tray, `2` Maximum Resilience. A higher profile also raises `PREVENTEXIT`, `ENABLEWATCHDOG`, `PROTECTDACL` and `AUTOSTART` | `ProtectionProfile` |
| `PREVENTEXIT` | `0` | `1` or `0`. Users cannot exit from the tray | `PreventUserExit` |
| `ENABLEWATCHDOG` | `0` | `1` or `0`. Guardian restarts the app if it is killed | `EnableWatchdogGuardian` |
| `PROTECTDACL` | `0` | `1` or `0`. Standard users cannot terminate the process | `ProtectProcessDacl` |
| `COMPANYNAME` | empty | Text shown as the brand and in the `{company}` token | `CompanyName` |
| `SUPPORTLABEL` | empty | Text of the quick-link button | `CustomSupportLabel` |
| `SUPPORTURL` | empty | `https:`, `http:` or `mailto:` link for that button | `CustomSupportUrl` |

The package also declares `GUARDIANTASK`, but nothing reads it: the Guardian scheduled task is always registered. Details of the protection options are in [Enterprise](Enterprise-Intune-and-ADMX-Policies#protection-profiles).

### Your options are remembered on upgrade

From 1.2.7, the MSI keeps the options you chose at install time.

- Each property is stored under `HKLM\Software\AtlasScreenShot\Defaults`.
- An upgrade or reinstall that does not pass a property **keeps** the stored value. This includes the silent updates, which run `msiexec` without properties.
- A value passed on the command line **wins** and is stored.
- The default in the table applies only when there is neither.
- Before 1.2.7 every update reset all options to the defaults.

The 1.2.7 installer reads the same registry values, so it also picks up the options of an existing 1.2.6 installation.

To change one option later, run the MSI again with the new value, for example `msiexec /i Atlas-ScreenShot-1.2.7-x64.msi /qn /norestart THEME=Light`. An empty value on the command line does not clear a stored one: clear the text options (`COMPANYNAME`, `SUPPORTLABEL`, `SUPPORTURL`) in the registry, or uninstall first.

> [!NOTE]
> The Intune wrapper `Install-AtlasScreenShot.ps1` passes 17 properties on every run (language, theme, accent, capture mode, delay, workflow, JPEG quality, start with Windows, PrintScreen options, protection profile, tray, save and QR switches), using its own defaults when you do not set a parameter. Those values always win over the stored ones. To keep stored options during an upgrade, call `msiexec` without them. The same applies to the command-line arguments of an Intune line-of-business app. The text properties (`COMPANYNAME`, `SUPPORTLABEL`, `SUPPORTURL`) are passed only when you give them a value.

### After a silent install

If `AUTOSTART=1` (the default), the app starts **hidden in the tray** for each signed-in user within about a minute.

How it works: the setup records the time of the install in `HKLM\Software\AtlasScreenShot\LastSetupUtcTicks`. The Guardian scheduled task (`\AtlasScreenShot\AtlasScreenShot-Guardian`, registered by the MSI) runs at sign-in and every minute for each user. When it sees a setup newer than the last one it handled for that user, and not older than 12 hours, it starts `AtlasScreenShot.exe --background` once, unless the app is already running. A user who signs in later than 12 hours after the install gets the app through the normal start with Windows.

With `AUTOSTART=0` the app does not start by itself. Users open it from the Start menu.

A silent install also adds the desktop shortcut. The wizard lets you untick it.

### Silent uninstall

```text
msiexec /x Atlas-ScreenShot-1.2.7-x64.msi /qn /norestart
```

You can also use the product code instead of the MSI file. The code can change from one version to the next, so look it up:

```powershell
$app = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue |
  Where-Object DisplayName -eq 'Atlas ScreenShot' | Select-Object -First 1
msiexec /x $app.PSChildName /qn /norestart
```

The uninstall closes the app and removes the Guardian and Updater scheduled tasks. Your `settings.json` is not touched.

### Intune scripts

The folder [`packaging/intune`](https://github.com/sesantanajr/Atlas-ScreenShot/tree/main/packaging/intune) has ready-made scripts: `Install-AtlasScreenShot.ps1` and `Uninstall-AtlasScreenShot.ps1` wrap `msiexec /qn` and `msiexec /x`, and the others handle detection, health checks, remediation and the Guardian task. They are described in [Enterprise](Enterprise-Intune-and-ADMX-Policies#intune-deployment-options). The uninstall script also deletes `HKLM\Software\AtlasScreenShot`, so a later install starts again from the defaults.

### Per-user install and uninstall

For the portable copy (no MSI, no admin rights):

| Command | What it does |
| --- | --- |
| `AtlasScreenShot.exe --install --silent` | Copies `AtlasScreenShot.exe` and `AtlasGuardian.exe` to `%LOCALAPPDATA%\Programs\Atlas ScreenShot`, adds a Start menu shortcut and a Settings › Apps entry, and sets start with Windows, PrintScreen replacement and automatic updates to on (unless a policy locks them). It shows no window, does not open the app and adds no desktop shortcut. Exit code `1` on failure |
| `AtlasScreenShot.exe --uninstall` | Closes the app and removes the start entry, the Settings › Apps entry and the shortcuts. The folder is deleted about two seconds later. Your `settings.json` stays. Exit code `1` when it is blocked: with `PreventUserExit` active, only an administrator can run it |

The Settings › Apps entry uses `AtlasScreenShot.exe --uninstall --silent` as its quiet uninstall command. If the copy runs from `Program Files` (an MSI install), `--install` copies nothing. Use `msiexec /x` to remove an MSI install.

---

| Previous | Home | Next |
| :--- | :---: | ---: |
| [← Shortcuts and settings](Shortcuts-Settings-and-Updates) | [Wiki Home](Home) | [Enterprise: Intune and ADMX →](Enterprise-Intune-and-ADMX-Policies) |
