![Atlas ScreenShot — Modern self-contained screenshot, Studio annotation, OCR & QR suite for Windows](docs/assets/atlas-screenshot-cover.svg)

<p align="center">
  <strong>🇺🇸 English</strong> · <a href="README.pt-BR.md">🇧🇷 Português (Brasil)</a> · <a href="README.es.md">🇪🇸 Español</a>
</p>

<p align="center">
  <b>Minimalist speed. Studio-grade polish. Built for Personal Desktop, Laptop &amp; Enterprise.</b><br>
  A 100% self-contained (<code>.NET 8 + SkiaSharp + ZXing + WinRT OCR</code>) open-source screen capture, annotation, and enterprise customization suite for Windows 10 &amp; Windows 11.
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-x64.msi"><img src="docs/assets/download-msi-en.svg" alt="Download Atlas ScreenShot 1.2.3 — Windows x64 MSI" width="272"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-admx-policies.zip"><img src="docs/assets/download-admx-en.svg" alt="Download ADMX/ADML Policies 1.2.3 — 50 Intune &amp; GPO Policies" width="265"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki"><img src="docs/assets/open-wiki-en.svg" alt="Open Atlas ScreenShot Wiki and User Manual" width="258"></a>
</p>

<p align="center">
  <a href="#explore-the-experience">Explore the Experience</a> ·
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki"><b>Wiki &amp; User Manual</b></a> ·
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-admx-policies.zip"><b>Download ADMX/ADML (ZIP)</b></a> ·
  <a href="#shortcuts-and-quick-start">Shortcuts</a> ·
  <a href="#microsoft-intune-deployment">Microsoft Intune &amp; 50 ADMX</a> ·
  <a href="CHANGELOG.md">Release Notes (v1.2.3)</a>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/sesantanajr/Atlas-ScreenShot/build.yml?branch=main&style=flat-square&label=Windows%20CI" alt="Windows CI"></a>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="https://img.shields.io/github/v/release/sesantanajr/Atlas-ScreenShot?style=flat-square&color=4F6BF6&label=Release" alt="Latest Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-10B981?style=flat-square" alt="MIT License"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0EA5E9?style=flat-square" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/.NET%208-Self--Contained-6366F1?style=flat-square" alt="Self-Contained .NET 8">
  <img src="https://img.shields.io/badge/Intune-MSI%20%2B%2050%20ADMX-D99B26?style=flat-square" alt="Microsoft Intune MSI + 50 ADMX">
</p>

<p align="center">
  <img src="docs/assets/metrics-en.svg" alt="Atlas ScreenShot v1.2.3 Key Capabilities" width="100%">
</p>

---

## Engineered for everyday speed, laptops &amp; enterprise governance

**Atlas ScreenShot v1.2.3** delivers a refined minimalist command hub (`960×620`) for **both personal productivity and enterprise fleets**, paired with an upgraded **Hybrid Win32 `RegisterHotKey` + Dedicated `WH_KEYBOARD_LL`** capture engine, **true anti-termination persistence via a detached `AtlasGuardian.exe` host (~150ms)**, and **permanent taskbar tray visibility (never vanishing into Hidden Icons)**. Press `PrintScreen` (or laptop `Fn+Print` / firmware `Win+Shift+S`, even over elevated Admin windows), fine-tune crops with **8 interactive resize handles**, repeat your **Last Area (`Ctrl+Shift+R`)**, extract text via offline OCR (`Ctrl+Shift+O`), or govern fleets via **50 live-reloading ADMX/ADML policies (including Kiosk &amp; DLP Clipboard-Only modes)**.

