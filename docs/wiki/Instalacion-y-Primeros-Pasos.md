<p align="center">
  <a href="Getting-Started-and-Installation">🇺🇸 English</a> · <a href="Instalacao-e-Primeiros-Passos">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Inicio de la Wiki](Inicio-ES) › **Capítulo 1: Instalación y Primeros Pasos**

# 1. Instalación y Primeros Pasos

Atlas ScreenShot **`v1.2.3`** se distribuye como una suite **100% autosuficiente para Windows x64** — incluye `.NET 8.0`, `AtlasGuardian.exe` (host de resiliencia), `SkiaSharp`, `ZXing.Net` y OCR WinRT nativo en memoria. No requiere descargas externas, no ejecuta `powershell.exe` y no necesita cuenta en la nube.

---

## Requisitos del Sistema

| Requisito | Compatible |
| --- | --- |
| Sistema Operativo | Windows 10 (1809+) o Windows 11 (64 bits / x64) |
| Runtime Externo | **Ninguno** (`.NET 8.0 x64` autosuficiente incluido) |
| Acceso a Internet | Opcional (solo para comprobar actualizaciones en GitHub Releases) |
| OCR Offline | Motor nativo de Windows 10/11 (`Windows.Media.Ocr`) |

---

## Opción 1 — Instalador MSI Interactivo (Recomendado)

<p>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-x64.msi"><img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-msi-es.svg" alt="Descargar MSI 1.2.3" width="290"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-admx-policies.zip"><img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-admx-es.svg" alt="Descargar ADMX 1.2.3" width="284"></a>
</p>

1. Descarga **`Atlas-ScreenShot-1.2.3-x64.msi`** (~64 MB) desde [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest).
2. Ejecuta el archivo `.msi` para abrir el asistente guiado.
3. Selecciona las opciones que prefieras:
   - **Atlas ScreenShot + Plantillas ADMX** *(base)*
   - **Iniciar automáticamente con Windows** *(se inicia discretamente en la bandeja del sistema)*
   - **Acceso directo en el Escritorio** *(opcional)*
4. Espera a que termine la barra de progreso, deja marcado **`[x] Abrir y ejecutar Atlas ScreenShot ahora`** y haz clic en **Finalizar**.

![Asistente de Instalación](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/installer-wizard.png)

> [!TIP]
> **¿Actualizando desde una versión anterior (ej. `1.2.2` → `1.2.3`)?** Ejecuta el nuevo `.msi` directamente (o `msiexec /i Atlas-ScreenShot-1.2.3-x64.msi /passive`). Actualiza la instalación limpiamente conservando tus atajos, tema y carpeta de guardado.

---

## Opción 2 — Edición Portátil Autosuficiente

1. Descarga **`Atlas-ScreenShot-1.2.3-portable-x64.zip`** desde [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest).
2. Extrae `AtlasScreenShot.exe` (y `AtlasGuardian.exe`) donde prefieras y ejecútalo sin permisos de administrador.
3. Instalación opcional por usuario en `%LOCALAPPDATA%\Programs\Atlas ScreenShot`:
   ```powershell
   AtlasScreenShot.exe --install
   AtlasScreenShot.exe --install --silent
   ```

---

## Bandeja del Sistema y Primera Captura

- **Clic izquierdo simple** en el icono de la bandeja → inicia una captura inmediatamente con el modo predeterminado.
- **Doble clic** → abre el **Panel de Atlas ScreenShot** (un debounce de 220 ms evita disparar capturas accidentales).
- **Clic derecho** → menú rápido con los 6 modos, temporizador (`2s`, `3s`, `5s`, `10s`), Cuentagotas, Configuración y Actualizaciones.
- **Tecla `PrintScreen`** → congela la pantalla en resolución física 1:1 y muestra el HUD Mica-Glass.

---

| Anterior | Inicio | Siguiente |
| :--- | :---: | ---: |
| — | [Inicio de la Wiki](Inicio-ES) | [2. Modos de Captura y HUD →](Modos-de-Captura-y-HUD) |
