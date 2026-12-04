<p align="center">
  <a href="Enterprise-Intune-and-ADMX-Policies">🇺🇸 English</a> · <a href="Implantacao-Corporativa-Intune-e-ADMX">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

# Atajos, Actualizaciones e Intune / ADMX

---

## Atajos Globales Predeterminados

Todos los atajos son configurables en **Atajos de Teclado**:

| Acción | Atajo |
| --- | --- |
| Captura principal (`PrintScreen`) | `PrintScreen` |
| Área rectangular / circular | `Ctrl+Shift+S` · `Ctrl+Shift+C` |
| Ventana / Un monitor / Todas las pantallas | `Alt+PrintScreen` · `Ctrl+Alt+PrintScreen` · `Ctrl+PrintScreen` |
| Captura con retraso / Cuentagotas / Abrir panel | `Ctrl+Shift+D` · `Ctrl+Shift+P` · `Ctrl+Shift+A` |
| Pegar imagen en el Editor Studio | `Ctrl+V` (en el Panel) |

---

## Actualizaciones Automáticas (GitHub + SHA-256)

En la sección **Actualizaciones**, Atlas ScreenShot consulta GitHub Releases y verifica el hash criptográfico **SHA-256** (`SHA256SUMS.txt`) antes de instalar:
- En sesiones estándar con MSI, solicita elevación UAC limpia al hacer clic en **Actualizar ahora** (sin cerrar ni reiniciar en bucle si se cancela UAC).
- En contexto elevado (`SYSTEM`/Intune `--update --silent`) o modo portátil, actualiza silenciosamente coordinando la ventana de mantenimiento del Watchdog.

---

## Despliegue Silencioso en Microsoft Intune y 28 Directivas ADMX

```powershell
# Instalación silenciosa MSI (Intune LOB / Win32 / SCCM)
msiexec /i Atlas-ScreenShot-1.2.1-x64.msi /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=es-ES THEME=Dark ACCENT=4F6BF6 CAPTUREMODE=Region DELAYSECONDS=0 ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall PREVENTEXIT=1 ENABLEWATCHDOG=1

# Actualización silenciosa y diagnóstico JSON
AtlasScreenShot.exe --update --silent
AtlasScreenShot.exe --status
```

- **28 directivas ADMX/ADML (`en-US`, `pt-BR`, `es-ES`):** disponibles en `packaging/admx/` y en `C:\Program Files\Atlas ScreenShot\Policies\`, con modos `Enforced` (`0`) y `SeedDefaults` (`1`), además de protección anti-cierre (`PreventUserExit`, `EnableWatchdogGuardian`, `ProtectProcessDacl`).
- **Solución rápida de problemas:** si `PrintScreen` sigue abriendo Recortes de Windows o OneDrive, desactiva *"Usar la tecla Imprimir pantalla para abrir captura de pantalla"* en Configuración de Windows -> Accesibilidad -> Teclado. Los archivos de configuración y logs se guardan en `%APPDATA%\AtlasScreenShot\`.
