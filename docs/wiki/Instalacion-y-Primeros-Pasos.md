<p align="center">
  <a href="Getting-Started-and-Installation">🇺🇸 English</a> · <a href="Instalacao-e-Primeiros-Passos">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

# Instalación y Primeros Pasos

Atlas ScreenShot `v1.2.1` incluye todo su entorno integrado (**`.NET 8.0 x64`** + **`SkiaSharp`** + **`ZXing.Net`** + OCR WinRT nativo). No necesita descargas adicionales ni PowerShell.

---

## Opción 1 — Instalador MSI Interactivo (Recomendado)

1. Descarga **`Atlas-ScreenShot-1.2.1-x64.msi`** (~62 MB) desde [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest).
2. Ejecuta el `.msi`, elige si deseas **Iniciar automáticamente con Windows** y crear acceso directo en el Escritorio.
3. Al finalizar la barra de progreso, deja marcado **`[x] Abrir y ejecutar Atlas ScreenShot ahora`** y haz clic en **Finalizar**.

![Asistente de Instalación](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/installer-wizard.png)

## Opción 2 — Edición Portátil (Ejecutable Único)

1. Descarga **`Atlas-ScreenShot-1.2.1-portable-x64.zip`**, extrae `AtlasScreenShot.exe` y ejecútalo sin requerir permisos de administrador.
2. Para instalarlo por usuario en `%LOCALAPPDATA%\Programs\Atlas ScreenShot`:
   ```powershell
   AtlasScreenShot.exe --install
   AtlasScreenShot.exe --install --silent
   ```

## Bandeja del Sistema y Primera Captura

- **Clic izquierdo simple** en el icono de la bandeja -> inicia una captura inmediatamente.
- **Doble clic** -> abre el panel principal de Atlas ScreenShot (sin disparar captura accidental).
- **Clic derecho** -> acceso rápido a los 6 modos, retraso (`2s`, `3s`, `5s`, `10s`), Cuentagotas, Configuración y Actualizaciones.
- **Tecla `PrintScreen`** -> congela la pantalla y muestra al instante el HUD Mica-Glass.
