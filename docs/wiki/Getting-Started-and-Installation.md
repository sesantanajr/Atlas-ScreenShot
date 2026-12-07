<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Instalacao-e-Primeiros-Passos">🇧🇷 Português (Brasil)</a> · <a href="Instalacion-y-Primeros-Pasos">🇪🇸 Español</a>
</p>

> [Wiki Home](Home) › **Chapter 1: Getting Started & Installation**

# 1. Getting Started & Installation

Atlas ScreenShot **`v1.2.3`** ships as a **100% self-contained Windows x64 application** — bundling `.NET 8.0`, `AtlasGuardian.exe` (resilience host), `SkiaSharp`, `ZXing.Net`, and in-process WinRT OCR. No external runtime downloads, no `powershell.exe` calls, and no cloud accounts are required.

---

## System Requirements

| Requirement | Supported |
| --- | --- |
| Operating System | Windows 10 (1809+) or Windows 11 (64-bit / x64) |
| External Runtime | **None** (self-contained `.NET 8.0 x64` bundled inside) |
| Internet Access | Optional (only used when checking GitHub Releases for updates) |
| Offline OCR | Built-in Windows 10/11 OCR (`Windows.Media.Ocr`) |

---

## Option 1 — Interactive MSI Installer (Recommended)

<p>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-x64.msi"><img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-msi-en.svg" alt="Download MSI 1.2.3" width="290"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-admx-policies.zip"><img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-admx-en.svg" alt="Download ADMX 1.2.3" width="284"></a>
</p>

1. Download **`Atlas-ScreenShot-1.2.3-x64.msi`** (~64 MB) from [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest).
2. Double-click the `.msi` to launch the guided setup wizard.
3. Choose your optional features:
   - **Atlas ScreenShot + ADMX Templates** *(core)*
   - **Start automatically with Windows** *(launches quietly in the system tray at logon)*
   - **Desktop Shortcut** *(optional)*
4. Watch the live progress bar complete, keep **`[x] Open and run Atlas ScreenShot now`** enabled, and click **Finish**.

![Setup Wizard Completion](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/installer-wizard.png)

> [!TIP]
> **Upgrading from an older release (e.g., `1.2.2` → `1.2.3`)?** Run the new `.msi` directly (or `msiexec /i Atlas-ScreenShot-1.2.3-x64.msi /passive`). It upgrades cleanly in-place while keeping your hotkeys, theme, and save folder intact.

---

## Option 2 — Portable Self-Contained Edition

1. Download **`Atlas-ScreenShot-1.2.3-portable-x64.zip`** from [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest).
2. Extract `AtlasScreenShot.exe` (and `AtlasGuardian.exe`) anywhere and run directly — zero admin privileges required.
3. Optional per-user self-installation into `%LOCALAPPDATA%\Programs\Atlas ScreenShot`:
   ```powershell
   # Graphical wizard
   AtlasScreenShot.exe --install

   # Silent per-user install
   AtlasScreenShot.exe --install --silent
   ```

---

## System Tray & First Capture

Once running, Atlas ScreenShot stays **permanently visible on the Windows System Tray** (automatically promoting `IsPromoted = 1` on Windows 11 so it never vanishes into *Hidden Icons*):
- **Single left-click** on the tray icon → configurable action (*Start Capture*, *Open Hub*, *Direct OCR*, or *Repeat Last Region*).
- **Double-click** on the tray icon → opens the **Atlas ScreenShot Dashboard** cleanly (220 ms debounce prevents double-clicks from accidentally starting a capture).
- **Right-click** → quick menu for all 6 capture modes, delay presets (`2s`, `3s`, `5s`, `10s`), Color Picker, Settings, and Updates.
- **Press `PrintScreen`** anywhere in Windows → freezes the screen at 1:1 resolution and opens the Mica-Glass Command Dock.

> [!NOTE]
> Closing the Dashboard window minimizes Atlas ScreenShot to the system tray by default so `PrintScreen` remains active instantaneously whenever you need it.

---

| Previous | Home | Next |
| :--- | :---: | ---: |
| — | [Wiki Home](Home) | [2. Capture Modes & HUD →](Capture-Modes-and-HUD) |
