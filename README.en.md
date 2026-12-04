![Atlas ScreenShot — Lightweight MSI screenshot and annotation suite for Windows and Microsoft Intune](docs/assets/atlas-screenshot-cover.svg)

<p align="center">
  <a href="README.md">🇧🇷 Português (Brasil)</a> · <strong>🇺🇸 English</strong> · <a href="README.es.md">🇪🇸 Español</a>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="https://img.shields.io/github/v/release/sesantanajr/Atlas-ScreenShot?style=for-the-badge&color=2563EB" alt="Latest Release"></a>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/sesantanajr/Atlas-ScreenShot/build.yml?branch=main&style=for-the-badge&label=Windows%20CI" alt="Windows Build"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-10B981?style=for-the-badge" alt="MIT License"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0EA5E9?style=for-the-badge" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/Intune-MSI%20%2B%2028%20ADMX-D99B26?style=for-the-badge" alt="Microsoft Intune MSI + ADMX">
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><b>Download x64 MSI</b></a> ·
  <a href="#features">Features</a> ·
  <a href="#installation-and-auto-updates">Install & Auto-Update</a> ·
  <a href="#microsoft-intune-deployment">Microsoft Intune</a> ·
  <a href="docs/GROUP-POLICY-ADMX.md">ADMX Catalog (28 policies)</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

---

# Atlas ScreenShot

**Modern, self-contained (`.NET 8 + SkiaSharp + ZXing + WinRT OCR`, ~63 MB standalone MSI with zero OS prerequisites) and 100% open-source screen capture, annotation, and Studio framing suite for Windows 10 and Windows 11 — engineered for pixel-accurate mixed-DPI multi-monitor capture, native PrintScreen replacement, SHA-256 verified GitHub auto-updates, and complete Microsoft Intune governance via MSI and 28 ADMX/ADML policies.**

| Independent & Self-Contained | Complete Studio Suite | Enterprise-Ready (Intune & GPO) |
| --- | --- | --- |
| Bundled **`.NET 8.0 x64` runtime** + native **`SkiaSharp`** imaging engine + **`ZXing.Net`** (~63 MB MSI). Zero external prerequisites, zero PowerShell, zero telemetry. | Redesigned Obsidian-Glass HUD with custom SVG vector icons, **circular optical loupe**, mixed-DPI multi-monitor capture, **Studio Backdrop Editor (6 presets)**, true Gaussian blur, pixel ruler (`px`), offline QR scanner, in-process WinRT OCR (< 60 ms), `1·2·3` steps, and `WebP/PNG/JPEG` export. | Interactive + silent WDAC-friendly MSI (`/qn`), **28 ADMX/ADML policies** (`en-US`, `pt-BR`, `es-ES`), anti-termination + Watchdog Guardian, policy-governed GitHub auto-updates, and Proactive Remediations. |

---

<a id="features"></a>
## Features

### Multi-Monitor Precision Capture (Per-Monitor V2 DPI)
- **Native `PrintScreen` Replacement:** low-level keyboard hook (`WH_KEYBOARD_LL`) + `PrintScreenKeyForSnippingEnabled` sync opens area selection with instant annotation tools before Windows Snipping Tool intervenes.
- **6 Capture Modes + Eyedropper Color Picker:** Rectangular Area (with redesigned Obsidian-Glass SVG HUD, `132×132` **Circular Optical Loupe**, & HEX copy via `C`), Circular / Elliptical (transparent PNG; hold `Shift` for perfect circle), Freeform Lasso, Window (clean DWM extended frame bounds), Single Monitor, All Monitors, plus **Color Picker (`Ctrl+Shift+P`)** copying `#HEX` and `RGB`.
- **Configurable Countdown Timer (`0–30s`):** discreet floating countdown pill automatically hides before screen capture so dropdown menus and tooltips are captured cleanly.

### SkiaSharp Engine, Instant Annotation, Offline QR & Studio Editor
- **Dim / Spotlight:** highlight one or more focus areas while smoothly dimming the surrounding screenshot.
- **Privacy Tools (Native SkiaSharp):** true **Gaussian Blur (`SKImageFilter.CreateBlur`)** and **Mosaic Pixelate** to mask passwords, tenant IDs, and PII.
- **Vector Objects & Pixel Ruler (`px`):** **Arrows**, **Rectangles**, **Circles/Ellipses**, **Lines**, **Pixel Ruler / Measure (`px`)**, **Freehand Pen**, **Highlighter**, and **Text Callouts** with select/move/resize and `Ctrl+Z` / `Ctrl+Y` undo/redo.
- **Sequential Step Markers (`1, 2, 3...`) with Custom Starting Number:** set the starting number (`1`, `2`, `3`, `5`, `10`...) live on the floating toolbar or via Settings/ADMX.
- **Studio Backdrop Editor & Corporate Watermark:** wrap captures in 6 studio gradient presets (*Obsidian*, *Aurora*, *Oceanic*, *Emerald*, *Sunset*, *Slate*), customizable padding (`0/24/44/68 px`), soft Skia drop shadows, window dots header, and optional/enforced compliance watermark (`{user} · {machine} · {date} {time}`).
- **In-Process WinRT OCR (< 60 ms), Offline QR Scanner & WebP Export:** native `Windows.Media.Ocr` (zero `powershell.exe`, AppLocker/CLM safe), offline QR/barcode decoding via `ZXing.Net`, `WebP/PNG/JPEG/BMP` export, and always-on-top pinned captures with mouse-wheel opacity.
- **Trilingual Obsidian-Graphite UI:** live runtime switching across **English**, **Português (Brasil)**, and **Español**, Dark/Light/System themes, and customizable Indigo-Sapphire (`#4F6BF6`) accent color.

