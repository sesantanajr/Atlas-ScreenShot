<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Atalhos-Configuracoes-e-Atualizacoes">🇧🇷 Português (Brasil)</a> · <a href="Atajos-Actualizaciones-e-Intune-ADMX">🇪🇸 Español</a>
</p>

# Shortcuts, Settings & Automatic Updates

Everything in Atlas ScreenShot is customizable from the left navigation sidebar — and every change applies immediately in real time without restarting the application.

---

## Global Hotkeys & PrintScreen Replacement

Navigate to **Hotkeys** to view or remap all 9 global shortcuts. Click any shortcut box, press your desired key combination, or press **`Backspace`** to clear it.

![Hotkeys and PrintScreen Settings](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/settings-hotkeys.png)

| Setting | Default Shortcut |
| --- | --- |
| Primary hotkey (uses default capture mode) | `PrintScreen` |
| Capture rectangular area | `Ctrl+Shift+S` |
| Capture circular area | `Ctrl+Shift+C` |
| Capture window | `Alt+PrintScreen` |
| Capture single monitor | `Ctrl+Alt+PrintScreen` |
| Capture all screens | `Ctrl+PrintScreen` |
| Capture with delay timer | `Ctrl+Shift+D` |
| Open Color Picker (`#HEX` / `RGB`) | `Ctrl+Shift+P` |
| Open Atlas ScreenShot dashboard | `Ctrl+Shift+A` |

> **PrintScreen Replacement:** When enabled, Atlas ScreenShot synchronizes Windows' `PrintScreenKeyForSnippingEnabled` setting and intercepts `PrintScreen` at the low-level input hook before Windows Snipping Tool runs. Disabling the toggle restores your previous Windows setting automatically.

---

## Capture, Delay Timer & Auto-Save

Navigate to **Capture & Timer** to configure default behavior:

![Capture Settings](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/settings-capture.png)

- **Default Capture Mode:** choose which mode opens when pressing `PrintScreen`.
- **Default Delay (`0s – 30s`):** use 2s–10s to open dropdown menus or tooltips before the screen freezes. You can also switch between `0s / 3s / 5s / 10s` in 1 click on the Dashboard or `0s / 3s / 5s` right inside the Capture HUD.
- **Auto-Copy & Auto-Save:** copy every finished capture automatically to the clipboard and/or save directly to disk.
- **Save Folder:** supports Windows environment variables such as `%USERPROFILE%\Pictures\Atlas ScreenShot` or `%OneDriveCommercial%\Pictures\Screenshots`.
- **Filename Pattern Tokens:** `{date}`, `{time}`, and `{seq}` (default: `Atlas_{date}_{time}_{seq}`).
- **Default Format:** `PNG`, `WebP`, `JPEG`, or `BMP`.

---

## Appearance, Themes & Languages

- **3 Languages in Real Time:** switch instantaneously between **English (`EN`)**, **Português (Brasil) (`PT`)**, and **Español (`ES`)** from the bottom-left pill in the sidebar or under **Appearance & Startup**.
- **Themes:** choose **Dark (Obsidian-Graphite)**, **Light (Alabaster)**, or **Follow Windows theme** (or toggle instantly with the Sun/Moon icon in the sidebar footer).
- **Accent Color:** pick from 6 harmonious studio presets (default Indigo-Sapphire `#4F6BF6`) or enter any custom `#RRGGBB` code.
- **Startup & Tray:** toggle *Start automatically with Windows*, *Start minimized in system tray*, *Keep running in system tray on close*, and *Show notifications*.

---

## Automatic Updates (GitHub Releases + SHA-256)

Navigate to **Updates** to check for new versions or configure automatic update behavior:

![Automatic Updates](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/updates-intune.png)

- **Cryptographic Verification:** before installing any update, Atlas ScreenShot downloads `SHA256SUMS.txt` from the GitHub Release and verifies the exact SHA-256 hash of the downloaded package.
- **Safe UAC Handling (`v1.2.1+`):**
  - On standard desktop sessions (MSI installed in `Program Files`), background checks notify you cleanly when an update is ready. Clicking **Update now** requests a single Windows UAC prompt and runs a smooth passive upgrade — if you cancel UAC, the app stays open without restarting.
  - When running elevated (`SYSTEM` / Admin / Intune `--update --silent`) or in Portable/Per-User mode, updates install silently without interrupting your workflow.
- **Update Modes:** `AutoInstall`, `NotifyOnly`, `ManualOnly`, or `Disabled` (fully governable via ADMX).

### Next Step
Deploying to an enterprise fleet? See **[Enterprise Intune & 28 ADMX Policies](Enterprise-Intune-and-ADMX-Policies)**.
