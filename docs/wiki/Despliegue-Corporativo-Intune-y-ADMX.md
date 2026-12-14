<p align="center">
  <a href="Enterprise-Intune-and-ADMX-Policies">🇺🇸 English</a> · <a href="Implantacao-Corporativa-Intune-e-ADMX">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Inicio de la Wiki](Inicio-ES) › **Capítulo 5: Despliegue Corporativo (Intune y 49 ADMX)**

# 5. Despliegue Corporativo — Microsoft Intune, Resiliencia Guardian, DLP y 49 Directivas ADMX (`v1.2.6`)

Atlas ScreenShot **v1.2.6** ofrece un **MSI autocontenido compatible con WDAC/AppLocker** (`C:\Program Files\Atlas ScreenShot\`), **guardián independiente `AtlasGuardian.exe`** (`CREATE_BREAKAWAY_FROM_JOB` + Tarea Programada automática `\AtlasScreenShot\AtlasScreenShot-Guardian` con recuperación en `~150 ms`), **visibilidad permanente en la bandeja (`AlwaysShowTrayIcon`)**, **49 directivas ADMX/ADML trilingües (`revision="1.23"`)** con recarga en vivo cada 5 segundos, modo Quiosco (`PolicyEnforcementMode = 2`), DLP Solo Portapapeles (`DisableSaveToDisk`) e interceptación `Fn+Print` (`InterceptWinShiftS`) para portátiles modernos.

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.6/Atlas-ScreenShot-1.2.6-x64.msi">
    <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-msi-es.svg" alt="Descargar MSI 1.2.6" height="54">
  </a>
  &nbsp;&nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.6/Atlas-ScreenShot-1.2.6-admx-policies.zip">
    <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-admx-es.svg" alt="Descargar ADMX 1.2.6 (49 Directivas ZIP)" height="54">
  </a>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/corporate-branding.png" alt="Personalización Corporativa ADMX y Directivas Activas" width="100%">
</p>

---

## 1. Despliegue Intune LOB MSI (`23` Propiedades Públicas)

```powershell
# Instalación silenciosa MSI v1.2.6 con Resiliencia Guardian, Fn+Print y Marca Corporativa
msiexec /i Atlas-ScreenShot-1.2.6-x64.msi /qn /norestart AUTOSTART=1 PROTECTIONPROFILE=2 FORCEPRINTSCREEN=1 INTERCEPTWINSHIFTS=1 ALWAYSSHOWTRAY=1 DEFAULTLANG=es-ES THEME=Dark ACCENT=4F6BF6 WORKFLOW=Annotate COMPANYNAME="Contoso Enterprise" SUPPORTLABEL="Soporte TI" SUPPORTURL="https://soporte.contoso.com" ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall
```

| Propiedad MSI | Predeterminado | Valores |
| --- | --- | --- |
| `AUTOSTART` / `ALWAYSSHOWTRAY` | `1` / `1` | Inicio automático + Tarea Guardian e icono siempre visible (`IsPromoted=1`) |
| `PROTECTIONPROFILE` | `0` | `0` (`StandardUser`), `1` (`ManagedResilient`), **`2` (`StrictEnterprise`: Anti-Exit + `AtlasGuardian.exe` + DACL)** |
| `FORCEPRINTSCREEN` / `INTERCEPTWINSHIFTS` | `0` / `0` | `1` fuerza `PrintScreen` e intercepta `Win+Shift+S` emitido por `Fn+Print` en portátiles |
| `DISABLESAVETODISK` / `DISABLEQR` | `0` / `0` | `1` activa DLP Solo Portapapeles (sin guardar en disco) o desactiva lector QR |
| `DEFAULTLANG` / `THEME` / `ACCENT` | `Auto` / `System` / `4F6BF6` | `en-US`, `pt-BR`, `es-ES` · `Dark`/`Light` · HEX 6 dígitos |
| `CAPTUREMODE` / `DELAYSECONDS` / `JPEGQUALITY` | `Region` / `0` / `92` | `Region`, `Circular`, `Window`, `Monitor`, `FullScreen`, `Freeform` · `0–30s` · `50–100%` |
| `ENABLEAUTOUPDATE` / `AUTOUPDATEMODE` | `1` / `AutoInstall` | `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` |
| `PREVENTEXIT` / `ENABLEWATCHDOG` / `PROTECTDACL` | `0` / `0` / `0` | Controles granulares individuales si `PROTECTIONPROFILE` no está definido |

---

## 2. Importación de las 49 Directivas ADMX / ADML (`v1.2.6`)

Descarga **[`Atlas-ScreenShot-1.2.6-admx-policies.zip`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.6/Atlas-ScreenShot-1.2.6-admx-policies.zip)** e importa `AtlasScreenShot.admx` (`revision="1.23"`, compatible con el esquema XSD de Intune) y `AtlasScreenShot.adml` (`en-US`, `pt-BR`, `es-ES`) en **Intune › Devices › Configuration › Import ADMX** o cópialos al Central Store de GPO (`SYSVOL\...\PolicyDefinitions\`).

- **Resiliencia y Bandeja:** `Pol_ProtectionProfile` (`0/1/2` con `AtlasGuardian.exe`), `Pol_AlwaysShowTrayIcon` (`IsPromoted=1` + `TaskbarCreated`).
- **PrintScreen Forzado y Portátiles `Fn+Print`:** `Pol_ForcePrintScreenKey`, `Pol_InterceptWinShiftS`, `Pol_LockHotkeys` y los 12 atajos globales.
- **DLP, Estilo y Redacción (`v1.2.6`):** `Pol_DisableSaveToDisk` (Solo Portapapeles), `Pol_DisableQrScanner`, `Pol_JpegQuality`, `Pol_DefaultAnnotationStyle` (color, grosor `S/M/L`, Beauty Frame) y `Pol_PrivacyRedactionDefaults` (desenfoque Gaussiano y opacidad de foco).

```mermaid
flowchart LR
  P1["1. Directiva HKLM<br/>(Dispositivo / GPO)"] --> P2["2. Directiva HKCU<br/>(Usuario / GPO)"]
  P2 --> P3["3. Valores MSI<br/>(HKLM\Software\AtlasScreenShot\Defaults)"]
  P3 --> P4["4. Local settings.json"]
```

> [!IMPORTANT]
> **`PolicyEnforcementMode`:** `0` (`Enforced`) bloquea controles administrados; `1` (`SeedDefaults`) precarga valores iniciales permitiendo personalización; **`2` (`EnforcedLockedUi` — Modo Quiosco)** oculta las pestañas *Atajos*, *Ajustes* y *Sistema*. Los atajos y la protección de salida/Guardian configurados por directiva siempre son obligatorios, incluso en `SeedDefaults`. Las actualizaciones instalan solo versiones estables.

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
