<p align="center">
  <a href="Capture-Modes-and-HUD">🇺🇸 English</a> · <a href="Modos-de-Captura-e-HUD">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Inicio de la Wiki](Inicio-ES) › **Capítulo 2: Modos de Captura y HUD Mica-Glass**

# 2. Modos de Captura y HUD Mica-Glass

Al presionar **`PrintScreen`**, el escritorio se congela en resolución física 1:1 y aparece el **HUD Mica-Glass Command Dock** anclado dentro del monitor donde se encuentra tu cursor.

![HUD Mica-Glass y Lupa Óptica Circular](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/capture-hud.png)

---

## Anatomía de la Barra Flotante de Preselección

| Control | Función |
| --- | --- |
| **6 Píldoras de Modo + OCR** | Cambia al instante entre **Área**, **Círculo**, **Lazo**, **Ventana**, **Pantalla**, **Todas** o **OCR Directo** (`Ctrl+Shift+O`) |
| **Selector de Retraso (`⏱ 0s`)** | Haz clic en el HUD para alternar **`0s` → `3s` → `5s` → `0s`** sin abrir Configuración |
| **Cuentagotas** | Copia el `#HEX` ampliado en la lupa circular (igual que pulsar **`C`**) |
| **Cerrar (`×` / `Esc`)** | Cancela la captura limpiamente |
| **Píldora de Ayuda Separada** | Muestra atajos rápidos en tiempo real debajo de la barra |

---

## Los 6 Modos de Captura + Cuentagotas Dedicado

| Modo | Atajo Predeterminado | Ideal Para |
| --- | --- | --- |
| **Área Rectangular (`Region`)** | `PrintScreen` / `Ctrl+Shift+S` | Capturas diarias con lupa circular `132×132`, guías de alineación y 8 tiradores circulares |
| **Área Circular / Elíptica (`Circular`)** | `Ctrl+Shift+C` | Recortes circulares en PNG transparente (mantén **`Shift`** para círculo perfecto) |
| **Forma Libre (`Freeform`)** | `Ctrl+Shift+L` / HUD | Contornos a mano alzada alrededor de elementos irregulares |
| **Repetir Última Área** | `Ctrl+Shift+R` / Tecla `R` en HUD | Reaplica al instante las coordenadas exactas del último recorte |
| **Ventana (`Window`)** | `Alt+PrintScreen` | Detecta automáticamente la ventana bajo el cursor con bordes DWM limpios |
| **Una Pantalla (`Monitor`)** | `Ctrl+Alt+PrintScreen` | Captura un monitor completo; con 2+ pantallas, pasa el cursor y haz clic |
| **Todas las Pantallas (`FullScreen`)** | `Ctrl+PrintScreen` | Captura todo el escritorio virtual multimonitor |
| **OCR Directo en Pantalla** | `Ctrl+Shift+O` / Píldora `OCR` del HUD | Arrastra sobre cualquier texto en pantalla para extraerlo y copiarlo sin conexión al portapapeles |
| **Cuentagotas de Color** | `Ctrl+Shift+P` | Lupa óptica circular `140×140`: **clic izquierdo** copia `#HEX`, **clic derecho** copia `rgb(r, g, b)` |

---

## Trucos Profesionales de Selección

> [!TIP]
> **Mantén `Espacio` mientras arrastras** para desplazar el recuadro completo sin soltar el botón del ratón — perfecto si tu esquina inicial quedó ligeramente corrida.

- **Lupa Óptica Circular (`132×132`):** amplía los píxeles con miras de doble contraste (visibles sobre blanco y negro) y cápsula `#HEX · X, Y`.
- **Guías de Alineación Discontinuas:** líneas horizontales y verticales cruzan el monitor activo para alinear bordes con precisión.
- **Mantén `Shift`:** bloquea proporción **1:1** (cuadrado o círculo perfecto).
- **Pulsa `C`:** copia al instante el `#HEX` bajo la retícula.
- **8 Tiradores Interactivos Post-Selección (`v1.2.3`):** tras soltar el ratón, arrastra cualquiera de los **8 tiradores** para ajustar el recorte, mantén **`Alt + Arrastrar`** para mover el recuadro o usa las **Flechas** (`1px` / `Ctrl+Flechas` `10px`).
- **Aceleradores en el HUD:** `1–6` cambian de modo, `O` activa OCR Directo, `R` repite la Última Área, `L` alterna la lupa, `G` alterna las guías y `C` copia `#HEX`.
- **Mantén `Ctrl` o `Alt` al soltar el ratón:** sobrescribe tu Flujo Post-Captura al vuelo — **`Ctrl`** copia inmediatamente al portapapeles y **`Alt`** abre la barra de anotaciones.
- **Pulsa `Ctrl+R`:** vuelve a seleccionar otra área sobre la misma captura congelada.

---

| Anterior | Inicio | Siguiente |
| :--- | :---: | ---: |
| [← 1. Instalación y Primeros Pasos](Instalacion-y-Primeros-Pasos) | [Inicio de la Wiki](Inicio-ES) | [3. Anotaciones, Studio, OCR y QR →](Anotaciones-Editor-Studio-OCR-y-QR) |
