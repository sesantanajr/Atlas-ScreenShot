<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Solucao-de-Problemas-e-FAQ">🇧🇷 Português (Brasil)</a> · <a href="Atajos-Actualizaciones-e-Intune-ADMX">🇪🇸 Español</a>
</p>

# Troubleshooting & FAQ

---

## Frequently Asked Questions

### Why is the `v1.2.1` MSI ~62 MB instead of ~1 MB?
Starting with `v1.2.1`, Atlas ScreenShot bundles a **100% self-contained `.NET 8.0 x64` desktop runtime**, the native **`SkiaSharp`** imaging engine (real Gaussian blur, Studio backdrop rendering, and WebP encoding), and **`ZXing.Net`** (offline QR/barcode decoding). This guarantees zero external dependencies, faster startup, zero `powershell.exe` calls for OCR, and consistent stability across every Windows 10 and Windows 11 build.

### Does Atlas ScreenShot send any data or screenshots to the cloud?
**No.** There is zero telemetry, zero analytics, and zero cloud uploading. OCR (`Windows.Media.Ocr`) and QR scanning (`ZXing.Net`) run 100% offline in memory. Network calls only occur if automatic GitHub update checks are enabled.

### How do I upgrade smoothly from `v1.2.0` to `v1.2.1`?
Download `Atlas-ScreenShot-1.2.1-x64.msi` from [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest) and run it directly (or run `msiexec /i Atlas-ScreenShot-1.2.1-x64.msi /passive`). Starting with `v1.2.1`, in-app MSI updates cleanly prompt for UAC and coordinate a Watchdog maintenance window automatically.

---

## Common Issues & Solutions

### 1. Pressing `PrintScreen` still opens Windows Snipping Tool or OneDrive
- Open **Atlas ScreenShot -> Hotkeys** and verify **Replace default Windows PrintScreen key** is turned **ON**.
- In **Windows Settings -> Accessibility -> Keyboard**, make sure *"Use the Print screen key to open screen capture"* is **OFF**.
- If **OneDrive** intercepts `PrintScreen`, open OneDrive Settings -> **Sync and backup** and disable *"Save screenshots I capture to OneDrive"*.

### 2. OCR says "No readable text detected"
Atlas ScreenShot uses the built-in Windows 10/11 OCR engine (`Windows.Media.Ocr`), which requires at least one Windows Language OCR pack installed (usually installed automatically with your Windows display language). You can check installed packs via PowerShell:
```powershell
Get-WindowsCapability -Online | Where-Object { $_.Name -like 'Language.OCR*' }
```

### 3. Multi-monitor capture alignment on mixed-DPI displays
Ensure you are running **`v1.2.1` or newer**. Atlas ScreenShot pins the capture overlay 1:1 to physical virtual desktop coordinates via Per-Monitor V2 DPI and clamps all floating bars strictly inside the active monitor under your cursor.

### 4. Where are settings and error logs stored?
- **User configuration:** `%APPDATA%\AtlasScreenShot\settings.json`
- **Diagnostic error log (if any unhandled UI exception occurs):** `%APPDATA%\AtlasScreenShot\error.log`
- **Live JSON health report:** run `AtlasScreenShot.exe --status` or click **Updates -> Export JSON Diagnostics**.

### 5. Clean Reset to Defaults
Close Atlas ScreenShot, delete `%APPDATA%\AtlasScreenShot\settings.json`, and reopen the app to regenerate clean defaults (or re-seed from MSI/ADMX defaults if managed).
