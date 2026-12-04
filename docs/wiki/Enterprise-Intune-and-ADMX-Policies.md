<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Implantacao-Corporativa-Intune-e-ADMX">🇧🇷 Português (Brasil)</a> · <a href="Atajos-Actualizaciones-e-Intune-ADMX">🇪🇸 Español</a>
</p>

# Enterprise Deployment — Microsoft Intune & 28 ADMX Policies

Atlas ScreenShot is engineered for zero-touch enterprise rollout on Windows 10 and Windows 11 with **WDAC/AppLocker-compliant installation** (`C:\Program Files\Atlas ScreenShot\`), silent MSI properties, **28 ADMX/ADML policies** (`en-US`, `pt-BR`, `es-ES`), anti-termination persistence, and Intune Proactive Remediations.

---

## 1. Intune LOB MSI Deployment (Fastest)

1. Download **`Atlas-ScreenShot-1.2.1-x64.msi`** from [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest).
2. In **Microsoft Intune admin center**, navigate to **Apps > Windows > Add > Line-of-business app**.
3. Upload the `.msi` and configure optional command-line arguments:
   ```text
   /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=en-US THEME=Dark ACCENT=4F6BF6 CAPTUREMODE=Region DELAYSECONDS=0 ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall PREVENTEXIT=1 ENABLEWATCHDOG=1
   ```
4. Assign to device or user groups.

### Supported MSI Public Properties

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
| `ENABLEWATCHDOG` | `0` | `1` (self-healing watchdog guardian) or `0` |
| `PROTECTDACL` | `0` | `1` (omit `PROCESS_TERMINATE` for standard users while keeping `SYSTEM`/Admins) or `0` |

---

## 2. Importing the 28 ADMX / ADML Policies

Download `Atlas-ScreenShot-1.2.1-admx-policies.zip` (or locate the templates automatically installed in `C:\Program Files\Atlas ScreenShot\Policies\`).

- **Microsoft Intune:** **Devices > Manage devices > Configuration > Import ADMX > Import** -> upload `AtlasScreenShot.admx` and `en-US\AtlasScreenShot.adml` (plus `pt-BR` / `es-ES` as needed). Then create a **Configuration Profile > Templates > Imported Administrative templates**.
- **Active Directory GPO:** copy `AtlasScreenShot.admx` and language folders to `\\<domain>\SYSVOL\<domain>\Policies\PolicyDefinitions\`.

### Policy Precedence & Enforcement Modes
1. `HKLM\Software\Policies\AtlasScreenShot` *(Device / Computer Policy — highest priority)*
2. `HKCU\Software\Policies\AtlasScreenShot` *(User Policy)*
3. `HKLM\Software\AtlasScreenShot\Defaults` *(Seeded by MSI properties)*
4. `%AppData%\AtlasScreenShot\settings.json` *(Local User Settings)*

Set **`PolicyEnforcementMode`** to **`0` (`Enforced`)** to lock settings in the UI, or **`1` (`SeedDefaults`)** to pre-populate corporate defaults while letting users customize later.

### Policy Categories Covered (28 Policies)
- **Governance:** `PolicyEnforcementMode`
- **Shortcuts:** `ReplacePrintScreen`, `PrimaryPrintHotkey`, `RegionHotkey`, `CircularHotkey`, `WindowHotkey`, `MonitorHotkey`, `FullScreenHotkey`, `DelayedCaptureHotkey`, `ColorPickerHotkey`
- **Capture & Output:** `DefaultCaptureMode`, `DefaultDelaySeconds`, `AutoCopyToClipboard`, `AutoSaveCaptures`, `DefaultSaveFolder`, `DefaultImageFormat`, `DefaultStepStartNumber`, `EnforceWatermark`, `WatermarkTemplate`, `MaxHistoryItems`, `DisableOcr`, `DisablePinToScreen`
- **Appearance & Startup:** `AppLanguage`, `AppThemeMode`, `ThemeAccentPreset`, `ThemeAccentColor`, `StartWithWindows`
- **Updates:** `EnableAutoUpdate`, `AutoUpdateMode`, `UpdateCheckIntervalHours`, `UpdateChannel`, `CustomUpdateUrl`
- **Anti-Termination & Persistence:** `PreventUserExit`, `EnableWatchdogGuardian`, `ProtectProcessDacl`

---

## 3. Proactive Remediations & CLI Automation

All scripts are bundled inside `packaging/intune/` and `Atlas-ScreenShot-1.2.1-admx-policies.zip`:
- **`Detect-AtlasScreenShotHealth.ps1`:** executes `AtlasScreenShot.exe --status`, parses the structured JSON health output, and checks minimum version compliance.
- **`Remediate-AtlasScreenShot.ps1`:** runs `AtlasScreenShot.exe --update --silent` as `SYSTEM` to silently download, SHA-256 verify, and apply the latest MSI release.
- **`Register-AtlasGuardianScheduledTask.ps1`:** optional OS-level Scheduled Task (`RestartOnFailure`) for maximum persistence on kiosk/managed workstations.

### CLI Flags Reference
```powershell
AtlasScreenShot.exe --background          # Start silently in the system tray
AtlasScreenShot.exe --capture Region      # Trigger capture immediately (Region/Circular/Window/Monitor/FullScreen/Freeform)
AtlasScreenShot.exe --version             # Print semantic version (e.g., 1.2.1)
AtlasScreenShot.exe --status              # Print structured JSON diagnostics
AtlasScreenShot.exe --update --silent     # SHA-256 verified silent update from GitHub
AtlasScreenShot.exe --install --silent    # Silent per-user installation (portable)
AtlasScreenShot.exe --uninstall --silent  # Silent per-user uninstallation (portable)
AtlasScreenShot.exe --quit                # Gracefully exit running tray instance
```

Full ADMX registry table: [GROUP-POLICY-ADMX.md](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/docs/GROUP-POLICY-ADMX.md).
