# Changelog

All notable changes to **Atlas ScreenShot** will be documented in this file.

## [2.0.2] - 2026-12-24
For companies: policies that really hold, default values that people can change, and a manual that goes step by step. For everybody: an update that waits its turn and always says what it is doing.

### Fixed
- **The page could stop at "Installing version…".** Windows installs one thing at a time, and Atlas closed itself to wait in line. Now it stays open until its turn comes, and the page says that it is next. A copy of Atlas that no longer answers is ended before Windows looks at the files, which is what could take minutes. **Leaving 2.0.0** can still take about two minutes, once, on a computer with many programs open: the cause is in the package of 2.0.0. From 2.0.1 it takes seconds.
- **Print Screen over Start, the search, the notifications, the quick settings or the task view** opened a capture without the keyboard: Esc and Enter went to the menu. Now Atlas closes the menu, which is still in the picture, and the capture has the keyboard, also when somebody goes on typing.
- **A program that opened behind a capture took the keyboard**, and Esc no longer closed the capture. Now the capture takes it back. What you open over the capture, such as the window that saves, keeps it.
- **Esc right after Save as could end Atlas** on Windows 11, while the window that saves was still opening. The recent captures were lost, and Print Screen did nothing until Atlas was opened again. Now a window waits for the dialog that is over it.
- **Removing Atlas with Intune answered that it had worked and removed nothing.** Intune runs the scripts in the 32-bit PowerShell, which did not see Atlas. This also happened in the detection, health and remediation scripts when they ran in 32 bits. Whoever published the scripts of 2.0.0 or 2.0.1 needs to replace them.
- The installer options `DISABLESAVETODISK` and `DISABLEQR` did nothing for whoever had already used Atlas. Now they hold for everybody on the computer. `LOCKHOTKEYS` was documented and locks nothing by itself: use the policy **Lock every shortcut**.
- **Some policies could be avoided.** With saving forbidden, the card after the capture, the Recent page and dragging still made a file. The required watermark was missing in a thin capture, such as one line of a table, in a very small one with a frame around it, when a capture was edited again, when its text came out empty, where a free-form cut left it outside, and in a drawing kept during an update. Somebody who had turned the updates off went on without them where the company says how to update, and somebody who had asked for Print Screen kept it where the company leaves it with Windows. The keys L and G of the capture turned on what a policy had turned off. Now a mandatory policy holds everywhere, whatever the preferences of the person are.
- **Save as** began in the last folder of the person. Where the company requires a folder, it now begins there.
- Every control that depends on a policy has the padlock. The theme button, the custom accent color and the list of keyboard profiles looked free and did nothing. So did a link in kiosk mode, and a click on the icon set to read text where that is forbidden: now it takes a capture.
- A restriction could stay with a person after the company had taken the policy away. Whoever began to use Atlas in 2.0.0 or 2.0.1 is also covered, as long as most policies are still the ones of that day.
- A policy that asks for protection had no effect on the task that opens Atlas again when it arrived after the installation. Now the task follows the policy.
- **A silent installation could close programs of others.** When a script or an inventory was reading a file of Atlas at that moment, Windows ended it, and with it everything in the same window of commands. Now they stay open, except when leaving 1.x. If one of them does not let the file go, the code is 3010: the new version is installed, and comes into use when Windows restarts. The Updates page, `--status` and the scripts of Intune say so. Before, Atlas went on asking for the same update, and whoever leaves 2.0.0 or 2.0.1 this way still does, once a day, until the restart.
- **A restart could undo an installation.** After a code 3010, or after an update that failed while another program was reading Atlas, Windows kept an old order to replace or delete the program, even when a newer version had been installed since then. Now the setup takes that order back.
- On Windows 11 25H2 and Windows Server 2022, **Finish** did not open the window of Atlas at the end of the setup, and a setup that somebody cancelled left Atlas closed.
- A silent installation without `/norestart` could restart the computer by itself. The package never does it now: the code 3010 says that a restart is missing.
- An option left empty in a policy was taken as a value. Now it defines nothing.
- **Atlas could come back after being removed**, when an update was still waiting for Windows Installer. Now the update sees that Atlas is gone and gives up.
- The remediation script of Intune could take longer than its own limit. Now it stops when its time is over, and says what the update is doing. Where Atlas could not even open, the script took an old answer for the new one and said that all was well.
- A portable copy said that it was installing while it only waited for its windows to be closed. Now it says so, and a button opens the new version at once. Where the company forbids saving or keeps no recent captures, that button, `--update` and **Install on this computer** threw away a drawing that nobody had saved, or a picture pinned to the screen: now Atlas asks about them first.
- A picture pinned from the editor was nowhere else, and closing it lost what had been drawn. Now it is also among the recent captures. Where the company keeps no recent captures, the editor asks before it closes a drawing that did not stay anywhere else.
- The editor took a copy or a save that failed as done, and closed without asking. Now it waits for the answer. The panel with the text of a picture also said that it was copied when another program was holding the clipboard.
- Atlas did not close, not even for an update, while the window that chooses a folder or a logo was open.
- With two **Save as** windows open, the picture of the first one was only saved after the second one was closed. Now each picture is saved as soon as you choose where.
- With updates turned off by the company, the page and the menu no longer offer a button that cannot work. Where only the setup turned them off, the button asks for an administrator.
- The keyboard profile appeared empty when the shortcuts were not the ones of a ready-made set. Now it says **Custom**.

### New for companies
- **Default values that people can change.** 36 policies now exist twice: the mandatory one, with a padlock, and the default value, which only says how the option comes. For the language, for example: one for everybody, or one to begin with that each person can change.
- **Print Screen always with Atlas.** With `ForcePrintScreenKey`, Atlas takes the key back when somebody returns it to the Snipping Tool in the settings of Windows.
- Four new policies: the mouse pointer in the capture, the thumbnail after it, opening only in the tray, and staying on when the window is closed. There are 53 now.
- Policies take effect at once, in the program that is open, also when Intune sends them after the installation.
- The **Organization** page and `--status` show the policies that do not exist, almost always a typing mistake. `--status` also says how many policies are only defaults, whether Print Screen still opens the Snipping Tool, and whether the protection task is there.
- The three languages of the templates, the reference and the tests now come from one description of each policy. No name, value or category of an older version changed, so there is no need to import the template again, except to use what is new.
- New pages in the wiki, in English, Portuguese and Spanish: the policies **step by step**, with real pictures of the Group Policy Editor, ready-made recipes, and a **reference** with what each policy does in each state, its registry value and its OMA-URI.

