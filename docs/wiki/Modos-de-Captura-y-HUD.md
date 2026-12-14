<p align="center">
  <a href="Capture-Modes-and-HUD">🇺🇸 English</a> · <a href="Modos-de-Captura-e-HUD">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Inicio de la wiki](Inicio-ES) › **Modos de captura y HUD**

# Modos de captura y HUD

Cómo iniciar una captura, elegir un modo y ajustar el área antes de soltar el ratón.

Pulsa **`PrintScreen`**. Atlas congela todos los monitores a su tamaño real en píxeles y muestra el **HUD de captura** en el monitor donde está el cursor. Arrastra para seleccionar. Pulsa `Esc` para cancelar en cualquier momento.

![HUD de captura con la lupa circular](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/capture-hud.png)

## Modos de captura

| Modo | Atajo predeterminado | Qué hace |
| --- | --- | --- |
| Área | `PrintScreen`, `Ctrl+Shift+S` | Arrastra un rectángulo. `PrintScreen` usa tu *modo de captura predeterminado*, que es Área mientras no lo cambies |
| Círculo | `Ctrl+Shift+C` | Círculo o elipse con esquinas transparentes. Mantén `Shift` para un círculo perfecto |
| Lazo (forma libre) | `Ctrl+Shift+L` | Dibuja cualquier contorno alrededor del área |
| Ventana | `Alt+PrintScreen` | Pasa el cursor sobre una ventana y haz clic. La captura usa el marco visible de la ventana |
| Pantalla (un monitor) | `Ctrl+Alt+PrintScreen` | Pasa el cursor sobre el monitor que quieras y haz clic |
| Todas | `Ctrl+PrintScreen` | Todos los monitores en una sola imagen |
| Última área | `Ctrl+Shift+R`, o `R` en el HUD | Vuelve a capturar las coordenadas exactas de tu región anterior |
| Captura con retraso | `Ctrl+Shift+D` | El modo predeterminado tras una cuenta atrás de al menos 3 segundos. Úsala para abrir antes menús y tooltips |
| OCR directo | `Ctrl+Shift+O` | Arrastra sobre un texto para copiarlo al portapapeles. Consulta [OCR](Anotaciones-Editor-Studio-OCR-y-QR#ocr-y-qr) |
| Cuentagotas de color | `Ctrl+Shift+P` | Clic para copiar `#HEX`, clic derecho para copiar `rgb(r, g, b)`, `Esc` para cancelar |

Todos los atajos se pueden cambiar en la pestaña **Atajos** ([detalles](Atajos-Configuracion-y-Actualizaciones#atajos)).

## El HUD

| Control | Uso |
| --- | --- |
| Botones de modo: Área, Círculo, Lazo, Ventana, Pantalla, Todas | Cambian de modo sin salir de la captura. Las teclas `1` a `6` hacen lo mismo, en ese orden |
| Botón OCR | Cambia a OCR directo. Tecla `O` |
| Chip de retraso | Clic para recorrer el retraso `0s` → `3s` → `5s` → `0s` |
| Cuentagotas | Copia el color `#HEX` bajo el cursor. Tecla `C` |
| Cerrar | Cancela la captura. Tecla `Esc` |

Otras teclas del HUD: `R` salta a la última área, `L` muestra u oculta la lupa y `G` muestra u oculta las guías de alineación. La lupa y las guías también se pueden desactivar en Ajustes › Identidad, Bandeja y HUD.

## Consejos de precisión

| Para... | Haz esto |
| --- | --- |
| Mover la selección mientras arrastras | Mantén `Space` |
| Obtener un cuadrado o un círculo perfecto | Mantén `Shift` mientras arrastras |
| Copiar el color bajo el cursor | Pulsa `C` |
| Copiar al instante al soltar | Mantén `Ctrl` al soltar el ratón |
| Abrir la barra de anotaciones aunque tu flujo la omita | Mantén `Alt` al soltar el ratón |
| Cambiar el tamaño tras seleccionar | Arrastra uno de los 8 tiradores (no en Círculo ni en Lazo) |
| Mover la selección tras seleccionar | Mantén `Alt` y arrastra |
| Mover 1 px o 10 px | Teclas de flecha, o `Ctrl` + flechas |
| Cambiar el tamaño con el teclado | `Shift` + flechas |
| Empezar de nuevo la selección sobre la misma pantalla congelada | `Ctrl+R` |

La lupa es un cristal circular de 132 × 132 que muestra el color `#HEX` y las coordenadas del puntero.

## Qué pasa al soltar el ratón

Depende de tu **flujo posterior a la captura**. Elígelo en la pestaña Capturar (fila **Flujo:**) o en Ajustes.

| Flujo | Resultado |
| --- | --- |
| Anotar (predeterminado) | La barra de anotaciones se abre junto a la selección |
| Copiar | Copia la imagen al portapapeles |
| Guardar | Guarda en tu carpeta de guardado y copia |
| Studio | Abre la imagen en el [editor Studio](Anotaciones-Editor-Studio-OCR-y-QR#editor-studio) |

`Ctrl` al soltar siempre copia al instante. `Alt` al soltar siempre abre la barra de anotaciones. El flujo *Guardar* se oculta cuando una directiva impide guardar en disco.

## Varios monitores y escalados distintos

Atlas reconoce el DPI de cada monitor. Lee cada monitor a su propio tamaño en píxeles, así que una pantalla de portátil al 150 % junto a un monitor externo al 100 % da capturas nítidas. La opción *Incluir el cursor del ratón* (**Cursor** en la pestaña Capturar) agrega el puntero a las capturas.

---

| Anterior | Inicio | Siguiente |
| :--- | :---: | ---: |
| [← Primeros pasos e instalación](Instalacion-y-Primeros-Pasos) | [Inicio de la wiki](Inicio-ES) | [Anotaciones, Studio, OCR y QR →](Anotaciones-Editor-Studio-OCR-y-QR) |
