# Protection: what it does and what it does not

For administrators who want Atlas always available on managed computers, and for whoever reviews its security. The values are in the [policy reference](GROUP-POLICY-ADMX.md#keep-atlas-always-running).

## Keeping the program running

| | Profile 0 | Profile 1 | Profile 2 |
| --- | --- | --- | --- |
| Exit in the tray menu | Yes | No | No |
| `--quit` and `--uninstall` without administrator rights | Yes | Refused | Refused |
| Starts with Windows, whatever the person chose | No | Yes | Yes |
| Reopened when it is ended | No | Within a minute, by the scheduled task | In about a second, by a companion process |
| Can be ended in Task Manager without administrator rights | Yes | Yes | No |
| Scheduled task checks every minute that it is open | No | Yes | Yes |

- **Companion.** The same `AtlasScreenShot.exe`, started with `--watchdog`. It only waits; it does not read the screen or the keyboard. If the program keeps failing, it opens it at most 8 times in 5 minutes and then makes longer and longer pauses, up to 5 minutes.
- **Process permissions.** People without administrator rights lose the right to end or suspend the process. The system and the administrators keep full access, so management tools still work.
- **Allowed ways to close.** Shutting down, signing out, installing, updating and uninstalling are never blocked.
- **Several people on one computer.** Each session has its own program and its own companion, and they do not interfere with each other.

**This is not a security boundary.** It stops somebody who closes the program by habit, not somebody who wants to defeat it: an administrator can always end it, and a person can always photograph the screen. Another capture program can also be opened, unless you block it.

## Keeping Print Screen

The policy `ForcePrintScreenKey` makes Atlas the program of the key, and `InterceptWinShiftS` does the same with Win + Shift + S.

- Windows has its own option that opens the Snipping Tool with the key, in **Settings › Accessibility › Keyboard**. While the policy asks for the key, Atlas turns that option off again as soon as somebody turns it on.
- The capture opens over every window. When a menu of Windows has the keyboard, such as Start or the search, Atlas closes it, because Windows would not hand the keyboard over.
- When the policy goes away, each person decides again. When Atlas is removed, the option of Windows goes back to what it was.

The icon beside the clock works in the same way, with `AlwaysShowTrayIcon`.

## Data that leaves the computer

- Captures, recognized text and codes are never sent anywhere.
- Atlas goes online only to look for updates: `github.com`, `api.github.com` (when the first does not answer) and the download servers of GitHub, or only your server with `CustomUpdateUrl`. The request carries the version of Atlas and nothing about the person or the computer.
- Recent captures are kept in memory. While an update replaces the program they go through a file that only that person can read, deleted as soon as the new version opens. With `DisableSaveToDisk`, or `MaxHistoryItems` set to 0, there is no such file: what is on the screen is gone. An update that Atlas makes by itself waits until the person has no window of it open, and one asked for in the program asks before it closes a drawing or a pinned capture. An installation with the MSI asks nothing, and neither does `--update` on a computer that has it: choose a time when nobody is using Atlas.
- Dragging to another program a capture that was not saved makes a PNG in `%TEMP%\AtlasScreenShot` of that person, deleted the first time Atlas opens after a day. `DisableSaveToDisk` does not let captures be dragged.
- The log has no file names, window titles, captured text or keys.

## How an update is trusted

1. The version is read from the redirect of `/releases/latest`. Drafts, pre-releases and tags with a suffix are ignored.
2. `SHA256SUMS.txt` and the package come over HTTPS, with the certificate checked by Windows.
3. When the program has public keys inside ([how to create them](PUBLICACAO.md), in Portuguese), the list of sums needs a valid ECDSA P-256 signature. Without it, nothing is installed.
4. The package needs the right SHA-256 when it is downloaded and again, with the file locked, right before Windows Installer opens it.
5. Only a version greater than the installed one is accepted.

In MSI installations this is done by the task `\AtlasScreenShot\AtlasScreenShot-Updater`, as the system. People without administrator rights can start it, but not change what it does: it takes no parameters, reads its settings only from `HKLM` and works in a folder that only the system and administrators can write to.

The program runs with the rights of the person, never as an administrator.

## What runs as the system

Only the update task and the steps of the installer have more rights than the person. Anybody signed in may start the task and ask Windows for a repair, so neither accepts anything from whoever starts it.

- **Folder.** Always `C:\Program Files\Atlas ScreenShot`, where only administrators write. The command line of the installer cannot change it.
- **Options.** The installer writes them when a version is installed or replaced. A repair fixes the files and leaves the options alone.
- **Downloads.** They go to a folder that only the system and the administrators can open. Each file is checked and stays locked until Windows Installer has read it.
- **Environment.** The variable that takes the data to another folder (`ATLAS_SCREENSHOT_DATA`) is ignored.
- **Libraries.** They are loaded only from `C:\Windows\System32`. This is also true for a portable copy that is opened in the folder of downloads.
- **Names.** The copies of the program find each other through objects with known names. Each one checks who created the object, so another person cannot stop the updates by creating it first.

## Shortcuts that Windows does not hand over

No program without administrator rights receives keys while the active window runs as an administrator, on the lock screen, or on the permission screen (UAC). Some laptops handle `Fn` keys in the firmware, and Windows never sees them. Test each model with **Shortcuts › Test your key**.

## Before you deploy it widely

The [automatic tests](../.github/workflows/build.yml) of each release run on Windows 11, Windows Server 2025 and Windows Server 2022. They install it, upgrade it from published versions, make an installation fail on purpose, apply policies through the management engine of Windows that Intune uses, run the scripts of Intune in 32 and in 64 bits, try to close it as somebody without administrator rights, and uninstall it. They do not replace a pilot on your computers:

- [ ] Each shortcut works on each laptop model, as a person without administrator rights
- [ ] With profile 1 or 2: the program comes back after it is ended, and shutting down and signing out are normal
- [ ] The update from your current version arrives, and the installer options are still there
- [ ] The antivirus and the application control accept the new `AtlasScreenShot.exe`
- [ ] The logo, the support button and the three languages look right
- [ ] Removing a policy gives the choice back to the person
- [ ] Remote Desktop, two people signed in, two monitors with different scales
