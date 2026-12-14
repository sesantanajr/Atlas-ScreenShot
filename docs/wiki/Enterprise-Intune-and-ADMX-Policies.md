<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Implantacao-Corporativa-Intune-e-ADMX">🇧🇷 Português (Brasil)</a> · <a href="Despliegue-Corporativo-Intune-y-ADMX">🇪🇸 Español</a>
</p>

> [Wiki Home](Home) › **Chapter 5: Enterprise Intune & 49 ADMX Policies**

# 5. Enterprise Intune, Guardian Resilience, DLP & 49 ADMX Policies (`v1.2.6`)

Atlas ScreenShot **v1.2.6** is engineered from the ground up for zero-compromise enterprise governance on Windows 10 and Windows 11 — delivering a **WDAC/AppLocker-compliant self-contained MSI** (`C:\Program Files\Atlas ScreenShot\`), a **detached `AtlasGuardian.exe` resilience host** (`CREATE_BREAKAWAY_FROM_JOB` + automatic MSI Scheduled Task `\AtlasScreenShot\AtlasScreenShot-Guardian` recovering Task Manager kills in `~150 ms`), **permanent System Tray visibility (`AlwaysShowTrayIcon`)**, **49 live-reloading trilingual ADMX/ADML policies (`revision="1.23"`)**, Kiosk UI lock (`PolicyEnforcementMode = 2`), DLP Clipboard-Only mode (`DisableSaveToDisk`), and modern laptop `Fn+Print` interception (`InterceptWinShiftS`).

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.6/Atlas-ScreenShot-1.2.6-x64.msi">
    <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-msi-en.svg" alt="Download MSI 1.2.6" height="54">
  </a>
  &nbsp;&nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.6/Atlas-ScreenShot-1.2.6-admx-policies.zip">
    <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-admx-en.svg" alt="Download ADMX 1.2.6 (49 Policies ZIP)" height="54">
  </a>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/corporate-branding.png" alt="Enterprise ADMX Branding and Active Policies" width="100%">
</p>

---

## 1. Intune LOB MSI Deployment (Fastest)

1. Download **[`Atlas-ScreenShot-1.2.6-x64.msi`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.6/Atlas-ScreenShot-1.2.6-x64.msi)** and **[`Atlas-ScreenShot-1.2.6-admx-policies.zip`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.6/Atlas-ScreenShot-1.2.6-admx-policies.zip)**.
2. In **Microsoft Intune admin center**, go to **Apps › Windows › Add › Line-of-business app**.
3. Upload the `.msi` and pass your corporate MSI properties (including protection profile, `Fn+Print` interception, tray visibility, and optional branding):
   ```text
   /qn /norestart AUTOSTART=1 PROTECTIONPROFILE=2 FORCEPRINTSCREEN=1 INTERCEPTWINSHIFTS=1 ALWAYSSHOWTRAY=1 DEFAULTLANG=en-US THEME=Dark ACCENT=4F6BF6 WORKFLOW=Annotate COMPANYNAME="Contoso Enterprise" SUPPORTLABEL="IT Support" SUPPORTURL="https://support.contoso.com" ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall
   ```
4. Assign to device or user groups.

### MSI Public Properties Matrix (`v1.2.6` — 23 Properties)

| Property | Default | Values |
| --- | --- | --- |
| `AUTOSTART` | `1` | `1` (machine `HKLM\...\Run` with `--background` + Guardian Scheduled Task) or `0` |
| `PROTECTIONPROFILE` | `0` | `0` (`StandardUser`), `1` (`ManagedResilient`), **`2` (`StrictEnterprise`: Anti-Exit + `AtlasGuardian.exe` + DACL)** |
| `FORCEPRINTSCREEN` | `0` | `1` (force `PrintScreen` hotkey and lock user tampering) or `0` |
| `INTERCEPTWINSHIFTS` | `0` | `1` (intercept `Win+Shift+S` emitted by `Fn+Print` on modern laptops) or `0` |
| `ALWAYSSHOWTRAY` | `1` | `1` (promote Windows 11 tray icon `IsPromoted=1` out of hidden overflow) or `0` |
| `REPLACEPRINTSCREEN` | `1` | `1` (replace Windows PrintScreen via hybrid engine) or `0` |
| `DEFAULTLANG` | `Auto` | `Auto`, `en-US`, `pt-BR`, `es-ES` |
| `THEME` | `System` | `System`, `Dark`, `Light` |
| `ACCENT` | `4F6BF6` | 6-digit HEX without `#` |
| `CAPTUREMODE` | `Region` | `Region`, `Circular`, `Window`, `Monitor`, `FullScreen`, `Freeform` |
| `WORKFLOW` | `Annotate` | `Annotate`, `QuickCopy`, `QuickSaveAndCopy`, `OpenStudio` |
| `DELAYSECONDS` | `0` | `0` – `30` |
| `JPEGQUALITY` | `92` | `50` – `100` (`WebP` and `JPEG` compression quality) |
| `DISABLESAVETODISK` | `0` | `1` (DLP Clipboard-Only mode: block writing capture files to disk) or `0` |
| `DISABLEQR` | `0` | `1` (disable offline QR / barcode scanner) or `0` |
| `COMPANYNAME` | *(empty)* | Organization name displayed in header, tray & `{company}` token |
| `SUPPORTLABEL` | *(empty)* | 1-click IT Support button text |
| `SUPPORTURL` | *(empty)* | Validated `https://`, `http://`, or `mailto:` helpdesk link |
| `ENABLEAUTOUPDATE` | `1` | `1` or `0` |
| `AUTOUPDATEMODE` | `AutoInstall` | `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` |
| `PREVENTEXIT` | `0` | `1` (hide Tray Exit & block unprivileged `Alt+F4` / `--quit`) or `0` |
| `ENABLEWATCHDOG` | `0` | `1` (self-healing `AtlasGuardian.exe` companion with `~150 ms` recovery) or `0` |
| `PROTECTDACL` | `0` | `1` (reversible DACL omitting `PROCESS_TERMINATE` for standard users) or `0` |

---

## 2. Corporate Governance & Importing the 49 ADMX / ADML Templates (`v1.2.6`)

Download **[`Atlas-ScreenShot-1.2.6-admx-policies.zip`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.6/Atlas-ScreenShot-1.2.6-admx-policies.zip)** (or locate the templates deployed to `C:\Program Files\Atlas ScreenShot\Policies\`).

- **Microsoft Intune:** **Devices › Manage devices › Configuration › Import ADMX › Import** → upload `AtlasScreenShot.admx` (`revision="1.23"`, 100% XSD-valid for Intune ADMX Import) and `en-US\AtlasScreenShot.adml` (plus `pt-BR` / `es-ES`). Then create a **Configuration Profile › Templates › Imported Administrative templates**.
- **Active Directory GPO:** copy to `\\<domain>\SYSVOL\<domain>\Policies\PolicyDefinitions\`.
- **Live 5-Second Reload:** GPO (`gpupdate /force`) and Intune MDM policy updates take effect automatically within 5 seconds (including instant DACL reversal, hotkey locking, and tray promotion).

```mermaid
flowchart LR
  P1["1. HKLM Policy<br/>(Device Intune / GPO)"] --> P2["2. HKCU Policy<br/>(User Intune / GPO)"]
  P2 --> P3["3. MSI Defaults<br/>(HKLM\Software\AtlasScreenShot\Defaults)"]
  P3 --> P4["4. Local settings.json"]
```

> [!IMPORTANT]
> **`PolicyEnforcementMode`:** Set to **`0` (`Enforced`, default)** to lock managed controls in the UI, **`1` (`SeedDefaults`)** to pre-populate corporate defaults while allowing personalization, or **`2` (`EnforcedLockedUi` — Kiosk Mode)** to hide *Shortcuts*, *Settings*, and *System* tabs across both the Hub and tray menu. Configured shortcut and exit/Guardian protection policies are always enforced, even in `SeedDefaults`. Updates install stable releases only.

### All 7 Policy Categories (49 Policies in `v1.2.6`)
- **Governance:** `PolicyEnforcementMode` (`0` Enforced · `1` SeedDefaults · `2` EnforcedLockedUi Kiosk)
- **Enterprise Branding & Tray:** `CompanyName`, `CustomAppSubtitle`, `CustomLogoPath`, `CustomTrayIconPath`, `CustomTrayTooltip`, `CustomSupportLabel`, `CustomSupportUrl`, `AlwaysShowTrayIcon`, `TrayClickAction`, `ShowNotifications`, `HideUpdateSettings`, `HideAboutSection`
- **Shortcuts, `Fn+Print` & Workflows:** `ForcePrintScreenKey`, `InterceptWinShiftS`, `LockHotkeys`, `ReplacePrintScreen`, `PrimaryPrintHotkeyPreset`, `PrimaryPrintHotkey`, `AllowPrintScreenFallbacks`, `PostCaptureWorkflow`, `RegionHotkey`, `CircularHotkey`, `FreeformHotkey`, `RepeatRegionHotkey`, `WindowHotkey`, `MonitorHotkey`, `FullScreenHotkey`, `DelayedCaptureHotkey`, `QuickOcrHotkey`, `ColorPickerHotkey`, `OpenAppHotkey`
- **Capture, DLP & Redaction Defaults:** `DefaultCaptureMode`, `DefaultDelaySeconds`, `AutoCopyToClipboard`, `AutoSaveCaptures`, `DisableSaveToDisk` *(DLP Clipboard-Only)*, `DefaultSaveFolder`, `DefaultFileNamePattern`, `DefaultImageFormat` (`PNG`/`WEBP`/`JPEG`/`BMP`), `JpegQuality` (`50–100%`), `DefaultStepStartNumber`, `DefaultStrokeColor`, `DefaultStrokeThickness`, `BeautyFrameByDefault`, `BlurStrength`, `DimOpacityPercent`, `EnforceWatermark`, `WatermarkTemplate`, `MaxHistoryItems`, `DisableOcr`, `DisableQrScanner`, `DisablePinToScreen`
- **Appearance & Studio:** `AppLanguage`, `AppThemeMode`, `ThemeAccentPreset`, `ThemeAccentColor`, `DefaultStudioBackdrop`, `HudDensity`, `StartWithWindows`
- **Updates:** `EnableAutoUpdate`, `AutoUpdateMode`, `UpdateCheckIntervalHours`, `CustomUpdateUrl`
- **Anti-Termination & Persistence:** `ProtectionProfile` (`0/1/2`), `PreventUserExit`, `EnableWatchdogGuardian` (`AtlasGuardian.exe`), `ProtectProcessDacl`

---

## 3. Proactive Remediations & CLI Automation

Scripts in `packaging/intune/` and **`Atlas-ScreenShot-1.2.6-admx-policies.zip`**:
- **`Detect-AtlasScreenShotHealth.ps1`:** runs `AtlasScreenShot.exe --status`, parses structured JSON health output (including `AtlasGuardian`, DLP, and hotkey engine state), and checks minimum version compliance.
- **`Remediate-AtlasScreenShot.ps1`:** triggers `AtlasScreenShot.exe --update --silent` as `SYSTEM` (HTTPS + SHA-256 verified silent upgrade).
- **`Register-AtlasGuardianScheduledTask.ps1`:** registers/repairs the OS-level Scheduled Task `\AtlasScreenShot\AtlasScreenShot-Guardian` targeting `AtlasGuardian.exe` with `RestartOnFailure`.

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
