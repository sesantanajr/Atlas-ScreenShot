![Atlas ScreenShot: capture, mark up and share](docs/assets/cover-en-US.png)

<p align="center">
  <strong>🇺🇸 English</strong> · <a href="README.pt-BR.md">🇧🇷 Português (Brasil)</a> · <a href="README.es.md">🇪🇸 Español</a>
</p>

<p align="center">
  <b>Free and open-source screen capture and markup for Windows 10 and 11.</b><br>
  A 2 MB program that opens at once, never sends your captures anywhere and updates itself, silently.
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="docs/assets/download-msi-en.svg" alt="Download for Windows 10 and 11" width="260"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Enterprise-Intune-and-ADMX-Policies"><img src="docs/assets/download-admx-en.svg" alt="For companies: MSI, Intune and 53 ADMX policies" width="260"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki"><img src="docs/assets/open-wiki-en.svg" alt="Open the manual in the wiki" width="260"></a>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/sesantanajr/Atlas-ScreenShot/build.yml?branch=main&style=flat-square&label=tests" alt="Automatic tests"></a>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="https://img.shields.io/github/v/release/sesantanajr/Atlas-ScreenShot?style=flat-square&color=4F6BF6&label=version" alt="Latest version"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-10B981?style=flat-square" alt="MIT license"></a>
</p>

## What it does

- **Captures the way you need.** Press `Print Screen`, then click a window or drag an area. It also captures one screen, all screens, a circle or a free outline, with a magnifier and sizes in pixels.
- **Marks up on the spot.** Arrows, shapes, text, numbered steps, highlighter, spotlight, ruler, blur and a **redaction bar** that really removes what is under it.
- **Reads text and codes.** Copy the text of anything on the screen and read QR codes and barcodes, without the internet.
- **Makes it presentable.** The editor crops the picture and puts it on a background with a margin, rounded corners and a shadow.
- **Takes it where you want.** Clipboard, file, drag into Teams or an e-mail, or pin it above the other windows.
- **Stays out of the way.** Idle in the tray it uses less than 3 MB of private memory. No account, no telemetry, no cloud.
- **Speaks your language.** English, Portuguese and Spanish, chosen in the setup or in the window. Light and dark, contrast themes and screen readers.

<p align="center">
  <img src="docs/screenshots/en-US/capture.png" alt="A capture being marked up with an arrow, numbered steps, text and a redaction bar" width="94%">
</p>

<details>
<summary><b>More pictures</b></summary>
<br>

| | |
| --- | --- |
| **Main window**<br><img src="docs/screenshots/en-US/home-dark.png" alt="Main window, dark theme"> | **Light theme**<br><img src="docs/screenshots/en-US/home-light.png" alt="Main window, light theme"> |
| **Editor with a frame**<br><img src="docs/screenshots/en-US/editor.png" alt="Editor with a background and a shadow"> | **Shortcuts**<br><img src="docs/screenshots/en-US/shortcuts.png" alt="Shortcuts page"> |
| **Updates**<br><img src="docs/screenshots/en-US/updates.png" alt="Updates page"> | **Company policies**<br><img src="docs/screenshots/en-US/organization.png" alt="Page with the policies in force"> |
| **Shortcuts decided by the company**<br><img src="docs/screenshots/en-US/shortcuts-managed.png" alt="Shortcuts page with padlocks"> | **Policies in Windows**<br><img src="docs/screenshots/en-US/gpedit-language.png" alt="Language policy in the Group Policy Editor"> |

</details>

## Install

Windows 11 (recommended: 24H2 or later) or Windows 10 (1809 or later), 64-bit. Nothing else needs to be installed.

| Option | Administrator | For |
| --- | --- | --- |
| **Installer** `Atlas-ScreenShot-<version>-x64.msi` | Once, to install | Most people, and companies |
| **Portable** `Atlas-ScreenShot-<version>-portable-x64.zip` | No | People who cannot install programs. Extract it and open `AtlasScreenShot.exe` |

