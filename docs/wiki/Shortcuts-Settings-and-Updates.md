<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Atalhos-Configuracoes-e-Atualizacoes">🇧🇷 Português (Brasil)</a> · <a href="Atajos-Configuracion-y-Actualizaciones">🇪🇸 Español</a>
</p>

> [Wiki Home](Home) › **Chapter 4: Shortcuts, Settings & Automatic Updates**

# 4. Shortcuts, Settings & Automatic Updates

Every setting in Atlas ScreenShot takes effect live in real time — no restart required.

---

## Global Hotkeys & PrintScreen Replacement

Open **Hotkeys** in the sidebar to remap any of the 9 global shortcuts. Click a box and press your new combination, or press **`Backspace`** to unbind it.

![Global Hotkeys Settings](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/settings-hotkeys.png)

| Action | Default Shortcut |
| --- | --- |
| Primary capture (default mode) | `PrintScreen` |
| Capture rectangular area | `Ctrl+Shift+S` |
| Capture circular area | `Ctrl+Shift+C` |
| Capture window | `Alt+PrintScreen` |
| Capture single monitor | `Ctrl+Alt+PrintScreen` |
| Capture all screens | `Ctrl+PrintScreen` |
| Capture with delay timer | `Ctrl+Shift+D` |
| Open Color Picker (`#HEX` / `RGB`) | `Ctrl+Shift+P` |
| Open Atlas ScreenShot dashboard | `Ctrl+Shift+A` |

> [!NOTE]
> Enabling **Replace default Windows PrintScreen key** synchronizes `PrintScreenKeyForSnippingEnabled` and hooks `VK_SNAPSHOT` before Windows Snipping Tool runs. Disabling the switch restores your original Windows setting cleanly.

---

## Capture Modes, Delay Timer & Auto-Save

![Capture & Output Settings](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/settings-capture.png)

- **Default Capture Mode & Delay (`0s–30s`):** use 2s–10s delays to expand menus or tooltips before freezing the screen.
- **Auto-Copy & Auto-Save:** automatically copy every completed capture to the clipboard and/or write it straight to disk.
- **Smart Save Path:** expands Windows environment variables such as `%USERPROFILE%\Pictures\Atlas ScreenShot` or `%OneDriveCommercial%\Pictures\Screenshots`.
- **Filename Tokens:** `{date}`, `{time}`, `{seq}` (default: `Atlas_{date}_{time}_{seq}`).
- **Default Format:** `PNG`, `WebP`, `JPEG`, or `BMP`.

---

## Appearance, Themes & Instant Languages

- **3 Live Languages:** switch anytime between **English (`EN`)**, **Português (`PT`)**, and **Español (`ES`)** from the bottom-left pill in the sidebar.
- **Themes:** **Dark (Obsidian-Graphite)**, **Light (Alabaster)**, or **Follow Windows theme** (quick Sun/Moon button in the sidebar footer).
- **Accent Color:** 6 harmonious studio presets (default `#4F6BF6`) or any custom `#RRGGBB` hex code.

---

## Cryptographic GitHub Automatic Updates (SHA-256)

Open **Updates** in the sidebar to inspect your current version, run on-demand checks, or adjust automatic update policies:

![Automatic Updates Screen](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/updates-intune.png)

```mermaid
flowchart TD
  A["Check GitHub Releases<br/>(Redirect + API Fallback)"] --> B["Download Package &amp;<br/>Verify SHA256SUMS.txt"]
  B --> C{"MSI Install &amp;<br/>Standard User?"}
  C -- "Yes" --> D["Notify User • Click Update Now<br/>UAC Prompt (/passive) • Safe if Cancelled"]
  C -- "No (Elevated / SYSTEM / Portable)" --> E["Pause Watchdog Maintenance Window<br/>Silent Install (/qn or Atomic Swap)"]
  D --> F["Relaunch Quietly in System Tray"]
  E --> F
```

> [!TIP]
> **Zero Restart Loops (`v1.2.1+`):** On standard user sessions with a `Program Files` MSI install, background update checks never close the running app without UAC — they notify you cleanly and apply via UAC only when you click **Update now**.

---

| Previous | Home | Next |
| :--- | :---: | ---: |
| [← 3. Annotations, Studio, OCR & QR](Annotations-Studio-OCR-and-QR) | [Wiki Home](Home) | [5. Enterprise Intune & ADMX →](Enterprise-Intune-and-ADMX-Policies) |
