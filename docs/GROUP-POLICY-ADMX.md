# ADMX / Group Policy Reference — Atlas ScreenShot

All policies support both **Computer Configuration** (`HKLM\Software\Policies\AtlasScreenShot`) and **User Configuration** (`HKCU\Software\Policies\AtlasScreenShot`).

## Precedence Order
1. **HKLM Policy** (`HKLM\Software\Policies\AtlasScreenShot`) — highest priority (Device Intune / Computer GPO)
2. **HKCU Policy** (`HKCU\Software\Policies\AtlasScreenShot`) — User Intune / User GPO
3. **MSI Machine Defaults** (`HKLM\Software\AtlasScreenShot\Defaults`) — seeded during silent MSI install
4. **User Settings** (`%AppData%\AtlasScreenShot\settings.json`)

## Enforcement Modes (`PolicyEnforcementMode`)
- **`0` (`Enforced`, default):** Policy values override user configuration at runtime and lock the corresponding controls in the UI with a *"Managed by your organization (Intune / GPO)"* indicator.
- **`1` (`SeedDefaults`):** Policy values pre-populate initial settings on first launch, while allowing users to personalize settings later. Exception: configured shortcut policies and exit/Guardian protection policies (`ProtectionProfile`, `PreventUserExit`, `EnableWatchdogGuardian`, `ProtectProcessDacl`) are always enforced.
- **`2` (`EnforcedLockedUi` — Concise Enterprise Kiosk):** Enforces all policies, locks configuration globally, and collapses settings/system/about navigation tabs so users see only the concise Capture Hub.

> **Upgrading to v1.2.6:** the `UpdateChannel` policy was removed (stable releases only; template revision `1.26`, 49 policies). Remove it from Intune configuration profiles before replacing the imported ADMX, or replace the files in the GPO central store. Old values are ignored. See [ENTERPRISE-HARDENING.md](ENTERPRISE-HARDENING.md).

## Policy Catalog (`Software\Policies\AtlasScreenShot` — 49 Policies, `v1.2.6`, Live-Reloaded Every 5s)

