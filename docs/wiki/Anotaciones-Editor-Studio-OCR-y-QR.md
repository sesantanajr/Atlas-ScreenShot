<p align="center">
  <a href="Annotations-Studio-OCR-and-QR">🇺🇸 English</a> · <a href="Anotacoes-Editor-Studio-OCR-e-QR">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Inicio de la wiki](Inicio-ES) › **Anotaciones, Studio, OCR y QR**

# Anotaciones, Studio, OCR y QR

Marca una captura, oculta datos privados, dale un marco cuidado, copia el texto que contiene y lee códigos QR. El OCR y el escaneo de QR funcionan sin conexión: ninguna imagen sale de tu equipo.

## Barra de anotaciones

Tras seleccionar un área, la barra de anotaciones aparece flotando junto a ella (cuando tu [flujo posterior a la captura](Modos-de-Captura-y-HUD#qué-pasa-al-soltar-el-ratón) es *Anotar*, el predeterminado). Pulsa la letra indicada para elegir una herramienta. Las mismas teclas funcionan en el editor Studio.

![Barra de anotaciones](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/capture-editor.png)

| Tecla | Herramienta | Notas |
| --- | --- | --- |
| `V` | Seleccionar / Mover | Haz clic en un elemento para moverlo o cambiar su tamaño. `Delete` o `Backspace` lo elimina |
| `A` | Flecha | |
| `R` | Rectángulo | |
| `E` | Elipse | |
| `L` | Línea | |
| `P` | Lápiz libre | |
| `H` | Resaltador | Marcador translúcido |
| `T` | Texto | |
| `S` | Marcadores de pasos 1, 2, 3... | Insignias con numeración automática. Define el número inicial en la barra (**Inicio #:**). El botón de reinicio vuelve a empezar la cuenta |
| `M` | Regla | Arrastra entre dos bordes para ver la distancia en píxeles |
| `D` | Atenuar (foco) | Atenúa todo lo que queda fuera de las áreas que dibujes |
| `B` | Desenfocar | Desenfoque gaussiano para ocultar tokens, contraseñas y datos personales |
| `X` | Pixelar | Mosaico de bloques con el mismo fin |
| `O` | OCR | Copia el texto que encuentra en la imagen |
| `Q` | QR / código de barras | Decodifica el código y copia el resultado |

Colores y grosor: elige una de las muestras de color y el grosor `S`, `M` o `L`. Los valores predeterminados (color, grosor, intensidad del desenfoque, opacidad del atenuado, primer número de paso) están en **Ajustes › Captura y Estilo**. La intensidad del desenfoque va de 4 a 28 (14 de forma predeterminada). La opacidad del atenuado va del 20 % al 85 % (55 % de forma predeterminada).

| Acción | Teclas |
| --- | --- |
| Deshacer / rehacer | `Ctrl+Z` / `Ctrl+Y` |
| Copiar al portapapeles | `Enter` (o `Ctrl+C`) |
| Guardar | `Ctrl+S`. Formatos: PNG, WebP, JPEG, BMP |
| Seleccionar un área nueva | `Ctrl+R` |
| Cancelar | `Esc` |

La barra también tiene **Fijar en pantalla**, **Abrir en editor** y dos chips: **Marco Studio** (un marco de presentación con sombra) y **Marca de agua**.

## Editor Studio

El editor Studio es una ventana completa para una sola imagen. Ábrelo desde la barra de anotaciones, desde el flujo *Studio*, con **Editar** en una captura reciente, o con `Ctrl+V` en la pestaña Capturar para editar una imagen que ya copiaste (**Pegar y Editar**).

![Editor Studio](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/studio-editor.png)

| Opción | Posibilidades |
| --- | --- |
| Fondo Studio | Ninguno, Obsidian, Aurora, Oceanic, Emerald, Sunset, Slate. El valor predeterminado se puede definir en Ajustes o por directiva |
| Margen | 0, 24, 44 o 68 px |
| Barra de ventana | Agrega en la parte superior los puntos propios de una ventana |
| Marca de agua | Estampa texto a partir de una plantilla. Tokens: `{company}`, `{user}`, `{machine}`, `{date}`, `{time}`. Plantilla predeterminada: `{user} · {machine} · {date} {time}`. Una directiva puede imponerla |
| Zoom | `Ctrl` + rueda del ratón, o los botones `-`, `100%` y `+` |
| Trazo | `S`, `M`, `L` y las muestras de color de la barra de herramientas |

Pulsa `O` o `Q` en Studio para abrir el **panel del inspector** a un lado. Muestra el texto o el resultado del código sin interrumpir tu trabajo. `Esc` lo cierra.

## OCR y QR

| | OCR | QR y códigos de barras |
| --- | --- | --- |
| Motor | OCR integrado de Windows (`Windows.Media.Ocr`) | ZXing.Net |
| Dónde | `Ctrl+Shift+O` sobre la pantalla, el botón **OCR Pantalla** de la pestaña Capturar, `O` sobre una captura, en Studio o sobre una imagen fijada | `Q` sobre una captura o en Studio |
| Resultado | El texto se copia al portapapeles | El contenido decodificado se copia al portapapeles |
| Requisitos | Un paquete de idioma OCR de Windows ([comprobar](Solucion-de-Problemas-y-FAQ#el-ocr-no-encuentra-texto)) | Ninguno |
| Se puede desactivar por directiva | `DisableOcr` | `DisableQrScanner` |

Para copiar el texto de cualquier cosa que haya en la pantalla, pulsa `Ctrl+Shift+O` y arrastra sobre él. No hay paso de anotación.

## Fijar en pantalla

Fija una captura como una tarjeta pequeña siempre visible, útil como referencia.

| Para... | Haz esto |
| --- | --- |
| Moverla | Arrastra |
| Cambiar la opacidad (del 25 % al 100 %) | Rueda del ratón |
| Hacer zoom (del 50 % al 250 %) | `Ctrl` + rueda del ratón |
| Copiar el texto que contiene | `O`, o el menú de clic derecho |
| Cerrarla | `Esc`, o doble clic |

El menú de clic derecho también copia o guarda la imagen. *Guardar* se oculta cuando una directiva impide guardar en disco. Se puede desactivar fijar con `DisablePinToScreen`.

---

| Anterior | Inicio | Siguiente |
| :--- | :---: | ---: |
| [← Modos de captura y HUD](Modos-de-Captura-y-HUD) | [Inicio de la wiki](Inicio-ES) | [Atajos y configuración →](Atajos-Configuracion-y-Actualizaciones) |
