<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Implantacao-Corporativa-Intune-e-ADMX">🇧🇷 Português (Brasil)</a> · <a href="Despliegue-Corporativo-Intune-y-ADMX">🇪🇸 Español</a>
</p>

> [Wiki Home](Home) › **Chapter 5: Enterprise Intune & 36 ADMX Policies**

# 5. Enterprise Intune, Corporate Branding & 36 ADMX Policies

Atlas ScreenShot v1.2.2 is built from the ground up for enterprise deployment on Windows 10 and Windows 11 — delivering a **WDAC/AppLocker-compliant self-contained MSI** (`C:\Program Files\Atlas ScreenShot\`), **36 live-reloading trilingual ADMX/ADML policies**, optional corporate white-label branding, a hybrid UIPI-safe PrintScreen engine for laptops & desktops, anti-termination persistence, and Intune Proactive Remediations.

<p align="center">
  <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/corporate-branding.png" alt="Enterprise ADMX Branding and Active Policies" width="100%">
</p>

---

## 1. Intune LOB MSI Deployment (Fastest)

1. Download **`Atlas-ScreenShot-1.2.2-x64.msi`** from [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest).
2. In **Microsoft Intune admin center**, go to **Apps › Windows › Add › Line-of-business app**.
3. Upload the `.msi` and pass your corporate MSI properties (including optional branding):
   ```text
   /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=en-US THEME=Dark ACCENT=4F6BF6 WORKFLOW=Annotate COMPANYNAME="Contoso Enterprise" SUPPORTLABEL="IT Support" SUPPORTURL="https://support.contoso.com" ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall PREVENTEXIT=1 ENABLEWATCHDOG=1
   ```
4. Assign to device or user groups.

### MSI Public Properties Matrix (16 Properties)

| Property | Default | Values |
| --- | --- | --- |
| `AUTOSTART` | `1` | `1` (machine `HKLM\...\Run` with `--background`) or `0` |
| `REPLACEPRINTSCREEN` | `1` | `1` (replace Windows PrintScreen via hybrid engine) or `0` |
| `DEFAULTLANG` | `Auto` | `Auto`, `en-US`, `pt-BR`, `es-ES` |
| `THEME` | `System` | `System`, `Dark`, `Light` |
| `ACCENT` | `4F6BF6` | 6-digit HEX without `#` |
| `CAPTUREMODE` | `Region` | `Region`, `Circular`, `Window`, `Monitor`, `FullScreen`, `Freeform` |
| `WORKFLOW` | `Annotate` | `Annotate`, `QuickCopy`, `QuickSaveAndCopy`, `OpenStudio` |
| `DELAYSECONDS` | `0` | `0` – `30` |
| `COMPANYNAME` | *(empty)* | Organization name displayed in header, tray & `{company}` token |
| `SUPPORTLABEL` | *(empty)* | 1-click IT Support button text |
| `SUPPORTURL` | *(empty)* | Validated `https://`, `http://`, or `mailto:` helpdesk link |
| `ENABLEAUTOUPDATE` | `1` | `1` or `0` |
| `AUTOUPDATEMODE` | `AutoInstall` | `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` |
| `PREVENTEXIT` | `0` | `1` (hide Tray Exit & block unprivileged `Alt+F4` / `--quit`) or `0` |
| `ENABLEWATCHDOG` | `0` | `1` (self-healing Watchdog companion) or `0` |
| `PROTECTDACL` | `0` | `1` (omit `PROCESS_TERMINATE` for standard users while keeping `SYSTEM`/Admins) or `0` |

---

## 2. Corporate Branding & Importing the 36 ADMX / ADML Templates

Download **`Atlas-ScreenShot-1.2.2-admx-policies.zip`** (or locate the templates automatically deployed to `C:\Program Files\Atlas ScreenShot\Policies\`).

- **Microsoft Intune:** **Devices › Manage devices › Configuration › Import ADMX › Import** → upload `AtlasScreenShot.admx` and `en-US\AtlasScreenShot.adml` (plus `pt-BR` / `es-ES`). Then create a **Configuration Profile › Templates › Imported Administrative templates**.
- **Active Directory GPO:** copy to `\\<domain>\SYSVOL\<domain>\Policies\PolicyDefinitions\`.
- **Live 5-Second Reload (v1.2.2):** GPO (`gpupdate /force`) and Intune MDM policy updates take effect automatically within seconds without restarting Atlas ScreenShot or rebooting Windows.

```mermaid
flowchart LR
  P1["1. HKLM Policy<br/>(Device Intune / GPO)"] --> P2["2. HKCU Policy<br/>(User Intune / GPO)"]
  P2 --> P3["3. MSI Defaults<br/>(HKLM\Software\AtlasScreenShot\Defaults)"]
  P3 --> P4["4. Local settings.json"]
```

> [!IMPORTANT]
> **`PolicyEnforcementMode`:** Set to **`0` (`Enforced`, default)** to lock controls in the UI, or **`1` (`SeedDefaults`)** to pre-populate corporate defaults while allowing users to personalize settings later. Configured shortcuts and exit/Guardian protection always remain enforced.

### All 7 Policy Categories (36 Policies)
- **Governance:** `PolicyEnforcementMode`
- **Enterprise Branding & Customization:** `CompanyName`, `CustomAppSubtitle`, `CustomLogoPath`, `CustomSupportLabel`, `CustomSupportUrl`, `HideUpdateSettings`, `HideAboutSection`
- **Shortcuts & Workflows:** `ReplacePrintScreen`, `PrimaryPrintHotkeyPreset`, `PrimaryPrintHotkey`, `AllowPrintScreenFallbacks`, `PostCaptureWorkflow`, `RegionHotkey`, `CircularHotkey`, `WindowHotkey`, `MonitorHotkey`, `FullScreenHotkey`, `DelayedCaptureHotkey`, `QuickOcrHotkey`, `ColorPickerHotkey`, `OpenAppHotkey`
- **Capture & Output:** `DefaultCaptureMode`, `DefaultDelaySeconds`, `AutoCopyToClipboard`, `AutoSaveCaptures`, `DefaultSaveFolder`, `DefaultFileNamePattern`, `DefaultImageFormat` (`PNG`/`WEBP`/`JPEG`/`BMP`), `DefaultStepStartNumber`, `EnforceWatermark`, `WatermarkTemplate`, `MaxHistoryItems`, `DisableOcr`, `DisablePinToScreen`
- **Appearance & Studio:** `AppLanguage`, `AppThemeMode`, `ThemeAccentPreset`, `ThemeAccentColor`, `DefaultStudioBackdrop`, `StartWithWindows`
- **Updates:** `EnableAutoUpdate`, `AutoUpdateMode`, `UpdateCheckIntervalHours`, `CustomUpdateUrl` (stable production releases only)
- **Anti-Termination & Persistence:** `PreventUserExit`, `EnableWatchdogGuardian`, `ProtectProcessDacl`

---

## 3. Proactive Remediations & CLI Automation

Scripts in `packaging/intune/` and `Atlas-ScreenShot-1.2.2-admx-policies.zip`:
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
