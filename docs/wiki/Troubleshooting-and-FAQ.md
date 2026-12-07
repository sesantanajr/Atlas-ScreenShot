<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Solucao-de-Problemas-e-FAQ">🇧🇷 Português (Brasil)</a> · <a href="Solucion-de-Problemas-y-FAQ">🇪🇸 Español</a>
</p>

> [Wiki Home](Home) › **Chapter 6: Troubleshooting & FAQ**

# 6. Troubleshooting & FAQ

---

## Frequently Asked Questions

### Why is the `v1.2.3` MSI ~64 MB instead of ~1 MB?
Atlas ScreenShot `v1.2.3` ships as a **100% self-contained `.NET 8.0 x64`** suite bundling the detached **`AtlasGuardian.exe`** resilience host, **`SkiaSharp`** (true Gaussian blur, Studio gradient rendering, 1:1 High-DPI physical pixel export, and WebP encoding), **`ZXing.Net`** (offline QR/barcode decoding), and all **50 trilingual ADMX/ADML templates**. This eliminates OS runtime dependencies, removes all `powershell.exe` OCR calls, and guarantees rock-solid enterprise stability across Windows 10 and Windows 11.

### Does Atlas ScreenShot upload any screenshots or telemetry?
**No.** Zero telemetry, zero analytics, and zero cloud uploading. OCR (`Windows.Media.Ocr`) and QR scanning (`ZXing.Net`) run strictly offline in local memory. Network access is used exclusively over **strict HTTPS** when checking GitHub Releases for updates.

### How do I upgrade smoothly to `v1.2.3` and download the 50 ADMX templates?
Download **[`Atlas-ScreenShot-1.2.3-x64.msi`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-x64.msi)** and **[`Atlas-ScreenShot-1.2.3-admx-policies.zip`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-admx-policies.zip)** from [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest) and run the MSI directly (or `msiexec /i Atlas-ScreenShot-1.2.3-x64.msi /passive`).

---

## Common Issues & Quick Fixes

### 1. On modern Windows 11 laptops (Dell, Lenovo, HP, ASUS), `Fn+Print` opens Snipping Tool or does not trigger Atlas
Many modern laptop firmwares synthesize **`Win+Shift+S`** (`VK_LWIN + VK_SHIFT + 0x53`) instead of `VK_SNAPSHOT` when `Fn+Print` is pressed:
- **1-Click Fix (`v1.2.3`):** open the **Shortcuts** tab and click the **`Fn + PrintScreen`** preset (or enable ADMX policy **`InterceptWinShiftS = 1`** / MSI property `INTERCEPTWINSHIFTS=1`). Use the **Live Key Tester** in Shortcuts to inspect the exact virtual-key chord emitted by your laptop.
- **Dedicated STA Hook & Elevated Windows:** `WH_KEYBOARD_LL` runs on a dedicated background STA message pump (immune to Windows `LowLevelHooksTimeout` eviction) paired with `Win32 RegisterHotKey` so `PrintScreen` works even over `gpedit.msc`, `regedit`, and Task Manager. If **OneDrive** still intercepts `PrintScreen`, disable *"Save screenshots I capture to OneDrive"*.

### 2. How do I prevent Task Manager termination and keep the tray icon out of hidden overflow?
- **Task Manager Self-Healing (`AtlasGuardian.exe`):** deploy ADMX policy **`Pol_ProtectionProfile = 2` (`StrictEnterprise`)** (or MSI `PROTECTIONPROFILE=2`). Detached `AtlasGuardian.exe` runs via `CREATE_BREAKAWAY_FROM_JOB` (surviving Windows 11 *"End process tree"*), detects forced termination on kernel process handles within `~150 ms`, immediately relaunches the app, and is backed by the automatic MSI Scheduled Task `\AtlasScreenShot\AtlasScreenShot-Guardian`.
- **Permanent System Tray Visibility:** enabled by default via **`AlwaysShowTrayIcon = 1`** (promotes Windows 11 `IsPromoted = 1` and automatically restores the tray icon after `explorer.exe` restarts).

### 3. OCR returns "No readable text detected"
Atlas ScreenShot uses Windows 10/11's built-in `Windows.Media.Ocr`, which requires at least one Windows Language OCR capability installed. Check installed packs in PowerShell:
```powershell
Get-WindowsCapability -Online | Where-Object { $_.Name -like 'Language.OCR*' }
```

### 4. High-DPI (125%, 150%, 200%) & multi-monitor mixed-DPI precision
**`v1.2.3`** adds true 1:1 logical-to-physical pixel scaling inside `AnnotationCanvas` alongside Per-Monitor V2 DPI — ensuring blurs, spotlights, arrows, and crops align pixel-perfectly on 4K displays and scaled Windows laptops.

### 5. Configuration files, logs & JSON diagnostics
> [!NOTE]
> - **User settings:** `%APPDATA%\AtlasScreenShot\settings.json`
> - **UI exception log:** `%APPDATA%\AtlasScreenShot\error.log`
> - **Structured health JSON:** run `AtlasScreenShot.exe --status` or click **System › Export JSON Diagnostics**.

### 6. Clean Reset to Factory Defaults
Exit Atlas ScreenShot, delete `%APPDATA%\AtlasScreenShot\settings.json`, and reopen the app to regenerate fresh defaults.

---

| Previous | Home | Next |
| :--- | :---: | ---: |
| [← 5. Enterprise Intune & ADMX](Enterprise-Intune-and-ADMX-Policies) | [Wiki Home](Home) | — |
