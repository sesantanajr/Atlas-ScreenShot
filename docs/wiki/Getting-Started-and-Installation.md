<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Instalacao-e-Primeiros-Passos">🇧🇷 Português (Brasil)</a> · <a href="Instalacion-y-Primeros-Pasos">🇪🇸 Español</a>
</p>

> [Wiki Home](Home) › **Getting started and installation**

# Getting started and installation

Install Atlas ScreenShot, take your first capture and find out where it keeps its files.

## Requirements

| | |
| --- | --- |
| Windows | Windows 10 version 1809 or later, or Windows 11. 64-bit (x64) only |
| Runtime | Nothing to install. .NET 8 is bundled |
| Internet | Optional. Used only to check GitHub for updates |
| OCR | Uses the Windows OCR engine. At least one Windows OCR language must be installed ([how to check](Troubleshooting-and-FAQ#ocr-finds-no-text)) |
| Rights | Portable: a standard user is enough. MSI: administrator (UAC prompt) |

## Choose an install type

| | MSI (recommended) | Portable ZIP | Per-user install |
| --- | --- | --- | --- |
| Where | `C:\Program Files\Atlas ScreenShot`, for all users | Any folder you choose | `%LOCALAPPDATA%\Programs\Atlas ScreenShot`, for you only |
| Admin rights | Yes | No | No |
| File | `Atlas-ScreenShot-1.2.7-x64.msi` | `Atlas-ScreenShot-1.2.7-portable-x64.zip` | Made from the portable ZIP with `--install` |
| Updates | Silent, no UAC prompt (from 1.2.7) | In place, silent | In place, silent |
| ADMX templates | Installed in `Policies\` | Separate [ADMX ZIP](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-admx-policies.zip) | Separate ADMX ZIP |
| Remove with | Settings › Apps, or `msiexec /x` | Delete the folder | Settings › Apps, or `--uninstall` |

Not sure? Use the MSI on your own PC. Use the portable ZIP when you cannot install software.

## Install with the MSI

<p>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-x64.msi"><img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-msi-en.svg" alt="Download Atlas ScreenShot 1.2.7 MSI" width="290"></a>
</p>

1. Download `Atlas-ScreenShot-1.2.7-x64.msi` (about 65 MB) from the [releases page](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest).
2. Double-click it and approve the UAC prompt.
3. In the wizard, accept the license and choose the features. **The MSI wizard is in Portuguese**, whatever your Windows language. The app itself is not.

   | Feature (as shown) | Meaning | Default |
   | --- | --- | --- |
   | Atlas ScreenShot | The app and the ADMX templates. Required | On |
   | Iniciar automaticamente com o Windows | Starts the app hidden in the tray when you sign in | On |
   | Atalho na Área de Trabalho | Desktop shortcut | On |

4. Finish the wizard. Leave **Abrir e executar o Atlas ScreenShot agora** checked to open the app.

To install with no wizard at all, see [Updates and silent install](Updates-and-Silent-Install#silent-install).

> [!TIP]
> **Upgrading, for example `1.2.6` → `1.2.7`?** Run the new MSI over the old one, or use `msiexec /i Atlas-ScreenShot-1.2.7-x64.msi /passive`. Your settings stay. If the old version updates itself to 1.2.7, that last step may still show the UAC prompt and an installer window. See [Updates and silent install](Updates-and-Silent-Install#the-first-jump-to-127).

### Check the download (optional)

Each release has a `SHA256SUMS.txt`. Compare the hash of your file with the matching line:

```powershell
Get-FileHash .\Atlas-ScreenShot-1.2.7-x64.msi -Algorithm SHA256
```

You can also check the GitHub build provenance with `gh attestation verify <file> -R sesantanajr/Atlas-ScreenShot`.

## Portable ZIP

1. Download `Atlas-ScreenShot-1.2.7-portable-x64.zip` and extract it anywhere.
2. Run `AtlasScreenShot.exe`. No admin rights are needed. Keep `AtlasGuardian.exe` next to it: only the [protection profiles](Enterprise-Intune-and-ADMX-Policies#protection-profiles) use it.
3. Optional: install it for your user only.

   ```powershell
   AtlasScreenShot.exe --install            # small setup window
   AtlasScreenShot.exe --install --silent   # no window
   ```

   This copies both programs to `%LOCALAPPDATA%\Programs\Atlas ScreenShot`, adds a Start menu shortcut and an entry in Settings › Apps, and turns on start with Windows, PrintScreen replacement and automatic updates (unless a policy locks them). The setup window also offers a desktop shortcut. The silent form shows no window and adds no desktop shortcut. To undo it, see [Updates and silent install](Updates-and-Silent-Install#per-user-install-and-uninstall).

## First run

Atlas ScreenShot lives in the **system tray**. Closing the window does not quit it.

| Tray action | Result |
| --- | --- |
| Single click on the icon | Starts a capture. In Settings › Identity, Tray & HUD you can change this to open the Hub, run OCR or repeat the last area |
| Double-click | Opens the main window (the Hub) |
| Right-click | Menu: every capture mode, repeat last area, delayed capture (2, 3, 5 or 10 s), screen OCR, color picker, open, settings, check for updates, exit |
| `PrintScreen` | Freezes the screen and starts the [capture HUD](Capture-Modes-and-HUD) |

The main window has five tabs: **Capture**, **Settings**, **Shortcuts**, **System** and **About**.

By default the tray icon is kept out of the Windows hidden-icons flyout. You can turn this off in Settings › Identity, Tray & HUD.

> [!NOTE]
> To own the `PrintScreen` key, Atlas turns off the Windows setting that opens the Windows screen capture tool with that key. It restores your previous value when you turn "Replace default Windows PrintScreen key" off.

## Where Atlas keeps its files

| What | Where |
| --- | --- |
| Your settings | `%APPDATA%\AtlasScreenShot\settings.json`. Set the `ATLAS_SCREENSHOT_DATA` environment variable to use another folder |
| Error log | `%APPDATA%\AtlasScreenShot\error.log` |
| Saved captures | `%USERPROFILE%\Pictures\Atlas ScreenShot` by default, when saving is on |
| Guardian log | `%LOCALAPPDATA%\AtlasScreenShot\Logs\resilience.log` |
| Update downloads (portable and per-user) | `%LOCALAPPDATA%\AtlasScreenShot\Updates` |
| Machine defaults (MSI) | `HKLM\Software\AtlasScreenShot\Defaults` |
| Policies | `HKLM` or `HKCU`, under `Software\Policies\AtlasScreenShot` |

## Uninstall

- **MSI:** Settings › Apps › Atlas ScreenShot › Uninstall, or `msiexec /x`. Your `settings.json` stays on disk.
- **Portable:** choose **Exit** in the tray menu, then delete the folder.
- **Per-user install:** Settings › Apps, or `AtlasScreenShot.exe --uninstall`.

---

| Previous | Home | Next |
| :--- | :---: | ---: |
| — | [Wiki Home](Home) | [Capture modes and HUD →](Capture-Modes-and-HUD) |
