<p align="center">
  <a href="Capture-Modes-and-HUD">🇺🇸 English</a> · <a href="Modos-de-Captura-e-HUD">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

# Modos de Captura, Anotaciones y Editor Studio

---

## HUD Mica-Glass y Lupa Óptica Circular (`132×132`)

Al presionar **`PrintScreen`**, el escritorio se congela en resolución física 1:1 (incluso con múltiples monitores de escalas mixtas como 150% + 100%) y aparece la barra flotante **Mica-Glass**:

![HUD Mica-Glass y Lupa Óptica Circular](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/capture-hud.png)

- **6 Modos de Captura:** **Área Rectangular**, **Círculo** (PNG transparente; mantén `Shift` para círculo perfecto), **Lazo (Forma Libre)**, **Ventana** (bordes DWM limpios), **Una Pantalla** (pasa el cursor y haz clic en el monitor deseado) y **Todas las Pantallas**.
- **Selector de Retraso en Vivo (`⏱ 0s`):** haz clic directamente en el HUD para alternar `0s / 3s / 5s`.
- **Trucos de Precisión:** mantén **`Espacio`** mientras arrastras para mover todo el recuadro de selección, presiona **`C`** para copiar el `#HEX` bajo la lupa circular y presiona **`Ctrl+R`** para volver a seleccionar el área.

---

## Barra Flotante Studio, OCR, QR y Editor Studio

![Barra Flotante Studio y Anotaciones](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/capture-editor.png)

- **Atenuar / Foco (*Spotlight*):** resalta una o más zonas iluminadas atenuando el resto.
- **Privacidad con SkiaSharp:** **Desenfoque Gaussiano real** y **Mosaico Pixelado** para ocultar claves, correos o contraseñas.
- **Regla / Medidor (`px`):** mide distancias exactas en píxeles con etiqueta centrada.
- **Pasos Secuenciales `1, 2, 3...`:** configura el número inicial (`1`, `2`, `3`, `5`...) en tiempo real en **`Inicio #: - [ # ] +`**.
- **OCR WinRT Offline (`< 60 ms`) y Lector QR (`ZXing.Net`):** extrae texto o decodifica códigos QR/barras 100% offline directo al portapapeles.
- **Fijar en Pantalla (`Pin`):** mantiene la captura flotando siempre encima (la rueda del ratón ajusta la opacidad).
- **Pegar y Editar (`Ctrl+V`) y Editor Studio:** pega cualquier imagen desde el portapapeles en el panel principal para aplicar **6 fondos degradados** (*Obsidian*, *Aurora*, *Oceanic*, *Emerald*, *Sunset*, *Slate*), margen (`0 / 24 / 44 / 68 px`), barra de ventana y exportar en **PNG**, **WebP**, **JPEG** o **BMP**.
