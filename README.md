![Atlas ScreenShot: capture, annotate and share on Windows](docs/assets/atlas-screenshot-cover.svg)

<p align="center">
  <strong>🇺🇸 English</strong> · <a href="README.pt-BR.md">🇧🇷 Português (Brasil)</a> · <a href="README.es.md">🇪🇸 Español</a>
</p>

<p align="center">
  <b>Free, open-source screen capture and annotation for Windows 10 and 11.</b><br>
  Capture an area, a window or a screen, mark it up, copy text with offline OCR and share. It also installs, updates and is managed silently across a company, with Intune and 49 ADMX policies.
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-x64.msi"><img src="docs/assets/download-msi-en.svg" alt="Download Atlas ScreenShot 1.2.7, Windows x64 MSI" width="272"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-admx-policies.zip"><img src="docs/assets/download-admx-en.svg" alt="Download ADMX policies 1.2.7, 49 Intune and GPO policies" width="265"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki"><img src="docs/assets/open-wiki-en.svg" alt="Open the Atlas ScreenShot wiki" width="258"></a>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/sesantanajr/Atlas-ScreenShot/build.yml?branch=main&style=flat-square&label=Windows%20CI" alt="Windows CI"></a>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="https://img.shields.io/github/v/release/sesantanajr/Atlas-ScreenShot?style=flat-square&color=4F6BF6&label=Release" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-10B981?style=flat-square" alt="MIT license"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0EA5E9?style=flat-square" alt="Windows 10 and 11, x64">
  <img src="https://img.shields.io/badge/.NET%208-self--contained-6366F1?style=flat-square" alt="Self-contained .NET 8">
  <img src="https://img.shields.io/badge/Intune-MSI%20%2B%2049%20ADMX-D99B26?style=flat-square" alt="Intune: MSI and 49 ADMX policies">
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#updates">Updates</a> ·
  <a href="#enterprise">Enterprise</a> ·
  <a href="#shortcuts">Shortcuts</a> ·
  <a href="#command-line">Command line</a> ·
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki"><b>Wiki</b></a> ·
  <a href="CHANGELOG.md">Release notes</a>
</p>

<p align="center">
  <a href="docs/screenshots/dashboard-dark.png"><img src="docs/screenshots/dashboard-dark.png" alt="Atlas ScreenShot main window, dark theme" width="82%"></a>
</p>

<details>
<summary><b>More screenshots</b></summary>
<br>

<table>
  <tr>
    <td width="50%"><b>Capture HUD with magnifier</b><br><a href="docs/screenshots/capture-hud.png"><img src="docs/screenshots/capture-hud.png" alt="Capture HUD with the mode bar and the magnifier loupe" width="100%"></a></td>
    <td width="50%"><b>Annotation bar</b><br><a href="docs/screenshots/capture-editor.png"><img src="docs/screenshots/capture-editor.png" alt="Annotation bar over a captured area" width="100%"></a></td>
  </tr>
  <tr>
    <td width="50%"><b>Studio editor</b><br><a href="docs/screenshots/studio-editor.png"><img src="docs/screenshots/studio-editor.png" alt="Studio editor with a gradient backdrop" width="100%"></a></td>
    <td width="50%"><b>Light theme</b><br><a href="docs/screenshots/dashboard-light.png"><img src="docs/screenshots/dashboard-light.png" alt="Main window, light theme" width="100%"></a></td>
  </tr>
  <tr>
    <td width="50%"><b>Shortcuts</b><br><a href="docs/screenshots/settings-hotkeys.png"><img src="docs/screenshots/settings-hotkeys.png" alt="Shortcuts tab" width="100%"></a></td>
    <td width="50%"><b>Settings</b><br><a href="docs/screenshots/settings-capture.png"><img src="docs/screenshots/settings-capture.png" alt="Capture and Style settings" width="100%"></a></td>
  </tr>
  <tr>
    <td width="50%"><b>Updates, policies and diagnostics</b><br><a href="docs/screenshots/updates-intune.png"><img src="docs/screenshots/updates-intune.png" alt="System tab with automatic updates and active policies" width="100%"></a></td>
    <td width="50%"><b>Corporate branding</b><br><a href="docs/screenshots/corporate-branding.png"><img src="docs/screenshots/corporate-branding.png" alt="Company name, logo and support link set by policy" width="100%"></a></td>
  </tr>
</table>

<sub>The screenshots were taken with version 1.2.6 and the Portuguese interface. The layout is the same in 1.2.7.</sub>

</details>

## What it does

