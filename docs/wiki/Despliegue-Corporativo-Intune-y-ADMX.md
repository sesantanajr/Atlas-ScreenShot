<p align="center">
  <a href="Enterprise-Intune-and-ADMX-Policies">🇺🇸 English</a> · <a href="Implantacao-Corporativa-Intune-e-ADMX">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Inicio de la Wiki](Inicio-ES) › **Capítulo 5: Despliegue Corporativo (Intune y 28 ADMX)**

# 5. Despliegue Corporativo — Microsoft Intune y 28 Directivas ADMX

Atlas ScreenShot ofrece un **MSI autocontenido compatible con WDAC/AppLocker** (`C:\Program Files\Atlas ScreenShot\`), **28 directivas ADMX/ADML trilíngues**, persistencia anti-cierre Watchdog y scripts de Intune Proactive Remediations.

---

## 1. Despliegue Intune LOB MSI

```powershell
# Instalación silenciosa MSI (Intune LOB / Win32 / SCCM)
msiexec /i Atlas-ScreenShot-1.2.1-x64.msi /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=es-ES THEME=Dark ACCENT=4F6BF6 CAPTUREMODE=Region DELAYSECONDS=0 ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall PREVENTEXIT=1 ENABLEWATCHDOG=1
```

| Propiedad MSI | Predeterminado | Valores |
| --- | --- | --- |
| `AUTOSTART` / `REPLACEPRINTSCREEN` | `1` / `1` | `1` (habilitado) o `0` |
| `DEFAULTLANG` / `THEME` / `ACCENT` | `Auto` / `System` / `4F6BF6` | `en-US`, `pt-BR`, `es-ES` · `Dark`/`Light` · HEX 6 dígitos |
| `CAPTUREMODE` / `DELAYSECONDS` | `Region` / `0` | `Region`, `Circular`, `Window`, `Monitor`, `FullScreen`, `Freeform` · `0–30` |
| `ENABLEAUTOUPDATE` / `AUTOUPDATEMODE` | `1` / `AutoInstall` | `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` |
| `PREVENTEXIT` / `ENABLEWATCHDOG` / `PROTECTDACL` | `0` / `0` / `0` | `1` (protección anti-cierre, auto-recuperación Watchdog y endurecimiento DACL) |

---

## 2. Importación de las 28 Directivas ADMX / ADML

Importa `AtlasScreenShot.admx` y `AtlasScreenShot.adml` (`en-US`, `pt-BR`, `es-ES`) en **Intune › Devices › Configuration › Import ADMX** o cópialos al Central Store de GPO (`SYSVOL\...\PolicyDefinitions\`).

```mermaid
flowchart LR
  P1["1. Directiva HKLM<br/>(Dispositivo / GPO)"] --> P2["2. Directiva HKCU<br/>(Usuario / GPO)"]
  P2 --> P3["3. Valores MSI<br/>(HKLM\Software\AtlasScreenShot\Defaults)"]
  P3 --> P4["4. Local settings.json"]
```

> [!IMPORTANT]
> **`PolicyEnforcementMode`:** `0` (`Enforced`) bloquea los controles en la interfaz; `1` (`SeedDefaults`) precarga valores iniciales permitiendo personalización local.

---

## 3. Proactive Remediations y Comandos CLI

```powershell
AtlasScreenShot.exe --background          # Inicia silenciosamente en la bandeja
AtlasScreenShot.exe --capture Region      # Dispara captura inmediata
AtlasScreenShot.exe --version             # Muestra la versión instalada
AtlasScreenShot.exe --status              # Devuelve diagnóstico JSON para Intune
AtlasScreenShot.exe --update --silent     # Actualiza silenciosamente con SHA-256
AtlasScreenShot.exe --quit                # Cierra la instancia en ejecución
```

Catálogo completo de registros: [GROUP-POLICY-ADMX.md](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/docs/GROUP-POLICY-ADMX.md).

---

| Anterior | Inicio | Siguiente |
| :--- | :---: | ---: |
| [← 4. Atajos, Config. y Actualizaciones](Atajos-Configuracion-y-Actualizaciones) | [Inicio de la Wiki](Inicio-ES) | [6. Solución de Problemas y FAQ →](Solucion-de-Problemas-y-FAQ) |