---

## Screenshots

<table>
  <tr>
    <td width="50%"><b>Dashboard (Dark Theme)</b><br><img src="docs/screenshots/dashboard-dark.png" alt="Dashboard dark theme" width="100%"></td>
    <td width="50%"><b>Dashboard (Light Theme)</b><br><img src="docs/screenshots/dashboard-light.png" alt="Dashboard light theme" width="100%"></td>
  </tr>
</table>

### Redesigned Obsidian-Glass Capture HUD & Circular Optical Loupe
![Redesigned Obsidian-Glass Capture HUD and Circular Optical Loupe](docs/screenshots/capture-hud.png)

### Live Studio Annotation Dock with Custom SVG Icons (Spotlight Dim, Skia Blur, Pixel Ruler, QR, Arrows & Steps `3 · 4 · 5`)
![Live capture overlay and floating annotation toolbar](docs/screenshots/capture-editor.png)

<table>
  <tr>
    <td width="50%"><b>GitHub Automatic Updates & Intune Governance</b><br><img src="docs/screenshots/updates-intune.png" alt="Automatic updates and Intune ADMX policies" width="100%"></td>
    <td width="50%"><b>Setup Wizard (Progress, Auto-Start & Finish)</b><br><img src="docs/screenshots/installer-wizard.png" alt="Setup wizard completion screen" width="100%"></td>
  </tr>
</table>

---

<a id="installation-and-auto-updates"></a>
## Installation & Automatic GitHub Updates

- **Interactive MSI Wizard:** Welcome → MIT License → Feature Selection (*Start automatically with Windows*, *Desktop Shortcut*) → Real-time Progress Bar → Completion screen with **`[x] Open and run Atlas ScreenShot now`** and **Finish** button.
- **Silent CLI & Unattended Enterprise Commands:**

```powershell
# Silent MSI install (Intune LOB / Win32 / SCCM)
msiexec /i Atlas-ScreenShot-1.2.1-x64.msi /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=en-US THEME=Dark ACCENT=4F6BF6 CAPTUREMODE=Region DELAYSECONDS=0 ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall PREVENTEXIT=1 ENABLEWATCHDOG=1

# Silent per-user install (portable binary)
AtlasScreenShot.exe --install --silent

# Silent SHA-256 verified update from GitHub
AtlasScreenShot.exe --update --silent

# Structured JSON diagnostics for Intune Proactive Remediations
AtlasScreenShot.exe --status
```

---

<a id="microsoft-intune-deployment"></a>
## Microsoft Intune & Group Policy Management

- **LOB MSI & Win32 App:** ready-to-use MSI plus wrapper scripts in [`packaging/intune/`](packaging/intune/).
- **28 ADMX/ADML Policies (`en-US`, `pt-BR`, `es-ES`):** located in [`packaging/admx/`](packaging/admx/) (and bundled inside `C:\Program Files\Atlas ScreenShot\Policies\`), covering hotkeys, PrintScreen replacement, default capture mode, countdown timer, theme & corporate accent color, startup, saving, watermarks, OCR/Pin governance, **GitHub automatic updates**, and **Anti-Termination & Persistence** (`PreventUserExit`, `EnableWatchdogGuardian`, `ProtectProcessDacl`).
- **Proactive Remediations & OS Guardian Task:** [`Detect-AtlasScreenShotHealth.ps1`](packaging/intune/Detect-AtlasScreenShotHealth.ps1), [`Remediate-AtlasScreenShot.ps1`](packaging/intune/Remediate-AtlasScreenShot.ps1), and [`Register-AtlasGuardianScheduledTask.ps1`](packaging/intune/Register-AtlasGuardianScheduledTask.ps1).

Documentation:
- [Microsoft Intune Deployment Guide](docs/INTUNE-DEPLOYMENT.md)
- [28-Policy ADMX / Registry Reference](docs/GROUP-POLICY-ADMX.md)
- [Code Signing & SmartScreen Guide](CODE_SIGNING_POLICY.md)

---

## License & Security
Licensed under the [MIT License](LICENSE). Zero telemetry, offline-first design, `SHA256SUMS.txt` verification, and GitHub build provenance attestations (`gh attestation verify`). See [SECURITY.md](SECURITY.md).