- **Six capture modes:** rectangle, circle, freehand lasso, window, one monitor or all monitors. Press `PrintScreen` and drag. Mixed-DPI, multi-monitor setups work at the real pixel size.
- **Precision HUD:** magnifier loupe, 8 resize handles, `Space` to move the selection, `Shift` for 1:1, `C` to copy the `#HEX` color under the cursor, repeat the last area with one key.
- **Annotate right away:** arrow, rectangle, ellipse, line, pen, highlighter, text, numbered steps, ruler, spotlight, blur and pixelate. Single-key tools.
- **Studio editor:** gradient backdrops, padding, a window-style header, watermark and export to PNG, WebP, JPEG or BMP.
- **Offline OCR and QR:** copy text from any capture or straight from the screen, and read QR codes and barcodes. Nothing leaves your PC.
- **Also:** pin a capture on top of other windows, color picker, delayed capture, paste an image from the clipboard to edit it, drag recent captures into chat or e-mail.
- **Private by design:** no telemetry, no account, no cloud. The only network traffic is the update check on GitHub.
- **Looks and speaks your way:** English, Portuguese and Spanish, dark and light themes, accent color, tray-resident.

## Install

Windows 10 (version 1809) or Windows 11, 64-bit. Pick one:

| Option | Admin rights | Updates | Get it |
| --- | --- | --- | --- |
| **MSI** (recommended) | Once, to install | Silent, in the background, no UAC prompt | [`Atlas-ScreenShot-1.2.7-x64.msi`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-x64.msi) |
| **Portable ZIP** | None | The app replaces its own files, silently | [`Atlas-ScreenShot-1.2.7-portable-x64.zip`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-portable-x64.zip) |
| **ADMX policies and Intune scripts** | For administrators | | [`Atlas-ScreenShot-1.2.7-admx-policies.zip`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-admx-policies.zip) |

**MSI:** open the file and follow the wizard (the installer wizard is always in Portuguese; the app follows your language). It installs to `C:\Program Files\Atlas ScreenShot`, starts with Windows and replaces the `PrintScreen` key. Run the MSI again to upgrade.

**Silent install** (scripts, Intune, other tools). Run it as administrator or SYSTEM:

```text
msiexec /i Atlas-ScreenShot-1.2.7-x64.msi /qn /norestart /l*v "%TEMP%\atlas-install.log"
```

