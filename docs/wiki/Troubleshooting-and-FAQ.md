<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Solucao-de-Problemas-e-FAQ">🇧🇷 Português (Brasil)</a> · <a href="Solucion-de-Problemas-y-FAQ">🇪🇸 Español</a>
</p>

> [Wiki Home](Home) › **Troubleshooting and FAQ**

# Troubleshooting and FAQ

Find your symptom, then follow the fix.

| Symptom | Go to |
| --- | --- |
| `Fn+Print` opens the snipping tool or does nothing | [Fn+Print](#fnprint-opens-the-snipping-tool-or-does-nothing) |
| `PrintScreen` still does something else | [PrintScreen](#printscreen-still-does-something-else) |
| A shortcut does nothing in some windows | [Shortcuts in some windows](#a-shortcut-does-nothing-in-some-windows) |
| OCR shows "No readable text" | [OCR](#ocr-finds-no-text) |
| The tray icon is missing | [Tray icon](#the-tray-icon-is-missing) |
| Nothing is saved to disk | [Saving](#captures-are-not-saved) |
| Settings are locked or the app cannot be closed | [Managed PCs](#settings-are-locked-or-the-app-cannot-be-closed) |
| An update does not install | [Updates](#an-update-does-not-install) |
| Windows warns before running the installer | [SmartScreen](#windows-warns-before-running-the-installer) |
| I want to start again from the defaults | [Reset](#reset-to-the-defaults) |

## Fixes

### Fn+Print opens the snipping tool or does nothing

Many laptops send `Win+Shift+S` when you press `Fn+Print`, so Windows gets it before Atlas does.

1. Open **Shortcuts** and click the **Laptop (Fn+Print Hybrid)** profile. This turns on **Modern laptop (intercept Win+Shift+S)**.
2. Still nothing? Click **Test Key / Fn+Print** and press the keys. It shows exactly what Windows receives. If it shows nothing, the keyboard firmware handles that key and no app can see it. Use the **Laptop (Ctrl+Shift+S / F12)** profile.
3. For many PCs, set the policy `InterceptWinShiftS` or the MSI property `INTERCEPTWINSHIFTS=1`. See [Enterprise](Enterprise-Intune-and-ADMX-Policies#policy-catalog).

### PrintScreen still does something else

- Check **Replace default Windows PrintScreen key** in Shortcuts. When it is on, Atlas turns off the Windows setting that opens the snipping tool with `PrintScreen`, and it restores that setting if you turn the replacement off.
- If **OneDrive** has its option to save the screenshots you capture to OneDrive turned on, it may take the key. Turn that option off in the OneDrive settings.
- Another program may hold the same shortcut (screen recorders, clipboard tools). Close it, or choose another shortcut in Atlas.
- Turn on **Force PrintScreen always active** if you set a different primary shortcut and still want `PrintScreen` to capture.

### A shortcut does nothing in some windows

Windows does not pass some keys to any app on the secure desktop (UAC prompts, the sign-in and lock screens). Reserved Windows shortcuts and keys handled by the laptop firmware are in the same group. Atlas registers its shortcuts with Windows (`RegisterHotKey`) and also watches the keyboard with a hook, so they work over almost every app. If one fails only in a specific program, that program may be capturing the keys, so try another combination.

### OCR finds no text

OCR uses the text recognition of Windows. The message is "No readable text was detected in the captured image."

1. Capture a larger area, with sharper and higher-contrast text.
2. Make sure Windows has an OCR language for your text. Atlas uses your Windows languages first, and then any recognizer that is installed. List the installed ones in PowerShell:
   ```powershell
   Get-WindowsCapability -Online | Where-Object { $_.Name -like 'Language.OCR*' }
   ```
3. Add the missing language in **Settings › Time & language › Language & region**. Choose the language and its optional features (text recognition), or run `Add-WindowsCapability -Online -Name <name>` as an administrator with a name from the list above.

### The tray icon is missing

Windows can move new icons to the hidden-icons flyout. Drag the icon out to the taskbar. Atlas asks Windows to keep it visible, and `AlwaysShowTrayIcon` (on by default) and the policy of the same name do the same on managed PCs. If you closed the app to the tray by mistake, open it from the Start menu.

### Captures are not saved

By default Atlas **copies** to the clipboard and does **not** save to disk. Choose **Save** in the capture bar or the editor, or turn on **Save every capture** in Settings. If the Save button is missing, your organization may have turned on clipboard-only mode (`DisableSaveToDisk`).

### Settings are locked or the app cannot be closed

A banner "Managed by your organization" means a policy controls that setting. Ask your IT team. To see which policies are active, open **System › Administrative Policies**. If **Exit** is replaced by "Protected by corporate policy", an administrator turned on exit protection (see [Protection profiles](Enterprise-Intune-and-ADMX-Policies#protection-profiles)).

### An update does not install

1. Open **System** and read the status line of **GitHub Automatic Updates**. On an MSI install it also shows the result of the last background update: when it worked, or the reason it failed.
2. Check the update mode. `NotifyOnly` and `ManualOnly` never install by themselves, and `Disabled` (or `EnableAutoUpdate` off) turns updates off. Policies may set this. See [Updates and silent install](Updates-and-Silent-Install#update-settings).
3. The PC needs HTTPS access to `github.com` (or to your `CustomUpdateUrl`). Check the proxy and firewall.
4. A background MSI update starts only when no Atlas window is open. Close the main window, the editor and any capture, and wait a minute. Or click **Update now**.
5. After 1.2.7 the app comes back in the tray within about a minute. If it does not, start it from the Start menu, then read the result in `HKLM\Software\AtlasScreenShot\Updater` and the logs in `C:\Windows\System32\config\systemprofile\AppData\Local\AtlasScreenShot\Logs`.
6. If the download failed the SHA-256 check, Atlas does not try that version again for 24 hours. Download the MSI by hand and compare its SHA-256 with `SHA256SUMS.txt`.
7. Updating from 1.2.6 or older may show a UAC prompt once. See [the first jump to 1.2.7](Updates-and-Silent-Install#the-first-jump-to-127).

### Windows warns before running the installer

SmartScreen may warn about a file downloaded from the internet, mainly when the release is not code-signed. See the [code signing policy](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/CODE_SIGNING_POLICY.md). Download only from the [releases page](https://github.com/sesantanajr/Atlas-ScreenShot/releases), compare the SHA-256 with `SHA256SUMS.txt`, then choose **More info › Run anyway**. Installs pushed by Intune with `msiexec /qn` show no prompt.

### Reset to the defaults

Close Atlas (tray menu › Exit), delete `%APPDATA%\AtlasScreenShot\settings.json` and open the app again. The **Restore defaults** button in Shortcuts resets only the shortcuts. Policies are not affected.

## Logs and diagnostics

| What | Where |
| --- | --- |
| Settings | `%APPDATA%\AtlasScreenShot\settings.json` |
| Error log | `%APPDATA%\AtlasScreenShot\error.log` |
| Guardian log | `%LOCALAPPDATA%\AtlasScreenShot\Logs\resilience.log` |
| Silent MSI update (SYSTEM) | `C:\Windows\System32\config\systemprofile\AppData\Local\AtlasScreenShot\Logs` and `HKLM\Software\AtlasScreenShot\Updater` |
| Health report (JSON) | `AtlasScreenShot.exe --status`, or **System › Copy Diagnostics** |
| Installer log | The path you give to `msiexec /l*v` |

When you report a problem, include the version, the Windows build and the output of **Copy Diagnostics**.

## FAQ

### Does Atlas upload screenshots or send telemetry?

No. Atlas has no telemetry, no analytics and no cloud upload. OCR and QR scanning run on your PC. The only network traffic is the update check and download from GitHub, or from the address in `CustomUpdateUrl`, over HTTPS.

### Which Windows versions work?

Windows 10 version 1809 or newer and Windows 11, 64-bit.

### Why is the MSI about 65 MB?

It carries everything: the .NET runtime (so nothing else has to be installed), the image engine for blur, WebP and 1:1 export, the QR decoder, the Guardian and the ADMX templates.

### Does it need administrator rights?

The MSI does, once, because it installs into Program Files and registers the scheduled tasks. The portable ZIP and the per-user install need none.

### Can I use Atlas without installing?

Yes. Unzip the portable ZIP and run `AtlasScreenShot.exe`. It keeps its settings in `%APPDATA%\AtlasScreenShot` and updates itself in its own folder.

### How do I get a pre-release or older version?

The app installs only the latest stable release, and there is no update channel. Download any version from the [releases page](https://github.com/sesantanajr/Atlas-ScreenShot/releases) and install it by hand.

### Where do I report a bug or a security problem?

Bugs and ideas: [GitHub issues](https://github.com/sesantanajr/Atlas-ScreenShot/issues). Security problems: follow [SECURITY.md](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/SECURITY.md) and do not open a public issue.

---

| Previous | Home | Next |
| :--- | :---: | ---: |
| [← Enterprise: Intune and ADMX](Enterprise-Intune-and-ADMX-Policies) | [Wiki Home](Home) | — |
