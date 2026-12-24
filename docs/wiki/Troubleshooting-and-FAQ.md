<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Solucao-de-Problemas-e-FAQ">🇧🇷 Português (Brasil)</a> · <a href="Solucion-de-Problemas-y-FAQ">🇪🇸 Español</a>
</p>

> [Manual](Home) › **Troubleshooting and FAQ**

# Troubleshooting and FAQ

## Troubleshooting

### Print Screen does not open Atlas

1. Check that the Atlas icon is next to the clock. If it is not, open Atlas from the Start menu.
2. In **Shortcuts**, turn on **Capture with the Print Screen key**. If it is already on and the Snipping Tool opens, turn it off and on again: Atlas takes the key back.
3. Click **Test** and press the key.
   - If it shows `Win+Shift+S`, turn on **Also capture with Win + Shift + S**.
   - If it shows another key, use that one as the main shortcut.
   - If it shows nothing, the laptop itself handles the key. Use `Ctrl+Shift+S` or choose **Laptop without Print** in **Keyboard profile**.

OneDrive and other capture programs also want this key. Turn off the option to save screenshots in them.

### The shortcut does not work in a certain window

Windows does not give keys to common programs while the active window runs as an administrator, nor on the permission (UAC) or lock screens. Click another window or the Atlas icon and try again.

### No text is found

- Select only the text, with a small margin, and zoom the page in if the letters are very small.
- The recognition uses the languages of Windows. In **Settings › Time & language › Language & region**, add the language of the text.

### I cannot find the pictures

By default, captures are copied, not saved. Use `Ctrl+S` in the capture, or turn on **Preferences › Files › Save automatically**. **Recent › Open folder** shows where they are.

### An option is locked or I cannot exit

Your company set that rule. The **Organization** page shows which ones. Talk to your IT support.

### The update does not work

Open **Updates** and click **Check now** or **Update now**: the reason is there.

- **Could not check right now:** there is no internet, or the access to GitHub is blocked.
- **Windows asks for an administrator:** the task that updates Atlas is not available, or whoever installed it turned the updates off. Accept, or install the newest MSI over it.
- **"Version… is ready":** the new portable copy is already in place, and opens when you close the windows of Atlas. Click **Restart Atlas** so as not to wait.
- **"Version… is already installed":** another program was reading Atlas during the installation. It comes into use when you **restart** Windows. Until then, the previous one keeps working.
- **"Updates managed by your organization":** your company decides when Atlas changes version.
- **Stopped at "Installing version…" for a minute or two:** it happens only once, when leaving 2.0.0, on computers with many programs open. Atlas comes back by itself.
- **Still on 1.x?** See [From version 1.x to 2](Updates-and-Silent-Install#from-version-1x-to-2).

### My preferences went back to the defaults

It is a defect of version 1. Up to 1.2.6, it happened each time the program opened, also while a new version replaced it. In 1.2.7, once, when it replaced an older one. Version 2 keeps what you choose. If 1.2.7 kept a copy of the old preferences, try to get them back:

1. Exit Atlas from its icon beside the clock.
2. Open the folder `%APPDATA%\AtlasScreenShot`.
3. Delete `settings.json` and rename `settings.unreadable.json` to `settings.json`.
4. Open Atlas. If the options are still the defaults, the copy was made after the old version erased them.

### The window says that my preferences could not be read yet

The file is there, but another program has it, such as a backup, or it is in a network that has not answered yet. Atlas tries again by itself and nothing is lost: what you change meanwhile is kept. If the notice does not go away, see whether the folder `%APPDATA%\AtlasScreenShot` opens in File Explorer.

### The window is blank, flickers or has odd colors

It may be the video driver. To draw with software, run this, exit Atlas and open it again:

```powershell
setx ATLAS_GRAPHICS software
```

To go back to normal:

```powershell
[Environment]::SetEnvironmentVariable("ATLAS_GRAPHICS", $null, "User")
```

### Colors look washed out on an HDR monitor

It is a known limit: the capture uses standard colors. Turn HDR off in **Settings › System › Display** when the color matters.

### The antivirus blocked Atlas

New programs that read the screen and the keyboard often cause that alert. [Check that the file is the official one](Getting-Started-and-Installation#check-the-download), mark it as allowed and send a sample to the maker of the antivirus as a false positive.

### Go back to the defaults

**Preferences › System › Restore everything**.

## Ask for help

In **Organization**, click **Copy report** and paste the result in a [new issue](https://github.com/sesantanajr/Atlas-ScreenShot/issues/new/choose). The report has versions, options and policies; it has no pictures, no captured text and not your name. The file `%LOCALAPPDATA%\AtlasScreenShot\Logs\atlas.log` keeps the errors.

Security problems should not be reported in public: follow the [security policy](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/SECURITY.md).

## Frequently asked questions

### How do I change the language?

Click the name of the language, in the lower left corner of the Atlas window. It changes at once. If it has a padlock, your company chose it.

### Does Atlas send my captures anywhere?

No. Captures, text and codes are processed on your computer. The only thing it does on the internet is look for a new version, and you can turn that off.

### Are the recent captures stored on the disk?

No. They live in memory and are gone when Atlas ends, unless you save them. They go through the disk for a moment in two cases: while Atlas updates itself, in a file deleted right after, and when you drag a capture that you did not save to another program, as a PNG in `%TEMP%\AtlasScreenShot`, deleted the first time Atlas opens after a day. Where the company blocks saving to disk, neither of them happens.

### What is that second Atlas process?

It is the companion that reopens Atlas when the company asks for protection, or when you turn on **Reopen if it is ended**. Without that there is only one process.

### Why is version 2 so much smaller?

Version 1 carried the whole .NET with it. Version 2 was rewritten in Rust and uses what Windows already has. The installer went from 62 MB to about 2 MB.

### Can I go back to version 1?

Yes. Uninstall version 2 and install the MSI of 1.2.7. If the removal ends with the code `3010`, restart Windows before installing. The preferences stay. Turn off the automatic updates, or it will go back to 2.

### Does it work on Windows ARM or 32-bit?

On Windows 11 on ARM, yes: the program is 64-bit (x64) and runs through the emulation of Windows itself. Each version is installed and tested this way before it is published. On 32-bit, no.

### Does it work over Remote Desktop and VDI?

Yes. Without a video card, Atlas switches to drawing with software by itself.

---

| Previous | Home | Next |
| :--- | :---: | ---: |
| [← Policy reference](Policy-Reference) | [Manual](Home) | |
