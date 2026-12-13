# Microsoft Intune Deployment Guide — Atlas ScreenShot

Atlas ScreenShot was built from day one for zero-touch enterprise deployment via **Microsoft Intune** (both **Line-of-Business MSI** and **Windows App Win32**) and centralized management via **Intune Import ADMX**.

---

## Option A — Intune Line-of-Business (LOB) MSI App (Fastest)
1. Download `Atlas-ScreenShot-<version>-x64.msi` from [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest).
2. In **Microsoft Intune admin center**, go to **Apps > Windows > Add > Line-of-business app**.
3. Upload `Atlas-ScreenShot-1.2.3-x64.msi`.
4. Set **Command-line arguments** (optional corporate defaults, including branding, tray visibility & anti-termination persistence):
   ```text
   /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 FORCEPRINTSCREEN=1 INTERCEPTWINSHIFTS=1 ALWAYSSHOWTRAY=1 PROTECTIONPROFILE=2 DEFAULTLANG=pt-BR THEME=Dark ACCENT=4F6BF6 CAPTUREMODE=Region WORKFLOW=Annotate COMPANYNAME="Contoso Enterprise" SUPPORTLABEL="Suporte TI" SUPPORTURL="https://support.contoso.com" DELAYSECONDS=0 ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall PREVENTEXIT=1 ENABLEWATCHDOG=1 PROTECTDACL=1 GUARDIANTASK=1
   ```
5. Assign to your target device or user groups (**Required** or **Available**).

---

## Option D — Intune Proactive Remediations (Fleet Health)
1. In **Microsoft Intune admin center**, go to **Devices > Scripts and remediations > Remediations > Create**.
2. Upload [`packaging/intune/Detect-AtlasScreenShotHealth.ps1`](../packaging/intune/Detect-AtlasScreenShotHealth.ps1) as the **Detection script** (queries `AtlasScreenShot.exe --status` JSON and validates minimum version).
3. Upload [`packaging/intune/Remediate-AtlasScreenShot.ps1`](../packaging/intune/Remediate-AtlasScreenShot.ps1) as the **Remediation script**. By default it **does not download anything**: it restarts the Guardian task and, when the version is below `-MinVersion`, reports that a new Win32 app version must be published.
4. Run in **64-bit PowerShell** under **System** context.

> **Version updates on managed devices belong to Intune.** Publish each new MSI as a new Win32 app version with supersedence (rings, pilots and detection stay consistent). `Install-AtlasScreenShot.ps1` now installs with `AUTOUPDATEMODE=NotifyOnly` by default, so devices only notify about new releases. Updating from the internet as SYSTEM (`Remediate-AtlasScreenShot.ps1 -AllowInternetUpdate`) is an explicit opt-in: it changes the MSI ProductCode outside Intune, so a Win32 app detected by ProductCode will show as "not detected" until the new version is published there too.

---

## Option E — OS-Level Anti-Termination Guardian Scheduled Task (Built into MSI + Standalone Intune Script)
Starting in `v1.2.3`, the MSI installer **automatically registers** `\AtlasScreenShot\AtlasScreenShot-Guardian` (invoking the dedicated headless `AtlasGuardian.exe --ensure-running` every 1 minute via language-neutral SID `S-1-5-32-545`), which silently activates whenever `ProtectionProfile=2`, `PreventUserExit=1`, or `EnableWatchdogGuardian=1` is pushed via ADMX/Intune. For Portable deployments or standalone remediation:
1. In **Microsoft Intune admin center**, go to **Devices > Scripts and remediations > Platform scripts > Add > Windows 10 and later**.
2. Upload [`packaging/intune/Register-AtlasGuardianScheduledTask.ps1`](../packaging/intune/Register-AtlasGuardianScheduledTask.ps1) running in **64-bit PowerShell** as **System**.
3. This registers `\AtlasScreenShot\AtlasScreenShot-Guardian` pointing to `AtlasGuardian.exe` with interactive user logon trigger, 1-minute repetition, and `RestartOnFailure` (`RestartCount=999`). Standard users cannot disable it from Task Manager Startup.