### Tested on
- Each version is now installed, updated, controlled by policies and removed on Windows 11 25H2 (on Arm, through emulation), Windows Server 2025 and Windows Server 2022. The policies go through the management engine of Windows that Intune uses, and the scripts of Intune run in 32 and in 64 bits.

## [2.0.1] - 2026-12-23
Fixes and finishing touches, after the first day of 2.0.0. It arrives by itself, like every update.

### Fixed
- **Blur and pixelate did nothing on the screen.** They only showed up in the file that was copied or saved. Now they appear while you drag, in the capture and in the editor.
- **An update could leave Atlas closed for up to two minutes.** The setup made Windows look for the programs that use its files in an old and slow way. In the tests of this version, Atlas is open again 2 to 7 seconds after the installation begins, coming from 1.2.6, 1.2.7 and 2.0.0. Leaving from this version, it takes 1 second.
- One key or one click threw away everything that was drawn in a capture. Now the first one only warns, and the second one gives it up.
- A drawing was also lost when something else closed the capture. Now it goes on in the editor when Windows is locked or a monitor comes or goes, and it is among the recent captures after an installation.
- Preferences went back to the default when their file could not be read as the program opened: a backup was holding it, it was in a network that came after the person, or a script had written it in another encoding. Now Atlas says so in its window and tries again until it can. What is changed meanwhile is kept, and there is no update until it knows what the person chose.
- A change that could not be written to the disk was forgotten. Now it is written as soon as it can be.
- The spotlight also darkened the arrows and texts that were already there.
- In the editor, a crop that was undone could not be redone.
- Opening, closing or capturing could be ignored while Atlas was opening or being updated.
- Repair, in the setup, left a file as it was when somebody had changed it.
- When a new version did not open and the previous one came back, the Updates page did not say so.
- Whoever got Atlas 2 as their first version could be welcomed as somebody who came from version 1.
- Screen readers did not say the short messages, such as the ones after a capture.

### New
- **Choose the language while you install.** The setup has new pages, in English, Portuguese and Spanish. The first one asks for the language, and Atlas opens in it. Every button also works with Alt and a letter.
- **The language is always in sight:** it changes at once, in the lower left corner of the window.
- **Numbers were redesigned:** a plain disc with a soft veil of the same color, and a digit that can be read over anything. The next number appears under the pointer before you click.
- **Each tool has its own color and size**, which are kept for the next captures. The highlighter starts yellow and the redaction bar starts black.
- Blur and pixelate have their own strength, in the bar or with the mouse wheel.
- Tools that need a drag say so, until the first time they are used.
- `--language` and `--start-with-windows` change these two preferences without opening anything, and `--help` answers in the language of the person.

### For administrators
- Same files, options, policies and folders. In Intune, only the package and the version of the detection rule change.
- From this version on, an update closes Atlas for everybody before Windows looks at its files, also where a policy keeps it open. Windows does not have to end it, and has no reason to ask for a restart.
- Whoever installs in silence sees nothing new: the language still comes from `DEFAULTLANG`, or from Windows.

## [2.0.0] - 2026-12-23
Atlas ScreenShot was rewritten from scratch as a native Windows program, in Rust. It is the same product for Windows, for Intune and for the versions already installed: 1.x updates itself to 2.0 and keeps settings, shortcuts and policies.

| | 1.2.7 | 2.0.0 |
| --- | --- | --- |
| Installer (MSI) | 62.2 MB | 2.3 MB |
| Portable ZIP | 139.2 MB | 1.7 MB |
| Private memory while idle in the tray (1.2.6 on the same PC) | 395 MB | 2.5 MB |
| Installed files | 478 (1.2.6) | 8 |
| Embedded runtime | .NET 8, out of support since November 10, 2026 | none |

### New interface
- New design, light and dark, with one main window: Capture, Recent, Shortcuts, Preferences, Updates, Organization and About. Every option has a short explanation, and changes apply at once.
- The selection highlights the window under the pointer: click to take the window, or drag to take an area.
- One compact toolbar for markup, the same in the capture and in the editor.
- After a capture, a small card in the corner lets you edit, pin, drag it into another program, or open the folder.
- Screen reader support (UI Automation), full keyboard use, Windows contrast themes and reduced motion.

### Added
- **Redact** tool: a solid bar that really removes what is under it. Blur can be reversed; the app now says so.
- Text annotations can be edited again after they are placed, have several lines and an optional background.
- Move, resize, duplicate and reorder every annotation, with full undo and redo.
- Crop in the editor. The presentation frame has adjustable margin, corners and shadow, and an optional window bar.
- The Updates page shows the download, the result and, when something fails, the reason.
- Updates can require a signature made with the project's own key, besides SHA-256 (see `docs/PUBLICACAO.md`).
- A version that breaks before it can be used looks for a newer one by itself, at the fourth start in a row that fails.

### Security
- Libraries are loaded only from the folder of Windows. A file with the name of one of them, left beside a portable copy, is ignored.
- Repairing the MSI cannot change the folder or the options of the computer. Anybody signed in may ask for a repair, and it runs as the system.
- What the system downloads goes to a folder that nobody else can open.
- Atlas checks who created the names that its copies use to talk to each other: another person on the computer cannot hold its updates or pass for it.

### Fixed
- **Preferences.** From 1.0.0 to 1.2.6, every preference went back to the default each time the app opened: the file was written with a byte order mark that the app could not read. 1.2.7 writes it correctly, but still resets the preferences once when it replaces one of those versions. 2.0 reads both files and keeps them, with one exception: on a computer with 1.2.3 to 1.2.6, the installer asks the old version to close, and by opening it resets the preferences one last time. An MSI sent by Intune and the portable copies are not affected.
- **Updates.** Up to 1.2.6, one unanswered permission prompt made the updater give up on that version forever. A failed MSI update could leave the computer without the app: the old version is now restored by Windows Installer. A clock that had been wrong could stop the update checks.
- **Portable copies** check that the new version answers and opens; if not, the previous one comes back.
- Turning off "Start with Windows" had no effect on MSI installs.
- Uninstalling did not give the Print Screen key back to Windows.
- A picture that could not be saved failed silently. The reason is now shown.
- The freeform cutout was misplaced on screens with a scale other than 100%.
- Moving or resizing the selection after drawing no longer moves the drawing away from what it marks, and no longer fills the undo history.
- The number in `{seq}` continues after the app is restarted.
- Hard-coded Portuguese texts in the installer steps and in the diagnostics.

