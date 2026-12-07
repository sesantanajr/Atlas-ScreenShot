<p align="center">
  <a href="Enterprise-Intune-and-ADMX-Policies">🇺🇸 English</a> · <a href="Implantacao-Corporativa-Intune-e-ADMX">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Inicio de la Wiki](Inicio-ES) › **Capítulo 5: Despliegue Corporativo (Intune y 36 ADMX)**

# 5. Despliegue Corporativo — Microsoft Intune, Marca Corporativa y 36 Directivas ADMX

Atlas ScreenShot v1.2.2 ofrece un **MSI autocontenido compatible con WDAC/AppLocker** (`C:\Program Files\Atlas ScreenShot\`), **36 directivas ADMX/ADML trilingües con recarga en vivo cada 5 segundos**, personalización de marca empresarial (`CompanyName`, logotipo y enlace de Soporte TI), motor híbrido `PrintScreen` para portátiles y ventanas elevadas, persistencia anti-cierre Watchdog y scripts de Intune Proactive Remediations.

<p align="center">
  <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/corporate-branding.png" alt="Personalización Corporativa ADMX y Directivas Activas" width="100%">
</p>

---

## 1. Despliegue Intune LOB MSI

```powershell
# Instalación silenciosa MSI con Marca Corporativa opcional (Intune LOB / Win32 / SCCM)
msiexec /i Atlas-ScreenShot-1.2.2-x64.msi /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=es-ES THEME=Dark ACCENT=4F6BF6 WORKFLOW=Annotate COMPANYNAME="Contoso Enterprise" SUPPORTLABEL="Soporte TI" SUPPORTURL="https://soporte.contoso.com" ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall PREVENTEXIT=1 ENABLEWATCHDOG=1
```

| Propiedad MSI | Predeterminado | Valores |
| --- | --- | --- |
| `AUTOSTART` / `REPLACEPRINTSCREEN` | `1` / `1` | `1` (habilitado) o `0` |
| `DEFAULTLANG` / `THEME` / `ACCENT` | `Auto` / `System` / `4F6BF6` | `en-US`, `pt-BR`, `es-ES` · `Dark`/`Light` · HEX 6 dígitos |
| `CAPTUREMODE` / `DELAYSECONDS` | `Region` / `0` | `Region`, `Circular`, `Window`, `Monitor`, `FullScreen`, `Freeform` · `0–30` |
| `ENABLEAUTOUPDATE` / `AUTOUPDATEMODE` | `1` / `AutoInstall` | `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` |
| `PREVENTEXIT` / `ENABLEWATCHDOG` / `PROTECTDACL` | `0` / `0` / `0` | `1` (protección anti-cierre, auto-recuperación Watchdog y endurecimiento DACL) |

---

## 2. Importación de las 36 Directivas ADMX / ADML

Importa `AtlasScreenShot.admx` y `AtlasScreenShot.adml` (`en-US`, `pt-BR`, `es-ES`) en **Intune › Devices › Configuration › Import ADMX** o cópialos al Central Store de GPO (`SYSVOL\...\PolicyDefinitions\`). Incluye la nueva categoría **Personalización Corporativa y Marca** (`CompanyName`, `CustomLogoPath`, `CustomSupportUrl`, `HideUpdateSettings`, `HideAboutSection`) y recarga automática cada 5 segundos sin reiniciar.

```mermaid
flowchart LR
  P1["1. Directiva HKLM<br/>(Dispositivo / GPO)"] --> P2["2. Directiva HKCU<br/>(Usuario / GPO)"]
  P2 --> P3["3. Valores MSI<br/>(HKLM\Software\AtlasScreenShot\Defaults)"]
  P3 --> P4["4. Local settings.json"]
```

> [!IMPORTANT]
> **`PolicyEnforcementMode`:** `0` (`Enforced`) bloquea los controles en la interfaz; `1` (`SeedDefaults`) precarga valores iniciales permitiendo personalización local. Los atajos y la protección de salida/Guardian configurados siempre son obligatorios. Solo se admiten versiones estables.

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
