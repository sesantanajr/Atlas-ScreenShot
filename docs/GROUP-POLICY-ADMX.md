# Policy reference (ADMX, Group Policy and Intune)

49 policies, 67 registry values, template revision 2.0. The templates are in [`packaging/admx`](../packaging/admx), in the `-admx-policies.zip` package of each release and in `C:\Program Files\Atlas ScreenShot\Policies`, with texts in English, Portuguese and Spanish.

- **Computer:** `HKLM\Software\Policies\AtlasScreenShot`
- **User:** `HKCU\Software\Policies\AtlasScreenShot`

Every policy exists on both sides. A change applies at once, without restarting the program. How to import the templates: [INTUNE-DEPLOYMENT.md](INTUNE-DEPLOYMENT.md#policies).

## Which value wins

| Order | Source | Where |
| --- | --- | --- |
| 1 | Computer policy | `HKLM\Software\Policies\AtlasScreenShot` |
| 2 | User policy | `HKCU\Software\Policies\AtlasScreenShot`, only for what the computer does not define |
| 3 | Choice of the person | `%APPDATA%\AtlasScreenShot\settings.json` |
| 4 | Installer options | `HKLM\Software\AtlasScreenShot\Defaults`. Starting values for people without a `settings.json` |
| 5 | Default of the program | |

`PrimaryPrintHotkeyPreset` and `PrimaryPrintHotkey` count as one setting: a computer value for either one replaces both user values.

## What a policy means

`PolicyEnforcementMode` (`DWORD`), at the top of the tree:

| Value | Meaning |
| --- | --- |
| `0` (default) | Policies win over the person, and their controls are locked |
| `1` | Policies are only starting values. The shortcut policies, `ProtectionProfile`, `PreventUserExit`, `EnableWatchdogGuardian` and `ProtectProcessDacl` are still enforced |
| `2` | As `0`, and people only see the capture page (kiosk). Applies while at least one other policy is defined |

In the tables below, a `DWORD` without values is `1` (enabled) or `0` (disabled).

## Capture and shortcuts

| Registry value | Type | Values | Effect |
| --- | --- | --- | --- |
| `ReplacePrintScreen` | `DWORD` | | Captures with Print Screen, instead of the Windows Snipping Tool |
| `ForcePrintScreenKey` | `DWORD` | | Print Screen always captures, even when the main shortcut is another combination |
| `AllowPrintScreenFallbacks` | `DWORD` | | Understands `Fn+Print` and keyboards that only report the key when it is released. Default `1` |
| `InterceptWinShiftS` | `DWORD` | | Also captures with `Win+Shift+S`, for laptops where `Fn+Print` sends it |
| `LockHotkeys` | `DWORD` | | Nobody can change the shortcuts |
| `PrimaryPrintHotkeyPreset` | `SZ` | `PrintScreen`, `Fn+PrintScreen`, `Ctrl+Shift+S`, `Ctrl+Shift+P`, `F12`, `F10`, `Alt+PrintScreen`, `Ctrl+PrintScreen`, `Shift+PrintScreen`, `Custom` | Main shortcut. `Fn+PrintScreen` also turns on the three laptop options above that are not defined |
| `PrimaryPrintHotkey` | `SZ` | For example `Ctrl+Alt+K` | Main shortcut when the preset is `Custom` or not defined |
| `RegionHotkey` | `SZ` | Default `Ctrl+Shift+S` | Capture an area |
| `CircularHotkey` | `SZ` | Default `Ctrl+Shift+C` | Capture a circle |
| `FreeformHotkey` | `SZ` | Default `Ctrl+Shift+L` | Capture a freeform area |
| `RepeatLastRegionHotkey` | `SZ` | Default `Ctrl+Shift+R` | Repeat the last area |
| `WindowHotkey` | `SZ` | Default `Alt+PrintScreen` | Capture a window |
| `MonitorHotkey` | `SZ` | Default `Ctrl+Alt+PrintScreen` | Capture one screen |
| `FullScreenHotkey` | `SZ` | Default `Ctrl+PrintScreen` | Capture all screens |
| `DelayedCaptureHotkey` | `SZ` | Default `Ctrl+Shift+D` | Capture with a delay |
| `QuickOcrHotkey` | `SZ` | Default `Ctrl+Shift+O` | Copy text from the screen |
| `ColorPickerHotkey` | `SZ` | Default `Ctrl+Shift+P` | Color picker |
| `OpenAppHotkey` | `SZ` | Default `Ctrl+Shift+A` | Open the main window |
| `DefaultCaptureMode` | `SZ` | `Region`, `Circular`, `Window`, `Monitor`, `FullScreen`, `Freeform` | Mode of the main shortcut |
| `DefaultDelaySeconds` | `DWORD` | `0` to `30` | Delay before a capture |
| `PostCaptureWorkflow` | `SZ` | `Annotate`, `QuickCopy`, `QuickSaveAndCopy`, `OpenStudio` | What happens after the selection: show the tools, copy, save and copy, open the editor |

If a policy shortcut and a personal one are the same combination, the policy wins. Two policies with the same combination are a mistake in the configuration; the first one wins. The page **Shortcuts** marks the conflict.

## Appearance and language

| Registry value | Type | Values | Effect |
| --- | --- | --- | --- |
| `AppThemeMode` | `SZ` | `System`, `Dark`, `Light` | Theme |
| `ThemeAccentPreset` | `SZ` | `#3B82F6`, `#06B6D4`, `#D99B26`, `#10B981`, `#8B5CF6`, `#EF4444`, `#F43F5E`, `#6366F1`, `#F97316`, `#64748B` | Accent color, from a list |
| `ThemeAccentColor` | `SZ` | `#RRGGBB` | Any accent color. Wins over the list |
| `AppLanguage` | `SZ` | `Auto`, `en-US`, `pt-BR`, `es-ES` | Language |
| `DefaultStudioBackdrop` | `SZ` | `None`, `Obsidian`, `Aurora`, `Oceanic`, `Emerald`, `Sunset`, `Slate` | Background of the frame in the editor |
| `ShowMagnifierLoupe` | `DWORD` | | Loupe during the selection |
| `ShowCrosshairGuides` | `DWORD` | | Guide lines during the selection |
| `PlayCaptureSound` | `DWORD` | | Sound when a capture is done |

## Startup and files

| Registry value | Type | Values | Effect |
| --- | --- | --- | --- |
| `StartWithWindows` | `DWORD` | | Starts with Windows, in the tray |
| `AutoCopyToClipboard` | `DWORD` | | Every capture goes to the clipboard |
| `AutoSaveCaptures` | `DWORD` | | Every capture is saved |
| `DefaultSaveFolder` | `SZ` | Path, with variables such as `%OneDriveCommercial%` | Folder of the captures |
| `DefaultFileNamePattern` | `SZ` | `{company}`, `{user}`, `{machine}`, `{date}`, `{time}`, `{seq}` | Name of the files |
| `DefaultImageFormat` | `SZ` | `PNG`, `WEBP`, `JPEG`, `BMP` | Format of the files. WebP is lossless |
| `JpegQuality` | `DWORD` | `50` to `100` | Quality of JPEG files. Default `94` |

## Markup and data protection

| Registry value | Type | Values | Effect |
| --- | --- | --- | --- |
| `DisableSaveToDisk` | `DWORD` | | Clipboard only: no saving, no folder and no dragging to other programs |
| `DisableOcr` | `DWORD` | | No copying of text from the screen |
| `DisableQrScanner` | `DWORD` | | No reading of QR codes and barcodes |
| `DisablePinToScreen` | `DWORD` | | No pinned pictures |
| `EnforceWatermark` | `DWORD` | | Watermark on every capture |
| `WatermarkTemplate` | `SZ` | `{company}`, `{user}`, `{machine}`, `{date}`, `{time}` | Text of the watermark. Default `{user} · {machine} · {date} {time}` |
| `MaxHistoryItems` | `DWORD` | `0` to `100` | Recent captures kept in memory. Default `24` |
| `DefaultStepStartNumber` | `DWORD` | `1` to `999` | First number of the numbered steps |
| `DefaultStrokeColor` | `SZ` | `#RRGGBB` | Starting color of the tools |
| `DefaultStrokeThickness` | `DWORD` | `1` to `12` | Starting thickness of the tools |
| `BeautyFrameByDefault` | `DWORD` | | Uses the frame in every new capture in the editor |
| `BlurStrength` | `DWORD` | `4` to `28` | Strength of blur and pixelation |
| `DimOpacityPercent` | `DWORD` | `20` to `85` | Darkness around the spotlight |

> Blur and pixelation are not a protection: they can be reversed. Tell people to use the redaction tool (`K`), which removes the pixels.

## Updates

| Registry value | Type | Values | Effect |
| --- | --- | --- | --- |
| `EnableAutoUpdate` | `DWORD` | | `0` turns every check off |
| `AutoUpdateMode` | `SZ` | `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` | Installs silently, only tells, only when asked, never. Default `AutoInstall` |
| `UpdateCheckIntervalHours` | `DWORD` | `1` to `720` | Hours between checks. Default `24` |
| `CustomUpdateUrl` | `SZ` | `owner/repository` or `https://…` | Another source: a fork on GitHub or [your own server](INTUNE-DEPLOYMENT.md#your-own-update-server) |

Set them for the **computer**. In MSI installations a task of the system does the update, and it reads only `HKLM`: user policies cannot change what it installs or where it comes from.

## Protection of the program

| Registry value | Type | Values | Effect |
| --- | --- | --- | --- |
| `ProtectionProfile` | `DWORD` | `0`, `1`, `2` | `0`: none. `1`: no way to exit, starts with Windows, icon always visible. `2`: the same, plus the two items below |
| `PreventUserExit` | `DWORD` | | No way to exit. Without profile `1`, it also turns on the next two |
| `EnableWatchdogGuardian` | `DWORD` | | A second process reopens the program when it is ended |
| `ProtectProcessDacl` | `DWORD` | | People without administrator rights cannot end the task |
| `AlwaysShowTrayIcon` | `DWORD` | | Keeps the icon out of the hidden icons menu |

A value for a single item wins over the profile. What this does and does not prevent: [ENTERPRISE-HARDENING.md](ENTERPRISE-HARDENING.md).

## Your brand

| Registry value | Type | Values | Effect |
| --- | --- | --- | --- |
| `CompanyName` | `SZ` | | Name at the top of the window and in the tray, and the `{company}` token |
| `CustomAppSubtitle` | `SZ` | | Line below the name |
| `CustomLogoPath` | `SZ` | Local path, with variables | Logo in PNG, JPEG or ICO, up to 5 MB. Network paths are ignored. Keep it in a folder that only administrators can change |
| `CustomSupportLabel` | `SZ` | | Text of the support button |
| `CustomSupportUrl` | `SZ` | `https:`, `http:` or `mailto:` | Address of the support button |
| `TrayClickAction` | `SZ` | `StartCapture`, `OpenHub`, `QuickOcr`, `RepeatLastRegion` | Click on the tray icon: capture, open the window, copy text, repeat the last area |
| `HideUpdateSettings` | `DWORD` | | Hides the update options |
| `HideAboutSection` | `DWORD` | | Hides the About page |

## Coming from the 1.x templates

Nothing has to change. Revision 2.0 keeps every policy, value and category of revision 1.26; only the texts are clearer. In Intune, an imported ADMX with profiles in use cannot be replaced: keep the old one, or import the new one after removing the profiles.

`UpdateChannel`, removed in 1.2.6, is still ignored.
