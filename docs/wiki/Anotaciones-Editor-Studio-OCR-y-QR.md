<p align="center">
  <a href="Annotations-Studio-OCR-and-QR">🇺🇸 English</a> · <a href="Anotacoes-Editor-Studio-OCR-e-QR">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Inicio de la Wiki](Inicio-ES) › **Capítulo 3: Anotaciones, Editor Studio, OCR y QR**

# 3. Anotaciones, Editor Studio, OCR y Lector QR

Al confirmar tu selección aparece la **Barra Flotante Studio** — equipada con iconos SVG nítidos, procesamiento nativo **SkiaSharp**, **OCR WinRT offline** y decodificador **`ZXing.Net`**.

![Barra Flotante Studio y Anotaciones](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/capture-editor.png)

---

## Fila 1 — Herramientas de Anotación y Acciones Inteligentes

### Foco, Privacidad y Precisión High-DPI 1:1 (`v1.2.3`)
- **Precisión Física 1:1 (`100%–250%` DPI):** en `v1.2.3`, las coordenadas lógicas WPF se escalan automáticamente a píxeles físicos reales — garantizando desenfoques, focos, flechas y etiquetas nítidas en monitores 4K y portátiles con escala de 125%, 150% o 200%.
- **Seleccionar / Mover / Eliminar:** selecciona y reubica cualquier flecha, forma, paso o texto ya colocado (`Supr` o `Retroceso` elimina el elemento seleccionado; mantén `Alt + Arrastrar` para desplazar el área recortada).
- **Atenuar / Foco (*Spotlight*):** resalta una o más regiones iluminadas atenuando suavemente el resto (opacidad configurable por usuario o directiva ADMX).
- **Desenfoque Gaussiano (`SkiaSharp`):** aplica `SKImageFilter.CreateBlur` real para ocultar contraseñas, tokens y datos privados (intensidad gobernable vía ADMX).
- **Pixelar (Mosaico):** ofuscación limpia en bloques.

### Dibujo Vectorial y Regla de Píxeles (`px`)
- **Flecha, Rectángulo, Elipse y Línea:** objetos vectoriales en 9 colores y 3 grosores (**`S` / `M` / `L`**).
- **Regla Arquitectónica (`Measure`):** arrastra entre dos puntos para mostrar la distancia exacta en píxeles con etiqueta central **`px`**.
- **Lápiz, Resaltador y Texto:** trazo libre, resaltado translúcido y etiquetas legibles sobre cualquier fondo.

### Pasos Secuenciales (`1, 2, 3...`) con Inicio Configurable
Pulsa **`1·2`** para colocar marcadores numerados consecutivos:
- Ajusta el número inicial al instante en **`Inicio #: - [ 6 ] +`** (por ejemplo, empezar en **`3`** para continuar una guía con `3, 4, 5...`).
- Al deshacer (`Ctrl+Z`), el contador retrocede automáticamente; **`↻`** reinicia al valor predeterminado.

> [!IMPORTANT]
> **Inteligencia 100% Offline:** Tanto el **OCR** (`Windows.Media.Ocr`, `< 60 ms`, sin `powershell.exe`) como el **Lector QR / Barras** (`ZXing.Net`) funcionan completamente en memoria local.

---

## Atlas Studio sin Bordes, OCR Directo (`Ctrl+Shift+O`) y Pegar (`Ctrl+V`)

<p align="center">
  <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/studio-editor.png" alt="Atlas Studio sin Bordes con Fondo Aurora y Panel OCR Inline" width="100%">
</p>

> [!TIP]
> Presiona **`Ctrl+Shift+O`** para arrastrar sobre cualquier texto en pantalla y copiarlo al instante mediante OCR WinRT offline (`< 60 ms`). ¿Ya tienes una imagen en el portapapeles? Presiona **`Ctrl+V`** en el Hub para abrirla directamente en **Atlas Studio**.

| Opción | Opciones Disponibles |
| --- | --- |
| **Fondos Degradados** | `Ninguno`, `Obsidian`, `Aurora`, `Oceanic`, `Emerald`, `Sunset`, `Slate` (configurable vía ADMX) |
| **Margen (Padding)** | `0 px`, `24 px`, `44 px`, `68 px` |
| **Barra de Ventana Studio (`v1.2.3`)** | Selector de grosor **`S` / `M` / `L`**, puntos estilo estudio, Zoom **`Ctrl + Rueda`** (`- / 100% / +`), atajos **`O`** (OCR) / **`Q`** (QR) y sombra Skia realista |
| **Fijar en Pantalla (`Pin`)** | Flota siempre encima (`Ctrl + Rueda` zoom `50%–250%`, rueda ajusta opacidad, tecla `O` extrae OCR rápido, exporta `PNG`/`WebP`/`JPEG`) |
| **Formatos de Exportación** | `PNG`, **`WebP`** (`50–100%`), `JPEG`, `BMP` |

---

| Anterior | Inicio | Siguiente |
| :--- | :---: | ---: |
| [← 2. Modos de Captura y HUD](Modos-de-Captura-y-HUD) | [Inicio de la Wiki](Inicio-ES) | [4. Atajos, Configuración y Actualizaciones →](Atajos-Configuracion-y-Actualizaciones) |
