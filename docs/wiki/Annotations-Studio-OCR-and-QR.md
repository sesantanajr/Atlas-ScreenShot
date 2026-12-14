<p align="center">
  <strong>🇺🇸 English</strong> · <a href="Anotacoes-Editor-Studio-OCR-e-QR">🇧🇷 Português (Brasil)</a> · <a href="Anotaciones-Editor-Studio-OCR-y-QR">🇪🇸 Español</a>
</p>

> [Wiki Home](Home) › **Annotations, Studio, OCR and QR**

# Annotations, Studio, OCR and QR

Mark up a capture, hide private data, give it a polished frame, copy text out of it and read QR codes. OCR and QR scanning work offline: no image leaves your PC.

## Annotation bar

After you select an area, the annotation bar floats next to it (when your [post-capture workflow](Capture-Modes-and-HUD#what-happens-when-you-release-the-mouse) is *Annotate*, the default). Press the letter shown below to pick a tool. The same keys work in the Studio editor.

![Annotation bar](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/capture-editor.png)

| Key | Tool | Notes |
| --- | --- | --- |
| `V` | Select / Move | Click an item to move or resize it. `Delete` or `Backspace` removes it |
| `A` | Arrow | |
| `R` | Rectangle | |
| `E` | Ellipse | |
| `L` | Line | |
| `P` | Freehand pen | |
| `H` | Highlighter | Translucent marker |
| `T` | Text | |
| `S` | Step markers 1, 2, 3... | Auto-numbered badges. Set the start number in the toolbar (**Start #**). The reset button restarts the count |
| `M` | Ruler | Drag between two edges to show the distance in pixels |
| `D` | Dim (spotlight) | Dims everything outside the areas you draw |
| `B` | Blur | Gaussian blur to hide tokens, passwords and personal data |
| `X` | Pixelate | Blocky mosaic for the same purpose |
| `O` | OCR | Copies the text found in the image |
| `Q` | QR / barcode | Decodes the code and copies the result |

Colors and thickness: pick one of the swatches, and the thickness `S`, `M` or `L`. Defaults (color, thickness, blur strength, dim opacity, first step number) are in **Settings › Capture & Style**. Blur strength goes from 4 to 28 (default 14). Dim opacity goes from 20% to 85% (default 55%).

| Action | Keys |
| --- | --- |
| Undo / redo | `Ctrl+Z` / `Ctrl+Y` |
| Copy to clipboard | `Enter` (or `Ctrl+C`) |
| Save | `Ctrl+S`. Formats: PNG, WebP, JPEG, BMP |
| Select a new area | `Ctrl+R` |
| Cancel | `Esc` |

The bar also has **Pin to screen**, **Open in editor** and two chips: **Studio Frame** (a presentation frame with a shadow) and **Watermark**.

## Studio editor

The Studio editor is a full window for one image. Open it from the annotation bar, from the *Studio* workflow, from **Edit** on a recent capture, or with `Ctrl+V` on the Capture tab to edit an image you already copied (**Paste & Edit**).

![Studio editor](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/studio-editor.png)

| Option | Choices |
| --- | --- |
| Backdrop | None, Obsidian, Aurora, Oceanic, Emerald, Sunset, Slate. The default can be set in Settings or by policy |
| Padding | 0, 24, 44 or 68 px |
| Window header | Adds window-style dots at the top |
| Watermark | Stamps text from a template. Tokens: `{company}`, `{user}`, `{machine}`, `{date}`, `{time}`. Default template: `{user} · {machine} · {date} {time}`. A policy can force it |
| Zoom | `Ctrl` + mouse wheel, or the `-`, `100%` and `+` buttons |
| Stroke | `S`, `M`, `L` and the color swatches in the toolbar |

Press `O` or `Q` in Studio to open the **inspector drawer** at the side. It shows the text or the code result without blocking your work. `Esc` closes it.

## OCR and QR

| | OCR | QR and barcodes |
| --- | --- | --- |
| Engine | Windows built-in OCR (`Windows.Media.Ocr`) | ZXing.Net |
| Where | `Ctrl+Shift+O` on the screen, the **Screen OCR** button on the Capture tab, `O` on a capture, in Studio or on a pinned image | `Q` on a capture or in Studio |
| Result | The text is copied to the clipboard | The decoded content is copied to the clipboard |
| Needs | A Windows OCR language pack ([check](Troubleshooting-and-FAQ#ocr-finds-no-text)) | Nothing |
| Can be disabled by policy | `DisableOcr` | `DisableQrScanner` |

To copy text from anything on screen, press `Ctrl+Shift+O` and drag over it. No annotation step is involved.

## Pin to screen

Pins a capture as a small always-on-top card, handy as a reference.

| To... | Do this |
| --- | --- |
| Move it | Drag |
| Change opacity (25% to 100%) | Mouse wheel |
| Zoom (50% to 250%) | `Ctrl` + mouse wheel |
| Copy the text on it | `O`, or the right-click menu |
| Close it | `Esc`, or double-click |

The right-click menu also copies or saves the image. *Save* is hidden when a policy blocks saving to disk. Pinning can be disabled with `DisablePinToScreen`.

---

| Previous | Home | Next |
| :--- | :---: | ---: |
| [← Capture modes and HUD](Capture-Modes-and-HUD) | [Wiki Home](Home) | [Shortcuts and settings →](Shortcuts-Settings-and-Updates) |