| Registry Value | Type | Valid Values | Purpose |
|---|---|---|---|
| `PolicyEnforcementMode` | `DWORD` | `0` (Enforced), `1` (SeedDefaults), `2` (EnforcedLockedUi) | Controls whether policies lock managed controls, seed defaults, or lock UI in concise kiosk mode |
| `ProtectionProfile` | `DWORD` | `0` (Standard), `1` (ManagedTray), `2` (MaximumResilience) | 1-dropdown persistence profile (`2` enables no-exit, pinned tray icon, detached `AtlasGuardian.exe`, kernel DACL & OS Task) |
| `ReplacePrintScreen` | `DWORD` | `1` (Enabled), `0` (Disabled) | Replaces Windows PrintScreen via Hybrid `RegisterHotKey` + Dedicated `WH_KEYBOARD_LL` + `WM_SETTINGCHANGE` |
| `ForcePrintScreenKey` | `DWORD` | `1` (Enabled), `0` (Disabled) | Forces `PrintScreen` and `Fn+Print` to always capture, even when a custom `PrimaryPrintHotkey` is also configured |
| `InterceptWinShiftS` | `DWORD` | `1` (Enabled), `0` (Disabled) | Captures `Fn+Print` on modern Windows 11 laptops whose EC firmware emits `Win+Shift+S` |
| `LockHotkeys` | `DWORD` | `1` (Locked), `0` (Editable) | Locks all shortcut fields in the Shortcuts tab from user modification |
| `PrimaryPrintHotkeyPreset` | `SZ` | `PrintScreen`, `Fn+PrintScreen`, `Ctrl+Shift+S`, `Ctrl+Shift+P`, `F12`, `F10`, `Alt+PrintScreen`, `Ctrl+PrintScreen`, `Shift+PrintScreen`, `Custom` | Verified primary capture hotkey dropdown preset (`Fn+PrintScreen` auto-enables `ReplacePrintScreen`, `AllowPrintScreenFallbacks` & `InterceptWinShiftS`) |
| `PrimaryPrintHotkey` | `SZ` | e.g. `PrintScreen`, `Fn+Print`, `Ctrl+Shift+S`, `F12` | Optional custom primary capture shortcut override (accepts `PrintScreen`, `Print Screen`, `Print`, `PrtScn`, `SysRq`, `Fn+Print`) |
| `AllowPrintScreenFallbacks` | `DWORD` | `1` (Enabled, default), `0` (Disabled) | Enables laptop `Fn+Print` (`WM_KEYUP` / `VK_PRINT`), `Win+PrintScreen` and `Shift+PrintScreen` resilience |
| `PostCaptureWorkflow` | `SZ` | `Annotate`, `QuickCopy`, `QuickSaveAndCopy`, `OpenStudio` | Default action immediately after dragging a selection |
| `RegionHotkey` | `SZ` | e.g. `Ctrl+Shift+S` | Rectangular area capture shortcut |
| `CircularHotkey` | `SZ` | e.g. `Ctrl+Shift+C` | Circular area capture shortcut |
| `FreeformHotkey` | `SZ` | e.g. `Ctrl+Shift+L` | Freeform lasso capture shortcut |
| `RepeatLastRegionHotkey` | `SZ` | e.g. `Ctrl+Shift+R` | Repeat last captured region coordinates shortcut |
| `WindowHotkey` | `SZ` | e.g. `Alt+PrintScreen` | Window capture shortcut |
| `MonitorHotkey` | `SZ` | e.g. `Ctrl+Alt+PrintScreen` | Single monitor capture shortcut |
| `FullScreenHotkey` | `SZ` | e.g. `Ctrl+PrintScreen` | All screens capture shortcut |
| `DelayedCaptureHotkey` | `SZ` | e.g. `Ctrl+Shift+D` | Delayed timer capture shortcut |
| `QuickOcrHotkey` | `SZ` | e.g. `Ctrl+Shift+O` | Direct screen-to-clipboard offline OCR capture shortcut |
| `ColorPickerHotkey` | `SZ` | e.g. `Ctrl+Shift+P` | Global shortcut for circular color picker loupe |
| `OpenAppHotkey` | `SZ` | e.g. `Ctrl+Shift+A` | Global shortcut to open the Minimalist Command Hub |
| `DefaultCaptureMode` | `SZ` | `Region`, `Circular`, `Window`, `Monitor`, `FullScreen`, `Freeform` | Default mode on primary shortcut |
| `DefaultDelaySeconds` | `DWORD` | `0` – `30` | Countdown delay before screen freeze |
| `AppThemeMode` | `SZ` | `System`, `Dark`, `Light` | Application theme mode |
| `ThemeAccentPreset` | `SZ` | `#4F6BF6`, `#3B82F6`, `#06B6D4`, `#D99B26`, `#10B981`, `#8B5CF6`, `#F43F5E` | Corporate accent color preset |
| `ThemeAccentColor` | `SZ` | `#RRGGBB` | Custom corporate HEX accent color override |
| `DefaultStudioBackdrop` | `SZ` | `None`, `Obsidian`, `Aurora`, `Oceanic`, `Emerald`, `Sunset`, `Slate` | Default presentation gradient backdrop in Atlas Studio |
| `AppLanguage` | `SZ` | `Auto`, `pt-BR`, `es-ES`, `en-US` | UI language |
| `StartWithWindows` | `DWORD` | `1` (Enabled), `0` (Disabled) | Auto-start minimized in system tray |
| `AutoCopyToClipboard` | `DWORD` | `1` (Enabled), `0` (Disabled) | Auto-copy finished captures to clipboard |
| `AutoSaveCaptures` | `DWORD` | `1` (Enabled), `0` (Disabled) | Auto-save every capture to disk |
| `DefaultSaveFolder` | `SZ` | Path with env vars (`%USERPROFILE%`, `%OneDriveCommercial%`) | Default capture storage folder |
| `DefaultFileNamePattern` | `SZ` | Tokens: `{company}`, `{user}`, `{machine}`, `{date}`, `{time}`, `{seq}` | Corporate standard filename pattern |
| `DefaultImageFormat` | `SZ` | `PNG`, `WEBP`, `JPEG`, `BMP` | Default saved image format |
| `JpegQuality` | `DWORD` | `50` – `100` | Encoder compression quality for `WEBP` and `JPEG` (default `94`) |
| `DefaultStepStartNumber` | `DWORD` | `1` – `999` | Default starting number for `1, 2, 3...` markers |
| `DefaultStrokeColor` | `SZ` | `#RRGGBB` (e.g. `#F43F5E`, `#3B82F6`) | Corporate default annotation stroke color (`Pol_DefaultAnnotationStyle`) |
| `DefaultStrokeThickness` | `DWORD` | `1` – `12` | Corporate default annotation stroke thickness in px (`Pol_DefaultAnnotationStyle`) |
| `BeautyFrameByDefault` | `DWORD` | `1` (Enabled), `0` (Disabled) | Enables Studio presentation frame by default (`Pol_DefaultAnnotationStyle`) |
| `BlurStrength` | `DWORD` | `4` – `28` | Minimum/default SkiaSharp Gaussian Blur & Mosaic redaction strength (`Pol_PrivacyRedactionDefaults`) |
| `DimOpacityPercent` | `DWORD` | `20` – `85` | Default Spotlight Dim focus opacity percentage (`Pol_PrivacyRedactionDefaults`) |
| `DisableOcr` | `DWORD` | `1` (Disabled), `0` (Allowed) | Hide and disable offline OCR features |
| `DisableQrScanner` | `DWORD` | `1` (Disabled), `0` (Allowed) | Hide and disable offline QR & barcode URL decoder (`Pol_DisableQrScanner`) |
| `DisablePinToScreen` | `DWORD` | `1` (Disabled), `0` (Allowed) | Hide and disable Pin-to-Screen floating windows |
| `DisableSaveToDisk` | `DWORD` | `1` (Clipboard-Only DLP), `0` (Allowed) | DLP compliance: blocks local file saves & file drag-and-drop while allowing clipboard copy |
| `EnforceWatermark` | `DWORD` | `1` (Enabled), `0` (Disabled) | Automatically stamp compliance watermark on captures |
| `WatermarkTemplate` | `SZ` | Tokens: `{company}`, `{user}`, `{machine}`, `{date}`, `{time}` | Format string for corporate watermark |
| `MaxHistoryItems` | `DWORD` | `0` – `100` | Maximum recent captures kept in session memory |
| `EnableAutoUpdate` | `DWORD` | `1` (Enabled), `0` (Disabled) | Enable or disable GitHub automatic update checks |
| `AutoUpdateMode` | `SZ` | `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` | Controls silent background updates vs notify vs Intune-only |
| `UpdateCheckIntervalHours` | `DWORD` | `1` – `720` | Hours between automatic GitHub release checks |
| `CustomUpdateUrl` | `SZ` | `owner/repo` or `https://...` | Optional custom GitHub repo or internal HTTPS mirror URL |
| `PreventUserExit` | `DWORD` | `1` (Enabled), `0` (Disabled) | Unified anti-termination lock: hides Tray Exit, blocks unprivileged Alt+F4 / `--quit` / `--uninstall`, enforces `StartWithWindows`, and auto-activates `EnableWatchdogGuardian`, `ProtectProcessDacl` & `AlwaysShowTrayIcon` |
| `AlwaysShowTrayIcon` | `DWORD` | `1` (Enabled), `0` (Disabled) | Prevents tray icon from disappearing into Windows 11/10 Hidden Icons (`IsPromoted=1` + Explorer `TaskbarCreated` self-healing) |
| `EnableWatchdogGuardian` | `DWORD` | `1` (Enabled), `0` (Disabled) | Runs tamper-resistant companion watchdog (`--watchdog`) that restarts the app in ~450ms if killed in Task Manager |
| `ProtectProcessDacl` | `DWORD` | `1` (Enabled), `0` (Disabled) | Hardens process DACL to omit `PROCESS_TERMINATE` for standard users while preserving `SYSTEM` and `Administrators` |
| `TrayClickAction` | `SZ` | `StartCapture`, `OpenHub`, `QuickOcr`, `RepeatLastRegion` | Single-click behavior on the system tray icon |
| `ShowMagnifierLoupe` | `DWORD` | `1` (Shown), `0` (Hidden) | Shows/hides circular optical magnifier loupe (`#HEX`) during PrintScreen capture |
| `ShowCrosshairGuides` | `DWORD` | `1` (Shown), `0` (Hidden) | Shows/hides alignment crosshair lines during PrintScreen capture |
| `PlayCaptureSound` | `DWORD` | `1` (Enabled), `0` (Muted) | Plays subtle audio confirmation when capture finishes |
| `CompanyName` | `SZ` | e.g. `Contoso Enterprise` | Displays corporate brand badge in header/tray and populates `{company}` token |
| `CustomAppSubtitle` | `SZ` | e.g. `Corporate IT Standard` | Custom subtitle under the app title |
| `CustomLogoPath` | `SZ` | e.g. `%ProgramData%\Company\logo.png` | Optional custom corporate PNG/ICO logo in the header |
| `CustomSupportLabel` | `SZ` | e.g. `IT Support` | Label for the 1-click helpdesk button in header and tray |
| `CustomSupportUrl` | `SZ` | `https://...`, `http://...`, or `mailto:...` | Validated helpdesk URL opened when clicking Support |
| `HideUpdateSettings` | `DWORD` | `1` (Hidden), `0` (Visible) | Replaces GitHub update controls with an IT-managed notice |
| `HideAboutSection` | `DWORD` | `1` (Hidden), `0` (Visible) | Hides the About tab for minimal kiosk/enterprise UX |