### Changed
- `AtlasGuardian.exe` is gone: `AtlasScreenShot.exe` does its work. The scheduled task no longer starts a process every minute unless a policy asks for protection.
- WebP pictures are now lossless. The quality option applies to JPEG only.
- The log moved to `%LOCALAPPDATA%\AtlasScreenShot\Logs\atlas.log`.
- The installer uses no PowerShell: its steps are done by the program itself.
- ADMX template revision 2.0: same 49 policies and values, clearer texts. Importing it again is optional.

### For administrators
- Coming from 1.2.7, the update is silent. From 1.2.1 to 1.2.6, the old version asks for an administrator once: deploy the MSI with Intune to avoid it. Details for every version: `docs/MIGRACAO-1X-PARA-2X.md`.
- Update application control and antivirus rules that name `AtlasGuardian.exe` or the hash of `AtlasScreenShot.exe`.
- The Intune install script passes only the options you write. It used to overwrite the stored options with its own defaults in every upgrade.
- `Uninstall-AtlasScreenShot.ps1` no longer deletes the whole `HKLM\Software\AtlasScreenShot` key.

### Known limits
- HDR screens are captured with standard colors and may look washed out.
- Undoing a crop cannot be redone.
- The pages of the installer are only in Portuguese, as in 1.x. The silent installation has no pages.
- Uninstalling the MSI gives the Print Screen key back to whoever is signed in. Other people on the computer turn it on again in the settings of Windows.

## [1.2.7] - 2026-12-14
### Added — Silent updates and installs
- **Updates install silently.** The MSI now registers an on-demand scheduled task, `\AtlasScreenShot\AtlasScreenShot-Updater`, that runs `AtlasScreenShot.exe --update --silent` as SYSTEM. In the default mode (automatic install), the app starts this task once none of its windows is open: there is no UAC prompt, no installer window and no notification. The setup closes the app and `AtlasGuardian.exe` reopens it in the tray. **Update now** on the System page uses the same task, and asks for administrator approval only when the task is missing.
- Any signed-in user may start the task, but nobody can change what it runs: it decides everything from machine settings and the update source, and verifies the package (SHA-256) before installing. Downloads and logs stay in the SYSTEM profile (`C:\Windows\System32\config\systemprofile\AppData\Local\AtlasScreenShot`). The last result is recorded in `HKLM\Software\AtlasScreenShot\Updater` (`State`, `Version`, `Message`, `LastRunUtc`) and shown on the System page.
- An automatic install that did not happen is tried again at most every 12 hours. A version that fails in a way a new try would not fix (for example, its package fails verification) is skipped for 24 hours; network errors and timeouts never block a version.
- **MSI options are remembered.** An upgrade or repair that does not pass a property keeps the value chosen at install time, read from `HKLM\Software\AtlasScreenShot\Defaults`; a value passed on the command line still wins. Until now every upgrade, including the automatic ones, reset them to the defaults (for example, `AUTOSTART=0` was turned back on).
- **The update from 1.2.6 to 1.2.7 still uses the 1.2.6 updater**, which asks standard users for administrator approval. Organizations can deploy the 1.2.7 MSI with Intune (or run the remediation script, which updates silently as SYSTEM). Silent updates apply from 1.2.7 onwards.

### Fixed
- **Opening the main window no longer resets settings.** While the window was being built, its sliders and the "0 s" delay button saved their starting values over your settings: JPEG/WebP quality 50, annotation thickness 1 px, dim 20%, blur 4 and capture delay 0 s, each time the window was created. CI now checks that rendering the window leaves the settings unchanged.
- With a company badge and a support button, or in a narrow window, the top navigation slid under the controls next to it and hid "System" and "About". When the labels do not fit, the tabs now show only their icons, with the name as a tooltip.
- Settings: the "Image format" label is no longer cut off, and the quality, thickness, dim and blur values sit at the right end of their labels instead of running into them.
- The key test in Settings → Shortcuts kept reading every key press, and kept all shortcuts paused, after the window was closed to the tray. It now stops when the window is hidden, and after 2 minutes.
- Turning off "Replace Print Screen" gives the key back to the Windows Snipping Tool also when Windows had no saved value (the Windows 11 default). Before, the key stayed disabled.
- An unreadable `settings.json` is kept as `settings.unreadable.json` before the defaults replace it. Settings are written to disk before they replace the previous file, so a power cut no longer leaves an empty file.
- The capture history keeps a small preview and the full image compressed (PNG) in memory. 24 captures of a 4K screen used about 800 MB of RAM for as long as the app ran.
- Window capture mode: the highlight no longer stays on screen when no window is under the cursor; the pixel just past a window's right or bottom edge belongs to the window next to it; switching to Window mode highlights the window under the cursor at once.
- The maximized main window no longer cuts about 8 px of content at the screen edges.
- In the light theme, capture thumbnails in the history sit on a light backdrop instead of black bars.
- Settings cards no longer use a drop shadow effect, which rendered all their text without ClearType.
- The "Default capture mode" setting showed the delay hint; each setting has its own hint now. The System page was titled "Automatic Updates". Shorter label for "Keep the tray icon always visible".
- The update status no longer says "SHA-256 verified" before anything is downloaded.
- An accent color written as `#RRGGBB` survives MSI upgrades.
- Upgrading, repairing, changing or removing an installed version deleted the whole `HKLM\Software\AtlasScreenShot` key first: a setup step used PowerShell's `New-Item -Force`, which deletes an existing registry key with all its subkeys. Values that the new package does not write again, such as the updater status, are now kept.
- Skia blur and shadow filters are released right after use.

### Other
- CI tests the updater task as a standard (non-administrator) user, a silent end-to-end update by the SYSTEM task from a lower version to the published release, and the MSI options kept across an upgrade.
- The Intune remediation script reports the updater's last result and the right log folder.
- README and wiki rewritten.

