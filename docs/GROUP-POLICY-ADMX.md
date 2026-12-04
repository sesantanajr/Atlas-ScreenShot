# ADMX / Group Policy Reference — Atlas ScreenShot

All policies support both **Computer Configuration** (`HKLM\Software\Policies\AtlasScreenShot`) and **User Configuration** (`HKCU\Software\Policies\AtlasScreenShot`).

## Precedence Order
1. **HKLM Policy** (`HKLM\Software\Policies\AtlasScreenShot`) — highest priority (Device Intune / Computer GPO)
2. **HKCU Policy** (`HKCU\Software\Policies\AtlasScreenShot`) — User Intune / User GPO
3. **MSI Machine Defaults** (`HKLM\Software\AtlasScreenShot\Defaults`) — seeded during silent MSI install
4. **User Settings** (`%AppData%\AtlasScreenShot\settings.json`)

## Enforcement Modes (`PolicyEnforcementMode`)
- **`0` (`Enforced`, default):** Policy values override user configuration at runtime and lock the corresponding controls in the UI with a *"Managed by your organization (Intune / GPO)"* indicator.
- **`1` (`SeedDefaults`):** Policy values pre-populate initial settings on first launch, while allowing users to personalize settings later.

## Policy Catalog (`Software\Policies\AtlasScreenShot` — 36 Policies, Live-Reloaded Every 5s)

| Registry Value | Type | Valid Values | Purpose |
|---|---|---|---|
| `PolicyEnforcementMode` | `DWORD` | `0` (Enforced), `1` (SeedDefaults) | Controls whether policies lock the UI or seed defaults |
| `ReplacePrintScreen` | `DWORD` | `1` (Enabled), `0` (Disabled) | Replaces Windows PrintScreen via Hybrid `RegisterHotKey` + `WH_KEYBOARD_LL` + `WM_SETTINGCHANGE` |
| `PrimaryPrintHotkeyPreset` | `SZ` | `PrintScreen`, `Ctrl+Shift+S`, `F12`, `Alt+PrintScreen`, `Ctrl+PrintScreen`, `Shift+PrintScreen`, `Custom` | Verified primary capture hotkey dropdown preset (auto-enables `ReplacePrintScreen` when `PrintScreen` is selected) |
| `PrimaryPrintHotkey` | `SZ` | e.g. `PrintScreen`, `Fn+Print`, `Ctrl+Shift+S`, `F12` | Optional custom primary capture shortcut override (accepts `PrintScreen`, `Print Screen`, `Print`, `PrtScn`, `SysRq`, `Fn+Print`) |
| `AllowPrintScreenFallbacks` | `DWORD` | `1` (Enabled, default), `0` (Disabled) | Enables laptop `Fn+Print` (`WM_KEYUP` / `VK_PRINT`) and `Shift+PrintScreen` resilience |
| `PostCaptureWorkflow` | `SZ` | `Annotate`, `QuickCopy`, `QuickSaveAndCopy`, `OpenStudio` | Default action immediately after dragging a selection |
| `RegionHotkey` | `SZ` | e.g. `Ctrl+Shift+S` | Rectangular area capture shortcut |
| `CircularHotkey` | `SZ` | e.g. `Ctrl+Shift+C` | Circular area capture shortcut |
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
| `DefaultStepStartNumber` | `DWORD` | `1` – `999` | Default starting number for `1, 2, 3...` markers |
| `DisableOcr` | `DWORD` | `1` (Disabled), `0` (Allowed) | Hide and disable offline OCR features |
| `DisablePinToScreen` | `DWORD` | `1` (Disabled), `0` (Allowed) | Hide and disable Pin-to-Screen floating windows |
| `EnforceWatermark` | `DWORD` | `1` (Enabled), `0` (Disabled) | Automatically stamp compliance watermark on captures |
| `WatermarkTemplate` | `SZ` | Tokens: `{company}`, `{user}`, `{machine}`, `{date}`, `{time}` | Format string for corporate watermark |
| `MaxHistoryItems` | `DWORD` | `0` – `100` | Maximum recent captures kept in session memory |
| `EnableAutoUpdate` | `DWORD` | `1` (Enabled), `0` (Disabled) | Enable or disable GitHub automatic update checks |
| `AutoUpdateMode` | `SZ` | `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` | Controls silent background updates vs notify vs Intune-only |
| `UpdateCheckIntervalHours` | `DWORD` | `1` – `720` | Hours between automatic GitHub release checks |
| `UpdateChannel` | `SZ` | `Stable`, `Preview` | Release channel (`Stable` recommended for production) |
| `CustomUpdateUrl` | `SZ` | `owner/repo` or `https://...` | Optional custom GitHub repo or internal HTTPS mirror URL |
| `PreventUserExit` | `DWORD` | `1` (Enabled), `0` (Disabled) | Hides Tray Exit, locks CloseToTray & StartWithWindows, blocks unprivileged Alt+F4 / `--quit` |
| `EnableWatchdogGuardian` | `DWORD` | `1` (Enabled), `0` (Disabled) | Runs lightweight companion watchdog (`--watchdog`) that restarts the app in <1s if killed in Task Manager |
| `ProtectProcessDacl` | `DWORD` | `1` (Enabled), `0` (Disabled) | Hardens process DACL to omit `PROCESS_TERMINATE` for standard users while preserving `SYSTEM` and `Administrators` |
| `CompanyName` | `SZ` | e.g. `Contoso Enterprise` | Displays corporate brand badge in header/tray and populates `{company}` token |
| `CustomAppSubtitle` | `SZ` | e.g. `Corporate IT Standard` | Custom subtitle under the app title |
| `CustomLogoPath` | `SZ` | e.g. `%ProgramData%\Company\logo.png` | Optional custom corporate PNG/ICO logo in the header |
| `CustomSupportLabel` | `SZ` | e.g. `IT Support` | Label for the 1-click helpdesk button in header and tray |
| `CustomSupportUrl` | `SZ` | `https://...`, `http://...`, or `mailto:...` | Validated helpdesk URL opened when clicking Support |
| `HideUpdateSettings` | `DWORD` | `1` (Hidden), `0` (Visible) | Replaces GitHub update controls with an IT-managed notice |
| `HideAboutSection` | `DWORD` | `1` (Hidden), `0` (Visible) | Hides the About tab for minimal kiosk/enterprise UX |
