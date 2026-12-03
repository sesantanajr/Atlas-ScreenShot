# Changelog

All notable changes to **Atlas ScreenShot** will be documented in this file.

## [1.1.0] - 2026-12-03
### Added
- **GitHub Automatic & Silent Updates (`UpdateService`):** SHA-256 verified updates against `SHA256SUMS.txt`, automatic background installer for both MSI (`msiexec /qn`) and portable/per-user copies (atomic `.exe` swap without UAC), plus CLI flags `--update --silent` and `--status`.
- **Interactive MSI Installer Wizard (WiX v5 `WixUI_FeatureTree`):** Branded Atlas artwork, live installation progress bar, selectable *Start automatically with Windows* and *Desktop Shortcut* features, completion screen with *Open and run Atlas ScreenShot now* checkbox and *Finish* button — keeping silent Intune deployment (`/qn`) 100% intact.
- **In-App Graphical & Silent Setup Wizard (`SetupWindow` / `SelfInstallerService`):** `--install`, `--install --silent`, `--uninstall --silent` with progress bar, auto-start toggle, launch-on-finish toggle, and Finish button.
- **25 Enterprise ADMX/ADML Policies (`pt-BR`, `es-ES`, `en-US`):** Added `Cat_UpdatesMaintenance` (`EnableAutoUpdate`, `AutoUpdateMode`, `UpdateCheckIntervalHours`, `UpdateChannel`, `CustomUpdateUrl`) plus `ColorPickerHotkey`, `EnforceWatermark`, `WatermarkTemplate`, and `MaxHistoryItems`.
- **UI Redesign & New Productivity Features:** Frameless Windows 11 `WindowChrome` header with status chips, ambient `SidebarGlow`, shortcut KBD pills on every capture card, dedicated **Updates & Intune** section, **12× Color Picker (`Ctrl+Shift+P`)**, **Presentation Shadow Frame**, **Corporate Watermark**, Intune Proactive Remediation scripts, and `CODE_SIGNING_POLICY.md`.

## [1.0.0] - 2026-12-03
### Added
- **Lightweight native Windows application (`< 1 MB` executable, zero external runtime dependencies)** built on `.NET Framework 4.8` WPF with Per-Monitor V2 DPI awareness.
- **Full PrintScreen replacement** via low-level keyboard hook (`WH_KEYBOARD_LL`) + optional sync with `PrintScreenKeyForSnippingEnabled`, plus 8 configurable global hotkeys.
- **6 capture modes + Delay Timer (`0–30s`)**: Rectangular Area (with 8x pixel magnifier loupe & HEX copy), Circular / Elliptical (transparent PNG), Freeform Lasso, Active/Hovered Window (clean DWM extended frame bounds), Single Monitor, and All Monitors.
- **Complete instant annotation suite**: Esmaecer / Spotlight Dim, Gaussian/Box Blur, Mosaic Pixelate, Arrows, Rectangles, Circles/Ellipses, Lines, Freehand Pen, Highlighter, Text Callouts, and **Sequential Step Markers (`1, 2, 3...`) with custom configurable starting number** both in Settings and live on the capture toolbar.
- **Screenshot HD productivity tools**: Pin to Screen (`Fixar na Tela` always-on-top floating window with mouse-wheel opacity), Offline Windows 10/11 OCR (`Windows.Media.Ocr`), Standalone Editor, Auto-Copy, Auto-Save, and Recent Captures history.
- **Trilingual UI & ADML templates**: Português (Brasil), Español, and English with instant runtime switching.
- **Enterprise MSI installer (WiX v5)** for Microsoft Intune LOB & Win32 silent deployment with public properties (`AUTOSTART`, `REPLACEPRINTSCREEN`, `DEFAULTLANG`, `THEME`, `ACCENT`, `CAPTUREMODE`, `DELAYSECONDS`) and graceful tray shutdown on upgrades/uninstalls.
- **17 Microsoft Intune / GPO ADMX Policies** with `Enforced` and `SeedDefaults` modes.
- **About page** featuring author **Sergio Sant'Ana Júnior** ([LinkedIn](https://www.linkedin.com/in/sergiosantanacloud/)) and official **Jornada 365** branding.