## [1.2.6] - 2026-12-14
### Changed — Enterprise policies (review candidate from PR #1, applied on top of 1.2.5)
- **Stable releases only.** The release channel selector and the `UpdateChannel` policy were removed; saved `Preview`/`Beta` values migrate to `Stable`. An update check accepts only the stable *latest* release: the tag reached through the `/releases/latest` redirect must have no pre-release suffix, the API answer must be neither a draft nor a pre-release, and the installer refuses anything else. Corporate mirrors are still discovered through their own redirect.
- **ADMX/ADML:** 49 policies, template revision `1.26`. In Intune, remove `UpdateChannel` from configuration profiles before replacing the imported ADMX.
- **Shortcut and exit/Guardian protection policies are always enforced**, also in `SeedDefaults` mode; the other policies keep seed semantics. `AtlasGuardian.exe` follows the same rule.
- **The device's primary shortcut wins.** An HKLM primary shortcut (preset or custom) replaces both user (HKCU) values; when it uses PrintScreen, PrintScreen replacement is locked on.
- **Locked settings keep the user's own values.** Saving another setting no longer copies policy values over the user's preferences, and a locked shortcut cannot be recorded.

### Fixed — Shortcuts
- A shortcut registered with Windows fires once per key press; the keyboard hook also fired it on every auto-repeat while the keys were held.
- When two actions share a key combination, the shortcut managed by policy wins over a local one and the conflict is shown in the shortcut engine status.
- The PrintScreen status is "active" only when its binding is really registered with Windows or seen by the keyboard hook.
- If the hidden shortcut window is lost, every shortcut is registered again within 5 seconds.

### Fixed — Shared PCs
- The app and `AtlasGuardian.exe` only consider the copy running in their own Windows session (fast user switching, Remote Desktop).

### Other
- `CustomAppSubtitle` and `CustomLogoPath` can be seeded from `HKLM\Software\AtlasScreenShot\Defaults`.
- New [docs/ENTERPRISE-HARDENING.md](docs/ENTERPRISE-HARDENING.md) with the pilot acceptance checklist.

## [1.2.5] - 2026-12-13
### Fixed — Installer and updates
- **Guardian scheduled task is registered again.** MSI formatting removed the braces of a PowerShell block that contained `[INSTALLFOLDER]`, so the command failed (its exit code was ignored) and `\AtlasScreenShot\AtlasScreenShot-Guardian` was never created. The command no longer puts properties inside braces and CI now fails if the task is missing.
- **The app comes back by itself after an update.** The setup closes the app to replace it; it now leaves a marker that the Guardian task (every minute, per user) uses to reopen the app once, in the background, for users who start it with Windows. It also ends the update's maintenance window, which could otherwise keep a protected app closed for up to 30 minutes.
- The setup no longer ends the whole process tree of `AtlasScreenShot.exe` (`taskkill /T`): programs opened from the app stay open; only `AtlasScreenShot.exe` and `AtlasGuardian.exe` are closed.

### CI
- New **in-app upgrade test**: installs the latest published release, then upgrades to the new build from a process named `AtlasScreenShot.exe` that starts `msiexec` and waits for it (as the updater does), and checks the installed version, the Guardian task and the setup marker.
- Interface captures show the real build version.

## [1.2.4] - 2026-12-13
### Fixed — Stability
- **Guardian spawn loop:** the app and `AtlasGuardian.exe` disagreed about when the Guardian is required, so with *ManagedTray* (UI or `ProtectionProfile=1`), `PreventUserExit=1` + `EnableWatchdogGuardian=0`, or *Maximum resilience* chosen in the UI of an MSI install, the app kept respawning a Guardian that exited at once (2–5 processes per second). Both executables now share one rule (`src/Shared/ProtectionPolicyResolver.cs`); the Guardian exits with code `3` when it is not needed and the app does not respawn it.
- **Respawn limit:** app ↔ Guardian relaunches use a sliding-window limit with an increasing pause (up to 5 min), logged to `%LOCALAPPDATA%\AtlasScreenShot\Logs\resilience.log`.
- **`--install --silent` no longer hangs** and returns exit code `1` on failure.
- **Global hotkeys:** a failed `RegisterHotKey` at logon no longer makes the retry reuse the id of another live hotkey.

### Improved — GitHub auto-update (same flow, more reliable)
- The app still checks GitHub Releases and installs new versions automatically; the downloaded package is kept locked from the SHA-256 check until it is installed.
- MSI updates are logged (`/l*v`) and the real `msiexec` result is reported; transient failures (network, another installation running) are retried at the next check instead of being skipped for that version.
- Portable updates replace `AtlasScreenShot.exe` and `AtlasGuardian.exe` together and roll back if anything fails; the new instance waits for the old one to close; previous binaries are kept for two minutes and old download folders are cleaned.
- Versions compare correctly including pre-releases (`1.3.0` > `1.3.0-beta.1`); the Preview channel picks the highest release from the GitHub API (parsed as JSON); a failed check no longer postpones the next one.
- Update source parsing uses the real host (`github.com.evil.example` is not GitHub), `https://github.com/owner/repo` URLs use their own repository, and mirrors are checked through their own `/releases/latest`.
- Intune remediation keeps updating from GitHub, but now reports success only when the installed version actually changed (or was already current); the installer wrapper accepts exit code `3010`.

### CI
- Read-only default permissions; only the tag-triggered `release` job can publish. Actions pinned by commit SHA and the signing module pinned to a version; signatures are checked after the optional signing step.
- A published release is never deleted and recreated (installed apps update from it); release notes come from this changelog.

