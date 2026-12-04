# Changelog

All notable changes to **Atlas ScreenShot** will be documented in this file.

## [1.2.1] - 2026-12-03
### Changed — Self-Contained `.NET 8.0` Studio Suite & Redesigned Capture Experience
- **100% Independent Self-Contained Runtime (`.NET 8.0 x64` + `SkiaSharp` + `ZXing.Net`):** Migrated from legacy `.NET Framework 4.8` to self-contained `net8.0-windows10.0.19041.0`. The WiX v5 MSI installer now bundles the complete unpacked desktop runtime & native SkiaSharp library (~63 MB MSI, WDAC/AppLocker compliant, zero OS runtime dependencies) alongside a single-file self-contained Portable executable (~74 MB).
- **Redesigned Pre-Selection Capture HUD & Circular Optical Loupe:** Fixed the cramped zero-padding `OverlayToolButton` template root cause and rebuilt the capture overlay from scratch with a refined neutral smoke veil (`#6E090B10`), spacious Obsidian-Glass pill bar (`TopModeBar`) with **27 custom Lucide-style SVG `<Path>` vector icons** (`Themes/Icons.xaml`), detached whisper hint pill, and a **132×132 Circular Optical Lens Loupe** with dual-contrast crosshairs, center pixel reticle, and `#HEX · X, Y` capsule readout (also upgraded `ColorPickerWindow` to a 140×140 circular optical loupe).
- **Harmonious Obsidian-Graphite & Alabaster Color System:** Refined `Dark.xaml` (`#0D0F14` / `#141720` / `#1E2330`), `Light.xaml` (`#F5F7FB` / `#FFFFFF`), and `Indigo-Sapphire` (`#4F6BF6` → `#3354E8`) accents across Dashboard, Settings, Wizard, Capture HUD, and Editor, plus curated 9-color studio annotation swatches and labeled `Moldura Studio` / `Marca d'água` pills.

### Added
- **Native In-Process WinRT OCR (`OcrService`):** Replaced slow `powershell.exe` subprocess invocation with direct in-memory `Windows.Media.Ocr.OcrEngine` + `SoftwareBitmap` (< 60 ms, zero PowerShell, AppLocker & Constrained Language Mode safe).
- **Offline QR & Barcode Scanner (`QrCodeService` via `ZXing.Net`):** Instant offline QR/barcode decoding directly from the capture dock and Studio Editor, copying decoded URLs/text to the clipboard.
- **Native SkiaSharp Imaging Engine (`SkiaImageEngine`) & Atlas Studio Editor (`EditorWindow`):** True hardware-quality Gaussian Blur (`SKImageFilter.CreateBlur`), Mosaic Pixelate, interactive **Studio Backdrop Strip** (6 gradient presets: *Obsidian*, *Aurora*, *Oceanic*, *Emerald*, *Sunset*, *Slate*; `0/24/44/68 px` padding; soft Skia drop shadows; optional studio window dots), and modern **WebP** export alongside PNG/JPEG/BMP.
- **Architectural Pixel Ruler (`AnnotationTool.Measure`):** Drag between any two points on screen to measure exact pixel distance with crisp end-caps and a centered `px` badge.
- **CI Visual Regression Gate for Pre-Selection HUD (`capture-hud.png`) & Unit Tests (`SkiaAndStudioTests`):** Automated rendering and verification of the pre-selection capture HUD + circular loupe and Skia/QR/Measure unit tests.

## [1.2.0] - 2026-12-03
### Fixed
- **Multi-Monitor & Mixed-DPI Capture Engine (`MultiMonitorHelper` + `ScreenCaptureService`):** Replaced `GetSystemMetrics(SM_*VIRTUALSCREEN)` with true physical per-monitor enumeration (`EnumDisplayMonitors` + `MONITORINFOEX` + `GetDpiForMonitor`) and `CreateDC("DISPLAY")` per-monitor `BitBlt`. Pinned `CaptureOverlayWindow` and `ColorPickerWindow` directly to exact physical virtual desktop bounds via Win32 `SetWindowPos`, blocking `WM_DPICHANGED` resize jumps and expanding `WM_GETMINMAXINFO` so dual/triple-screen setups with mixed scaling (e.g., 150% laptop + 100% external monitor) render 1:1 with zero distortion and zero half-window offset.
- **Single-Monitor UI Anchoring:** `TopModeBar`, `FloatingToolbar`, `LoupeCard`, and `CountdownOverlayWindow` now center and clamp strictly inside the active monitor under the cursor or selection — never splitting across the bezel between two screens. Added interactive monitor hover/click selection in `Monitor` capture mode when 2+ displays are attached.

### Added
- **3 Corporate Anti-Termination & Persistence ADMX/ADML Policies (28 policies total across `pt-BR`, `es-ES`, `en-US`):**
  - `PreventUserExit`: hides Exit from System Tray, enforces `CloseToTray` & `StartWithWindows`, and blocks unprivileged `Alt+F4` / `--quit`.
  - `EnableWatchdogGuardian` (`WatchdogService`): lightweight mutual-heartbeat companion (`--watchdog`) that restarts the main agent within <1s if forcibly killed in Task Manager / `taskkill`, while standing down cleanly during Windows shutdown, verified auto-updates, or elevated MSI/Intune maintenance.
  - `ProtectProcessDacl`: hardens process DACL to omit `PROCESS_TERMINATE` for standard users while preserving full access for `NT AUTHORITY\SYSTEM` and `Administrators`.
- **Intune Guardian Scheduled Task & MSI Properties:** Added `PREVENTEXIT`, `ENABLEWATCHDOG`, and `PROTECTDACL` MSI properties, elevated SYSTEM `ForceStopRunningInstances` custom action for clean MSI upgrades/uninstalls, and `packaging/intune/Register-AtlasGuardianScheduledTask.ps1`.
- **Executive Fluent UI/UX Polish:** Added crisp `1px` outer window contours (`WindowBorder`), elevated tactile `SecondaryButton` tokens (`ButtonBg` / `ButtonBorder`), 1-click Dashboard timer pills (`0s`/`3s`/`5s`/`10s`), inline `- [ 1 ] +` step stepper, `Cursor` toggle chip, segmented `PT | ES | EN` footer pill + matching bordered theme toggle, active color swatch halo rings, active `S/M/L` stroke toggles, 8 selection corner/midpoint handles, and `"Reselect area (Ctrl+R)"` toolbar action.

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
