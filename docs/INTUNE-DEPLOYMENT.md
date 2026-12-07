# Microsoft Intune Deployment Guide — Atlas ScreenShot

Atlas ScreenShot was built from day one for zero-touch enterprise deployment via **Microsoft Intune** (both **Line-of-Business MSI** and **Windows App Win32**) and centralized management via **Intune Import ADMX**.

---

## Option A — Intune Line-of-Business (LOB) MSI App (Fastest)
1. Download `Atlas-ScreenShot-<version>-x64.msi` from [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest).
2. In **Microsoft Intune admin center**, go to **Apps > Windows > Add > Line-of-business app**.
3. Upload `Atlas-ScreenShot-1.2.2-x64.msi`.
4. Set **Command-line arguments** (optional corporate defaults, including branding & anti-termination persistence):
   ```text
   /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=en-US THEME=Dark ACCENT=4F6BF6 CAPTUREMODE=Region WORKFLOW=Annotate COMPANYNAME="Contoso Enterprise" SUPPORTLABEL="IT Support" SUPPORTURL="https://support.contoso.com" DELAYSECONDS=0 ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall PREVENTEXIT=1 ENABLEWATCHDOG=1
   ```
5. Assign to your target device or user groups (**Required** or **Available**).

---

## Option D — Intune Proactive Remediations (Fleet Health & Silent Auto-Update)
1. In **Microsoft Intune admin center**, go to **Devices > Scripts and remediations > Remediations > Create**.
2. Upload [`packaging/intune/Detect-AtlasScreenShotHealth.ps1`](../packaging/intune/Detect-AtlasScreenShotHealth.ps1) as the **Detection script** (queries `AtlasScreenShot.exe --status` JSON and validates minimum version).
3. Upload [`packaging/intune/Remediate-AtlasScreenShot.ps1`](../packaging/intune/Remediate-AtlasScreenShot.ps1) as the **Remediation script** (triggers `AtlasScreenShot.exe --update --silent` with SHA-256 verification).
4. Run in **64-bit PowerShell** under **System** context.

---

## Option E — OS-Level Anti-Termination Guardian Scheduled Task (Optional Hardening)
For environments where you want OS-level persistence in addition to the ADMX policies `PreventUserExit`, `EnableWatchdogGuardian`, and `ProtectProcessDacl`:
1. In **Microsoft Intune admin center**, go to **Devices > Scripts and remediations > Platform scripts > Add > Windows 10 and later**.
2. Upload [`packaging/intune/Register-AtlasGuardianScheduledTask.ps1`](../packaging/intune/Register-AtlasGuardianScheduledTask.ps1) running in **64-bit PowerShell** as **System**.
3. This registers `\AtlasScreenShot\AtlasScreenShot-Guardian` with interactive user logon trigger and `RestartOnFailure` (`RestartCount=999`, every 1 minute). Standard users cannot disable it from Task Manager Startup.

---

## Option B — Intune Win32 App (`.intunewin`) with Custom Wrapper
Use the scripts in `packaging/intune/` when you prefer Win32 app delivery (recommended alongside Autopilot):
1. Place `Atlas-ScreenShot-1.2.2-x64.msi`, `Install-AtlasScreenShot.ps1`, and `Uninstall-AtlasScreenShot.ps1` in a folder and package with `IntuneWinAppUtil.exe` (or [J365 IntunePSApp](https://github.com/sesantanajr/J365-IntunePSApp)).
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
5. Expand **Atlas ScreenShot (Jornada 365)** and configure the available ADMX policies: hybrid PrintScreen & notebook shortcuts, corporate branding (`CompanyName`, `CustomLogoPath`, `CustomSupportUrl`), post-capture workflow (`Annotate` / `QuickCopy` / `QuickSaveAndCopy` / `OpenStudio`), default Studio backdrop, file naming pattern (`{company}`), save folder (`%OneDriveCommercial%\Pictures\Screenshots`), and `Enforced` vs `SeedDefaults` governance mode. Policies are checked every 5 seconds. Some Windows shortcut conflicts may require additional action. See [enterprise validation checklist](ENTERPRISE-HARDENING.md).

---

## Active Directory Group Policy (GPO Central Store)
Copy the template files to your SYSVOL Central Store:
- `AtlasScreenShot.admx` → `\\<domain>\SYSVOL\<domain>\Policies\PolicyDefinitions\`
- `pt-BR\AtlasScreenShot.adml` → `...\PolicyDefinitions\pt-BR\`
- `es-ES\AtlasScreenShot.adml` → `...\PolicyDefinitions\es-ES\`
- `en-US\AtlasScreenShot.adml` → `...\PolicyDefinitions\en-US\`