## [1.2.3] - 2026-12-07
### Added, Fixed & Refactored — Dedicated `AtlasGuardian.exe` Resilience Host, Minimalist Polish, High-DPI Precision & 50 ADMX/ADML Policies
- **True Non-Terminable Persistence (`AtlasGuardian.exe` + Abandoned-Mutex Recovery + OS & User Guardian Tasks):**
  - Introduced a dedicated headless resilience executable **`AtlasGuardian.exe`** (`Product="Atlas Endpoint Resilience Host"`) spawned outside Explorer's PCA Job Object via Win32 `CreateProcessW` (`CREATE_BREAKAWAY_FROM_JOB | CREATE_NEW_PROCESS_GROUP | DETACHED_PROCESS`), preventing Windows 11 Task Manager from grouping and killing both main and guardian processes in a single *"End task"* action.
  - Replaced `Mutex.TryOpenExisting` / `createdNew` checks with instant `WaitOne(0)` + `AbandonedMutexException` takeover on SID-scoped kernel handles (`Local\AtlasScreenShot_Primary_<SID>`), fixing the race where `TerminateProcess` left an abandoned mutex handle during kernel/WER rundown and caused respawned instances to exit immediately.
  - Upgraded bidirectional kernel-handle process monitoring (`Process.Exited` event on `AtlasScreenShot.exe` ↔ `AtlasGuardian.exe`) for **`~120–250 ms` instant resurrection**, reversible `PROCESS_TERMINATE` + `PROCESS_SUSPEND_RESUME` DACL hardening, smart crash backoff (eliminating the 30-second freeze during repeated Task Manager termination tests), and unconditional MSI Scheduled Task registration (`\AtlasScreenShot\AtlasScreenShot-Guardian` every 1 minute via universal SID `S-1-5-32-545`) plus dynamic per-user fallback (`\AtlasScreenShot\AtlasScreenShot-UserGuardian`) when enabled live via ADMX/Intune.
  - Hardened CLI `--quit` and `--uninstall` privilege gates and `WatchdogService.IsAuthorizedShutdownAllowed()` to ignore user-writable `HKCU` maintenance flags and `Local\` events whenever anti-termination is enforced by `HKLM` machine policy.
- **Security, Stability & Memory Hardening (`SingleInstanceManager`, `UpdateService`, `ClipboardHelper`, `ConfigStore`, `ScreenCaptureService`):**
  - **IPC Hardening:** Scoped Named Pipes per user SID (`AtlasScreenShot_IPC_<SID>`) with `PipeOptions.CurrentUserOnly` kernel ACLs, 256-byte bounded payload reads, and 1.5s read timeouts.
  - **Update Hardening:** Eliminated the `%TEMP%\apply-update.cmd` TOCTOU privilege-escalation vector by staging verified packages in `%LOCALAPPDATA%\AtlasScreenShot\Updates\<Version>-<Guid>`, invoking `System32\msiexec.exe` directly via `runas`, enforcing `https://` on `CustomUpdateUrl` (blocking plain `http://` MITM), using `CryptographicOperations.FixedTimeEquals` for SHA-256 checks, and enforcing Zip-Slip traversal validation.
  - **SMB Net-NTLMv2 Leak Prevention & Resilient Clipboard:** Added `ClipboardHelper` with 5-attempt retry backoff for `CLIPBRD_E_CANT_OPEN` contention and `NormalizeSafeLocalImagePath` blocking UNC paths (`\\server\share\...`) and oversized (>5 MB) logo images.
  - **High-DPI 125%–200% Annotation & Blur Precision (`AnnotationCanvas`):** Fixed logical-to-physical pixel coordinate scaling on high-DPI laptops so Gaussian Blur, Mosaic, Arrows, Rectangles, Spotlights, and Step badges export 1:1 without top-left coordinate drift.
  - **Zero-Lock Pixel Sampling, Handle Cleanup & Atomic Config:** Added `CapturedScreenData.TrySamplePixel` (zero GDI+ `Bitmap.GetPixel` locks during mouse movement in the optical loupe & color picker), proper `ContextMenuStrip`/`HICON` disposal in `TrayService`, `AtlasGuardian.exe` binary swap during portable updates & `--install`, atomic temp-file swap in `ConfigStore` (`ConfigSchemaVersion = 2`), frozen static `DefaultBrandLogo`, and 512 KB-rotated crash logging across `DispatcherUnhandledException`, `AppDomain.UnhandledException`, and `TaskScheduler.UnobservedTaskException`.
- **System Tray Anti-Disappearance & Hidden Icons Guard (`Pol_AlwaysShowTrayIcon` + Self-Healing `TrayService`):**
  - Added a top-level hidden Win32 tool window (`WM_CLOSE`-immune against unprivileged `taskkill`) listening for Explorer `TaskbarCreated`, early-logon `Shell_TrayWnd` staggered retries, `SessionSwitch` recovery, and continuous Windows 11 `HKCU\Control Panel\NotifyIconSettings\*\IsPromoted = 1` promotion so the icon **never vanishes into Hidden Icons (`Ícones ocultos`)**.
  - Added custom PNG/ICO tray icon loading (`CustomLogoPath`) and configurable single-click tray action (`Pol_TrayClickAction`: `StartCapture`, `OpenHub`, `QuickOcr`, `RepeatLastRegion`).
- **Revamped 50-Policy ADMX/ADML Governance Suite (`revision="1.23"`, `Pol_ProtectionProfile`, Concise Kiosk Mode & DLP):**
  - Added **3rd Enforcement Tier** `PolicyEnforcementMode = 2` (**`EnforcedLockedUi` — Concise Enterprise Kiosk Mode**), collapsing unlocked configuration tabs and tray settings items for pure capture workstations while honoring admin-configured policies.
  - Added **`Pol_ProtectionProfile`** (`0 = Standard / Personal`, `1 = Managed Tray (No Exit + Always Visible)`, `2 = Maximum Resilience (Guardian + DACL + Tray)`), **`Pol_DisableSaveToDisk`** (DLP clipboard-only mode disabling disk save, drag-to-file export, and auto-save across Overlay, Studio, and Pin windows), **`Pol_JpegQuality`** (`50–100`), **`Pol_DefaultAnnotationStyle`** (`DefaultStrokeColor`, `DefaultStrokeThickness`, `BeautyFrameByDefault`), **`Pol_PrivacyRedactionDefaults`** (`BlurStrength`, `DimOpacityPercent`), and **`Pol_DisableQrScanner`**.
  - Upgraded `HotkeyManager` with a dedicated high-priority STA message-pump thread for `WH_KEYBOARD_LL`, delayed post-`WM_SETTINGCHANGE` `RegisterHotKey` re-claiming, `Pol_ForcePrintScreenKey`, `Pol_InterceptWinShiftS` & `Fn+PrintScreen` ADMX preset (supporting modern Windows 11 laptops whose `Fn+Print` emits `Win+Shift+S` or `Win+PrintScreen`), `Pol_LockHotkeys`, `FreeformHotkey`, `RepeatLastRegionHotkey`, live duplicate shortcut detection, and an interactive **`Fn+Print` Live Key Tester**.
