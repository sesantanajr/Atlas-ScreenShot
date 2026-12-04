![Atlas ScreenShot — Modern self-contained screenshot, Studio annotation, OCR & QR suite for Windows](docs/assets/atlas-screenshot-cover.svg)

<p align="center">
  <strong>🇺🇸 English</strong> · <a href="README.pt-BR.md">🇧🇷 Português (Brasil)</a> · <a href="README.es.md">🇪🇸 Español</a>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="https://img.shields.io/github/v/release/sesantanajr/Atlas-ScreenShot?style=for-the-badge&color=4F6BF6" alt="Latest Release"></a>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/sesantanajr/Atlas-ScreenShot/build.yml?branch=main&style=for-the-badge&label=Windows%20CI" alt="Windows Build"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-10B981?style=for-the-badge" alt="MIT License"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0EA5E9?style=for-the-badge" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/.NET%208-Self--Contained-6366F1?style=for-the-badge" alt="Self-Contained .NET 8">
  <img src="https://img.shields.io/badge/Intune-MSI%20%2B%2028%20ADMX-D99B26?style=for-the-badge" alt="Microsoft Intune MSI + 28 ADMX">
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><b>Download x64 MSI</b></a> ·
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki"><b>Wiki &amp; User Guide</b></a> ·
  <a href="#features">Features</a> ·
  <a href="#how-to-use-and-shortcuts">How to Use &amp; Shortcuts</a> ·
  <a href="#installation-and-auto-updates">Install &amp; Auto-Update</a> ·
  <a href="#microsoft-intune-deployment">Enterprise &amp; ADMX</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

---

# Atlas ScreenShot

**A modern, 100% self-contained (`.NET 8 + SkiaSharp + ZXing + WinRT OCR`, ~62 MB standalone MSI with zero OS prerequisites) and open-source screen capture, annotation, and Studio framing suite for Windows 10 and Windows 11 — built to replace the default `PrintScreen` key, deliver pixel-accurate mixed-DPI multi-monitor capture, auto-update safely via GitHub with SHA-256 verification, and scale to enterprise fleets through MSI and 28 ADMX/ADML policies.**

| Independent & Self-Contained | Modern Studio & Capture Suite | Enterprise-Ready (Intune & GPO) |
| --- | --- | --- |
| Bundled **`.NET 8.0 x64` desktop runtime**, native **`SkiaSharp`** imaging engine, and **`ZXing.Net`** offline decoder (~62 MB MSI). Zero external prerequisites, zero PowerShell calls, zero telemetry. | **Mica-Glass Command Dock** with **41 custom SVG vector icons**, **132×132 Circular Optical Loupe**, live `0s/3s/5s` HUD timer, alignment hairlines, Spacebar-to-move drag, **Studio Backdrop Editor (6 gradients)**, true Gaussian Blur, Pixel Ruler (`px`), WinRT OCR (`<60 ms`), offline QR scanner, `1·2·3` steps, Paste & Edit (`Ctrl+V`), and `WebP/PNG/JPEG/BMP` export. | Interactive and silent WDAC/AppLocker-compliant MSI (`/qn`), **28 ADMX/ADML policies** (`en-US`, `pt-BR`, `es-ES`), anti-termination + self-healing Watchdog Guardian, policy-governed GitHub auto-updates, and Proactive Remediations. |

---

<a id="wiki"></a>
## Wiki & Complete User Manual