| Hybrid PrintScreen &amp; Laptop Engine | Minimalist Hub &amp; Frameless Studio | `AtlasGuardian` &amp; Governance (50 ADMX) |
| --- | --- | --- |
| **Dual-layer `Win32 RegisterHotKey` + Dedicated `WH_KEYBOARD_LL`** works across UIPI over elevated Admin windows, handles `WM_KEYUP` / `VK_PRINT` / `SysRq` &amp; `Win+Shift+S` firmware laptops (`Fn+Print`), broadcasts `WM_SETTINGCHANGE`, and recovers after Sleep. | Minimalist scroll-free `960×620` Hub, **8 interactive crop handles**, **Repeat Last Region (`R`)**, **Direct Screen OCR (`Ctrl+Shift+O`)**, **Drag-and-Drop Shelf**, Mica-Glass HUD, 132×132 Optical Loupe, **6 Studio Gradients** &amp; `WebP/PNG/JPEG/BMP`. | Self-contained `.NET 8 + SkiaSharp` MSI (~64 MB), **50 live-reloading ADMX/ADML policies** (`en-US`, `pt-BR`, `es-ES`), detached **`AtlasGuardian.exe`** (`CREATE_BREAKAWAY_FROM_JOB` + DACL + OS Task), **Kiosk Mode (`EnforcedLockedUi`)**, **DLP (`DisableSaveToDisk`)** &amp; HTTPS SHA-256 updates. |

---

<a id="explore-the-experience"></a>
## Explore the experience

Every screenshot below is rendered directly from the compiled Windows `v1.2.3` executable during CI. Click any image to view full resolution.

### 01 · Redesigned Minimalist Command Hub (Dark &amp; Light)

No bloated sidebars or cluttered dashboards. Enjoy a razor-sharp `960×620` frameless hub with segmented top pills, **1-click Post-Capture Workflow** selector (*Annotate*, *Quick Copy*, *Save*, *Studio*), **Direct Screen OCR**, `Ctrl+V` Paste &amp; Edit, `#HEX` Color Picker, compact `3×2` capture mode tiles, and a **Drag-and-Drop Recent Captures shelf** to drag thumbnails directly into Teams, Slack, WhatsApp, or Email.

<table>
  <tr>
    <td width="50%"><b>Minimalist Hub — Obsidian Dark</b><br><a href="docs/screenshots/dashboard-dark.png"><img src="docs/screenshots/dashboard-dark.png" alt="Minimalist Command Hub Dark Theme" width="100%"></a></td>
    <td width="50%"><b>Minimalist Hub — Alabaster Light</b><br><a href="docs/screenshots/dashboard-light.png"><img src="docs/screenshots/dashboard-light.png" alt="Minimalist Command Hub Light Theme" width="100%"></a></td>
  </tr>
</table>

---

### 02 · Precision Capture HUD, Direct OCR &amp; Circular Optical Loupe

Press **`PrintScreen`** to freeze single or mixed-DPI multi-monitor setups at 1:1 physical resolution. Switch between **Region**, **Circle**, **Lasso**, **Window**, **Display**, **All**, or **Direct OCR** directly inside the Mica-Glass HUD, hold **`Space`** to nudge your selection mid-drag, hold **`Ctrl`** on release to copy instantly in 1 step, or press **`C`** to copy the `#HEX` magnified in the **132×132 Circular Optical Loupe**.

<a href="docs/screenshots/capture-hud.png"><img src="docs/screenshots/capture-hud.png" alt="Mica-Glass Capture HUD with Direct OCR pill and 132x132 Circular Optical Loupe" width="100%"></a>

---

### 03 · Compact Floating Annotation Dock &amp; Frameless Atlas Studio

Annotate immediately on the frozen screen (with single-key accelerators `A` Arrow, `R` Rect, `B` Blur, `S` Steps `1·2·3`, `M` Ruler, `O` OCR) or open the **Frameless Atlas Studio** with live zoom, **6 SkiaSharp gradient backdrops**, window header chrome, and a non-blocking **inline OCR / QR Inspector Drawer**.

