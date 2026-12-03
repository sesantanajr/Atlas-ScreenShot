![Atlas ScreenShot — Lightweight MSI screenshot and annotation tool for Windows and Microsoft Intune](docs/assets/atlas-screenshot-cover.jpg)

<p align="center">
  <a href="README.md">🇧🇷 Português (Brasil)</a> · <strong>🇺🇸 English</strong> · <a href="README.es.md">🇪🇸 Español</a>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="https://img.shields.io/github/v/release/sesantanajr/Atlas-ScreenShot?style=for-the-badge&color=2563EB" alt="Latest Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-10B981?style=for-the-badge" alt="MIT License"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0EA5E9?style=for-the-badge" alt="Windows 10/11">
  <img src="https://img.shields.io/badge/Intune-MSI%20%2B%20ADMX-D99B26?style=for-the-badge" alt="Microsoft Intune MSI + ADMX">
</p>

# Atlas ScreenShot

**Modern, ultra-lightweight (< 2 MB), 100% open-source screen capture and annotation suite for Windows 10/11 — engineered to replace Windows' built-in PrintScreen tool and deploy silently via MSI and ADMX/ADML Group Policy in Microsoft Intune.**

Created by **Sergio Sant'Ana Júnior** ([LinkedIn](https://www.linkedin.com/in/sergiosantanacloud/)) · **Jornada 365** ([jornada365.cloud](https://jornada365.cloud))

---

## Key Features

- **Native `PrintScreen` Replacement:** intercepts `PrintScreen` cleanly before Windows Snipping Tool (`WH_KEYBOARD_LL` + `PrintScreenKeyForSnippingEnabled` sync) and immediately opens interactive selection + annotation.
- **6 Capture Modes + Configurable Countdown Delay (`0–30s`):**
  - **Rectangular Area** (with 8× pixel magnifier loupe & HEX copy via `C`)
  - **Circular / Elliptical Area** (transparent PNG output; hold `Shift` for perfect circle)
  - **Freeform Lasso**
  - **Window Capture** (clean DWM extended frame bounds)
  - **Single Monitor** (current monitor under cursor)
  - **All Monitors** (Per-Monitor V2 DPI virtual desktop)
- **Instant Screenshot-HD-Style Annotation Engine:**
  - **Dim / Spotlight (`Esmaecer`):** keep focus areas bright while smoothly dimming the rest of the capture
  - **Blur & Mosaic Pixelate:** mask passwords, Tenant IDs, emails, and PII in one drag
  - **Arrows, Rectangles, Circles/Ellipses, Lines, Freehand Pen, Highlighter, and Text Callouts**
  - **Sequential Step Markers (`1, 2, 3...`) with Custom Starting Number:** start numbering at `1`, `2`, `3`, `5`, `10`, or any number right from the floating capture toolbar or Settings/ADMX, with smart Undo/Redo counter sync
- **Built-in Productivity Tools:** Offline Windows 10/11 **OCR** text extraction, **Pin to Screen** always-on-top floating screenshots with mouse-wheel opacity, standalone **Editor**, **Recent Captures**, and **Start with Windows** in system tray.
- **Trilingual UI & ADML:** live switching across **English**, **Português (Brasil)**, and **Español**.
- **Enterprise Ready (MSI + ADMX/ADML):** zero external runtime dependencies (uses OS-bundled `.NET Framework 4.8`), silent x64 MSI installer, and **17 Microsoft Intune Import ADMX-compatible policies**.

---

## Silent MSI Installation (Microsoft Intune)

```powershell
msiexec /i Atlas-ScreenShot-1.0.0-x64.msi /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=en-US THEME=Dark ACCENT=#3B82F6 CAPTUREMODE=Region DELAYSECONDS=0
```

See full enterprise guides:
- [Microsoft Intune Deployment Guide (LOB MSI, Win32 & ADMX Import)](docs/INTUNE-DEPLOYMENT.md)
- [ADMX / Group Policy Reference](docs/GROUP-POLICY-ADMX.md)

---

## Author & Community

<p align="center">
  <a href="https://jornada365.cloud">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/j365-blog-logo-dark.png">
      <source media="(prefers-color-scheme: light)" srcset="docs/assets/j365-blog-logo.png">
      <img src="docs/assets/j365-blog-logo.png" alt="Jornada 365" height="62">
    </picture>
  </a>
</p>

Created by **Sergio Sant'Ana Júnior** — [Sergio Sant'Ana Júnior | LinkedIn](https://www.linkedin.com/in/sergiosantanacloud/) · [Jornada 365](https://jornada365.cloud)

Released under the [MIT License](LICENSE).
