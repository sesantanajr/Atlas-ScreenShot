<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Modos-de-Captura-e-HUD">🇧🇷 Português (Brasil)</a> · <a href="Modos-de-Captura-Anotaciones-y-Studio">🇪🇸 Español</a>
</p>

# Capture Modes & Mica-Glass HUD

Pressing **`PrintScreen`** (or clicking **New Capture** in the Dashboard) immediately freezes your entire desktop at native 1:1 physical pixel resolution and opens the **Mica-Glass Command Dock**.

![Mica-Glass Capture HUD and Circular Optical Loupe](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/capture-hud.png)

---

## Inside the Pre-Selection Command Dock

At the top of your active monitor, the floating Mica-Glass dock gives you instant access to every tool without leaving the screen:

1. **Mode Pills:** switch instantaneously between **Region**, **Circle**, **Lasso**, **Window**, **Display**, and **All**.
2. **Live Delay Chip (`⏱ 0s`):** click directly in the HUD to cycle between **`0s`**, **`3s`**, and **`5s`** capture delay without returning to Settings.
3. **Eyedropper Button:** copies the hovered `#HEX` color directly to your clipboard (same as pressing **`C`**).
4. **Close Button (`×` / `Esc`):** cancels the capture cleanly.
5. **Whisper Hint Pill:** floating below the dock with real-time keyboard reminders.

---

## The 6 Capture Modes + Color Picker

| Mode | Default Shortcut | Best For |
| --- | --- | --- |
| **Rectangular Area (`Region`)** | `PrintScreen` / `Ctrl+Shift+S` | Everyday screenshots with precision circular loupe, alignment hairlines, and 8 circular handles |
| **Circular / Elliptical (`Circular`)** | `Ctrl+Shift+C` | Round avatars, badges, or spotlight cutouts exported as transparent PNGs (hold **`Shift`** for a perfect circle) |
| **Freeform Lasso (`Freeform`)** | HUD Pill / Dashboard | Drawing custom freehand outlines around irregular UI elements |
| **Window (`Window`)** | `Alt+PrintScreen` | Auto-detects the window under your cursor using clean DWM frame bounds (no excess invisible drop-shadow padding) |
| **Single Monitor (`Monitor`)** | `Ctrl+Alt+PrintScreen` | Captures one full display; on 2+ monitors, simply hover over the target screen and click |
| **All Monitors (`FullScreen`)** | `Ctrl+PrintScreen` | Captures the complete virtual desktop across multi-monitor workspaces |
| **Color Picker** | `Ctrl+Shift+P` | Dedicated 140×140 Circular Optical Loupe: **left-click** copies `#HEX`, **right-click** copies `rgb(r, g, b)` |

---

## Pro Selection Tricks

- **Circular Optical Loupe (`132×132`):** magnifies pixels under your cursor with dual-contrast optical crosshairs (visible on both bright white and pitch-black backgrounds) plus a `#HEX · X, Y` readout capsule.
- **Dashed Alignment Hairlines:** subtle horizontal and vertical dashed guides span the active monitor so you can align edges pixel-by-pixel before dragging.
- **Hold `Space` While Dragging:** started your selection rectangle slightly off-target? Keep holding the mouse button, hold **`Space`**, and slide the entire box into place without restarting!
- **Hold `Shift` While Dragging:** locks aspect ratio to a perfect **1:1 square** (Region mode) or **perfect circle** (Circular mode).
- **Press `C` Anytime Before Locking:** instantly copies the exact `#HEX` color under the optical reticle.
- **Wrong Selection? Press `Ctrl+R`:** clicks *Reselect area* on the annotation dock so you can immediately draw a new box on the same frozen screen.

---

## Multi-Monitor & Mixed-DPI Precision

Atlas ScreenShot uses a native Per-Monitor V2 DPI engine (`EnumDisplayMonitors` + per-monitor `BitBlt` + Win32 `SetWindowPos`):
- Works seamlessly on mixed-scaling setups (for example, a 150% laptop screen next to a 100% external 4K/FHD monitor) with **zero stretching or half-screen offset**.
- Floating toolbars, countdown pills, and the circular loupe automatically anchor inside the monitor where your cursor is located — never splitting across the bezel between two screens.

### Next Step
Learn how to annotate, blur, measure, scan OCR/QR, and frame captures in **[Annotations, Studio Editor, OCR & QR](Annotations-Studio-OCR-and-QR)**.