- **Refined Minimalist UI Modernization (Personal + Corporate):**
  - Elevated the `960×620` Command Hub with cohesive studio capture tiles, active color-swatch selection rings, non-blocking floating glass toast notifications (`HubToast`), real-time sync between quick delay/step pills and physical `PrintScreen`, and sub-segmented *Ajustes* (**`Captura e Estilo`** | **`Identidade, Bandeja e HUD`**) with live WebP/JPEG quality slider.
  - Modernized `CaptureOverlayWindow`, `EditorWindow`, and `PinWindow` with **8-handle post-selection crop resizing**, `Alt+Drag` crop panning, arrow-key `1px`/`10px` nudging, **Repeat Last Region (`Última Área` / `R` / `Ctrl+Shift+R`)**, Studio `S/M/L` thickness toggles + `Ctrl+Wheel` zoom, and `PinWindow` vector chrome + `Ctrl+Wheel` zoom + 1-key `O` Quick OCR.

## [1.2.2] - 2026-12-04
### Fixed — PrintScreen via ADMX, Laptop `Fn+Print` / `Ctrl+Fn+Print` & Elevated Windows
- **Hybrid Dual-Layer Hotkey Engine (`Win32 RegisterHotKey` + Self-Healing `WH_KEYBOARD_LL`):**
  - Added a hidden `HWND_MESSAGE` Win32 message sink using native `RegisterHotKey` (`WM_HOTKEY`) as Layer 1 so `PrintScreen`, `Ctrl+PrintScreen`, `Alt+PrintScreen`, `Shift+PrintScreen`, and all custom shortcuts work **across UIPI even when elevated Administrator windows (`gpedit.msc`, `regedit.exe`, Task Manager, Admin PowerShell) have focus** and never suffer from Windows `LowLevelHooksTimeout` drops.
  - Added `WM_SETTINGCHANGE` broadcast (`SendMessageTimeout`) right after setting `PrintScreenKeyForSnippingEnabled = 0` so Windows 11 `explorer.exe` releases `VK_SNAPSHOT` immediately without requiring a sign-out/reboot.
  - Added `WM_KEYUP` / `WM_SYSKEYUP` fallback handling and `VK_PRINT` (`0x2A`) / SysRq (`0x54`) scan-code normalization inside `HotkeyManager` and `HotkeyBox`, resolving laptops where `Fn+Print` or `Ctrl+Fn+Print` only emits KeyUp events or alternate scan codes.
  - Expanded `HotkeyBinding.TryParse` to accept flexible ADMX strings (`PrintScreen`, `Print Screen`, `Print`, `PrtScn`, `SysRq`, `Impr Pant`, `Fn+Print`, `Ctrl+Fn+Print`), and automatically coupled ADMX `PrimaryPrintHotkey` (`VK_SNAPSHOT`) with `ReplacePrintScreen = true`.
  - Added **Live ADMX Registry Policy Sync** (5-second fingerprint watcher + `WM_SETTINGCHANGE` listener) and `PowerModeChanged` (`Resume`) recovery so GPO (`gpupdate /force`) and Microsoft Intune policy pushes take effect in real time without restarting the app or rebooting.
  - Updated MSI `ExitDialog` launch condition and Intune PowerShell installer/remediation wrappers so `AtlasScreenShot.exe --background` starts immediately in active interactive sessions after install/upgrade.

### Changed — Minimalist Command Hub Redesign & Personal/Notebook/Enterprise Ergonomics
- **Redesigned Minimalist Command Hub (`960×620`):** Replaced the wide sidebar layout with a compact frameless top segmented navigation bar (`Capturar`, `Ajustes`, `Atalhos`, `Sistema`, `Sobre`), clean horizontal Windows 11/Linear-style settings rows, sleek `6px` custom pill scrollbars (eliminating legacy white Win32 scrollbars), compact `3×2` capture tiles, and zero clipped buttons.
- **Frameless Atlas Studio Editor (`EditorWindow`):** Upgraded to a modern frameless header with live Zoom (`- / 100% / +`), default Studio backdrop setting, single-key tool accelerators (`V, D, B, X, A, R, E, L, M, P, H, T, S, O`), and an inline non-blocking **OCR / QR Inspector Drawer** (replacing blocking Win32 `MessageBox` dialogs in both Capture Overlay and Studio).
- **Notebook-Safe Compact Annotation Dock & Keyboard Profiles:** Tightened overlay toolbar sizing for `1366×768` / `1080p @ 150%` laptops and added 1-click **Desktop (`PrintScreen`)** and **Notebook (`Ctrl+Shift+S / F12`)** shortcut presets.

### Added — Enterprise Customization (36 ADMX/ADML Policies) & Practical Productivity
- **8 New Enterprise & Workflow ADMX/ADML Policies (36 total across `pt-BR`, `es-ES`, `en-US`):**
  - New **Enterprise Branding (`Cat_EnterpriseBranding`)** category: `Pol_CompanyBranding` (`CompanyName`, `CustomAppSubtitle`, `CustomLogoPath`), `Pol_CompanySupportLink` (`CustomSupportLabel`, `CustomSupportUrl` with strict `https/http/mailto` validation), `Pol_HideUpdateSettings`, and `Pol_HideAboutSection`.
  - Added `{company}` token support in watermarks and file names (`Pol_DefaultFileNamePattern`), `Pol_PostCaptureWorkflow` (`Annotate`, `QuickCopy`, `QuickSaveAndCopy`, `OpenStudio`), `Pol_DefaultStudioBackdrop`, `Pol_AllowPrintScreenFallbacks`, verified `PrimaryPrintHotkeyPreset` dropdown in `Pol_PrimaryPrintHotkey`, `QuickOcrHotkey` & `OpenAppHotkey` in `Pol_SecondaryHotkeys`, and `WEBP` in `Pol_DefaultImageFormat`.