Browse the step-by-step **[Atlas ScreenShot Wiki](https://github.com/sesantanajr/Atlas-ScreenShot/wiki)** (available in **English**, **Português**, and **Español**):

- **[Getting Started & Installation](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Getting-Started-and-Installation)** — Interactive MSI wizard, portable self-installer, silent CLI, and tray behavior
- **[Capture Modes & Mica-Glass HUD](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Capture-Modes-and-HUD)** — PrintScreen replacement, 6 capture modes, Circular Optical Loupe, live delay & multi-monitor DPI
- **[Annotations, Studio Editor, OCR & QR](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Annotations-Studio-OCR-and-QR)** — Spotlight dim, Skia Gaussian blur, Pixel Ruler, sequential `1·2·3` steps, OCR, QR scanner, Pin & Studio backdrops
- **[Shortcuts, Settings & Automatic Updates](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Shortcuts-Settings-and-Updates)** — Global hotkeys, themes, filename tokens & SHA-256 GitHub updates
- **[Enterprise Intune & 28 ADMX Policies](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Enterprise-Intune-and-ADMX-Policies)** — Silent MSI properties, ADMX import, Watchdog persistence & Proactive Remediations
- **[Troubleshooting & FAQ](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Troubleshooting-and-FAQ)** — PrintScreen conflicts, UAC updates, mixed-DPI setups & diagnostic logs

---

<a id="features"></a>
## Features

### Precision Multi-Monitor Capture & Mica-Glass HUD (Per-Monitor V2 DPI)
- **Native `PrintScreen` Replacement:** low-level keyboard hook (`WH_KEYBOARD_LL`) + automatic `PrintScreenKeyForSnippingEnabled` sync opens area selection immediately before Windows Snipping Tool intervenes.
- **Zero-Distortion Multi-Monitor Engine (`EnumDisplayMonitors` + `SetWindowPos`):** captures every display at native physical resolution via `CreateDC("DISPLAY")`, prevents `WM_DPICHANGED` / `WM_GETMINMAXINFO` jumps across mixed-DPI monitors (e.g., 150% laptop + 100% external screen), and keeps all floating docks anchored inside the active monitor.
- **Mica-Glass Command Dock & 41 Custom SVG Vector Icons:** spacious specular-glass mode dock, **live `0s / 3s / 5s` HUD delay toggle**, dashed alignment hairlines, **hold `Space` while dragging** to reposition your selection box on the fly, and a **132×132 Circular Optical Loupe** with dual-contrast crosshairs and `#HEX · X, Y` capsule readout.
- **6 Capture Modes + Eyedropper Color Picker:**
  - **Rectangular Area** with circular pixel loupe, 8 circular precision handles, *Reselect area (`Ctrl+R`)*, and `#HEX` copy (`C`)
  - **Circular / Elliptical Area** with transparent PNG crop (hold `Shift` for a perfect circle)
  - **Freeform Lasso** for irregular shapes
  - **Window** with automatic clean DWM extended frame detection (no extra shadow padding)
  - **Single Monitor** with interactive hover/click monitor picker on 2+ displays
  - **All Monitors** across the full virtual desktop
  - **Color Picker (`Ctrl+Shift+P`):** 140×140 circular optical loupe copying `#HEX` (left-click) and `RGB` (right-click)

### SkiaSharp Imaging Engine, Studio Editor, WinRT OCR & Offline QR
- **Spotlight / Dim Focus:** highlight one or multiple bright focus regions while smoothly dimming the surrounding image.
- **Native SkiaSharp Privacy Tools:** real hardware-quality **Gaussian Blur (`SKImageFilter.CreateBlur`)** and **Mosaic Pixelate** to redact API keys, tenant IDs, passwords, and PII.
- **Editable Vector Objects & Pixel Ruler (`px`):** **Arrows**, **Rectangles**, **Circles/Ellipses**, **Lines**, **Architectural Pixel Ruler (`px`)**, **Freehand Pen**, **Highlighter**, and **Text Callouts** with move, resize, Undo (`Ctrl+Z`), and Redo (`Ctrl+Y`).
- **Sequential Step Markers (`1, 2, 3...`) with Custom Start Number:** set the starting number (`1`, `2`, `3`, `5`, `10`...) right on the floating toolbar, dashboard stepper, or via ADMX.
- **Atlas Studio Editor & Paste-to-Edit (`Ctrl+V`):** press `Ctrl+V` (or click **Paste & Edit**) from the dashboard to open any clipboard image directly in the Studio Editor with **6 gradient backdrops** (*Obsidian*, *Aurora*, *Oceanic*, *Emerald*, *Sunset*, *Slate*), customizable padding (`0 / 24 / 44 / 68 px`), soft Skia drop shadows, optional studio window dots, and compliance watermarks (`{user}`, `{machine}`, `{date}`, `{time}`).
- **In-Process WinRT OCR (`< 60 ms`), Offline QR Scanner & Modern Export:** native `Windows.Media.Ocr` (zero `powershell.exe`, AppLocker/CLM compliant), offline QR & barcode decoding (`ZXing.Net`), **Pin to Screen** always-on-top floating cards (mouse-wheel opacity), and export in **PNG**, **WebP**, **JPEG**, or **BMP**.
- **Trilingual Obsidian-Graphite & Alabaster Interface:** instant live switching across **English**, **Português (Brasil)**, and **Español**, Dark/Light/System themes, and customizable Indigo-Sapphire (`#4F6BF6`) or custom `#RRGGBB` accent color.

---

<a id="how-to-use-and-shortcuts"></a>
## How to Use & Keyboard Shortcuts

1. **Press `PrintScreen`** (or click **New Capture** / single-click the tray icon) to freeze the screen and launch the Mica-Glass HUD.
2. **Drag to select** any area — hold **`Space`** to reposition the box mid-drag, hold **`Shift`** for a perfect square/circle, or press **`C`** to copy the pixel `#HEX` color under the circular loupe.
3. **Annotate immediately** on the floating dock (Spotlight, Blur, Arrows, Pixel Ruler, `1·2·3` Steps, OCR, QR) and press **`Enter`** to copy, **`Ctrl+S`** to save, or click **Studio** to add a gradient presentation backdrop.

| Action | Default Shortcut | Context |
| --- | --- | --- |
| Primary capture (default mode) | `PrintScreen` | Global |
| Rectangular area capture | `Ctrl+Shift+S` | Global |
| Circular area capture | `Ctrl+Shift+C` | Global |
| Active / hovered window capture | `Alt+PrintScreen` | Global |
| Single monitor capture | `Ctrl+Alt+PrintScreen` | Global |
| All screens capture | `Ctrl+PrintScreen` | Global |
| Delayed capture (timer) | `Ctrl+Shift+D` | Global |
| Color Picker (`#HEX` / `RGB`) | `Ctrl+Shift+P` | Global |
| Open Atlas ScreenShot dashboard | `Ctrl+Shift+A` | Global |
| Paste clipboard image into Studio Editor | `Ctrl+V` | Dashboard |
| Reposition selection while dragging | Hold `Space` | Capture HUD |
| Lock 1:1 square / circle ratio | Hold `Shift` | Capture HUD |
| Copy hovered `#HEX` color | `C` | Capture HUD |
| Reselect capture area | `Ctrl+R` | Annotation Overlay |
| Copy / Save / Undo / Redo / Cancel | `Enter` · `Ctrl+S` · `Ctrl+Z` · `Ctrl+Y` · `Esc` | Annotation Overlay |

---

## Real Application Screenshots (`v1.2.1`)

> Every screenshot below is automatically rendered by the compiled Windows executable on `windows-latest` during CI.

<table>
  <tr>
    <td width="50%"><b>Dashboard (Obsidian-Graphite Dark Theme)</b><br><img src="docs/screenshots/dashboard-dark.png" alt="Dashboard dark theme" width="100%"></td>
    <td width="50%"><b>Dashboard (Alabaster Light Theme)</b><br><img src="docs/screenshots/dashboard-light.png" alt="Dashboard light theme" width="100%"></td>
  </tr>
</table>

### Mica-Glass Capture HUD, Alignment Hairlines & Circular Optical Loupe (`132×132`)
![Mica-Glass Capture HUD and Circular Optical Loupe](docs/screenshots/capture-hud.png)

### Live Studio Annotation Dock with Custom SVG Icons (Spotlight, Skia Blur, Pixel Ruler `px`, QR & Steps `3 · 4 · 5`)
![Live capture overlay and floating annotation toolbar](docs/screenshots/capture-editor.png)

<table>
  <tr>
    <td width="50%"><b>GitHub Automatic Updates &amp; Diagnostics</b><br><img src="docs/screenshots/updates-intune.png" alt="GitHub Automatic Updates" width="100%"></td>
    <td width="50%"><b>Setup Wizard (Progress, Auto-Start &amp; Finish)</b><br><img src="docs/screenshots/installer-wizard.png" alt="Setup wizard completion screen" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><b>Global Hotkeys &amp; PrintScreen Replacement</b><br><img src="docs/screenshots/settings-hotkeys.png" alt="Hotkeys and PrintScreen settings" width="100%"></td>
    <td width="50%"><b>Capture Modes, Delay Timer &amp; Output Format</b><br><img src="docs/screenshots/settings-capture.png" alt="Capture settings and timer" width="100%"></td>
  </tr>
</table>

---

<a id="installation-and-auto-updates"></a>
## Installation & Automatic GitHub Updates

### 1. Interactive MSI Installer (Progress Bar & Finish Wizard)
Run `Atlas-ScreenShot-1.2.1-x64.msi` (~62 MB self-contained) for the full guided wizard:
1. Welcome & MIT License;
2. Feature selection (**Application + ADMX Templates**, **Start automatically with Windows**, **Desktop Shortcut**);
3. Real-time installation progress bar;
4. Completion screen with **`[x] Open and run Atlas ScreenShot now`** and **Finish**.

### 2. Silent CLI & Unattended Commands
```powershell
# Silent per-machine MSI installation (Intune LOB / Win32 / SCCM)
msiexec /i Atlas-ScreenShot-1.2.1-x64.msi /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=en-US THEME=Dark ACCENT=4F6BF6 CAPTUREMODE=Region DELAYSECONDS=0 ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall PREVENTEXIT=1 ENABLEWATCHDOG=1

# Passive MSI upgrade with progress bar (interactive workstation)
msiexec /i Atlas-ScreenShot-1.2.1-x64.msi /passive /norestart

# Silent per-user install (portable single-file executable)
AtlasScreenShot.exe --install --silent

# Silent SHA-256 verified update from GitHub Releases
AtlasScreenShot.exe --update --silent

# Structured JSON diagnostics for inventory & Intune Proactive Remediations
AtlasScreenShot.exe --status
```

### 3. SHA-256 Verified Automatic Updates (GitHub Releases)
Atlas ScreenShot checks GitHub Releases using rate-limit-friendly redirect detection + `SHA256SUMS.txt` cryptographic validation before installing:
- **Standard user sessions (MSI):** notifies cleanly and prompts for UAC elevation only when you click **Update now** (staying open safely if UAC is cancelled — zero restart loops).
- **Elevated / SYSTEM / Intune (`--update --silent`) & Portable installs:** applies updates silently without interruption, coordinating a clean Watchdog maintenance window.

---

<a id="microsoft-intune-deployment"></a>
## Microsoft Intune & Group Policy Management

| Scenario | Files / Commands |
| --- | --- |
| **Intune LOB (MSI)** | Upload `Atlas-ScreenShot-1.2.1-x64.msi` with `/qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=en-US PREVENTEXIT=1 ENABLEWATCHDOG=1` |
| **Intune Win32 (`.intunewin`)** | Use [`packaging/intune/Install-AtlasScreenShot.ps1`](packaging/intune/Install-AtlasScreenShot.ps1), `Uninstall-AtlasScreenShot.ps1`, and `Detect-AtlasScreenShot.ps1` |
| **Intune Import ADMX** | Import [`packaging/admx/AtlasScreenShot.admx`](packaging/admx/AtlasScreenShot.admx) + `AtlasScreenShot.adml` (`en-US`, `pt-BR`, `es-ES`) — **28 policies** under `Software\Policies\AtlasScreenShot` |
| **Proactive Remediations** | Use `Detect-AtlasScreenShotHealth.ps1` and `Remediate-AtlasScreenShot.ps1` (`--status` JSON + `--update --silent`) |
| **OS-Level Persistence** | Use `packaging/intune/Register-AtlasGuardianScheduledTask.ps1` to register a Scheduled Task with `RestartOnFailure` |

### Supported MSI Public Properties

| Property | Default | Accepted Values |
| --- | --- | --- |
| `AUTOSTART` | `1` | `1` (start minimized with Windows) or `0` |
| `REPLACEPRINTSCREEN` | `1` | `1` (replace Windows PrintScreen) or `0` |
| `DEFAULTLANG` | `Auto` | `Auto`, `en-US`, `pt-BR`, `es-ES` |
| `THEME` | `System` | `System`, `Dark`, `Light` |
| `ACCENT` | `4F6BF6` | HEX color without `#` (e.g., `4F6BF6`, `06B6D4`, `D99B26`, `10B981`) |
| `CAPTUREMODE` | `Region` | `Region`, `Circular`, `Window`, `Monitor`, `FullScreen`, `Freeform` |
| `DELAYSECONDS` | `0` | `0` to `30` |
| `ENABLEAUTOUPDATE` | `1` | `1` (enabled) or `0` (Intune/GPO managed only) |
| `AUTOUPDATEMODE` | `AutoInstall` | `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` |
| `PREVENTEXIT` | `0` | `1` (hide Tray Exit & block unprivileged `Alt+F4` / `--quit`) or `0` |
| `ENABLEWATCHDOG` | `0` | `1` (self-healing watchdog guardian) or `0` |
| `PROTECTDACL` | `0` | `1` (omit `PROCESS_TERMINATE` for standard users while keeping `SYSTEM`/Admins) or `0` |

Detailed documentation:
- [Atlas ScreenShot Wiki (Complete User & Admin Guides)](https://github.com/sesantanajr/Atlas-ScreenShot/wiki)
- [Microsoft Intune Deployment Guide](docs/INTUNE-DEPLOYMENT.md)
- [28-Policy ADMX / Registry Reference](docs/GROUP-POLICY-ADMX.md)
- [Code Signing & SmartScreen Policy](CODE_SIGNING_POLICY.md)

---

## Local Build (Windows x64)

```powershell
dotnet test tests/AtlasScreenShot.Tests -c Release
dotnet publish src/AtlasScreenShot/AtlasScreenShot.csproj -c Release -r win-x64 --self-contained true -p:PublishSingleFile=false -o publish/msi
dotnet tool install --global wix --version 5.0.2
wix extension add -g WixToolset.UI.wixext/5.0.2
$pub = (Resolve-Path publish/msi).Path
wix build packaging/msi/AtlasScreenShot.wxs -ext WixToolset.UI.wixext -culture pt-BR -arch x64 -pdbtype none -b "PublishDir=$pub" -d Version=1.2.1 -o dist/Atlas-ScreenShot-1.2.1-x64.msi
```

---

## License & Security

- Distributed under the [MIT License](LICENSE).
- Auditable open-source codebase, zero telemetry, offline-first OCR & QR processing, cryptographic `SHA256SUMS.txt` verification, and GitHub build provenance attestations (`gh attestation verify`). See [SECURITY.md](SECURITY.md) and [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md).
