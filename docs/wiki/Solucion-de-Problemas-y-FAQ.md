<p align="center">
  <a href="Troubleshooting-and-FAQ">🇺🇸 English</a> · <a href="Solucao-de-Problemas-e-FAQ">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Inicio de la Wiki](Inicio-ES) › **Capítulo 6: Solución de Problemas y FAQ**

# 6. Solución de Problemas y Preguntas Frecuentes (FAQ)

---

## Preguntas Frecuentes

### ¿Por qué el MSI de `v1.2.3` pesa ~64 MB en lugar de ~1 MB?
Atlas ScreenShot `v1.2.3` incluye **`.NET 8.0 x64` autocontenido**, el guardián independiente **`AtlasGuardian.exe`**, **`SkiaSharp`** (Desenfoque Gaussiano real, Editor Studio, precisión física High-DPI 1:1 y WebP), **`ZXing.Net`** (lector QR offline) y las **50 directivas ADMX/ADML trilingües**. Esto elimina dependencias externas, suprime llamadas a `powershell.exe` y garantiza estabilidad corporativa total en Windows 10 y Windows 11.

### ¿Atlas ScreenShot envía capturas o telemetría a la nube?
**No.** Cero telemetría y cero carga a la nube. El OCR (`Windows.Media.Ocr`) y el escáner QR (`ZXing.Net`) funcionan 100% offline en memoria local, y las actualizaciones usan exclusivamente **HTTPS estricto**.

### ¿Cómo actualizar a `v1.2.3` y descargar las 50 directivas ADMX?
Descarga **[`Atlas-ScreenShot-1.2.3-x64.msi`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-x64.msi)** y **[`Atlas-ScreenShot-1.2.3-admx-policies.zip`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-admx-policies.zip)** desde [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest) y ejecuta el MSI directamente (o `msiexec /i Atlas-ScreenShot-1.2.3-x64.msi /passive`).

---

## Problemas Comunes y Soluciones

### 1. En portátiles modernos (Dell, Lenovo, HP, ASUS), `Fn+Print` abre Recortes de Windows 11 o no responde
Muchos firmwares de portátiles emiten **`Win+Shift+S`** en lugar de `VK_SNAPSHOT` al pulsar `Fn+Print`:
- **Solución en 1 clic (`v1.2.3`):** abre la pestaña **Atajos** y selecciona el perfil **`Fn + PrintScreen`** (o activa la directiva ADMX **`InterceptWinShiftS = 1`** / propiedad MSI `INTERCEPTWINSHIFTS=1`). Usa el **Probador de Teclas en Vivo** para verificar el código exacto de tu teclado. El hook corre en un hilo STA dedicado inmune a `LowLevelHooksTimeout` y funciona sobre ventanas de Administrador.

### 2. ¿Cómo evitar el cierre desde el Administrador de Tareas y mantener el icono siempre visible en la bandeja?
- **Resiliencia Anti-Cierre (`AtlasGuardian.exe`):** configura **`Pol_ProtectionProfile = 2` (`StrictEnterprise`)** (o `PROTECTIONPROFILE=2` en el MSI). `AtlasGuardian.exe` se ejecuta desacoplado (`CREATE_BREAKAWAY_FROM_JOB`), detecta cierres forzados en `~150 ms`, relanza la app de inmediato y cuenta con la Tarea Programada automática `\AtlasScreenShot\AtlasScreenShot-Guardian`.
- **Icono Permanente en la Bandeja:** activado por defecto mediante **`AlwaysShowTrayIcon = 1`** (`IsPromoted = 1` en Windows 11 y restauración automática si se reinicia `explorer.exe`).

### 3. El OCR no detecta texto
Comprueba que exista al menos un paquete OCR de Windows instalado en PowerShell:
```powershell
Get-WindowsCapability -Online | Where-Object { $_.Name -like 'Language.OCR*' }
```

### 4. Precisión High-DPI (125%, 150%, 200%) y Archivos de Diagnóstico JSON
La **`v1.2.3`** añade escalado físico 1:1 en `AnnotationCanvas` junto con Per-Monitor V2 DPI para nitidez absoluta en pantallas 4K.
> [!NOTE]
> - **Configuración local:** `%APPDATA%\AtlasScreenShot\settings.json`
> - **Registro de errores UI:** `%APPDATA%\AtlasScreenShot\error.log`
> - **Diagnóstico JSON:** ejecuta `AtlasScreenShot.exe --status` o haz clic en **Sistema › Exportar Diagnóstico JSON**.

---

| Anterior | Inicio | Siguiente |
| :--- | :---: | ---: |
| [← 5. Despliegue Corporativo (Intune y ADMX)](Despliegue-Corporativo-Intune-y-ADMX) | [Inicio de la Wiki](Inicio-ES) | — |