- **Direct Screen OCR (`Ctrl+Shift+O` + HUD `OCR` Pill + Hub `OCR Tela` Button):** Drag over any text on screen to extract and copy directly to the clipboard in `< 60 ms`.
- **1-Click Post-Capture Workflows & Drag-and-Drop Shelf:** Switch between *Annotate*, *Quick Copy*, *Quick Save & Copy*, or *Open Studio* in 1 click (or hold `Ctrl` on mouse release for instant copy), and drag any recent capture thumbnail straight into Teams, Slack, WhatsApp, Outlook, or Browser.
- **10 Automated Real WPF CI Screenshots:** Added `studio-editor.png` and `corporate-branding.png` to the CI visual verification suite.

## [1.2.1] - 2026-12-03
### Fixed — Stability & Constant Close/Reopen Bug
- **Eliminated Constant Close/Reopen Loops (`UpdateService`, `WatchdogService`, `SingleInstanceManager`, `TrayService`):**
  - Fixed non-elevated background/UI MSI updates closing the running app and calling `msiexec /qn` without admin elevation (which silently failed on `Program Files` and immediately relaunched the old version). Non-elevated desktop sessions now request clean UAC elevation (`/passive` via `runas`) only on user action — and never close the app if UAC is cancelled — while elevated/SYSTEM/Intune `--update --silent` remains 100% unattended (`/qn`).
  - Fixed `WatchdogService` 750ms duplicate-spawn storm when another primary `AtlasScreenShot` instance already held the single-instance mutex: Watchdog now detects and adopts the active primary PID, coordinates cross-process maintenance windows during updates (`BeginMaintenanceWindow` / `ClearMaintenanceWindow`), and includes a 60s circuit breaker.
  - Fixed `SingleInstanceManager.TryAcquire()` failing to reset stale `ManualReset` quit events left by prior upgrades/`--quit`, which could kill a newly launched instance immediately.
  - Fixed System Tray `MouseClick` vs `DoubleClick` collision with a 220ms debounce so double-clicking the tray icon opens the Dashboard cleanly without also launching a capture overlay underneath.
  - Added global `DispatcherUnhandledException` logging (`%APPDATA%\AtlasScreenShot\error.log`) for graceful recovery.

### Changed — Self-Contained `.NET 8.0` Studio Suite & Full Interface Modernization
- **100% Independent Self-Contained Runtime (`.NET 8.0 x64` + `SkiaSharp` + `ZXing.Net`):** Migrated from legacy `.NET Framework 4.8` to self-contained `net8.0-windows10.0.19041.0`. The WiX v5 MSI installer now bundles the complete unpacked desktop runtime & native SkiaSharp library (~62 MB MSI, WDAC/AppLocker compliant, zero OS runtime dependencies) alongside a single-file self-contained Portable executable (~74 MB).
- **Mica-Glass Capture Command Dock & Circular Optical Loupe:** Rebuilt the pre-selection HUD with specular glass borders (`GlassBorderBrush`), 41 custom Lucide-style SVG `<Path>` vector icons across the entire app (Dashboard, Sidebar, Capture HUD, Annotation Dock, Setup Wizard, Countdown & Studio Editor — zero legacy MDL2 glyphs), live `0s / 3s / 5s` HUD delay toggle, dashed alignment crosshair hairlines, **Spacebar-to-move selection while dragging**, detached whisper hint pill, and a **132×132 Circular Optical Lens Loupe** with dual-contrast crosshairs and `#HEX · X, Y` capsule readout.
- **Cleaner Updates Navigation & Quick Paste-to-Edit (`Ctrl+V`):** Renamed **Atualizações e Intune** to **Atualizações** / **Atualizações Automáticas** / **Instalação e Diagnóstico** across `pt-BR`, `es-ES`, and `en-US` (keeping all 28 ADMX/ADML policies intact under the hood), added a `PrtSc` badge inside the Sidebar CTA, modernized empty-state cards, and added 1-click **Colar e Editar (`Ctrl+V`)** to open any clipboard image directly in the Studio Editor.

### Added
- **Native In-Process WinRT OCR (`OcrService`):** Replaced slow `powershell.exe` subprocess invocation with direct in-memory `Windows.Media.Ocr.OcrEngine` + `SoftwareBitmap` (< 60 ms, zero PowerShell, AppLocker & Constrained Language Mode safe).
- **Offline QR & Barcode Scanner (`QrCodeService` via `ZXing.Net`):** Instant offline QR/barcode decoding directly from the capture dock and Studio Editor, copying decoded URLs/text to the clipboard.
- **Native SkiaSharp Imaging Engine (`SkiaImageEngine`) & Atlas Studio Editor (`EditorWindow`):** True hardware-quality Gaussian Blur (`SKImageFilter.CreateBlur`), Mosaic Pixelate, interactive **Studio Backdrop Strip** (6 gradient presets: *Obsidian*, *Aurora*, *Oceanic*, *Emerald*, *Sunset*, *Slate*; `0/24/44/68 px` padding; soft Skia drop shadows; optional studio window dots), and modern **WebP** export alongside PNG/JPEG/BMP.
- **Architectural Pixel Ruler (`AnnotationTool.Measure`):** Drag between any two points on screen to measure exact pixel distance with crisp end-caps and a centered `px` badge.
- **CI Visual Regression Gate for Pre-Selection HUD (`capture-hud.png`) & Unit Tests (`SkiaAndStudioTests`):** Automated rendering and verification of the pre-selection capture HUD + circular loupe and Skia/QR/Measure unit tests.

## [1.2.0] - 2026-12-03
### Fixed
- **Multi-Monitor & Mixed-DPI Capture Engine (`MultiMonitorHelper` + `ScreenCaptureService`):** Replaced `GetSystemMetrics(SM_*VIRTUALSCREEN)` with true physical per-monitor enumeration (`EnumDisplayMonitors` + `MONITORINFOEX` + `GetDpiForMonitor`) and `CreateDC("DISPLAY")` per-monitor `BitBlt`. Pinned `CaptureOverlayWindow` and `ColorPickerWindow` directly to exact physical virtual desktop bounds via Win32 `SetWindowPos`, blocking `WM_DPICHANGED` resize jumps and expanding `WM_GETMINMAXINFO` so dual/triple-screen setups with mixed scaling (e.g., 150% laptop + 100% external monitor) render 1:1 with zero distortion and zero half-window offset.
- **Single-Monitor UI Anchoring:** `TopModeBar`, `FloatingToolbar`, `LoupeCard`, and `CountdownOverlayWindow` now center and clamp strictly inside the active monitor under the cursor or selection — never splitting across the bezel between two screens. Added interactive monitor hover/click selection in `Monitor` capture mode when 2+ displays are attached.