<table>
  <tr>
    <td width="50%"><b>Compact Annotation Dock (Notebook-Safe)</b><br><a href="docs/screenshots/capture-editor.png"><img src="docs/screenshots/capture-editor.png" alt="Floating Annotation Dock with SkiaSharp Blur, Ruler, Spotlight and Steps 3-4-5" width="100%"></a></td>
    <td width="50%"><b>Frameless Atlas Studio &amp; Inline OCR Drawer</b><br><a href="docs/screenshots/studio-editor.png"><img src="docs/screenshots/studio-editor.png" alt="Frameless Atlas Studio with Aurora Gradient Backdrop and Inline OCR Inspector" width="100%"></a></td>
  </tr>
</table>

---

### 04 · Hybrid PrintScreen Engine (Desktop, Laptop `Fn+Print` &amp; UIPI) &amp; Clean Settings

Built to work reliably across personal desktops, modern laptops, and managed workstations: **Win32 `RegisterHotKey` + Dedicated STA `WH_KEYBOARD_LL` (`WM_KEYUP` / `VK_PRINT` / `SysRq` / `Win+Shift+S`)**, 3 1-click keyboard presets (**Desktop `PrintScreen`**, **Modern Laptop `Fn + PrintScreen`**, and **Compact `Ctrl+Shift+S / F12`**), Live Key Tester, `WebP/JPEG` quality slider (`50–100%`), and `PNG / WebP / JPEG / BMP` output rules.

<table>
  <tr>
    <td width="50%"><b>Hybrid Hotkeys &amp; Laptop Profiles</b><br><a href="docs/screenshots/settings-hotkeys.png"><img src="docs/screenshots/settings-hotkeys.png" alt="Hybrid Hotkeys and Laptop Compatibility Profiles" width="100%"></a></td>
    <td width="50%"><b>Clean Horizontal Preferences &amp; Workflows</b><br><a href="docs/screenshots/settings-capture.png"><img src="docs/screenshots/settings-capture.png" alt="Clean Horizontal Capture and Style Preferences" width="100%"></a></td>
  </tr>
</table>

---

### 05 · Enterprise Branding via ADMX/ADML, Governance &amp; Guided Setup

Organizations can white-label, harden, and govern Atlas ScreenShot via **50 live-reloading ADMX/ADML policies (`v1.2.3`)** (reloaded every 5s — zero restart required): inject company name, custom PNG/ICO logo, a 1-click **IT Support / Helpdesk** button, `{company}` filename/watermark tokens, detached **`AtlasGuardian.exe`** self-healing persistence, **Kiosk UI Lock (`EnforcedLockedUi`)**, **DLP Clipboard-Only mode (`DisableSaveToDisk`)**, or hide GitHub updates when managed exclusively through Intune.

<table>
  <tr>
    <td width="50%"><b>Enterprise Branding &amp; Live ADMX Policies</b><br><a href="docs/screenshots/corporate-branding.png"><img src="docs/screenshots/corporate-branding.png" alt="Enterprise ADMX Branding with Company Badge, IT Support Button and Active Policy Table" width="100%"></a></td>
    <td width="50%"><b>SHA-256 Updates, Persistence &amp; Diagnostics</b><br><a href="docs/screenshots/updates-intune.png"><img src="docs/screenshots/updates-intune.png" alt="System Updates, Watchdog Persistence and Diagnostics" width="100%"></a></td>
  </tr>
</table>

<details>
<summary><b>View Interactive Setup Wizard (v1.2.3)</b></summary>
<br>
<a href="docs/screenshots/installer-wizard.png"><img src="docs/screenshots/installer-wizard.png" alt="Interactive Setup Completion Wizard" width="620"></a>
</details>

---

<a id="shortcuts-and-quick-start"></a>
## Get started in three steps &amp; keyboard shortcuts

