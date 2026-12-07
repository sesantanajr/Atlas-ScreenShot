<p align="center">
  <a href="Shortcuts-Settings-and-Updates">🇺🇸 English</a> · <a href="Atalhos-Configuracoes-e-Atualizacoes">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Inicio de la Wiki](Inicio-ES) › **Capítulo 4: Atajos, Configuración y Actualizaciones**

# 4. Atajos, Configuración y Actualizaciones

Cada cambio de configuración entra en vigor al instante en tiempo real — sin reiniciar el programa.

---

## Atajos Globales, Motor Híbrido PrintScreen y Perfiles de Portátil

Abre **Atajos** en la barra superior para personalizar los **12 atajos globales**, diagnosticar teclas en el **Probador de Teclas en Vivo** o aplicar uno de los **3 perfiles en 1 clic** (**Escritorio `PrintScreen`**, **Portátil Moderno `Fn + PrintScreen`** con interceptación `Win+Shift+S`, o **Teclado Compacto `Ctrl+Shift+S / F12`**). Haz clic en cualquier campo y pulsa la nueva combinación, o pulsa **`Retroceso`** para borrarlo.

![Atajos de Teclado](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/settings-hotkeys.png)

| Acción | Atajo Predeterminado |
| --- | --- |
| Captura principal (modo predeterminado) | `PrintScreen` (`Fn+Print` / `Shift+Print`) |
| Extraer texto de la pantalla (OCR Directo offline) | `Ctrl+Shift+O` |
| Capturar área rectangular | `Ctrl+Shift+S` |
| Capturar área circular | `Ctrl+Shift+C` |
| Capturar trazo libre (*Freeform*) | `Ctrl+Shift+L` |
| Repetir última región capturada | `Ctrl+Shift+R` |
| Capturar ventana | `Alt+PrintScreen` |
| Capturar un monitor | `Ctrl+Alt+PrintScreen` |
| Capturar todas las pantallas | `Ctrl+PrintScreen` |
| Capturar con retraso (temporizador) | `Ctrl+Shift+D` |
| Abrir cuentagotas de color (`#HEX` / `RGB`) | `Ctrl+Shift+P` |
| Abrir Hub de Atlas ScreenShot | `Ctrl+Shift+A` |

> [!NOTE]
> **Motor Híbrido Dedicado (`Win32 RegisterHotKey` + Hilo STA `WH_KEYBOARD_LL`):** En `v1.2.3`, el hook de teclado se ejecuta en un **hilo STA dedicado en segundo plano** (inmune a pausas de interfaz y al `LowLevelHooksTimeout` de Windows), captura `PrintScreen` sobre ventanas de Administrador, intercepta portátiles modernos donde `Fn+Print` emite `Win+Shift+S` (`VK_LWIN + VK_SHIFT + 0x53`), difunde `WM_SETTINGCHANGE` para liberar Recortes de Windows 11 al instante y recarga directivas ADMX cada 5 segundos.

---

## Captura, Flujo Post-Captura, Temporizador y Guardado Automático

![Configuración de Captura](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/settings-capture.png)

- **Modo Predeterminado y Retraso (`0s–30s`):** usa 2s–10s para desplegar menús o tooltips antes de congelar la pantalla.
- **Auto-Copiado y Auto-Guardado:** copia automáticamente cada captura completada y/o guárdala directamente en disco.
- **Carpeta Inteligente:** soporta variables de Windows como `%USERPROFILE%\Pictures\Atlas ScreenShot` o `%OneDriveCommercial%\Pictures\Screenshots`.
- **Flujo Post-Captura (`v1.2.3`):** elige si al soltar el ratón se abre la barra de anotaciones (*Anotar*), se copia al instante (*Copia rápida*), se guarda y copia (*Guardado rápido*) o se abre *Studio* (mantén `Ctrl` al soltar para copia instantánea o `Alt` para anotar).
- **Tokens del Nombre de Archivo:** `{company}`, `{user}`, `{machine}`, `{date}`, `{time}`, `{seq}` (predeterminado: `Atlas_{date}_{time}_{seq}`).
- **Formato Predeterminado y Calidad WebP/JPEG (`50%–100%`):** exporta en `PNG`, `WebP`, `JPEG` o `BMP` con control deslizante en vivo de compresión `WebP/JPEG` (predeterminado `92%`, también gobernable por ADMX).
- **Estudio de Personalización y Bandeja Siempre Visible:** organizado en dos subpestañas limpias (**Captura y Estilo** | **Identidad, Bandeja y HUD**) para configurar color de trazo, grosor `S/M/L`, Beauty Frame por defecto, intensidad de desenfoque/atenuación, densidad del HUD y **Visibilidad Permanente en la Bandeja (`AlwaysShowTrayIcon` / Windows 11 `IsPromoted = 1`)** incluso si se reinicia `explorer.exe`.

---

## Apariencia, Temas e Idiomas al Instante

- **3 Idiomas en Vivo:** alterna en cualquier momento entre **English (`EN`)**, **Português (`PT`)** y **Español (`ES`)** desde la barra superior del Hub.
- **Temas:** **Oscuro (Obsidian-Graphite)**, **Claro (Alabaster)** o **Seguir el tema de Windows** (botón rápido Sol/Luna en la barra superior).
- **Color de Acento:** 6 paletas armónicas (predeterminado `#4F6BF6`) o cualquier código `#RRGGBB`.

---

## Actualizaciones Automáticas desde GitHub (SHA-256)

Abre **Sistema** en la barra superior para consultar tu versión, buscar actualizaciones o ajustar la política automática:

![Actualizaciones Automáticas](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/updates-intune.png)

> [!TIP]
> **HTTPS Estricto, Sin Scripts `%TEMP%` y Doble Intercambio Atómico (`v1.2.3`):** El actualizador exige **HTTPS estricto**, verifica **`SHA256SUMS.txt`**, actualiza conjuntamente `AtlasScreenShot.exe` y `AtlasGuardian.exe` sin scripts temporales de PowerShell y, en sesiones estándar con MSI en `Program Files`, solicita elevación UAC limpia únicamente al hacer clic en **Actualizar ahora**.

---

| Anterior | Inicio | Siguiente |
| :--- | :---: | ---: |
| [← 3. Anotaciones, Studio, OCR y QR](Anotaciones-Editor-Studio-OCR-y-QR) | [Inicio de la Wiki](Inicio-ES) | [5. Despliegue Corporativo (Intune y ADMX) →](Despliegue-Corporativo-Intune-y-ADMX) |
