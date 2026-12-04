<p align="center">
  <a href="Shortcuts-Settings-and-Updates">🇺🇸 English</a> · <a href="Atalhos-Configuracoes-e-Atualizacoes">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Inicio de la Wiki](Inicio-ES) › **Capítulo 4: Atajos, Configuración y Actualizaciones**

# 4. Atajos, Configuración y Actualizaciones

Cada cambio de configuración se aplica al instante en tiempo real sin reiniciar el programa.

---

## Atajos Globales y Reemplazo de PrintScreen

Abre **Atajos de Teclado** para personalizar los 9 atajos globales (haz clic en cualquier campo y pulsa la nueva combinación, o **`Retroceso`** para borrarlo).

![Atajos de Teclado](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/settings-hotkeys.png)

| Acción | Atajo Predeterminado |
| --- | --- |
| Captura principal (modo predeterminado) | `PrintScreen` |
| Área rectangular / circular | `Ctrl+Shift+S` · `Ctrl+Shift+C` |
| Ventana / Un monitor / Todas las pantallas | `Alt+PrintScreen` · `Ctrl+Alt+PrintScreen` · `Ctrl+PrintScreen` |
| Captura con retraso / Cuentagotas / Abrir panel | `Ctrl+Shift+D` · `Ctrl+Shift+P` · `Ctrl+Shift+A` |

---

## Captura, Temporizador, Idioma y Temas

![Configuración de Captura](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/settings-capture.png)

- **Retraso (`0s–30s`), Auto-Copiado y Auto-Guardado:** soporta variables como `%USERPROFILE%\Pictures\Atlas ScreenShot` o `%OneDriveCommercial%`, tokens `{date}`, `{time}`, `{seq}` y formatos `PNG`, `WebP`, `JPEG` o `BMP`.
- **3 Idiomas al Instante:** cambia entre **English (`EN`)**, **Português (`PT`)** y **Español (`ES`)** en el pie lateral.
- **Temas:** **Oscuro (Obsidian-Graphite)**, **Claro (Alabaster)** o **Seguir el tema de Windows**, más acento `#4F6BF6` o cualquier `#RRGGBB`.

---

## Actualizaciones Automáticas desde GitHub (SHA-256)

![Actualizaciones Automáticas](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/updates-intune.png)

> [!TIP]
> **Sin bucles de reinicio (`v1.2.1+`):** En sesiones estándar con MSI en `Program Files`, el actualizador notifica de forma limpia y solicita elevación UAC únicamente al hacer clic en **Actualizar ahora** (manteniéndose abierto si cancelas UAC). En sesiones elevadas (`SYSTEM` / `--update --silent`) o modo portátil, actualiza silenciosamente con verificación **`SHA256SUMS.txt`**.

---

| Anterior | Inicio | Siguiente |
| :--- | :---: | ---: |
| [← 3. Anotaciones, Studio, OCR y QR](Anotaciones-Editor-Studio-OCR-y-QR) | [Inicio de la Wiki](Inicio-ES) | [5. Despliegue Corporativo (Intune y ADMX) →](Despliegue-Corporativo-Intune-y-ADMX) |