1. **Install:** Click **Download MSI 1.2.3** above and complete the guided wizard (or extract the portable ZIP).
2. **Capture or Extract Text:** Press **`PrintScreen`** (`Fn+Print` on laptops) to capture, or **`Ctrl+Shift+O`** to drag over any text on screen and copy it via offline WinRT OCR.
3. **Deliver:** Annotate (`A`, `R`, `B`, `S`), hold **`Ctrl`** on mouse release for instant 1-step copy, press **`Enter`** to copy, **`Ctrl+S`** to save, or drag thumbnails straight into Teams, Slack, or Email.

<details>
<summary><b>View complete keyboard shortcut reference (20+ shortcuts)</b></summary>

| Action | Default Shortcut | Context |
| --- | --- | --- |
| Primary capture (default mode) | `PrintScreen` (`Fn+Print` / `Shift+Print`) | Global (Win32 HotKey + Hook) |
| Direct Screen Text Extraction (Offline OCR) | `Ctrl+Shift+O` | Global |
| Rectangular / Circular / Freeform / Repeat Last Region | `Ctrl+Shift+S` · `Ctrl+Shift+C` · `Ctrl+Shift+L` · `Ctrl+Shift+R` | Global |
| Window / Single Monitor / All Screens | `Alt+PrintScreen` · `Ctrl+Alt+PrintScreen` · `Ctrl+PrintScreen` | Global |
| Delayed capture / Color Picker / Open Hub | `Ctrl+Shift+D` · `Ctrl+Shift+P` · `Ctrl+Shift+A` | Global |
| Paste clipboard image into Atlas Studio | `Ctrl+V` | Command Hub |
| Move selection mid-drag / Lock 1:1 / Copy `#HEX` | Hold `Space` · Hold `Shift` · `C` | Capture HUD |
| Instant 1-step Copy / Force Annotate on release | Hold `Ctrl` · Hold `Alt` | Capture HUD |
| Single-key annotation tools | `V` Select · `D` Dim · `B` Blur · `X` Pixelate · `A` Arrow · `R` Rect · `E` Ellipse · `L` Line · `M` Ruler · `P` Pen · `H` Highlight · `T` Text · `S` Steps · `O` OCR | Overlay &amp; Studio |
| Copy / Save / Reselect / Undo / Redo / Cancel | `Enter` · `Ctrl+S` · `Ctrl+R` · `Ctrl+Z` · `Ctrl+Y` · `Esc` | Overlay &amp; Studio |

</details>

---

<a id="installation-and-auto-updates"></a>
<a id="microsoft-intune-deployment"></a>
## 06 · Enterprise deployment — Microsoft Intune &amp; 50 ADMX policies

```mermaid
flowchart LR
  A["HKLM Policy<br/>(Intune Device / GPO)"] --> B["HKCU Policy<br/>(Intune User / GPO)"]
  B --> C["MSI Machine Defaults<br/>(HKLM\Software\AtlasScreenShot\Defaults)"]
  C --> D["Local User Settings<br/>(%AppData%\AtlasScreenShot\settings.json)"]
  D --> E["Live-Synced Effective Config<br/>(Auto-reloads every 5s · Zero restart)"]
```

```powershell
# Silent per-machine MSI install with AtlasGuardian & Enterprise Branding (Intune LOB / Win32 / SCCM)
msiexec /i Atlas-ScreenShot-1.2.3-x64.msi /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 FORCEPRINTSCREEN=1 INTERCEPTWINSHIFTS=1 ALWAYSSHOWTRAY=1 PROTECTIONPROFILE=2 DEFAULTLANG=en-US THEME=Dark ACCENT=4F6BF6 WORKFLOW=Annotate COMPANYNAME="Contoso Enterprise" SUPPORTLABEL="IT Support" SUPPORTURL="https://support.contoso.com" ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall PREVENTEXIT=1 ENABLEWATCHDOG=1 PROTECTDACL=1

# Interactive upgrade with clean progress bar
msiexec /i Atlas-ScreenShot-1.2.3-x64.msi /passive /norestart

# Silent SHA-256 verified update & JSON health diagnostics (Intune Proactive Remediations)
AtlasScreenShot.exe --update --silent
AtlasScreenShot.exe --status
```