### Added
- **3 Corporate Anti-Termination & Persistence ADMX/ADML Policies (28 policies total across `pt-BR`, `es-ES`, `en-US`):**
  - `PreventUserExit`: hides Exit from System Tray, enforces `CloseToTray` & `StartWithWindows`, and blocks unprivileged `Alt+F4` / `--quit`.
  - `EnableWatchdogGuardian` (`WatchdogService`): lightweight mutual-heartbeat companion (`--watchdog`) that restarts the main agent within <1s if forcibly killed in Task Manager / `taskkill`, while standing down cleanly during Windows shutdown, verified auto-updates, or elevated MSI/Intune maintenance.
  - `ProtectProcessDacl`: hardens process DACL to omit `PROCESS_TERMINATE` for standard users while preserving full access for `NT AUTHORITY\SYSTEM` and `Administrators`.
- **Intune Guardian Scheduled Task & MSI Properties:** Added `PREVENTEXIT`, `ENABLEWATCHDOG`, and `PROTECTDACL` MSI properties, elevated SYSTEM `ForceStopRunningInstances` custom action for clean MSI upgrades/uninstalls, and `packaging/intune/Register-AtlasGuardianScheduledTask.ps1`.
- **Executive Fluent UI/UX Polish:** Added crisp `1px` outer window contours (`WindowBorder`), elevated tactile `SecondaryButton` tokens (`ButtonBg` / `ButtonBorder`), 1-click Dashboard timer pills (`0s`/`3s`/`5s`/`10s`), inline `- [ 1 ] +` step stepper, `Cursor` toggle chip, segmented `PT | ES | EN` footer pill + matching bordered theme toggle, active color swatch halo rings, active `S/M/L` stroke toggles, 8 selection corner/midpoint handles, and `"Reselect area (Ctrl+R)"` toolbar action.

## [1.1.0] - 2026-12-03
### Added
- **GitHub Automatic & Silent Updates (`UpdateService`):** SHA-256 verified updates against `SHA256SUMS.txt`, automatic background installer for both MSI (`msiexec /qn`) and portable/per-user copies (atomic `.exe` swap without UAC), plus CLI flags `--update --silent` and `--status`.
- **Interactive MSI Installer Wizard (WiX v5 `WixUI_FeatureTree`):** Branded Atlas artwork, live installation progress bar, selectable *Start automatically with Windows* and *Desktop Shortcut* features, completion screen with *Open and run Atlas ScreenShot now* checkbox and *Finish* button — keeping silent Intune deployment (`/qn`) 100% intact.
- **In-App Graphical & Silent Setup Wizard (`SetupWindow` / `SelfInstallerService`):** `--install`, `--install --silent`, `--uninstall --silent` with progress bar, auto-start toggle, launch-on-finish toggle, and Finish button.
- **25 Enterprise ADMX/ADML Policies (`pt-BR`, `es-ES`, `en-US`):** Added `Cat_UpdatesMaintenance` (`EnableAutoUpdate`, `AutoUpdateMode`, `UpdateCheckIntervalHours`, `UpdateChannel`, `CustomUpdateUrl`) plus `ColorPickerHotkey`, `EnforceWatermark`, `WatermarkTemplate`, and `MaxHistoryItems`.
- **UI Redesign & New Productivity Features:** Frameless Windows 11 `WindowChrome` header with status chips, ambient `SidebarGlow`, shortcut KBD pills on every capture card, dedicated **Updates & Intune** section, **12× Color Picker (`Ctrl+Shift+P`)**, **Presentation Shadow Frame**, **Corporate Watermark**, Intune Proactive Remediation scripts, and `CODE_SIGNING_POLICY.md`.

## [1.0.0] - 2026-12-03
### Added
- **Lightweight native Windows application (`< 1 MB` executable, zero external runtime dependencies)** built on `.NET Framework 4.8` WPF with Per-Monitor V2 DPI awareness.
- **Full PrintScreen replacement** via low-level keyboard hook (`WH_KEYBOARD_LL`) + optional sync with `PrintScreenKeyForSnippingEnabled`, plus 8 configurable global hotkeys.
- **6 capture modes + Delay Timer (`0–30s`)**: Rectangular Area (with 8x pixel magnifier loupe & HEX copy), Circular / Elliptical (transparent PNG), Freeform Lasso, Active/Hovered Window (clean DWM extended frame bounds), Single Monitor, and All Monitors.
- **Complete instant annotation suite**: Esmaecer / Spotlight Dim, Gaussian/Box Blur, Mosaic Pixelate, Arrows, Rectangles, Circles/Ellipses, Lines, Freehand Pen, Highlighter, Text Callouts, and **Sequential Step Markers (`1, 2, 3...`) with custom configurable starting number** both in Settings and live on the capture toolbar.
- **Screenshot HD productivity tools**: Pin to Screen (`Fixar na Tela` always-on-top floating window with mouse-wheel opacity), Offline Windows 10/11 OCR (`Windows.Media.Ocr`), Standalone Editor, Auto-Copy, Auto-Save, and Recent Captures history.
- **Trilingual UI & ADML templates**: Português (Brasil), Español, and English with instant runtime switching.
- **Enterprise MSI installer (WiX v5)** for Microsoft Intune LOB & Win32 silent deployment with public properties (`AUTOSTART`, `REPLACEPRINTSCREEN`, `DEFAULTLANG`, `THEME`, `ACCENT`, `CAPTUREMODE`, `DELAYSECONDS`) and graceful tray shutdown on upgrades/uninstalls.
- **17 Microsoft Intune / GPO ADMX Policies** with `Enforced` and `SeedDefaults` modes.
- **About page** featuring author **Sergio Sant'Ana Júnior** ([LinkedIn](https://www.linkedin.com/in/sergiosantanacloud/)) and official **Jornada 365** branding.
