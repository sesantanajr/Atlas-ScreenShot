<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Instalacao-e-Primeiros-Passos">🇧🇷 Português (Brasil)</a> · <a href="Instalacion-y-Primeros-Pasos">🇪🇸 Español</a>
</p>

> [Manual](Home) › **Getting started**

# Getting started

Atlas works on Windows 11 (recommended: 24H2 or later) and Windows 10 (1809 or later), 64-bit. Nothing else needs to be installed.

## Choose how to use it

| Option | Administrator | Updates | Best for |
| --- | --- | --- | --- |
| [Installer](#install) | Only to install | Silent | Most people, and companies |
| [Portable copy](#portable-copy) | No | Silent | People who cannot install programs |

## Install

1. On the [page of the latest version](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest), download the file that ends in `-x64.msi`.
2. Open it and choose **your language**: English, Portuguese or Spanish. The setup goes on in it, and so does Atlas.
3. Choose whether Atlas starts with Windows and whether it gets a desktop shortcut. Windows asks for an administrator once.

When it ends, Atlas is next to the clock, ready to use.

> [!NOTE]
> If Windows shows "Windows protected your PC", the installer does not have a recognized digital signature yet. [Check the download](#check-the-download) and, if it is right, choose **More info › Run anyway**.

### Check the download

Compare the result of this command with the line of the file in `SHA256SUMS.txt`, on the page of the version:

```powershell
Get-FileHash .\Atlas-ScreenShot-2.0.2-x64.msi
```

## Portable copy

1. Download the file that ends in `-portable-x64.zip`.
2. Extract it to a folder of yours, for example in Documents.
3. Open `AtlasScreenShot.exe`.

To get a Start menu shortcut and an entry in Settings › Apps, without an administrator, use **Organization › Install on this computer**.

## Already using Atlas 1.x?

It updates itself to version 2 and keeps preferences and shortcuts. Depending on the version, Windows may ask for an administrator one last time. See [what to expect from each version](Updates-and-Silent-Install#from-version-1x-to-2).

## First capture

Press `Print Screen`. The screen gets darker and the window under the pointer is highlighted:

- **click** to capture the highlighted window;
- **drag** to capture an area.

The markup tools show up next to the selection. `Enter` copies the picture, and you can paste it anywhere.

![Capture with markup](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/en-US/capture.png)

> [!TIP]
> If `Print Screen` opens the Windows Snipping Tool or does nothing, see [Print Screen does not open Atlas](Troubleshooting-and-FAQ#print-screen-does-not-open-atlas).

## Know the main window

Right-click the icon next to the clock and choose **Open this window**, or press `Ctrl+Shift+A`.

![Main window](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/en-US/home-dark.png)

| Page | What for |
| --- | --- |
| **Capture** | Start a capture in any mode and decide what happens next |
| **Recent** | Edit, copy, save, pin or drag the captures of this session |
| **Shortcuts** | Change the keys and test the keyboard |
| **Preferences** | Files, markup, appearance and starting with Windows |
| **Updates** | Installed version and how to update |
| **Organization** | Company policies and diagnostics |

The **language** and the light or dark theme change at once, in the lower left corner of the window.

Closing the window does not end Atlas: the shortcuts keep working. To end it, use **Exit Atlas** in the menu of the icon.

## Where the files are

| What | Where |
| --- | --- |
| Saved pictures | `Pictures\Atlas ScreenShot`, or the folder you choose |
| Preferences | `%APPDATA%\AtlasScreenShot\settings.json` |
| Error log | `%LOCALAPPDATA%\AtlasScreenShot\Logs\atlas.log` |

**Recent captures live in memory only** and are gone when Atlas ends, unless you save them. Only when you drag one of them to another program does Atlas make a PNG, in `%TEMP%\AtlasScreenShot`, and it deletes it the first time it opens after a day.

## Uninstall

In **Settings › Apps › Installed apps**, find Atlas ScreenShot and choose **Uninstall**. The `Print Screen` key goes back to Windows. Your pictures and preferences stay; to remove the preferences too, delete the folder `%APPDATA%\AtlasScreenShot`.

---

| Previous | Home | Next |
| :--- | :---: | ---: |
| [← Home](Home) | [Manual](Home) | [Capture the screen →](Capture-Modes-and-HUD) |