| Deployment Channel | Included Files &amp; Usage |
| --- | --- |
| **Intune LOB (MSI)** | Upload [`Atlas-ScreenShot-1.2.3-x64.msi`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-x64.msi) with silent properties (`AUTOSTART`, `REPLACEPRINTSCREEN`, `FORCEPRINTSCREEN`, `INTERCEPTWINSHIFTS`, `ALWAYSSHOWTRAY`, `PROTECTIONPROFILE`, `DISABLESAVETODISK`, `COMPANYNAME`, `SUPPORTURL`, `WORKFLOW`, `PREVENTEXIT`, `ENABLEWATCHDOG`, `PROTECTDACL`) |
| **Intune Win32 (`.intunewin`)** | Wrapper scripts in [`packaging/intune/`](packaging/intune/) (`Install-AtlasScreenShot.ps1` with immediate interactive launch, `Uninstall-AtlasScreenShot.ps1`, `Detect-AtlasScreenShot.ps1`) |
| **Intune Import ADMX / GPO** | **[Download `Atlas-ScreenShot-1.2.3-admx-policies.zip`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-admx-policies.zip)** (or browse [`packaging/admx/`](packaging/admx/)) — **50 live-reloading policies** (`en-US`, `pt-BR`, `es-ES`) covering `Pol_ProtectionProfile`, Kiosk Mode (`EnforcedLockedUi`), DLP (`DisableSaveToDisk`), hybrid PrintScreen/laptop presets, annotation/redaction defaults &amp; HTTPS updates |
| **Proactive Remediations** | `Detect-AtlasScreenShotHealth.ps1` + `Remediate-AtlasScreenShot.ps1` + built-in OS-level `AtlasGuardian.exe` task (`Register-AtlasGuardianScheduledTask.ps1`) |

---

## Release deliverables &amp; documentation

| Artifact (Direct Download) | Purpose |
| --- | --- |
| **[`Atlas-ScreenShot-1.2.3-x64.msi`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-x64.msi)** (~64 MB) | Complete self-contained x64 installer (`.NET 8 + AtlasGuardian.exe + SkiaSharp + ZXing + 50 ADMX/ADML`), WDAC/AppLocker compliant |
| **[`Atlas-ScreenShot-1.2.3-admx-policies.zip`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-admx-policies.zip)** | All **50 ADMX/ADML policy templates (`v1.2.3`)** (`en-US`, `pt-BR`, `es-ES`) + Intune scripts &amp; deployment guides |
| **[`Atlas-ScreenShot-1.2.3-portable-x64.zip`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-portable-x64.zip)** (~76 MB) | Self-contained portable package (`AtlasScreenShot.exe` + `AtlasGuardian.exe`) with built-in per-user installer (`--install`) |
| **[`SHA256SUMS.txt`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/SHA256SUMS.txt)** | Cryptographic SHA-256 verification manifest + GitHub build provenance attestation (`gh attestation verify`) |

**Documentation Hub:** [Official Wiki &amp; User Manual](https://github.com/sesantanajr/Atlas-ScreenShot/wiki) · [Download ADMX Policies (ZIP)](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-admx-policies.zip) · [Intune Deployment Guide](docs/INTUNE-DEPLOYMENT.md) · [50-Policy ADMX Reference](docs/GROUP-POLICY-ADMX.md) · [Changelog](CHANGELOG.md) · [Security Policy](SECURITY.md) · [Code Signing Policy](CODE_SIGNING_POLICY.md)

---

## License &amp; Security

Licensed under the [MIT License](LICENSE). 100% open-source, auditable, offline-first OCR &amp; QR processing, zero telemetry, cryptographic `SHA256SUMS.txt` integrity checks, and signed GitHub build provenance attestations.