---

## Option B — Intune Win32 App (`.intunewin`) with Custom Wrapper
Use the scripts in `packaging/intune/` when you prefer Win32 app delivery (recommended alongside Autopilot):
1. Place `Atlas-ScreenShot-1.2.3-x64.msi`, `Install-AtlasScreenShot.ps1`, and `Uninstall-AtlasScreenShot.ps1` in a folder and package with `IntuneWinAppUtil.exe` (or [J365 IntunePSApp](https://github.com/sesantanajr/J365-IntunePSApp)).
2. **Install command:**
   ```powershell
   powershell.exe -ExecutionPolicy Bypass -File Install-AtlasScreenShot.ps1 -Language en-US -Theme Dark -Accent "#4F6BF6" -AutoStart 1 -ReplacePrintScreen 1 -CompanyName "Contoso Enterprise"
   ```
3. **Uninstall command:**
   ```powershell
   powershell.exe -ExecutionPolicy Bypass -File Uninstall-AtlasScreenShot.ps1
   ```
4. **Install behavior:** `System`
5. **Detection rule:** Upload `packaging/intune/Detect-AtlasScreenShot.ps1` (or MSI ProductCode / File exists `C:\Program Files\Atlas ScreenShot\AtlasScreenShot.exe`).

---

## Option C — Import ADMX / ADML Policies into Microsoft Intune
1. Download `Atlas-ScreenShot-<version>-admx-policies.zip` (or use `packaging/admx/`).
2. In **Microsoft Intune admin center**, navigate to:
   **Devices > Manage devices > Configuration > Import ADMX > Import**.
3. Upload `AtlasScreenShot.admx` and your preferred language `AtlasScreenShot.adml` (`en-US`, `pt-BR`, or `es-ES`).
   - *Tip:* Intune requires the ADML language matching your Intune tenant/upload locale (usually `en-US` first). `AtlasScreenShot.admx` uses only the built-in `Microsoft.Policies.Windows` namespace and `Software\Policies\AtlasScreenShot` keys, so it passes Intune ADMX validation cleanly.
4. Create a new **Configuration Profile**:
   - **Platform:** Windows 10 and later
   - **Profile type:** Templates > **Imported Administrative templates (Preview)**
5. Expand **Atlas ScreenShot (Jornada 365)** and configure all **50 ADMX policies**: protection profiles (`Pol_ProtectionProfile`: `Standard`, `ManagedTray`, or `MaximumResilience` with detached `AtlasGuardian.exe`), permanent taskbar tray visibility (`AlwaysShowTrayIcon`), forced PrintScreen & notebook `Fn+Print` (`ForcePrintScreenKey`, `InterceptWinShiftS`, `LockHotkeys`, `PrimaryPrintHotkeyPreset`), custom shortcuts (`FreeformHotkey`, `RepeatLastRegionHotkey`), DLP clipboard-only mode (`Pol_DisableSaveToDisk`), annotation & redaction governance (`Pol_DefaultAnnotationStyle`, `Pol_PrivacyRedactionDefaults`, `Pol_DisableQrScanner`), JPEG/WebP quality (`Pol_JpegQuality`), corporate branding (`CompanyName`, `CustomLogoPath`, `CustomSupportUrl`, `TrayClickAction`), and `Enforced` vs `SeedDefaults` vs **`EnforcedLockedUi` (Concise Kiosk)** governance mode. Policies reload live within 5 seconds — no restart or reboot required.

---

## Active Directory Group Policy (GPO Central Store)
Copy the template files to your SYSVOL Central Store:
- `AtlasScreenShot.admx` → `\\<domain>\SYSVOL\<domain>\Policies\PolicyDefinitions\`
- `pt-BR\AtlasScreenShot.adml` → `...\PolicyDefinitions\pt-BR\`
- `es-ES\AtlasScreenShot.adml` → `...\PolicyDefinitions\es-ES\`
- `en-US\AtlasScreenShot.adml` → `...\PolicyDefinitions\en-US\`
