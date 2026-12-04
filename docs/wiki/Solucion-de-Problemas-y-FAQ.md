<p align="center">
  <a href="Troubleshooting-and-FAQ">🇺🇸 English</a> · <a href="Solucao-de-Problemas-e-FAQ">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Inicio de la Wiki](Inicio-ES) › **Capítulo 6: Solución de Problemas y FAQ**

# 6. Solución de Problemas y Preguntas Frecuentes (FAQ)

---

## Preguntas Frecuentes

### ¿Por qué el MSI de `v1.2.1` pesa ~62 MB en lugar de ~1 MB?
Desde `v1.2.1`, Atlas ScreenShot incluye **`.NET 8.0 x64` autocontenido**, **`SkiaSharp`** (Desenfoque Gaussiano real, Editor Studio y WebP) y **`ZXing.Net`** (lector QR offline). Esto elimina dependencias externas, suprime llamadas a `powershell.exe` y garantiza estabilidad total en Windows 10 y Windows 11.

### ¿Atlas ScreenShot envía capturas o telemetría a la nube?
**No.** Cero telemetría y cero carga a la nube. El OCR (`Windows.Media.Ocr`) y el escáner QR (`ZXing.Net`) funcionan 100% offline en memoria local.

### ¿Cómo actualizar desde `v1.2.0` a `v1.2.1` sin incidentes?
Descarga **`Atlas-ScreenShot-1.2.1-x64.msi`** desde [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest) y ejecútalo directamente (o `msiexec /i Atlas-ScreenShot-1.2.1-x64.msi /passive`). La `v1.2.1` corrige definitivamente los bucles de cierre/apertura de versiones anteriores.

---

## Problemas Comunes y Soluciones

### 1. `PrintScreen` sigue abriendo Recortes de Windows o OneDrive
- Abre **Atlas ScreenShot › Atajos de Teclado** y verifica que **Reemplazar la tecla PrintScreen predeterminada** esté activado.
- En **Configuración de Windows › Accesibilidad › Teclado**, desactiva *"Usar la tecla Imprimir pantalla para abrir captura de pantalla"*.
- En OneDrive › **Sincronización y copia de seguridad**, desactiva *"Guardar automáticamente las capturas de pantalla en OneDrive"*.

### 2. El OCR no detecta texto
Comprueba que exista al menos un paquete OCR de Windows instalado en PowerShell:
```powershell
Get-WindowsCapability -Online | Where-Object { $_.Name -like 'Language.OCR*' }
```

### 3. Archivos de configuración y diagnóstico JSON
> [!NOTE]
> - **Configuración local:** `%APPDATA%\AtlasScreenShot\settings.json`
> - **Registro de errores UI:** `%APPDATA%\AtlasScreenShot\error.log`
> - **Diagnóstico JSON:** ejecuta `AtlasScreenShot.exe --status` o haz clic en **Actualizaciones › Exportar Diagnóstico JSON**.

---

| Anterior | Inicio | Siguiente |
| :--- | :---: | ---: |
| [← 5. Despliegue Corporativo (Intune y ADMX)](Despliegue-Corporativo-Intune-y-ADMX) | [Inicio de la Wiki](Inicio-ES) | — |
