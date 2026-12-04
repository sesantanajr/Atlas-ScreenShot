<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Solucao-de-Problemas-e-FAQ">🇧🇷 Português (Brasil)</a> · <a href="Solucion-de-Problemas-y-FAQ">🇪🇸 Español</a>
</p>

> [Wiki Home](Home) › **Chapter 6: Troubleshooting & FAQ**

# 6. Troubleshooting & FAQ

---

## Frequently Asked Questions

### Why is the `v1.2.1` MSI ~62 MB instead of ~1 MB?
Starting in `v1.2.1`, Atlas ScreenShot ships as a **100% self-contained `.NET 8.0 x64`** suite bundling **`SkiaSharp`** (true Gaussian blur, Studio gradient rendering, and WebP encoding) and **`ZXing.Net`** (offline QR/barcode decoding). This eliminates OS runtime dependencies, removes all `powershell.exe` OCR calls, and guarantees consistent stability across Windows 10 and Windows 11.

### Does Atlas ScreenShot upload any screenshots or telemetry?
**No.** Zero telemetry, zero analytics, and zero cloud uploading. OCR (`Windows.Media.Ocr`) and QR scanning (`ZXing.Net`) run strictly offline in local memory. Network access is used exclusively when checking GitHub Releases for updates.

### How do I upgrade smoothly to `v1.2.2`?
Download **`Atlas-ScreenShot-1.2.2-x64.msi`** from [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest) and run it directly (or run `msiexec /i Atlas-ScreenShot-1.2.2-x64.msi /passive`). `v1.2.2` brings the hybrid `PrintScreen` engine, live ADMX reload, 36 enterprise branding policies, and the Minimalist Command Hub.

---

## Common Issues & Quick Fixes

### 1. `PrintScreen`, `Fn+Print`, or `Ctrl+Fn+Print` did not respond after setting ADMX policies
In **`v1.2.2`**, the global hotkey engine was rebuilt as a **dual-layer hybrid (`Win32 RegisterHotKey` + `WH_KEYBOARD_LL`)**:
- **Works over elevated Administrator windows (`gpedit.msc`, `regedit`, Task Manager, Admin PowerShell):** native Win32 `RegisterHotKey` bypasses Windows UIPI hook blocks.
- **Compact laptops (`Fn+Print` / `Ctrl+Fn+Print`):** handles `WM_KEYUP` / `WM_SYSKEYUP`-only hardware, `VK_PRINT` (`0x2A`), `SysRq` (`0x54`) scan codes, and optional `Shift+PrintScreen` fallbacks.
- **Live ADMX reload:** changes pushed via `gpupdate /force` or Intune MDM are detected and reloaded automatically within **5 seconds** — zero restart required.
- **Quick check:** open the **Shortcuts** tab and verify the green **`Win32 HotKey + Hook`** badge, or run `AtlasScreenShot.exe --status` to inspect `hotkeyEngine` and `osHotkeysRegistered`. If **OneDrive** still intercepts `PrintScreen`, disable *"Save screenshots I capture to OneDrive"* in OneDrive settings.

### 2. OCR returns "No readable text detected"
Atlas ScreenShot uses Windows 10/11's built-in `Windows.Media.Ocr`, which requires at least one Windows Language OCR capability installed. Check installed packs in PowerShell:
```powershell
Get-WindowsCapability -Online | Where-Object { $_.Name -like 'Language.OCR*' }
```

### 3. Multi-monitor mixed-DPI alignment
Ensure you are running **`v1.2.1` or newer**. Per-Monitor V2 DPI pins the overlay 1:1 to physical virtual desktop coordinates and clamps every floating dock inside the active display.

### 4. Configuration files, logs & JSON diagnostics
> [!NOTE]
> - **User settings:** `%APPDATA%\AtlasScreenShot\settings.json`
> - **UI exception log:** `%APPDATA%\AtlasScreenShot\error.log`
> - **Structured health JSON:** run `AtlasScreenShot.exe --status` or click **Updates › Export JSON Diagnostics**.

### 5. Clean Reset to Factory Defaults
Exit Atlas ScreenShot, delete `%APPDATA%\AtlasScreenShot\settings.json`, and reopen the app to regenerate fresh defaults.

---

| Previous | Home | Next |
| :--- | :---: | ---: |
| [← 5. Enterprise Intune & ADMX](Enterprise-Intune-and-ADMX-Policies) | [Wiki Home](Home) | — |
