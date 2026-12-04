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

## Policy Catalog (`Software\Policies\AtlasScreenShot`)

| Registry Value | Type | Valid Values | Purpose |
|---|---|---|---|
| `PolicyEnforcementMode` | `DWORD` | `0` (Enforced), `1` (SeedDefaults) | Controls whether policies lock the UI or seed defaults |
| `ReplacePrintScreen` | `DWORD` | `1` (Enabled), `0` (Disabled) | Replaces Windows PrintScreen / Snipping Tool |
| `PrimaryPrintHotkey` | `SZ` | e.g. `PrintScreen`, `Ctrl+Shift+S` | Default primary capture shortcut |
| `RegionHotkey` | `SZ` | e.g. `Ctrl+Shift+S` | Rectangular area capture shortcut |
| `CircularHotkey` | `SZ` | e.g. `Ctrl+Shift+C` | Circular area capture shortcut |
| `WindowHotkey` | `SZ` | e.g. `Alt+PrintScreen` | Window capture shortcut |
| `MonitorHotkey` | `SZ` | e.g. `Ctrl+Alt+PrintScreen` | Single monitor capture shortcut |
| `FullScreenHotkey` | `SZ` | e.g. `Ctrl+PrintScreen` | All screens capture shortcut |
| `DelayedCaptureHotkey` | `SZ` | e.g. `Ctrl+Shift+D` | Delayed timer capture shortcut |
| `DefaultCaptureMode` | `SZ` | `Region`, `Circular`, `Window`, `Monitor`, `FullScreen`, `Freeform` | Default mode on primary shortcut |
| `DefaultDelaySeconds` | `DWORD` | `0` – `30` | Countdown delay before screen freeze |
| `AppThemeMode` | `SZ` | `System`, `Dark`, `Light` | Application theme mode |
| `ThemeAccentPreset` | `SZ` | `#4F6BF6`, `#3B82F6`, `#06B6D4`, `#D99B26`, `#10B981`, `#8B5CF6`, `#F43F5E` | Corporate accent color preset |
| `ThemeAccentColor` | `SZ` | `#RRGGBB` | Custom corporate HEX accent color override |
| `AppLanguage` | `SZ` | `Auto`, `pt-BR`, `es-ES`, `en-US` | UI language |
| `StartWithWindows` | `DWORD` | `1` (Enabled), `0` (Disabled) | Auto-start minimized in system tray |
| `AutoCopyToClipboard` | `DWORD` | `1` (Enabled), `0` (Disabled) | Auto-copy finished captures to clipboard |
| `AutoSaveCaptures` | `DWORD` | `1` (Enabled), `0` (Disabled) | Auto-save every capture to disk |
| `DefaultSaveFolder` | `SZ` | Path with env vars (`%USERPROFILE%`, `%OneDriveCommercial%`) | Default capture storage folder |
| `DefaultImageFormat` | `SZ` | `PNG`, `WEBP`, `JPEG`, `BMP` | Default saved image format |
| `DefaultStepStartNumber` | `DWORD` | `1` – `999` | Default starting number for `1, 2, 3...` markers |
| `DisableOcr` | `DWORD` | `1` (Disabled), `0` (Allowed) | Hide and disable offline OCR button |
| `DisablePinToScreen` | `DWORD` | `1` (Disabled), `0` (Allowed) | Hide and disable Pin-to-Screen floating windows |
| `ColorPickerHotkey` | `SZ` | e.g. `Ctrl+Shift+P` | Global shortcut for 12× color picker loupe |
| `EnforceWatermark` | `DWORD` | `1` (Enabled), `0` (Disabled) | Automatically stamp compliance watermark on captures |
| `WatermarkTemplate` | `SZ` | Tokens: `{user}`, `{machine}`, `{date}`, `{time}` | Format string for corporate watermark |
| `MaxHistoryItems` | `DWORD` | `0` – `100` | Maximum recent captures kept in session memory |
| `EnableAutoUpdate` | `DWORD` | `1` (Enabled), `0` (Disabled) | Enable or disable GitHub automatic update checks |
| `AutoUpdateMode` | `SZ` | `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` | Controls silent background updates vs notify vs Intune-only |
| `UpdateCheckIntervalHours` | `DWORD` | `1` – `720` | Hours between automatic GitHub release checks |
| `UpdateChannel` | `SZ` | `Stable`, `Preview` | Release channel (`Stable` recommended for production) |
| `CustomUpdateUrl` | `SZ` | `owner/repo` or `https://...` | Optional custom GitHub repo or internal HTTPS mirror URL |
| `PreventUserExit` | `DWORD` | `1` (Enabled), `0` (Disabled) | Hides Tray Exit, locks CloseToTray & StartWithWindows, blocks unprivileged Alt+F4 / `--quit` |
| `EnableWatchdogGuardian` | `DWORD` | `1` (Enabled), `0` (Disabled) | Runs lightweight companion watchdog (`--watchdog`) that restarts the app in <1s if killed in Task Manager |
| `ProtectProcessDacl` | `DWORD` | `1` (Enabled), `0` (Disabled) | Hardens process DACL to omit `PROCESS_TERMINATE` for standard users while preserving `SYSTEM` and `Administrators` |
