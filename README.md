![Atlas ScreenShot — Modern self-contained screenshot, Studio annotation, OCR & QR suite for Windows](docs/assets/atlas-screenshot-cover.svg)

<p align="center">
  <strong>🇺🇸 English</strong> · <a href="README.pt-BR.md">🇧🇷 Português (Brasil)</a> · <a href="README.es.md">🇪🇸 Español</a>
</p>

<p align="center">
  <b>Precision capture. Studio-grade polish. Zero external dependencies.</b><br>
  A 100% self-contained (<code>.NET 8 + SkiaSharp + ZXing + WinRT OCR</code>) open-source screen capture, annotation, and enterprise governance suite for Windows 10 &amp; Windows 11.
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.1/Atlas-ScreenShot-1.2.1-x64.msi"><img src="docs/assets/download-msi-en.svg" alt="Download Atlas ScreenShot 1.2.1 — Windows x64 MSI" width="360"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki"><img src="docs/assets/open-wiki-en.svg" alt="Open Atlas ScreenShot Wiki and User Manual" width="340"></a>
</p>

<p align="center">
  <a href="#explore-the-experience">Explore the Experience</a> ·
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki"><b>Wiki &amp; User Manual</b></a> ·
  <a href="#shortcuts-and-quick-start">Shortcuts</a> ·
  <a href="#installation-and-auto-updates">Silent Install &amp; Auto-Update</a> ·
  <a href="#microsoft-intune-deployment">Microsoft Intune &amp; 28 ADMX</a> ·
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/tag/v1.2.1">Release Notes (v1.2.1)</a>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/sesantanajr/Atlas-ScreenShot/build.yml?branch=main&style=flat-square&label=Windows%20CI" alt="Windows CI"></a>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="https://img.shields.io/github/v/release/sesantanajr/Atlas-ScreenShot?style=flat-square&color=4F6BF6&label=Release" alt="Latest Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-10B981?style=flat-square" alt="MIT License"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0EA5E9?style=flat-square" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/.NET%208-Self--Contained-6366F1?style=flat-square" alt="Self-Contained .NET 8">
  <img src="https://img.shields.io/badge/Intune-MSI%20%2B%2028%20ADMX-D99B26?style=flat-square" alt="Microsoft Intune MSI + 28 ADMX">
</p>

<p align="center">
  <img src="docs/assets/metrics-en.svg" alt="Atlas ScreenShot v1.2.1 Key Capabilities" width="100%">
</p>

---

## Engineered for everyday speed and enterprise control

**Atlas ScreenShot** replaces the default Windows `PrintScreen` flow with a modern, responsive studio workspace. Press one key to freeze single or mixed-DPI multi-monitor screens at 1:1 physical resolution, annotate with vector clarity, blur sensitive tokens with native **SkiaSharp**, extract text or QR codes 100% offline, and frame visuals for documentation in seconds.

| Zero-Dependency Native Engine | Studio-Grade Capture &amp; Editing | Zero-Touch Enterprise Governance |
| --- | --- | --- |
| Ships with **`.NET 8.0 x64`**, **`SkiaSharp`**, and **`ZXing.Net`** self-contained inside a ~62 MB MSI. No runtime downloads, no `powershell.exe` calls, no cloud telemetry. | **Mica-Glass Command Dock** with **41 custom SVG icons**, **132×132 Circular Optical Loupe**, live `0s/3s/5s` timer, alignment hairlines, Spacebar drag, **6 Studio gradient backdrops**, Pixel Ruler (`px`), `1·2·3` steps, `Ctrl+V` Paste &amp; Edit, and `WebP/PNG/JPEG/BMP` export. | Interactive and silent `/qn` WDAC/AppLocker-friendly MSI, **28 ADMX/ADML policies** (`en-US`, `pt-BR`, `es-ES`), anti-termination + Watchdog Guardian persistence, SHA-256 GitHub updates, and Intune Proactive Remediations. |

---

<a id="explore-the-experience"></a>
## Explore the experience

Every image below is rendered directly from the compiled Windows `v1.2.1` executable during CI. Click any screenshot to inspect full resolution.

### 01 · Precision capture &amp; Mica-Glass HUD across multi-monitor setups

Press **`PrintScreen`** to freeze your entire virtual desktop at physical 1:1 resolution (`EnumDisplayMonitors` + `SetWindowPos`, zero distortion even when pairing a 150% laptop screen with a 100% external monitor). Switch seamlessly between **Region**, **Circle**, **Lasso**, **Window**, **Display**, and **All**, toggle capture delay (`0s / 3s / 5s`) directly inside the HUD, hold **`Space`** to slide your selection box mid-drag, or press **`C`** to copy the `#HEX` pixel color magnified inside the **132×132 Circular Optical Loupe**.