Add options after it, for example `THEME=Dark DEFAULTLANG=en-US COMPANYNAME="Contoso" PROTECTIONPROFILE=2`. The app then starts hidden in the tray for signed-in users within about a minute. Silent uninstall: `msiexec /x Atlas-ScreenShot-1.2.7-x64.msi /qn /norestart`. All options: [Updates and silent install](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Updates-and-Silent-Install#public-properties).

**Portable:** unzip anywhere and run `AtlasScreenShot.exe`. Settings go to `%APPDATA%\AtlasScreenShot`. To add a Start menu entry and Settings › Apps entry for the current user only, run `AtlasScreenShot.exe --install`.

**Check your download.** Compare its hash with the matching line of [`SHA256SUMS.txt`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/SHA256SUMS.txt):

```powershell
Get-FileHash .\Atlas-ScreenShot-1.2.7-x64.msi -Algorithm SHA256
```

The build provenance can be checked with `gh attestation verify <file> -R sesantanajr/Atlas-ScreenShot`.

## Updates

Atlas checks GitHub Releases and installs **stable** releases only. Every file is checked against `SHA256SUMS.txt` before it runs. There is no update channel and no telemetry.

- **MSI installs update silently (new in 1.2.7).** When a new release is found and no Atlas window is open, the app starts a scheduled task that runs as SYSTEM (`AtlasScreenShot-Updater`). There is no UAC prompt, no installer window and no notification. Setup closes the app, installs with `msiexec /qn`, and the app comes back in the tray within about a minute. Your install options are kept.
- **Portable copies** replace their own files in place, also silently.
- **The first jump to 1.2.7** is done by the older version, so from 1.2.6 or earlier you may see the UAC prompt and the installer window once. Every update after 1.2.7 is silent.
- **Control it** in the app (System tab) or with policies: `EnableAutoUpdate`, `AutoUpdateMode` (`AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled`), `UpdateCheckIntervalHours` and `CustomUpdateUrl` for an internal mirror.

Details and troubleshooting: [Updates and silent install](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Updates-and-Silent-Install).

## Enterprise

- **MSI for Intune or any deployment tool.** Self-contained, no .NET runtime to install, with 25 options for defaults (language, theme, protection profile, branding and more). Scripts for install, uninstall, detection, health check and remediation are in [`packaging/intune`](packaging/intune).
- **49 ADMX policies** in English, Portuguese and Spanish, for Intune (Import ADMX) and Group Policy. Device policies beat user policies, and changes apply within 5 seconds, with no restart.
- **Enforcement modes:** locked settings, seeded defaults, or a kiosk mode that hides the settings.
- **Protection profiles:** stop users from exiting the app, and optionally bring it back within a second if someone kills it (the Guardian) and block process termination for standard users.
- **Data loss prevention:** clipboard-only mode (no saving to disk), enforced watermark, and switches to turn off OCR, QR scanning and pin to screen.
- **Branding:** company name, logo, subtitle and an IT support link.

Guides: [Enterprise: Intune and ADMX](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Enterprise-Intune-and-ADMX-Policies), [Group Policy reference](docs/GROUP-POLICY-ADMX.md), [Intune deployment guide](docs/INTUNE-DEPLOYMENT.md), [Enterprise hardening notes](docs/ENTERPRISE-HARDENING.md).

## Shortcuts

All shortcuts are global and can be changed in the **Shortcuts** tab (or locked by policy).

| Action | Default |
| --- | --- |
| Capture with the default mode | `PrintScreen` (laptops: also `Fn+Print`, `Shift+Print`) |
| Rectangular area | `Ctrl+Shift+S` |
| Circular area | `Ctrl+Shift+C` |
| Freehand lasso | `Ctrl+Shift+L` |
| Repeat last area | `Ctrl+Shift+R` |
| Window | `Alt+PrintScreen` |
| One monitor | `Ctrl+Alt+PrintScreen` |
| All monitors | `Ctrl+PrintScreen` |
| Delayed capture | `Ctrl+Shift+D` |
| OCR: copy text from the screen | `Ctrl+Shift+O` |
| Color picker | `Ctrl+Shift+P` |
| Open Atlas ScreenShot | `Ctrl+Shift+A` |

If `Fn+Print` opens the Windows snipping tool, see [Troubleshooting](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Troubleshooting-and-FAQ#fnprint-opens-the-snipping-tool-or-does-nothing).

## Command line

| Command | What it does |
| --- | --- |
| `AtlasScreenShot.exe --background` | Starts hidden in the tray |
| `AtlasScreenShot.exe --capture [Region\|Circular\|Window\|Monitor\|FullScreen\|Freeform]` | Starts a capture in the running app |
| `AtlasScreenShot.exe --update [--silent]` | Checks for and installs an update |
| `AtlasScreenShot.exe --status` | Prints a JSON health report |
| `AtlasScreenShot.exe --version` | Prints the version |
| `AtlasScreenShot.exe --quit` | Closes the running app |
| `AtlasScreenShot.exe --install [--silent]` / `--uninstall` | Per-user install and uninstall of the portable copy |

## Documentation

The [wiki](https://github.com/sesantanajr/Atlas-ScreenShot/wiki) is the user manual, in English, Portuguese and Spanish.

| Page | What is in it |
| --- | --- |
| [Getting started](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Getting-Started-and-Installation) | Requirements, install types, first run, where files are kept |
| [Capture modes and HUD](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Capture-Modes-and-HUD) | The six modes, the HUD and precision tips |
| [Annotations, Studio, OCR and QR](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Annotations-Studio-OCR-and-QR) | Tools, editor, text and QR recognition, pin to screen |
| [Shortcuts and settings](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Shortcuts-Settings-and-Updates) | Every shortcut and setting |
| [Updates and silent install](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Updates-and-Silent-Install) | How updates work, MSI options, silent install and uninstall |
| [Enterprise: Intune and ADMX](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Enterprise-Intune-and-ADMX-Policies) | Deployment, policies, protection profiles |
| [Troubleshooting and FAQ](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Troubleshooting-and-FAQ) | Fixes for common problems |

## Build from source

You need Windows, the .NET 8 SDK and, for the MSI, WiX 5.

```powershell
dotnet test tests/AtlasScreenShot.Tests -c Release

dotnet publish src/AtlasScreenShot/AtlasScreenShot.csproj -c Release -r win-x64 --self-contained true -o publish/msi
dotnet publish src/AtlasGuardian/AtlasGuardian.csproj -c Release -r win-x64 --self-contained true -o publish/msi

dotnet tool install --global wix --version 5.0.2
wix extension add -g WixToolset.UI.wixext/5.0.2
New-Item -ItemType Directory -Force dist | Out-Null
wix build packaging/msi/AtlasScreenShot.wxs -ext WixToolset.UI.wixext -culture pt-BR -arch x64 -pdbtype none -b "PublishDir=$PWD\publish\msi" -d Version=1.2.7 -o dist\Atlas-ScreenShot-1.2.7-x64.msi
```

`python3 tools/validate_repo.py` checks that the three languages stay in sync and that the ADMX, ADML and XAML files are valid. The release workflow in [`.github/workflows/build.yml`](.github/workflows/build.yml) builds the MSI, the portable ZIP, the policy ZIP and `SHA256SUMS.txt`.

## Contributing, security and license

- [Contributing](CONTRIBUTING.md). Every UI string goes into the three language files.
- [Security policy](SECURITY.md): report vulnerabilities privately.
- [Code signing policy](CODE_SIGNING_POLICY.md).
- [MIT license](LICENSE), by [Jornada 365](https://jornada365.cloud).
