<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Modos-de-Captura-e-HUD">🇧🇷 Português (Brasil)</a> · <a href="Modos-de-Captura-y-HUD">🇪🇸 Español</a>
</p>

> [Wiki Home](Home) › **Capture modes and HUD**

# Capture modes and HUD

How to start a capture, pick a mode and fine-tune the area before you release the mouse.

Press **`PrintScreen`**. Atlas freezes every monitor at its real pixel size and shows the **capture HUD** on the monitor under your cursor. Drag to select. Press `Esc` to cancel at any time.

![Capture HUD with the circular loupe](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/capture-hud.png)

## Capture modes

| Mode | Default shortcut | What it does |
| --- | --- | --- |
| Region | `PrintScreen`, `Ctrl+Shift+S` | Drag a rectangle. `PrintScreen` uses your *default capture mode*, which is Region unless you change it |
| Circle | `Ctrl+Shift+C` | Circle or ellipse with transparent corners. Hold `Shift` for a perfect circle |
| Lasso (freeform) | `Ctrl+Shift+L` | Draw any outline around the area |
| Window | `Alt+PrintScreen` | Hover a window and click. The capture uses the window's visible frame |
| Display (one monitor) | `Ctrl+Alt+PrintScreen` | Hover the monitor you want and click |
| All | `Ctrl+PrintScreen` | All monitors in one image |
| Last area | `Ctrl+Shift+R`, or `R` in the HUD | Re-captures the exact coordinates of your previous region |
| Delayed capture | `Ctrl+Shift+D` | Default mode after a countdown of at least 3 seconds. Use it to open menus and tooltips first |
| Direct OCR | `Ctrl+Shift+O` | Drag over text to copy it to the clipboard. See [OCR](Annotations-Studio-OCR-and-QR#ocr-and-qr) |
| Color picker | `Ctrl+Shift+P` | Click to copy `#HEX`, right-click to copy `rgb(r, g, b)`, `Esc` to cancel |

All shortcuts can be changed in the **Shortcuts** tab ([details](Shortcuts-Settings-and-Updates#shortcuts)).

## The HUD

| Control | Use |
| --- | --- |
| Mode pills: Region, Circle, Lasso, Window, Display, All | Switch mode without leaving the capture. Keys `1` to `6` do the same, in that order |
| OCR pill | Switches to direct OCR. Key `O` |
| Delay chip | Click to cycle the delay `0s` → `3s` → `5s` → `0s` |
| Eyedropper | Copies the `#HEX` color under the cursor. Key `C` |
| Close | Cancels the capture. Key `Esc` |

Other HUD keys: `R` snaps to the last area, `L` shows or hides the magnifier loupe, `G` shows or hides the alignment guides. The loupe and the guides can also be turned off in Settings › Identity, Tray & HUD.

## Precision tips

| To... | Do this |
| --- | --- |
| Move the selection while you drag | Hold `Space` |
| Get a perfect square or circle | Hold `Shift` while dragging |
| Copy the color under the cursor | Press `C` |
| Copy at once when you release | Hold `Ctrl` when you release the mouse |
| Open the annotation bar even if your workflow skips it | Hold `Alt` when you release the mouse |
| Resize after selecting | Drag one of the 8 handles (not for Circle and Lasso) |
| Move the selection after selecting | Hold `Alt` and drag |
| Nudge by 1 px or 10 px | Arrow keys, or `Ctrl` + arrow keys |
| Resize with the keyboard | `Shift` + arrow keys |
| Start the selection again on the same frozen screen | `Ctrl+R` |

The loupe is a 132 × 132 circular magnifier that shows the `#HEX` color and the pointer coordinates.

## What happens when you release the mouse

This depends on your **post-capture workflow**. Pick it on the Capture tab (**After capture** row) or in Settings.

| Workflow | Result |
| --- | --- |
| Annotate (default) | The annotation bar opens next to the selection |
| Copy | Copies the image to the clipboard |
| Save | Saves to your save folder and copies |
| Studio | Opens the image in the [Studio editor](Annotations-Studio-OCR-and-QR#studio-editor) |

`Ctrl` on release always copies at once. `Alt` on release always opens the annotation bar. The *Save* workflow is hidden when a policy blocks saving to disk.

## Several monitors and mixed scaling

Atlas is per-monitor DPI aware. It reads each monitor at its own pixel size, so a 150% laptop screen next to a 100% external monitor gives sharp captures. The *Include mouse pointer* option (**Cursor** on the Capture tab) adds the pointer to captures.

---

| Previous | Home | Next |
| :--- | :---: | ---: |
| [← Getting started and installation](Getting-Started-and-Installation) | [Wiki Home](Home) | [Annotations, Studio, OCR and QR →](Annotations-Studio-OCR-and-QR) |