Both are on the [page of the latest version](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest). Already using Atlas 1.x? Almost every version updates itself, and your settings are kept. See [what to expect from each one](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Updates-and-Silent-Install#from-version-1x-to-2).

**Silent installation**, as an administrator:

```powershell
msiexec /i Atlas-ScreenShot-2.0.2-x64.msi /qn /norestart
```

Every option of the installer is in [Updates and silent install](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Updates-and-Silent-Install).

**Check the download:** compare the result below with the line of the file in `SHA256SUMS.txt`, or use `gh attestation verify Atlas-ScreenShot-2.0.2-x64.msi -R sesantanajr/Atlas-ScreenShot`.

```powershell
Get-FileHash .\Atlas-ScreenShot-2.0.2-x64.msi
```

## Silent updates

Atlas looks for a new version once a day. When it finds one, it waits for you to finish what you are doing, installs without windows or questions, and goes back to the tray. Every package is checked before it is used and, if the installation fails, the previous version keeps working.

Would you rather decide? In **Updates**, choose **Only tell me**, **Only when I check** or **Never look**.

## For companies

- **A 2 MB MSI** with 25 installation options, ready for Intune, with [scripts to install, detect, check and repair](packaging/intune).
- **53 policies** in ADMX, in English, Portuguese and Spanish. They lock the option, and 36 also exist as a default value, which people can change. They apply at once.
- **Language:** a fixed one for everybody, or one to begin with that each person can change.
- **Print Screen always opens Atlas:** if somebody gives the key back to the Snipping Tool, Atlas takes it again.
- **Always on:** no exit option, comes back when it is closed and resists being ended, in two levels.
- **Data protection:** clipboard only, mandatory watermark, no OCR, no QR, no pinning.
- **Your brand:** name, logo and support button.

| To | Read |
| --- | --- |
| Install it with Intune | [Enterprise: Intune and ADMX](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Enterprise-Intune-and-ADMX-Policies) |
| Create the policies, with pictures of each step | [Policies: step by step](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Policies-Step-by-Step) |
| Know what each policy does | [Policy reference](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Policy-Reference) |
| Review the security | [Protection](docs/ENTERPRISE-HARDENING.md) |

## Shortcuts

All of them can be changed in **Shortcuts**.

| Action | Default |
| --- | --- |
| Capture | `Print Screen` |
| An area | `Ctrl+Shift+S` |
| A window | `Alt+Print Screen` |
| One screen | `Ctrl+Alt+Print Screen` |
| All screens | `Ctrl+Print Screen` |
| Freeform | `Ctrl+Shift+L` |
| Circle | `Ctrl+Shift+C` |
| Repeat the last area | `Ctrl+Shift+R` |
| Capture with a delay | `Ctrl+Shift+D` |
| Copy text from the screen | `Ctrl+Shift+O` |
| Color picker | `Ctrl+Shift+P` |
| Open Atlas | `Ctrl+Shift+A` |

## Documentation

| To | Read |
| --- | --- |
| Use the program | [Manual in the wiki](https://github.com/sesantanajr/Atlas-ScreenShot/wiki) |
| Solve a problem | [Troubleshooting and FAQ](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Troubleshooting-and-FAQ) |
| Deploy it in a company | [Intune guide](docs/INTUNE-DEPLOYMENT.md) and [policy reference](docs/GROUP-POLICY-ADMX.md) |
| See what changed | [Changelog](CHANGELOG.md) |
| Work on the code | [Contributing](CONTRIBUTING.md). In Portuguese: [architecture](docs/ARQUITETURA.md), [why Rust](docs/adr/0001-reescrita-em-rust.md), [migration from 1.x](docs/MIGRACAO-1X-PARA-2X.md) and [how to release](docs/PUBLICACAO.md) |

## Build

With [Rust](https://rustup.rs) installed:

```powershell
cargo run --package atlas-screenshot
```

The rest (tests, MSI, pictures) is in [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE), by [Jornada 365](https://jornada365.cloud). The licenses of what is inside the program are in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). Found a security problem? See the [security policy](SECURITY.md).
