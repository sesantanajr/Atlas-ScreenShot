<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Instalacao-e-Primeiros-Passos">🇧🇷 Português (Brasil)</a> · <a href="Instalacion-y-Primeros-Pasos">🇪🇸 Español</a>
</p>

# Getting Started & Installation

Atlas ScreenShot `v1.2.1` ships as a **100% self-contained Windows x64 application** (`.NET 8.0` desktop runtime + `SkiaSharp` + `ZXing.Net` + native WinRT OCR bundled inside). You do **not** need to install any external runtime or PowerShell modules.

---

## System Requirements

| Requirement | Supported |
| --- | --- |
| Operating System | Windows 10 (1809+) or Windows 11 (64-bit / x64) |
| External Runtime | **None required** (self-contained `.NET 8.0` bundled) |
| Internet Access | Optional (only used when checking GitHub Releases for updates) |
| Offline OCR | Uses built-in Windows 10/11 OCR language packs (`Windows.Media.Ocr`) |

---

## Option 1 — Interactive MSI Installer (Recommended)

1. Download **`Atlas-ScreenShot-1.2.1-x64.msi`** (~62 MB) from [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest).
2. Double-click the `.msi` file to open the guided setup wizard.
3. Choose optional features during installation:
   - **Atlas ScreenShot + ADMX Templates** *(required)*
   - **Start automatically with Windows** *(starts quietly in the system tray at sign-in)*
   - **Desktop Shortcut** *(optional)*
4. Watch the live progress bar complete, keep **`[x] Open and run Atlas ScreenShot now`** checked, and click **Finish**.

![Setup Wizard Completion](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/installer-wizard.png)

> **Upgrading from an older version (e.g., `1.2.0` -> `1.2.1`)?** Just run the new `.msi` installer directly (or `msiexec /i Atlas-ScreenShot-1.2.1-x64.msi /passive`). It cleanly replaces the old installation while preserving your settings.

---

## Option 2 — Portable Single-File Edition

1. Download **`Atlas-ScreenShot-1.2.1-portable-x64.zip`** from [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest).
2. Extract `AtlasScreenShot.exe` anywhere and run it directly — no admin rights needed.
3. Want to install it cleanly into `%LOCALAPPDATA%\Programs\Atlas ScreenShot` with Start Menu shortcuts? Run:
   ```powershell
   # Graphical setup wizard
   AtlasScreenShot.exe --install

   # Silent per-user install
   AtlasScreenShot.exe --install --silent
   ```

---

## System Tray Behavior & Your First Capture

Once running, Atlas ScreenShot stays ready in the Windows **System Tray**:
- **Single left-click** on the tray icon -> starts a capture immediately using your default mode (`Rectangular Area`).
- **Double-click** on the tray icon -> opens the **Atlas ScreenShot Dashboard** (a built-in 220 ms debounce ensures double-clicking never triggers a capture by accident).
- **Right-click** on the tray icon -> opens the quick menu with all 6 capture modes, delay timer (`2s`, `3s`, `5s`, `10s`), Color Picker, Settings, and Updates.
- **Press `PrintScreen`** anywhere in Windows -> freezes the screen and launches the Mica-Glass Capture HUD right away!

### Next Step
Continue to **[Capture Modes & Mica-Glass HUD](Capture-Modes-and-HUD)**.