<a href="docs/screenshots/capture-hud.png"><img src="docs/screenshots/capture-hud.png" alt="Mica-Glass Capture HUD, dashed alignment hairlines, and 132x132 Circular Optical Loupe" width="100%"></a>

---

### 02 · Annotate, redact, measure &amp; scan OCR / QR in milliseconds

Release the mouse to reveal the **Floating Studio Annotation Dock** anchored cleanly inside your active monitor. Highlight focus areas with **Spotlight Dim**, redact API tokens and PII with true **SkiaSharp Gaussian Blur** or **Mosaic Pixelate**, measure exact distances with the **Architectural Pixel Ruler (`px`)**, stamp **sequential `1 · 2 · 3` markers** starting at any custom number (`3 · 4 · 5...`), extract text offline in **`< 60 ms`** via native WinRT OCR, or decode QR codes and barcodes via **`ZXing.Net`**.

<a href="docs/screenshots/capture-editor.png"><img src="docs/screenshots/capture-editor.png" alt="Floating Studio Annotation Dock with SkiaSharp Blur, 426px Pixel Ruler, Spotlight, Arrows, and Steps 3-4-5" width="100%"></a>

---

### 03 · Crafted for Obsidian-Graphite Dark &amp; Alabaster Light workspaces

Enjoy a calm, frameless Fluent dashboard powered by **41 custom Lucide-inspired SVG vector icons**, 1-click timer pills (`0s / 3s / 5s / 10s`), inline step-start stepper (`- [ 1 ] +`), **Paste &amp; Edit (`Ctrl+V`)** to open clipboard images straight into the Studio Editor, a dedicated `140×140` **Color Picker**, and live switching between **English**, **Português**, and **Español**.

<table>
  <tr>
    <td width="50%"><b>Obsidian-Graphite Dark Theme</b><br><a href="docs/screenshots/dashboard-dark.png"><img src="docs/screenshots/dashboard-dark.png" alt="Atlas ScreenShot Dark Dashboard" width="100%"></a></td>
    <td width="50%"><b>Alabaster Light Theme</b><br><a href="docs/screenshots/dashboard-light.png"><img src="docs/screenshots/dashboard-light.png" alt="Atlas ScreenShot Light Dashboard" width="100%"></a></td>
  </tr>
</table>

---

### 04 · Custom global hotkeys, PrintScreen replacement &amp; smart output rules

Intercept **`PrintScreen`** at the low-level input hook (`WH_KEYBOARD_LL`) before Windows Snipping Tool launches, customize all **9 global shortcuts**, configure `0–30s` countdown delays, enable auto-copy/auto-save with environment variables (`%OneDriveCommercial%`, `%USERPROFILE%`), and export natively to **`PNG`**, **`WebP`**, **`JPEG`**, or **`BMP`**.

<table>
  <tr>
    <td width="50%"><b>Global Hotkeys &amp; PrintScreen Replacement</b><br><a href="docs/screenshots/settings-hotkeys.png"><img src="docs/screenshots/settings-hotkeys.png" alt="Global Hotkeys Configuration" width="100%"></a></td>
    <td width="50%"><b>Default Mode, Delay Timer &amp; File Rules</b><br><a href="docs/screenshots/settings-capture.png"><img src="docs/screenshots/settings-capture.png" alt="Capture Modes and Output Format Settings" width="100%"></a></td>
  </tr>
</table>

---

### 05 · Guided installation wizard &amp; cryptographic SHA-256 GitHub updates

Install interactively via the branded MSI wizard (progress bar, *Start with Windows*, *Desktop Shortcut*, and *Open &amp; run now*) or silently via `/qn`. Built-in GitHub updates validate **`SHA256SUMS.txt`** cryptographically, handle Windows UAC gracefully without restart loops, and coordinate maintenance windows with the Watchdog engine.

<table>
  <tr>
    <td width="50%"><b>Setup Wizard (Progress, Auto-Start &amp; Finish)</b><br><a href="docs/screenshots/installer-wizard.png"><img src="docs/screenshots/installer-wizard.png" alt="Interactive Setup Completion Screen" width="100%"></a></td>
    <td width="50%"><b>Automatic GitHub Updates &amp; Diagnostics</b><br><a href="docs/screenshots/updates-intune.png"><img src="docs/screenshots/updates-intune.png" alt="Automatic Updates and Diagnostics" width="100%"></a></td>
  </tr>
</table>

---

### 06 · Atlas Studio Editor, Pin-to-Screen &amp; Presentation Framing

