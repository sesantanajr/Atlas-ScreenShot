<p align="center">
  <a href="Annotations-Studio-OCR-and-QR">🇺🇸 English</a> · <a href="Anotacoes-Editor-Studio-OCR-e-QR">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Inicio de la Wiki](Inicio-ES) › **Capítulo 3: Anotaciones, Editor Studio, OCR y QR**

# 3. Anotaciones, Editor Studio, OCR y Lector QR

Al confirmar tu selección aparece la **Barra Flotante Studio** — equipada con iconos SVG nítidos, procesamiento nativo **SkiaSharp**, **OCR WinRT offline** y decodificador **`ZXing.Net`**.

![Barra Flotante Studio y Anotaciones](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/capture-editor.png)

---

## Fila 1 — Herramientas de Anotación y Acciones Inteligentes

### Foco y Privacidad (SkiaSharp Nativo)
- **Seleccionar / Mover:** selecciona y reubica cualquier flecha, forma, paso o texto ya colocado.
- **Atenuar / Foco (*Spotlight*):** resalta una o más regiones iluminadas atenuando suavemente el resto.
- **Desenfoque Gaussiano (`SkiaSharp`):** aplica `SKImageFilter.CreateBlur` real para ocultar contraseñas, tokens y datos privados.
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

## Editor Studio y Pegar y Editar (`Ctrl+V`)

> [!TIP]
> ¿Ya tienes una imagen en el portapapeles? Abre el panel de Atlas ScreenShot y presiona **`Ctrl+V`** (o haz clic en **Pegar y Editar**) para abrirla directamente en el **Atlas Studio Editor**.

| Opción | Opciones Disponibles |
| --- | --- |
| **Fondos Degradados** | `Ninguno`, `Obsidian`, `Aurora`, `Oceanic`, `Emerald`, `Sunset`, `Slate` |
| **Margen (Padding)** | `0 px`, `24 px`, `44 px`, `68 px` |
| **Barra de Ventana** | Puntos estilo estudio y sombra Skia realista |
| **Fijar en Pantalla (`Pin`)** | Flota siempre encima (rueda del ratón ajusta opacidad, doble clic cierra) |
| **Formatos de Exportación** | `PNG`, **`WebP`**, `JPEG`, `BMP` |

---

| Anterior | Inicio | Siguiente |
| :--- | :---: | ---: |
| [← 2. Modos de Captura y HUD](Modos-de-Captura-y-HUD) | [Inicio de la Wiki](Inicio-ES) | [4. Atajos, Configuración y Actualizaciones →](Atajos-Configuracion-y-Actualizaciones) |
