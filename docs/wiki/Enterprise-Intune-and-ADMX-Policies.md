<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Implantacao-Corporativa-Intune-e-ADMX">🇧🇷 Português (Brasil)</a> · <a href="Despliegue-Corporativo-Intune-y-ADMX">🇪🇸 Español</a>
</p>

> [Wiki Home](Home) › **Chapter 5: Enterprise Intune & 28 ADMX Policies**

# 5. Enterprise Intune & 28 ADMX Policies

Atlas ScreenShot is built from the ground up for enterprise deployment on Windows 10 and Windows 11 — delivering a **WDAC/AppLocker-compliant self-contained MSI** (`C:\Program Files\Atlas ScreenShot\`), **28 trilingual ADMX/ADML policies**, anti-termination persistence, and Intune Proactive Remediations.

---

## 1. Intune LOB MSI Deployment (Fastest)

1. Download **`Atlas-ScreenShot-1.2.1-x64.msi`** from [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest).
2. In **Microsoft Intune admin center**, go to **Apps › Windows › Add › Line-of-business app**.
3. Upload the `.msi` and pass your corporate MSI properties:
   ```text
   /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=en-US THEME=Dark ACCENT=4F6BF6 CAPTUREMODE=Region DELAYSECONDS=0 ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall PREVENTEXIT=1 ENABLEWATCHDOG=1
   ```
4. Assign to device or user groups.

### MSI Public Properties Matrix

| Property | Default | Values |
| --- | --- | --- |
| `AUTOSTART` | `1` | `1` (machine `HKLM\...\Run` with `--background`) or `0` |
| `REPLACEPRINTSCREEN` | `1` | `1` (replace Windows PrintScreen) or `0` |
| `DEFAULTLANG` | `Auto` | `Auto`, `en-US`, `pt-BR`, `es-ES` |
| `THEME` | `System` | `System`, `Dark`, `Light` |
| `ACCENT` | `4F6BF6` | 6-digit HEX without `#` |
| `CAPTUREMODE` | `Region` | `Region`, `Circular`, `Window`, `Monitor`, `FullScreen`, `Freeform` |
| `DELAYSECONDS` | `0` | `0` – `30` |
| `ENABLEAUTOUPDATE` | `1` | `1` or `0` |
| `AUTOUPDATEMODE` | `AutoInstall` | `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` |
| `PREVENTEXIT` | `0` | `1` (hide Tray Exit & block unprivileged `Alt+F4` / `--quit`) or `0` |
| `ENABLEWATCHDOG` | `0` | `1` (self-healing Watchdog companion) or `0` |
| `PROTECTDACL` | `0` | `1` (omit `PROCESS_TERMINATE` for standard users while keeping `SYSTEM`/Admins) or `0` |

---

## 2. Importing the 28 ADMX / ADML Templates

Download **`Atlas-ScreenShot-1.2.1-admx-policies.zip`** (or locate the templates automatically deployed to `C:\Program Files\Atlas ScreenShot\Policies\`).

- **Microsoft Intune:** **Devices › Manage devices › Configuration › Import ADMX › Import** → upload `AtlasScreenShot.admx` and `en-US\AtlasScreenShot.adml` (plus `pt-BR` / `es-ES`). Then create a **Configuration Profile › Templates › Imported Administrative templates**.
- **Active Directory GPO:** copy to `\\<domain>\SYSVOL\<domain>\Policies\PolicyDefinitions\`.

```mermaid
flowchart LR
  P1["1. HKLM Policy<br/>(Device Intune / GPO)"] --> P2["2. HKCU Policy<br/>(User Intune / GPO)"]
  P2 --> P3["3. MSI Defaults<br/>(HKLM\Software\AtlasScreenShot\Defaults)"]
  P3 --> P4["4. Local settings.json"]
```

> [!IMPORTANT]
> **`PolicyEnforcementMode`:** Set to **`0` (`Enforced`, default)** to lock controls in the UI, or **`1` (`SeedDefaults`)** to pre-populate corporate defaults while allowing users to personalize settings later.

### All 6 Policy Categories (28 Policies)
- **Governance:** `PolicyEnforcementMode`
- **Shortcuts:** `ReplacePrintScreen`, `PrimaryPrintHotkey`, `RegionHotkey`, `CircularHotkey`, `WindowHotkey`, `MonitorHotkey`, `FullScreenHotkey`, `DelayedCaptureHotkey`, `ColorPickerHotkey`
- **Capture & Output:** `DefaultCaptureMode`, `DefaultDelaySeconds`, `AutoCopyToClipboard`, `AutoSaveCaptures`, `DefaultSaveFolder`, `DefaultImageFormat`, `DefaultStepStartNumber`, `EnforceWatermark`, `WatermarkTemplate`, `MaxHistoryItems`, `DisableOcr`, `DisablePinToScreen`
- **Appearance & Startup:** `AppLanguage`, `AppThemeMode`, `ThemeAccentPreset`, `ThemeAccentColor`, `StartWithWindows`
- **Updates:** `EnableAutoUpdate`, `AutoUpdateMode`, `UpdateCheckIntervalHours`, `UpdateChannel`, `CustomUpdateUrl`
- **Anti-Termination & Persistence:** `PreventUserExit`, `EnableWatchdogGuardian`, `ProtectProcessDacl`

---

## 3. Proactive Remediations & CLI Automation

Scripts in `packaging/intune/` and `Atlas-ScreenShot-1.2.1-admx-policies.zip`:
- **`Detect-AtlasScreenShotHealth.ps1`:** runs `AtlasScreenShot.exe --status`, parses structured JSON health output, and checks minimum version compliance.
- **`Remediate-AtlasScreenShot.ps1`:** triggers `AtlasScreenShot.exe --update --silent` as `SYSTEM` (SHA-256 verified silent upgrade).
- **`Register-AtlasGuardianScheduledTask.ps1`:** optional OS-level Scheduled Task (`RestartOnFailure`) for maximum persistence.

```powershell
AtlasScreenShot.exe --background          # Start silently in the system tray
AtlasScreenShot.exe --capture Region      # Launch immediate capture (Region/Circular/Window/Monitor/FullScreen/Freeform)
AtlasScreenShot.exe --version             # Print semantic version
AtlasScreenShot.exe --status              # Print structured JSON diagnostics
AtlasScreenShot.exe --update --silent     # SHA-256 verified silent update from GitHub
AtlasScreenShot.exe --quit                # Gracefully exit running tray instance
```

Full registry key catalog: [GROUP-POLICY-ADMX.md](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/docs/GROUP-POLICY-ADMX.md).

---

| Previous | Home | Next |
| :--- | :---: | ---: |
| [← 4. Shortcuts, Settings & Updates](Shortcuts-Settings-and-Updates) | [Wiki Home](Home) | [6. Troubleshooting & FAQ →](Troubleshooting-and-FAQ) |