Click **Studio** on the annotation dock — or press **`Ctrl+V`** in the Dashboard — to polish any screenshot for blogs, documentation, or executive slides:
- **6 Gradient Backdrops:** `Obsidian`, `Aurora`, `Oceanic`, `Emerald`, `Sunset`, and `Slate` (plus `None`)
- **Adjustable Padding &amp; Drop Shadows:** `0`, `24`, `44`, or `68 px` margins with hardware-smooth SkiaSharp drop shadows and optional studio window titlebar dots
- **Pin to Screen:** float any capture always-on-top over other windows, scroll the mouse wheel to adjust opacity, drag to reposition, or double-click to dismiss
- **Compliance Watermark:** optional or ADMX-enforced stamp supporting `{user}`, `{machine}`, `{date}`, and `{time}`

---

<a id="shortcuts-and-quick-start"></a>
## Get started in three steps &amp; keyboard shortcuts

1. **Install:** Click **Download MSI 1.2.1** above and complete the guided wizard (or extract the portable ZIP).
2. **Capture:** Press **`PrintScreen`** anywhere — drag to select, hold **`Space`** to nudge the frame, or press **`C`** to copy `#HEX`.
3. **Deliver:** Annotate, blur, or run OCR/QR, then press **`Enter`** to copy or **`Ctrl+S`** to save (`PNG`, `WebP`, `JPEG`, `BMP`).

<details>
<summary><b>View complete keyboard shortcut reference (15 shortcuts)</b></summary>

| Action | Default Shortcut | Context |
| --- | --- | --- |
| Primary capture (default mode) | `PrintScreen` | Global |
| Rectangular area capture | `Ctrl+Shift+S` | Global |
| Circular area capture (transparent PNG) | `Ctrl+Shift+C` | Global |
| Active / hovered window capture | `Alt+PrintScreen` | Global |
| Single monitor capture | `Ctrl+Alt+PrintScreen` | Global |
| All screens capture | `Ctrl+PrintScreen` | Global |
| Delayed capture (timer) | `Ctrl+Shift+D` | Global |
| Color Picker (`#HEX` / `RGB`) | `Ctrl+Shift+P` | Global |
| Open Atlas ScreenShot dashboard | `Ctrl+Shift+A` | Global |
| Paste clipboard image into Studio Editor | `Ctrl+V` | Dashboard |
| Reposition selection box mid-drag | Hold `Space` | Capture HUD |
| Lock 1:1 square / perfect circle | Hold `Shift` | Capture HUD |
| Copy hovered `#HEX` pixel color | `C` | Capture HUD |
| Reselect area on frozen screen | `Ctrl+R` | Annotation Dock |
| Copy / Save / Undo / Redo / Cancel | `Enter` · `Ctrl+S` · `Ctrl+Z` · `Ctrl+Y` · `Esc` | Annotation Dock |

</details>

---

<a id="installation-and-auto-updates"></a>
<a id="microsoft-intune-deployment"></a>
## 07 · Enterprise deployment — Microsoft Intune &amp; 28 ADMX policies

```mermaid
flowchart LR
  A["HKLM Policy<br/>(Intune Device / GPO)"] --> B["HKCU Policy<br/>(Intune User / GPO)"]
  B --> C["MSI Machine Defaults<br/>(HKLM\Software\AtlasScreenShot\Defaults)"]
  C --> D["Local User Settings<br/>(%AppData%\AtlasScreenShot\settings.json)"]
  D --> E["Effective Runtime Config<br/>(Enforced or SeedDefaults)"]
```

```powershell
# Silent per-machine MSI install (Intune LOB / Win32 / SCCM)
msiexec /i Atlas-ScreenShot-1.2.1-x64.msi /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=en-US THEME=Dark ACCENT=4F6BF6 CAPTUREMODE=Region DELAYSECONDS=0 ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall PREVENTEXIT=1 ENABLEWATCHDOG=1

# Interactive upgrade with clean progress bar
msiexec /i Atlas-ScreenShot-1.2.1-x64.msi /passive /norestart

# Silent SHA-256 verified update & JSON health diagnostics (Intune Proactive Remediations)
AtlasScreenShot.exe --update --silent
AtlasScreenShot.exe --status
```

| Deployment Channel | Included Files &amp; Usage |
| --- | --- |
| **Intune LOB (MSI)** | Upload `Atlas-ScreenShot-1.2.1-x64.msi` with silent properties (`AUTOSTART`, `REPLACEPRINTSCREEN`, `PREVENTEXIT`, `ENABLEWATCHDOG`, `PROTECTDACL`) |
| **Intune Win32 (`.intunewin`)** | Wrapper scripts in [`packaging/intune/`](packaging/intune/) (`Install-AtlasScreenShot.ps1`, `Uninstall-AtlasScreenShot.ps1`, `Detect-AtlasScreenShot.ps1`) |
| **Intune Import ADMX / GPO** | **28 policies** in [`packaging/admx/`](packaging/admx/) (`en-US`, `pt-BR`, `es-ES`) covering hotkeys, themes, capture defaults, watermarks, OCR/Pin, auto-updates &amp; anti-termination |
| **Proactive Remediations** | `Detect-AtlasScreenShotHealth.ps1` + `Remediate-AtlasScreenShot.ps1` + optional OS-level `Register-AtlasGuardianScheduledTask.ps1` |

<details>
<summary><b>View all 12 MSI public properties</b></summary>

| Property | Default | Accepted Values |
| --- | --- | --- |
| `AUTOSTART` | `1` | `1` (start minimized with Windows) or `0` |
| `REPLACEPRINTSCREEN` | `1` | `1` (replace Windows PrintScreen) or `0` |
| `DEFAULTLANG` | `Auto` | `Auto`, `en-US`, `pt-BR`, `es-ES` |
| `THEME` | `System` | `System`, `Dark`, `Light` |
| `ACCENT` | `4F6BF6` | 6-digit HEX without `#` (e.g., `4F6BF6`, `06B6D4`, `10B981`) |
| `CAPTUREMODE` | `Region` | `Region`, `Circular`, `Window`, `Monitor`, `FullScreen`, `Freeform` |
| `DELAYSECONDS` | `0` | `0` – `30` |
| `ENABLEAUTOUPDATE` | `1` | `1` (enabled) or `0` (Intune/GPO only) |
| `AUTOUPDATEMODE` | `AutoInstall` | `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` |
| `PREVENTEXIT` | `0` | `1` (hide Tray Exit &amp; block unprivileged `Alt+F4` / `--quit`) or `0` |
| `ENABLEWATCHDOG` | `0` | `1` (self-healing watchdog guardian) or `0` |
| `PROTECTDACL` | `0` | `1` (omit `PROCESS_TERMINATE` for standard users while keeping `SYSTEM`/Admins) or `0` |

</details>

---

## Release deliverables &amp; documentation

| Artifact | Purpose |
| --- | --- |
| **`Atlas-ScreenShot-1.2.1-x64.msi`** (~62 MB) | Complete self-contained x64 installer (`.NET 8 + SkiaSharp + ZXing + ADMX/ADML`), WDAC/AppLocker compliant |
| **`Atlas-ScreenShot-1.2.1-portable-x64.zip`** (~74 MB) | Single-file self-contained portable executable with built-in per-user installer (`--install`) |
| **`Atlas-ScreenShot-1.2.1-admx-policies.zip`** | All 28 ADMX/ADML policy templates (`en-US`, `pt-BR`, `es-ES`) + Intune scripts &amp; guides |
| **`SHA256SUMS.txt`** | Cryptographic SHA-256 verification manifest + GitHub build provenance attestation (`gh attestation verify`) |

**Documentation Hub:** [Official Wiki &amp; User Manual](https://github.com/sesantanajr/Atlas-ScreenShot/wiki) · [Intune Deployment Guide](docs/INTUNE-DEPLOYMENT.md) · [28-Policy ADMX Reference](docs/GROUP-POLICY-ADMX.md) · [Changelog](CHANGELOG.md) · [Security Policy](SECURITY.md) · [Code Signing Policy](CODE_SIGNING_POLICY.md)

<details>
<summary><b>Build from source (Windows x64)</b></summary>

```powershell
dotnet test tests/AtlasScreenShot.Tests -c Release
dotnet publish src/AtlasScreenShot/AtlasScreenShot.csproj -c Release -r win-x64 --self-contained true -p:PublishSingleFile=false -o publish/msi
dotnet tool install --global wix --version 5.0.2
wix extension add -g WixToolset.UI.wixext/5.0.2
$pub = (Resolve-Path publish/msi).Path
wix build packaging/msi/AtlasScreenShot.wxs -ext WixToolset.UI.wixext -culture pt-BR -arch x64 -pdbtype none -b "PublishDir=$pub" -d Version=1.2.1 -o dist/Atlas-ScreenShot-1.2.1-x64.msi
```

</details>

---

## License &amp; Security

Licensed under the [MIT License](LICENSE). 100% open-source, auditable, offline-first OCR &amp; QR processing, zero telemetry, cryptographic `SHA256SUMS.txt` integrity checks, and signed GitHub build provenance attestations.
