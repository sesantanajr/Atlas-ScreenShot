<p align="center">
  <a href="Policy-Reference">🇺🇸 English</a> · <a href="Referencia-de-Politicas">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Manual](Inicio-ES) › [Corporativo](Despliegue-Corporativo-Intune-y-ADMX) › **Referencia de directivas**

# Referencia de directivas

Qué hace cada directiva de Atlas, qué ocurre en cada estado y qué escribe en el registro. Para importar las plantillas, crear el primer perfil y copiar recetas listas, empiece por [Directivas: paso a paso](Directivas-Paso-a-Paso).

## Cómo leer esta página

- **Habilitada, Deshabilitada y No configurada** son los estados que muestran Intune y el Editor de directivas de grupo. En las directivas con campos, Deshabilitada es lo mismo que No configurada.
- **En Intune** muestra el nombre en inglés, porque Intune solo acepta los textos en inglés de una plantilla importada.
- **También como predeterminado (✓)** significa que existe una segunda directiva con el mismo nombre, en la carpeta *Valores predeterminados (la persona puede cambiarlos)*. Define cómo viene la opción, y la elección de la persona vale más.
- **Registro y OMA-URI** trae un ejemplo listo para copiar. En las directivas de activar y desactivar, use `/d 0` y `<disabled/>` para deshabilitar.

## Dónde quedan los valores

| | Obligatorio | Valor predeterminado |
| --- | --- | --- |
| Equipo | `HKLM\Software\Policies\AtlasScreenShot` | `HKLM\Software\Policies\AtlasScreenShot\Recommended` |
| Usuario | `HKCU\Software\Policies\AtlasScreenShot` | `HKCU\Software\Policies\AtlasScreenShot\Recommended` |

El nombre y el tipo del valor son los mismos en las cuatro claves. Un cambio se aplica al instante, sin reiniciar Atlas.

## Quién decide cada opción

Se aplica el primero que esté definido:

1. Directiva obligatoria del equipo
2. Directiva obligatoria del usuario
3. Elección de la persona
4. Valor predeterminado del equipo
5. Valor predeterminado del usuario
6. [Opciones del instalador](Actualizaciones-e-Instalacion-Silenciosa#opciones-del-instalador)
7. Cómo viene Atlas

## Todas las directivas

<!-- policies -->

Son 53 directivas. Las 36 marcadas con ✓ también existen como valor predeterminado.

- [Regla general](#regla-general)
- [Captura y atajos](#captura-y-atajos)
- [Apariencia e idioma](#apariencia-e-idioma)
- [Inicio y archivos](#inicio-y-archivos)
- [Anotaciones y protección de datos](#anotaciones-y-protección-de-datos)
- [Actualizaciones](#actualizaciones)
- [Mantener Atlas siempre activo](#mantener-atlas-siempre-activo)
- [Marca e interfaz](#marca-e-interfaz)

### Regla general

#### Qué significan las directivas

En Intune: **What the policies mean**.

Decide si las directivas de esta carpeta son obligatorias. Para elegir opción por opción, deje Obligatorio y use también la carpeta “Valores predeterminados (la persona puede cambiarlos)”.

Con Valor predeterminado, siguen siendo obligatorios los atajos, la protección y lo que no tiene opción en el programa, como impedir guardar en disco. Quien abre Atlas por primera vez se queda con los valores que puede cambiar, incluso después de retirar la directiva.

| Opción (`PolicyEnforcementMode`) | Valor en el registro |
| --- | --- |
| Obligatorio: la persona no cambia lo que define la directiva | `0` |
| Valor predeterminado: la persona puede cambiarlo, menos atajos, protección y bloqueos | `1` |
| Quiosco: obligatorio, y la ventana solo muestra la página de captura | `2` |

**No configurada:** Se aplica Obligatorio.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v PolicyEnforcementMode /t REG_DWORD /d 0 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot/Pol_PolicyEnforcementMode
```

Valor (cadena):

```xml
<enabled/>
<data id="El_PolicyEnforcementMode" value="0"/>
```

</details>

### Captura y atajos

Tecla Imprimir pantalla, atajos, modo de captura y qué ocurre después de capturar.

| Directiva | Valor en el registro | También como predeterminado |
| --- | --- | --- |
| [Imprimir pantalla siempre abre Atlas](#imprimir-pantalla-siempre-abre-atlas) | `ForcePrintScreenKey` | ✓ |
| [Capturar con la tecla Imprimir pantalla](#capturar-con-la-tecla-imprimir-pantalla) | `ReplacePrintScreen` | ✓ |
| [Capturar también con Win + Mayús + S](#capturar-también-con-win--mayús--s) | `InterceptWinShiftS` | ✓ |
| [Compatibilidad de Imprimir pantalla con portátiles](#compatibilidad-de-imprimir-pantalla-con-portátiles) | `AllowPrintScreenFallbacks` | ✓ |
| [Bloquear todos los atajos](#bloquear-todos-los-atajos) | `LockHotkeys` |  |
| [Atajo principal](#atajo-principal) | `PrimaryPrintHotkeyPreset`, `PrimaryPrintHotkey` | ✓ |
| [Atajos de cada acción](#atajos-de-cada-acción) | `RegionHotkey` + 10 | ✓ |
| [Modo de captura predeterminado](#modo-de-captura-predeterminado) | `DefaultCaptureMode` | ✓ |
| [Retardo antes de la captura](#retardo-antes-de-la-captura) | `DefaultDelaySeconds` | ✓ |
| [Qué ocurre después de seleccionar](#qué-ocurre-después-de-seleccionar) | `PostCaptureWorkflow` | ✓ |
| [Incluir el puntero del ratón](#incluir-el-puntero-del-ratón) | `IncludeCursor` | ✓ |
| [Miniatura después de la captura](#miniatura-después-de-la-captura) | `ShowNotifications` | ✓ |

#### Imprimir pantalla siempre abre Atlas

En Intune: **Print Screen always opens Atlas**. También existe como valor predeterminado, que la persona puede cambiar.

La tecla Imprimir pantalla abre Atlas aunque el atajo principal sea otro.

Es la directiva que convierte a Atlas en el programa de captura del equipo: la opción que devuelve la tecla a Windows queda bloqueada, y Atlas vuelve a desactivar la captura del propio Windows en la tecla Imprimir pantalla si alguien la activa en Configuración › Accesibilidad › Teclado.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | Imprimir pantalla siempre es de Atlas. |
| Deshabilitada | Imprimir pantalla solo abre Atlas cuando es el atajo principal o cuando la directiva “Capturar con la tecla Imprimir pantalla” está habilitada. |
| No configurada | Cada persona decide. Viene desactivado. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ForcePrintScreenKey /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_ForcePrintScreenKey
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_ForcePrintScreenKey_Recommended
```

Valor (cadena):

```xml
<enabled/>
```

</details>

#### Capturar con la tecla Imprimir pantalla

En Intune: **Capture with the Print Screen key**. También existe como valor predeterminado, que la persona puede cambiar.

Decide quién responde a la tecla Imprimir pantalla: Atlas o la Herramienta Recortes de Windows.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | Imprimir pantalla abre Atlas. |
| Deshabilitada | Imprimir pantalla sigue siendo de Windows. |
| No configurada | Cada persona decide. Viene activado. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ReplacePrintScreen /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_ReplacePrintScreen
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_ReplacePrintScreen_Recommended
```

Valor (cadena):

```xml
<enabled/>
```

</details>

#### Capturar también con Win + Mayús + S

En Intune: **Also capture with Win + Shift + S**. También existe como valor predeterminado, que la persona puede cambiar.

Win + Mayús + S pasa a abrir Atlas en lugar de la Herramienta Recortes. Muchos portátiles envían esa combinación cuando la persona pulsa Fn + Impr.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | Win + Mayús + S abre Atlas. |
| Deshabilitada | Win + Mayús + S sigue siendo de Windows. |
| No configurada | Cada persona decide. Viene desactivado. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v InterceptWinShiftS /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_InterceptWinShiftS
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_InterceptWinShiftS_Recommended
```

Valor (cadena):

```xml
<enabled/>
```

</details>

#### Compatibilidad de Imprimir pantalla con portátiles

En Intune: **Print Screen compatibility with laptops**. También existe como valor predeterminado, que la persona puede cambiar.

Reconoce Fn + Impr, Mayús + Impr y los teclados que solo avisan a Windows cuando se suelta la tecla.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | Esas teclas también abren Atlas. |
| Deshabilitada | Solo la combinación exacta abre Atlas. |
| No configurada | Cada persona decide. Viene activado. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v AllowPrintScreenFallbacks /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_AllowPrintScreenFallbacks
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_AllowPrintScreenFallbacks_Recommended
```

Valor (cadena):

```xml
<enabled/>
```

</details>

#### Bloquear todos los atajos

En Intune: **Lock every shortcut**.

Nadie cambia los atajos ni las opciones de la tecla Imprimir pantalla en la aplicación.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | Los atajos quedan bloqueados: se aplican los definidos por directiva y, en los demás, los que ya estaban en uso. |
| Deshabilitada | Cada persona elige los atajos que ninguna directiva define. |
| No configurada | Lo mismo que Deshabilitada. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v LockHotkeys /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_LockHotkeys
```

Valor (cadena):

```xml
<enabled/>
```

</details>

#### Atajo principal

En Intune: **Main shortcut**. También existe como valor predeterminado, que la persona puede cambiar.

Combinación que abre la captura en el modo predeterminado. Elija en la lista o escriba otra en el campo de texto, que vale más que la lista. Fn + Imprimir pantalla activa también la compatibilidad con portátiles y Win + Mayús + S.

| Opción (`PrimaryPrintHotkeyPreset`) | Valor en el registro |
| --- | --- |
| Imprimir pantalla (recomendado) | `PrintScreen` |
| Fn + Imprimir pantalla (portátiles) | `Fn+PrintScreen` |
| Ctrl + Mayús + S | `Ctrl+Shift+S` |
| Ctrl + Mayús + P | `Ctrl+Shift+P` |
| F12 | `F12` |
| F10 | `F10` |
| Alt + Imprimir pantalla | `Alt+PrintScreen` |
| Ctrl + Imprimir pantalla | `Ctrl+PrintScreen` |
| Mayús + Imprimir pantalla | `Shift+PrintScreen` |
| Otra, escrita en el campo de abajo | `Custom` |

| Campo | Valor en el registro | Acepta | Viene con |
| --- | --- | --- | --- |
| Otra combinación (opcional, por ejemplo Ctrl+Alt+K) | `PrimaryPrintHotkey` | texto de hasta 64 caracteres | en blanco |

**No configurada:** Cada persona decide. Viene con Imprimir pantalla.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v PrimaryPrintHotkeyPreset /t REG_SZ /d "Custom" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v PrimaryPrintHotkey /t REG_SZ /d "Ctrl+Alt+K" /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_PrimaryPrintHotkey
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_PrimaryPrintHotkey_Recommended
```

Valor (cadena):

```xml
<enabled/>
<data id="El_PrimaryPrintHotkeyPreset" value="Custom"/>
<data id="El_PrimaryPrintHotkey" value="Ctrl+Alt+K"/>
```

</details>

#### Atajos de cada acción

En Intune: **Shortcuts of each action**. También existe como valor predeterminado, que la persona puede cambiar.

Un campo para cada acción. Escriba las teclas en inglés, con el signo más: Ctrl+Shift+S, Alt+PrintScreen, F9. Un campo en blanco no define nada, y la persona sigue eligiendo ese atajo. None deja la acción sin atajo.

| Campo | Valor en el registro | Acepta | Viene con |
| --- | --- | --- | --- |
| Capturar un área | `RegionHotkey` | texto de hasta 64 caracteres | `Ctrl+Shift+S` |
| Capturar en círculo | `CircularHotkey` | texto de hasta 64 caracteres | `Ctrl+Shift+C` |
| Capturar en forma libre | `FreeformHotkey` | texto de hasta 64 caracteres | `Ctrl+Shift+L` |
| Repetir la última área | `RepeatLastRegionHotkey` | texto de hasta 64 caracteres | `Ctrl+Shift+R` |
| Capturar una ventana | `WindowHotkey` | texto de hasta 64 caracteres | `Alt+PrintScreen` |
| Capturar una pantalla | `MonitorHotkey` | texto de hasta 64 caracteres | `Ctrl+Alt+PrintScreen` |
| Capturar todas las pantallas | `FullScreenHotkey` | texto de hasta 64 caracteres | `Ctrl+PrintScreen` |
| Capturar con retardo | `DelayedCaptureHotkey` | texto de hasta 64 caracteres | `Ctrl+Shift+D` |
| Copiar texto de la pantalla | `QuickOcrHotkey` | texto de hasta 64 caracteres | `Ctrl+Shift+O` |
| Cuentagotas de color | `ColorPickerHotkey` | texto de hasta 64 caracteres | `Ctrl+Shift+P` |
| Abrir la ventana de Atlas | `OpenAppHotkey` | texto de hasta 64 caracteres | `Ctrl+Shift+A` |

**No configurada:** Cada persona decide. Vienen con los valores que ya aparecen en los campos.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v RegionHotkey /t REG_SZ /d "Ctrl+Shift+S" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v CircularHotkey /t REG_SZ /d "Ctrl+Shift+C" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v FreeformHotkey /t REG_SZ /d "Ctrl+Shift+L" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v RepeatLastRegionHotkey /t REG_SZ /d "Ctrl+Shift+R" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v WindowHotkey /t REG_SZ /d "Alt+PrintScreen" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v MonitorHotkey /t REG_SZ /d "Ctrl+Alt+PrintScreen" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v FullScreenHotkey /t REG_SZ /d "Ctrl+PrintScreen" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DelayedCaptureHotkey /t REG_SZ /d "Ctrl+Shift+D" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v QuickOcrHotkey /t REG_SZ /d "Ctrl+Shift+O" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ColorPickerHotkey /t REG_SZ /d "Ctrl+Shift+P" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v OpenAppHotkey /t REG_SZ /d "Ctrl+Shift+A" /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_SecondaryHotkeys
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_SecondaryHotkeys_Recommended
```

Valor (cadena):

```xml
<enabled/>
<data id="El_RegionHotkey" value="Ctrl+Shift+S"/>
<data id="El_CircularHotkey" value="Ctrl+Shift+C"/>
<data id="El_FreeformHotkey" value="Ctrl+Shift+L"/>
<data id="El_RepeatLastRegionHotkey" value="Ctrl+Shift+R"/>
<data id="El_WindowHotkey" value="Alt+PrintScreen"/>
<data id="El_MonitorHotkey" value="Ctrl+Alt+PrintScreen"/>
<data id="El_FullScreenHotkey" value="Ctrl+PrintScreen"/>
<data id="El_DelayedCaptureHotkey" value="Ctrl+Shift+D"/>
<data id="El_QuickOcrHotkey" value="Ctrl+Shift+O"/>
<data id="El_ColorPickerHotkey" value="Ctrl+Shift+P"/>
<data id="El_OpenAppHotkey" value="Ctrl+Shift+A"/>
```

</details>

#### Modo de captura predeterminado

En Intune: **Default capture mode**. También existe como valor predeterminado, que la persona puede cambiar.

Modo que usan el atajo principal y el clic en el icono de la bandeja.

| Opción (`DefaultCaptureMode`) | Valor en el registro |
| --- | --- |
| Área | `Region` |
| Círculo | `Circular` |
| Ventana | `Window` |
| Una pantalla | `Monitor` |
| Todas las pantallas | `FullScreen` |
| Forma libre | `Freeform` |

**No configurada:** Cada persona decide. Viene con Área.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultCaptureMode /t REG_SZ /d "Window" /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_DefaultCaptureMode
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_DefaultCaptureMode_Recommended
```

Valor (cadena):

```xml
<enabled/>
<data id="El_DefaultCaptureMode" value="Window"/>
```

</details>

#### Retardo antes de la captura

En Intune: **Delay before the capture**. También existe como valor predeterminado, que la persona puede cambiar.

Segundos de espera antes de cada captura, de 0 a 30. Da tiempo de abrir un menú que debe aparecer en la imagen.

| Campo | Valor en el registro | Acepta | Viene con |
| --- | --- | --- | --- |
| Segundos (0 a 30) | `DefaultDelaySeconds` | número de 0 a 30 | `0` |

**No configurada:** Cada persona decide. Viene con 0.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultDelaySeconds /t REG_DWORD /d 3 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_DefaultDelaySeconds
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_DefaultDelaySeconds_Recommended
```

Valor (cadena):

```xml
<enabled/>
<data id="El_DefaultDelaySeconds" value="3"/>
```

</details>

#### Qué ocurre después de seleccionar

En Intune: **What happens after the selection**. También existe como valor predeterminado, que la persona puede cambiar.

Lo que hace Atlas cuando la persona suelta el ratón.

| Opción (`PostCaptureWorkflow`) | Valor en el registro |
| --- | --- |
| Mostrar las herramientas de anotación | `Annotate` |
| Copiar y terminar | `QuickCopy` |
| Guardar, copiar y terminar | `QuickSaveAndCopy` |
| Abrir en el editor | `OpenStudio` |

**No configurada:** Cada persona decide. Viene con las herramientas de anotación.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v PostCaptureWorkflow /t REG_SZ /d "QuickCopy" /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_PostCaptureWorkflow
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_PostCaptureWorkflow_Recommended
```

Valor (cadena):

```xml
<enabled/>
<data id="El_PostCaptureWorkflow" value="QuickCopy"/>
```

</details>

#### Incluir el puntero del ratón

En Intune: **Include the mouse pointer**. Desde la versión 2.0.2. También existe como valor predeterminado, que la persona puede cambiar.

Dibuja el puntero del ratón en la imagen. Útil para tutoriales.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | El puntero aparece en las capturas. |
| Deshabilitada | El puntero nunca aparece. |
| No configurada | Cada persona decide. Viene desactivado. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v IncludeCursor /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_IncludeCursor
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_IncludeCursor_Recommended
```

Valor (cadena):

```xml
<enabled/>
```

</details>

#### Miniatura después de la captura

En Intune: **Thumbnail after the capture**. Desde la versión 2.0.2. También existe como valor predeterminado, que la persona puede cambiar.

Tarjeta en la esquina de la pantalla para editar, arrastrar, fijar o abrir la carpeta. Los avisos de error aparecen siempre.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | La tarjeta aparece después de cada captura. |
| Deshabilitada | La captura termina sin aviso. |
| No configurada | Cada persona decide. Viene activado. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ShowNotifications /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_ShowNotifications
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_ShowNotifications_Recommended
```

Valor (cadena):

```xml
<enabled/>
```

</details>

### Apariencia e idioma

Idioma, tema, color de énfasis y lo que aparece durante la selección.

| Directiva | Valor en el registro | También como predeterminado |
| --- | --- | --- |
| [Idioma de la aplicación](#idioma-de-la-aplicación) | `AppLanguage` | ✓ |
| [Tema claro u oscuro](#tema-claro-u-oscuro) | `AppThemeMode` | ✓ |
| [Color de énfasis](#color-de-énfasis) | `ThemeAccentPreset`, `ThemeAccentColor` | ✓ |
| [Lupa durante la selección](#lupa-durante-la-selección) | `ShowMagnifierLoupe` | ✓ |
| [Líneas guía durante la selección](#líneas-guía-durante-la-selección) | `ShowCrosshairGuides` | ✓ |
| [Sonido al capturar](#sonido-al-capturar) | `PlayCaptureSound` | ✓ |
| [Fondo del marco en el editor](#fondo-del-marco-en-el-editor) | `DefaultStudioBackdrop` | ✓ |

#### Idioma de la aplicación

En Intune: **Language of the application**. También existe como valor predeterminado, que la persona puede cambiar.

Idioma de las ventanas, los menús y los mensajes de Atlas.

| Opción (`AppLanguage`) | Valor en el registro |
| --- | --- |
| Igual que Windows | `Auto` |
| Portugués (Brasil) | `pt-BR` |
| Español | `es-ES` |
| Inglés | `en-US` |

**No configurada:** Cada persona decide. Viene igual que el idioma de Windows.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v AppLanguage /t REG_SZ /d "es-ES" /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AppearanceLanguage/Pol_AppLanguage
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AppearanceLanguage_Recommended/Pol_AppLanguage_Recommended
```

Valor (cadena):

```xml
<enabled/>
<data id="El_AppLanguage" value="es-ES"/>
```

</details>

#### Tema claro u oscuro

En Intune: **Light or dark theme**. También existe como valor predeterminado, que la persona puede cambiar.

Tema de las ventanas de Atlas.

| Opción (`AppThemeMode`) | Valor en el registro |
| --- | --- |
| Igual que Windows | `System` |
| Oscuro | `Dark` |
| Claro | `Light` |

**No configurada:** Cada persona decide. Viene igual que Windows.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v AppThemeMode /t REG_SZ /d "Dark" /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AppearanceLanguage/Pol_AppThemeMode
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AppearanceLanguage_Recommended/Pol_AppThemeMode_Recommended
```

Valor (cadena):

```xml
<enabled/>
<data id="El_AppThemeMode" value="Dark"/>
```

</details>

#### Color de énfasis

En Intune: **Accent color**. También existe como valor predeterminado, que la persona puede cambiar.

Color de los botones y las selecciones. Elija en la lista o escriba el color de la empresa en #RRGGBB, que vale más que la lista.

| Opción (`ThemeAccentPreset`) | Valor en el registro |
| --- | --- |
| Azul (#3B82F6) | `#3B82F6` |
| Cian (#06B6D4) | `#06B6D4` |
| Dorado (#D99B26) | `#D99B26` |
| Esmeralda (#10B981) | `#10B981` |
| Violeta (#8B5CF6) | `#8B5CF6` |
| Rojo (#EF4444) | `#EF4444` |
| Rosa (#F43F5E) | `#F43F5E` |
| Índigo (#6366F1) | `#6366F1` |
| Naranja (#F97316) | `#F97316` |
| Gris (#64748B) | `#64748B` |

| Campo | Valor en el registro | Acepta | Viene con |
| --- | --- | --- | --- |
| Otro color (opcional, por ejemplo #2563EB) | `ThemeAccentColor` | texto de hasta 16 caracteres | en blanco |

**No configurada:** Cada persona decide. Viene con el azul de Atlas.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ThemeAccentPreset /t REG_SZ /d "#10B981" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ThemeAccentColor /t REG_SZ /d "#2563EB" /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AppearanceLanguage/Pol_ThemeAccentColor
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AppearanceLanguage_Recommended/Pol_ThemeAccentColor_Recommended
```

Valor (cadena):

```xml
<enabled/>
<data id="El_ThemeAccentPreset" value="#10B981"/>
<data id="El_ThemeAccentColor" value="#2563EB"/>
```

</details>

#### Lupa durante la selección

En Intune: **Loupe during the selection**. También existe como valor predeterminado, que la persona puede cambiar.

Amplía los píxeles y muestra el color bajo el puntero.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | La lupa aparece. |
| Deshabilitada | La lupa no aparece. |
| No configurada | Cada persona decide. Viene activado. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ShowMagnifierLoupe /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AppearanceLanguage/Pol_ShowMagnifierLoupe
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AppearanceLanguage_Recommended/Pol_ShowMagnifierLoupe_Recommended
```

Valor (cadena):

```xml
<enabled/>
```

</details>

#### Líneas guía durante la selección

En Intune: **Guide lines during the selection**. También existe como valor predeterminado, que la persona puede cambiar.

Cruz que atraviesa la pantalla y ayuda a alinear el área.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | Las líneas aparecen. |
| Deshabilitada | Las líneas no aparecen. |
| No configurada | Cada persona decide. Viene activado. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ShowCrosshairGuides /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AppearanceLanguage/Pol_ShowCrosshairGuides
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AppearanceLanguage_Recommended/Pol_ShowCrosshairGuides_Recommended
```

Valor (cadena):

```xml
<enabled/>
```

</details>

#### Sonido al capturar

En Intune: **Capture sound**. También existe como valor predeterminado, que la persona puede cambiar.

Un clic discreto cuando termina la captura.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | El sonido se oye. |
| Deshabilitada | Sin sonido. |
| No configurada | Cada persona decide. Viene desactivado. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v PlayCaptureSound /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AppearanceLanguage/Pol_PlayCaptureSound
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AppearanceLanguage_Recommended/Pol_PlayCaptureSound_Recommended
```

Valor (cadena):

```xml
<enabled/>
```

</details>

#### Fondo del marco en el editor

En Intune: **Frame background in the editor**. También existe como valor predeterminado, que la persona puede cambiar.

Fondo de color puesto alrededor de las capturas abiertas en el editor. Con un fondo definido, el marco ya viene activado.

| Opción (`DefaultStudioBackdrop`) | Valor en el registro |
| --- | --- |
| Ninguno | `None` |
| Obsidian (oscuro) | `Obsidian` |
| Aurora (índigo y cian) | `Aurora` |
| Oceanic (azul) | `Oceanic` |
| Emerald (verde) | `Emerald` |
| Sunset (ámbar y rojo) | `Sunset` |
| Slate (gris claro) | `Slate` |

**No configurada:** Cada persona decide. Viene sin fondo.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultStudioBackdrop /t REG_SZ /d "Aurora" /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AppearanceLanguage/Pol_DefaultStudioBackdrop
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AppearanceLanguage_Recommended/Pol_DefaultStudioBackdrop_Recommended
```

Valor (cadena):

```xml
<enabled/>
<data id="El_DefaultStudioBackdrop" value="Aurora"/>
```

</details>

### Inicio y archivos

Inicio con Windows, portapapeles, carpeta, nombre y formato de los archivos.

| Directiva | Valor en el registro | También como predeterminado |
| --- | --- | --- |
| [Abrir con Windows](#abrir-con-windows) | `StartWithWindows` | ✓ |
| [Abrir solo en la bandeja](#abrir-solo-en-la-bandeja) | `StartMinimizedInTray` | ✓ |
| [Seguir activo al cerrar la ventana](#seguir-activo-al-cerrar-la-ventana) | `CloseToTray` | ✓ |
| [Copiar automáticamente](#copiar-automáticamente) | `AutoCopyToClipboard` | ✓ |
| [Guardar automáticamente](#guardar-automáticamente) | `AutoSaveCaptures` | ✓ |
| [Carpeta de las capturas](#carpeta-de-las-capturas) | `DefaultSaveFolder` | ✓ |
| [Nombre de los archivos](#nombre-de-los-archivos) | `DefaultFileNamePattern` | ✓ |
| [Formato de la imagen](#formato-de-la-imagen) | `DefaultImageFormat` | ✓ |
| [Calidad del JPEG](#calidad-del-jpeg) | `JpegQuality` | ✓ |

#### Abrir con Windows

En Intune: **Start with Windows**. También existe como valor predeterminado, que la persona puede cambiar.

Los atajos solo funcionan con Atlas abierto. Con esta opción se abre solo, en la bandeja, cuando la persona inicia sesión.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | Atlas siempre se abre con Windows. |
| Deshabilitada | Atlas no se abre solo, salvo que la protección lo exija. |
| No configurada | Cada persona decide. Viene activado. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v StartWithWindows /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_StartWithWindows
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_StartWithWindows_Recommended
```

Valor (cadena):

```xml
<enabled/>
```

</details>

#### Abrir solo en la bandeja

En Intune: **Start in the tray only**. Desde la versión 2.0.2. También existe como valor predeterminado, que la persona puede cambiar.

Decide si la ventana de Atlas aparece cuando se abre junto con Windows.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | Solo aparece el icono de la bandeja. |
| Deshabilitada | La ventana también se abre. |
| No configurada | Cada persona decide. Viene activado. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v StartMinimizedInTray /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_StartMinimizedInTray
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_StartMinimizedInTray_Recommended
```

Valor (cadena):

```xml
<enabled/>
```

</details>

#### Seguir activo al cerrar la ventana

En Intune: **Keep running when the window closes**. Desde la versión 2.0.2. También existe como valor predeterminado, que la persona puede cambiar.

Cerrar la ventana deja Atlas en la bandeja, con los atajos funcionando. Las directivas de protección ya lo exigen.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | Atlas sigue en la bandeja. |
| Deshabilitada | Cerrar la ventana cierra Atlas, y la persona no puede activar “Sin opción de salir”. |
| No configurada | Cada persona decide. Viene activado. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v CloseToTray /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_CloseToTray
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_CloseToTray_Recommended
```

Valor (cadena):

```xml
<enabled/>
```

</details>

#### Copiar automáticamente

En Intune: **Copy automatically**. También existe como valor predeterminado, que la persona puede cambiar.

Cada captura terminada va al portapapeles.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | La captura queda lista para pegar. |
| Deshabilitada | La persona copia cuando quiera. |
| No configurada | Cada persona decide. Viene activado. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v AutoCopyToClipboard /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_AutoCopyToClipboard
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_AutoCopyToClipboard_Recommended
```

Valor (cadena):

```xml
<enabled/>
```

</details>

#### Guardar automáticamente

En Intune: **Save automatically**. También existe como valor predeterminado, que la persona puede cambiar.

Guarda una copia de cada captura en la carpeta definida en “Carpeta de las capturas”.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | Cada captura se convierte en un archivo. |
| Deshabilitada | Solo se guarda lo que la persona guarde. |
| No configurada | Cada persona decide. Viene desactivado. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v AutoSaveCaptures /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_AutoSaveCaptures
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_AutoSaveCaptures_Recommended
```

Valor (cadena):

```xml
<enabled/>
```

</details>

#### Carpeta de las capturas

En Intune: **Folder of the captures**. También existe como valor predeterminado, que la persona puede cambiar.

Dónde se guardan los archivos. Acepta variables de Windows, por ejemplo %OneDriveCommercial%\Capturas.

Es la carpeta del guardado automático y la que se abre en “Guardar como”. En esa ventana, la persona todavía puede elegir otra.

| Campo | Valor en el registro | Acepta | Viene con |
| --- | --- | --- | --- |
| Carpeta | `DefaultSaveFolder` | texto de hasta 260 caracteres | `%USERPROFILE%\Pictures\Atlas ScreenShot` |

**No configurada:** Cada persona decide. Viene con %USERPROFILE%\Pictures\Atlas ScreenShot.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultSaveFolder /t REG_SZ /d "%OneDriveCommercial%\Capturas" /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_DefaultSaveFolder
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_DefaultSaveFolder_Recommended
```

Valor (cadena):

```xml
<enabled/>
<data id="El_DefaultSaveFolder" value="%OneDriveCommercial%\Capturas"/>
```

</details>

#### Nombre de los archivos

En Intune: **Name of the files**. También existe como valor predeterminado, que la persona puede cambiar.

Modelo del nombre, sin la extensión. Atlas reemplaza {company}, {user}, {machine}, {date}, {time} y {seq} por los valores del momento.

Es el nombre del guardado automático y el que sugiere “Guardar como”. En esa ventana, la persona todavía puede escribir otro.

| Campo | Valor en el registro | Acepta | Viene con |
| --- | --- | --- | --- |
| Modelo del nombre | `DefaultFileNamePattern` | texto de hasta 120 caracteres | `{company}_{date}_{time}_{seq}` |

**No configurada:** Cada persona decide. Viene con el nombre de Atlas, la fecha y la hora.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultFileNamePattern /t REG_SZ /d "{company}_{user}_{date}_{time}" /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_DefaultFileNamePattern
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_DefaultFileNamePattern_Recommended
```

Valor (cadena):

```xml
<enabled/>
<data id="El_DefaultFileNamePattern" value="{company}_{user}_{date}_{time}"/>
```

</details>

#### Formato de la imagen

En Intune: **Picture format**. También existe como valor predeterminado, que la persona puede cambiar.

PNG se abre en cualquier lugar. WebP tampoco pierde calidad y ocupa menos. JPEG es el más pequeño, con pérdida.

Es el formato del guardado automático y el que sugiere “Guardar como”. En esa ventana, la persona todavía puede elegir otro.

| Opción (`DefaultImageFormat`) | Valor en el registro |
| --- | --- |
| PNG | `PNG` |
| WebP | `WEBP` |
| JPEG | `JPEG` |
| BMP | `BMP` |

**No configurada:** Cada persona decide. Viene con PNG.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultImageFormat /t REG_SZ /d "WEBP" /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_DefaultImageFormat
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_DefaultImageFormat_Recommended
```

Valor (cadena):

```xml
<enabled/>
<data id="El_DefaultImageFormat" value="WEBP"/>
```

</details>

#### Calidad del JPEG

En Intune: **JPEG quality**. También existe como valor predeterminado, que la persona puede cambiar.

De 50 a 100. Solo se aplica a los archivos JPEG.

| Campo | Valor en el registro | Acepta | Viene con |
| --- | --- | --- | --- |
| Calidad (50 a 100) | `JpegQuality` | número de 50 a 100 | `94` |

**No configurada:** Cada persona decide. Viene con 94.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v JpegQuality /t REG_DWORD /d 90 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_JpegQuality
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_JpegQuality_Recommended
```

Valor (cadena):

```xml
<enabled/>
<data id="El_JpegQuality" value="90"/>
```

</details>

### Anotaciones y protección de datos

Marca de agua, bloqueo de guardar en disco, lectura de texto y códigos, y estilo de las anotaciones.

| Directiva | Valor en el registro | También como predeterminado |
| --- | --- | --- |
| [Impedir guardar en disco](#impedir-guardar-en-disco) | `DisableSaveToDisk` |  |
| [Marca de agua en cada captura](#marca-de-agua-en-cada-captura) | `EnforceWatermark` | ✓ |
| [Texto de la marca de agua](#texto-de-la-marca-de-agua) | `WatermarkTemplate` | ✓ |
| [Desactivar la lectura de texto (OCR)](#desactivar-la-lectura-de-texto-ocr) | `DisableOcr` |  |
| [Desactivar la lectura de códigos](#desactivar-la-lectura-de-códigos) | `DisableQrScanner` |  |
| [Desactivar fijar en la pantalla](#desactivar-fijar-en-la-pantalla) | `DisablePinToScreen` |  |
| [Cantidad de capturas recientes](#cantidad-de-capturas-recientes) | `MaxHistoryItems` |  |
| [Primer número de los pasos](#primer-número-de-los-pasos) | `DefaultStepStartNumber` | ✓ |
| [Estilo de las anotaciones](#estilo-de-las-anotaciones) | `DefaultStrokeColor`, `DefaultStrokeThickness`, `BeautyFrameByDefault` | ✓ |
| [Intensidad de desenfocar, pixelar y destacar](#intensidad-de-desenfocar-pixelar-y-destacar) | `BlurStrength`, `DimOpacityPercent` | ✓ |

#### Impedir guardar en disco

En Intune: **Block saving to disk**.

Para entornos con datos confidenciales. Las capturas solo van al portapapeles: sin guardar, sin abrir la carpeta y sin arrastrar a otros programas.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | Atlas no guarda ni exporta archivos. La persona todavía puede pegar la imagen en otro programa y guardarla allí. Las capturas recientes no pasan de una versión a otra. |
| Deshabilitada | La persona puede guardar. |
| No configurada | Lo mismo que Deshabilitada. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DisableSaveToDisk /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_DisableSaveToDisk
```

Valor (cadena):

```xml
<enabled/>
```

</details>

#### Marca de agua en cada captura

En Intune: **Watermark on every capture**. También existe como valor predeterminado, que la persona puede cambiar.

Estampa un texto en la esquina de la imagen. Mientras la directiva “Texto de la marca de agua” no defina el texto, cada persona puede cambiarlo.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | Cada captura lleva el texto, y nadie lo quita en el editor. Solo no hay espacio para él en una imagen de menos de 90 puntos de ancho y menos de 50 de alto. |
| Deshabilitada | Ninguna captura lleva el texto. |
| No configurada | Cada persona decide. Viene desactivado. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v EnforceWatermark /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_EnforceWatermark
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AnnotationsGovernance_Recommended/Pol_EnforceWatermark_Recommended
```

Valor (cadena):

```xml
<enabled/>
```

</details>

#### Texto de la marca de agua

En Intune: **Text of the watermark**. También existe como valor predeterminado, que la persona puede cambiar.

Atlas reemplaza {company}, {user}, {machine}, {date} y {time} por los valores del momento. Solo aparece con la marca de agua activada.

| Campo | Valor en el registro | Acepta | Viene con |
| --- | --- | --- | --- |
| Texto | `WatermarkTemplate` | texto de hasta 160 caracteres | `{user} · {machine} · {date} {time}` |

**No configurada:** Cada persona decide. Viene con usuario, equipo, fecha y hora.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v WatermarkTemplate /t REG_SZ /d "{company} · {user} · {date} {time}" /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_WatermarkTemplate
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AnnotationsGovernance_Recommended/Pol_WatermarkTemplate_Recommended
```

Valor (cadena):

```xml
<enabled/>
<data id="El_WatermarkTemplate" value="{company} · {user} · {date} {time}"/>
```

</details>

#### Desactivar la lectura de texto (OCR)

En Intune: **Turn off text reading (OCR)**.

Quita los botones y el atajo que copian el texto de una imagen. La lectura se hace en el propio equipo y nunca envía nada.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | Nadie copia texto de la pantalla con Atlas. |
| Deshabilitada | La lectura de texto funciona. |
| No configurada | Lo mismo que Deshabilitada. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DisableOcr /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_DisableOcr
```

Valor (cadena):

```xml
<enabled/>
```

</details>

#### Desactivar la lectura de códigos

En Intune: **Turn off code reading**.

Quita los botones que leen códigos QR y de barras. No depende de la directiva de la lectura de texto.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | Nadie lee códigos con Atlas. |
| Deshabilitada | La lectura de códigos funciona. |
| No configurada | Lo mismo que Deshabilitada. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DisableQrScanner /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_DisableQrScanner
```

Valor (cadena):

```xml
<enabled/>
```

</details>

#### Desactivar fijar en la pantalla

En Intune: **Turn off pinning to the screen**.

Quita la opción de dejar una captura flotando sobre las demás ventanas.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | Nadie fija capturas. |
| Deshabilitada | Fijar en la pantalla funciona. |
| No configurada | Lo mismo que Deshabilitada. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DisablePinToScreen /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_DisablePinToScreen
```

Valor (cadena):

```xml
<enabled/>
```

</details>

#### Cantidad de capturas recientes

En Intune: **Number of recent captures**.

Capturas guardadas en la página Recientes, de 0 a 100. Quedan solo en la memoria y desaparecen al cerrar Atlas. Con 0, no se guarda nada.

| Campo | Valor en el registro | Acepta | Viene con |
| --- | --- | --- | --- |
| Capturas (0 a 100) | `MaxHistoryItems` | número de 0 a 100 | `24` |

**No configurada:** Se guardan 24.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v MaxHistoryItems /t REG_DWORD /d 10 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_MaxHistoryItems
```

Valor (cadena):

```xml
<enabled/>
<data id="El_MaxHistoryItems" value="10"/>
```

</details>

#### Primer número de los pasos

En Intune: **First step number**. También existe como valor predeterminado, que la persona puede cambiar.

Número en que empieza la herramienta de pasos numerados, de 1 a 999.

| Campo | Valor en el registro | Acepta | Viene con |
| --- | --- | --- | --- |
| Primer número (1 a 999) | `DefaultStepStartNumber` | número de 1 a 999 | `1` |

**No configurada:** Cada persona decide. Viene con 1.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultStepStartNumber /t REG_DWORD /d 10 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_DefaultStepStartNumber
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AnnotationsGovernance_Recommended/Pol_DefaultStepStartNumber_Recommended
```

Valor (cadena):

```xml
<enabled/>
<data id="El_DefaultStepStartNumber" value="10"/>
```

</details>

#### Estilo de las anotaciones

En Intune: **Style of the markup**. También existe como valor predeterminado, que la persona puede cambiar.

Color y grosor con que empiezan las flechas, las formas y los números, y si cada captura en el editor ya viene con el marco.

| Campo | Valor en el registro | Acepta | Viene con |
| --- | --- | --- | --- |
| Color (#RRGGBB) | `DefaultStrokeColor` | texto de hasta 16 caracteres | `#EF4444` |
| Grosor (1 a 12) | `DefaultStrokeThickness` | número de 1 a 12 | `3` |
| Usar el marco en cada captura en el editor | `BeautyFrameByDefault` | `1` (activado) o `0` (desactivado) | `0` |

**No configurada:** Cada persona decide. Viene en rojo, con grosor 3 y sin marco.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultStrokeColor /t REG_SZ /d "#EF4444" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultStrokeThickness /t REG_DWORD /d 5 /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v BeautyFrameByDefault /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_DefaultAnnotationStyle
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AnnotationsGovernance_Recommended/Pol_DefaultAnnotationStyle_Recommended
```

Valor (cadena):

```xml
<enabled/>
<data id="El_DefaultStrokeColor" value="#EF4444"/>
<data id="El_DefaultStrokeThickness" value="5"/>
<data id="El_BeautyFrameByDefault" value="true"/>
```

</details>

#### Intensidad de desenfocar, pixelar y destacar

En Intune: **Strength of blur, pixelate and spotlight**. También existe como valor predeterminado, que la persona puede cambiar.

Fuerza con que empiezan los efectos. Desenfocar y pixelar se pueden revertir: para datos confidenciales, indique a las personas que usen la franja (tecla K), que elimina los píxeles.

| Campo | Valor en el registro | Acepta | Viene con |
| --- | --- | --- | --- |
| Desenfocar y pixelar (4 a 28) | `BlurStrength` | número de 4 a 28 | `14` |
| Oscurecimiento alrededor del foco (20 a 85%) | `DimOpacityPercent` | número de 20 a 85 | `55` |

**No configurada:** Cada persona decide. Viene con 14 y 55%.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v BlurStrength /t REG_DWORD /d 20 /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DimOpacityPercent /t REG_DWORD /d 70 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_PrivacyRedactionDefaults
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AnnotationsGovernance_Recommended/Pol_PrivacyRedactionDefaults_Recommended
```

Valor (cadena):

```xml
<enabled/>
<data id="El_BlurStrength" value="20"/>
<data id="El_DimOpacityPercent" value="70"/>
```

</details>

### Actualizaciones

Si Atlas se actualiza solo, con qué frecuencia busca y de dónde descarga. Defina estas directivas en el equipo: quien instala es una tarea del sistema, que no lee las directivas del usuario.

| Directiva | Valor en el registro | También como predeterminado |
| --- | --- | --- |
| [Permitir actualizaciones por Atlas](#permitir-actualizaciones-por-atlas) | `EnableAutoUpdate` |  |
| [Cuando haya una versión nueva](#cuando-haya-una-versión-nueva) | `AutoUpdateMode` | ✓ |
| [Horas entre las verificaciones](#horas-entre-las-verificaciones) | `UpdateCheckIntervalHours` | ✓ |
| [Otra dirección de actualización](#otra-dirección-de-actualización) | `CustomUpdateUrl` |  |

#### Permitir actualizaciones por Atlas

En Intune: **Allow updates by Atlas**.

Interruptor general. Deshabilítela cuando cada versión se envíe por Intune o por otra herramienta.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | Atlas busca versiones nuevas, como se defina en “Cuando haya una versión nueva”. |
| Deshabilitada | Atlas nunca busca ni instala versiones. |
| No configurada | Lo mismo que Habilitada. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v EnableAutoUpdate /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_UpdatesMaintenance/Pol_EnableAutoUpdate
```

Valor (cadena):

```xml
<enabled/>
```

</details>

#### Cuando haya una versión nueva

En Intune: **When there is a new version**. También existe como valor predeterminado, que la persona puede cambiar.

Lo que hace Atlas al encontrar una versión nueva. En las instalaciones por MSI el cambio lo hace el sistema, sin ventanas y sin pedir administrador, cuando nadie está capturando.

| Opción (`AutoUpdateMode`) | Valor en el registro |
| --- | --- |
| Instalar en silencio | `AutoInstall` |
| Solo avisar a la persona | `NotifyOnly` |
| Solo cuando la persona verifique | `ManualOnly` |
| Nunca buscar | `Disabled` |

**No configurada:** Instala en silencio, y cada persona puede cambiarlo.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v AutoUpdateMode /t REG_SZ /d "NotifyOnly" /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_UpdatesMaintenance/Pol_AutoUpdateMode
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_UpdatesMaintenance_Recommended/Pol_AutoUpdateMode_Recommended
```

Valor (cadena):

```xml
<enabled/>
<data id="El_AutoUpdateMode" value="NotifyOnly"/>
```

</details>

#### Horas entre las verificaciones

En Intune: **Hours between checks**. También existe como valor predeterminado, que la persona puede cambiar.

De 1 a 720 horas (30 días).

| Campo | Valor en el registro | Acepta | Viene con |
| --- | --- | --- | --- |
| Horas (1 a 720) | `UpdateCheckIntervalHours` | número de 1 a 720 | `24` |

**No configurada:** Una vez al día, y cada persona puede cambiarlo.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v UpdateCheckIntervalHours /t REG_DWORD /d 12 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_UpdatesMaintenance/Pol_UpdateCheckIntervalHours
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_UpdatesMaintenance_Recommended/Pol_UpdateCheckIntervalHours_Recommended
```

Valor (cadena):

```xml
<enabled/>
<data id="El_UpdateCheckIntervalHours" value="12"/>
```

</details>

#### Otra dirección de actualización

En Intune: **Another update address**.

Para quien guarda las versiones en un servidor de la empresa: una dirección https:// o dueño/repositorio en GitHub. El servidor debe seguir el formato descrito en la documentación.

| Campo | Valor en el registro | Acepta | Viene con |
| --- | --- | --- | --- |
| Dirección | `CustomUpdateUrl` | texto de hasta 260 caracteres | `sesantanajr/Atlas-ScreenShot` |

**No configurada:** Atlas usa la página oficial en GitHub.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v CustomUpdateUrl /t REG_SZ /d "https://atualizacoes.contoso.com/atlas" /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_UpdatesMaintenance/Pol_CustomUpdateUrl
```

Valor (cadena):

```xml
<enabled/>
<data id="El_CustomUpdateUrl" value="https://atualizacoes.contoso.com/atlas"/>
```

</details>

### Mantener Atlas siempre activo

Impide que la persona cierre Atlas y lo trae de vuelta si se cierra. Apagar Windows, cerrar la sesión y actualizar Atlas nunca se bloquean.

| Directiva | Valor en el registro | También como predeterminado |
| --- | --- | --- |
| [Perfil de protección](#perfil-de-protección) | `ProtectionProfile` |  |
| [Quitar la opción de salir](#quitar-la-opción-de-salir) | `PreventUserExit` |  |
| [Reabrir si se cierra](#reabrir-si-se-cierra) | `EnableWatchdogGuardian` |  |
| [Impedir finalizar la tarea](#impedir-finalizar-la-tarea) | `ProtectProcessDacl` |  |
| [Icono siempre visible en la bandeja](#icono-siempre-visible-en-la-bandeja) | `AlwaysShowTrayIcon` | ✓ |

#### Perfil de protección

En Intune: **Protection profile**.

Activa de una vez las protecciones de abajo. Use Máximo para que Atlas esté siempre abierto. Una directiva individual de esta carpeta vale más que el perfil.

El perfil Ninguno no deshace la protección que vino del instalador o que la persona activó. Para deshacerla, deshabilite “Quitar la opción de salir”.

| Opción (`ProtectionProfile`) | Valor en el registro |
| --- | --- |
| 0 - Ninguno: la persona puede salir | `0` |
| 1 - Bandeja: sin opción de salir, se abre con Windows, icono siempre visible | `1` |
| 2 - Máximo: lo mismo, y Atlas vuelve solo y no se puede finalizar sin administrador | `2` |

**No configurada:** Lo mismo que Ninguno.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ProtectionProfile /t REG_DWORD /d 2 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_SecurityPersistence/Pol_ProtectionProfile
```

Valor (cadena):

```xml
<enabled/>
<data id="El_ProtectionProfile" value="2"/>
```

</details>

#### Quitar la opción de salir

En Intune: **Remove the way to exit**.

Quita Salir del menú de la bandeja, rechaza --quit y --uninstall de quien no es administrador, abre Atlas con Windows y mantiene visible el icono. Por sí sola activa también las dos protecciones siguientes, salvo que el perfil sea 1.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | La persona no puede salir de Atlas. |
| Deshabilitada | La persona puede salir, incluso con un perfil de protección. |
| No configurada | Se aplica el perfil de protección. Sin perfil, la persona decide. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v PreventUserExit /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_SecurityPersistence/Pol_PreventUserExit
```

Valor (cadena):

```xml
<enabled/>
```

</details>

#### Reabrir si se cierra

En Intune: **Reopen when it is ended**.

Un segundo proceso del propio Atlas espera y lo abre de nuevo en cerca de un segundo. Si se cierran los dos, una tarea programada de Windows abre Atlas en un minuto como máximo.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | Atlas vuelve solo. |
| Deshabilitada | Atlas queda cerrado hasta que alguien lo abra. |
| No configurada | Se aplica el perfil de protección. Sin perfil, la persona decide. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v EnableWatchdogGuardian /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_SecurityPersistence/Pol_EnableWatchdogGuardian
```

Valor (cadena):

```xml
<enabled/>
```

</details>

#### Impedir finalizar la tarea

En Intune: **Block ending the task**.

Quien no es administrador recibe “Acceso denegado” al finalizar Atlas en el Administrador de tareas. El sistema y los administradores siguen pudiendo.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | Solo un administrador finaliza la tarea. |
| Deshabilitada | Cualquier persona finaliza la tarea. |
| No configurada | Se aplica el perfil de protección. Sin perfil, la persona decide. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ProtectProcessDacl /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_SecurityPersistence/Pol_ProtectProcessDacl
```

Valor (cadena):

```xml
<enabled/>
```

</details>

#### Icono siempre visible en la bandeja

En Intune: **Icon always visible in the tray**. También existe como valor predeterminado, que la persona puede cambiar.

Mantiene el icono al lado del reloj, fuera del menú de iconos ocultos de Windows 11.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | El icono vuelve a la barra si alguien lo oculta. |
| Deshabilitada | Windows y la persona deciden. |
| No configurada | Cada persona decide. Viene activado. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v AlwaysShowTrayIcon /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_SecurityPersistence/Pol_AlwaysShowTrayIcon
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_SecurityPersistence_Recommended/Pol_AlwaysShowTrayIcon_Recommended
```

Valor (cadena):

```xml
<enabled/>
```

</details>

### Marca e interfaz

Nombre y logotipo de la empresa, botón de soporte y partes de la ventana que se pueden ocultar.

| Directiva | Valor en el registro | También como predeterminado |
| --- | --- | --- |
| [Nombre y logotipo de la empresa](#nombre-y-logotipo-de-la-empresa) | `CompanyName`, `CustomAppSubtitle`, `CustomLogoPath` |  |
| [Botón de soporte](#botón-de-soporte) | `CustomSupportLabel`, `CustomSupportUrl` |  |
| [Clic en el icono de la bandeja](#clic-en-el-icono-de-la-bandeja) | `TrayClickAction` | ✓ |
| [Ocultar la página Actualizaciones](#ocultar-la-página-actualizaciones) | `HideUpdateSettings` |  |
| [Ocultar la página Acerca de](#ocultar-la-página-acerca-de) | `HideAboutSection` |  |

#### Nombre y logotipo de la empresa

En Intune: **Name and logo of the company**.

Aparecen en la parte superior de la ventana y en la bandeja. El nombre también se usa para {company} en los archivos y en la marca de agua. El logotipo es un PNG, JPEG o ICO de hasta 5 MB en un disco local: las direcciones de red se ignoran. Guárdelo en una carpeta que solo cambien los administradores.

| Campo | Valor en el registro | Acepta | Viene con |
| --- | --- | --- | --- |
| Nombre de la empresa | `CompanyName` | texto de hasta 64 caracteres | en blanco |
| Línea debajo del nombre (opcional) | `CustomAppSubtitle` | texto de hasta 96 caracteres | en blanco |
| Archivo del logotipo (opcional, por ejemplo %ProgramData%\Contoso\logo.png) | `CustomLogoPath` | texto de hasta 260 caracteres | en blanco |

**No configurada:** Aparece el nombre de Atlas.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v CompanyName /t REG_SZ /d "Contoso" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v CustomAppSubtitle /t REG_SZ /d "TI Contoso" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v CustomLogoPath /t REG_SZ /d "%ProgramData%\Contoso\logo.png" /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_EnterpriseBranding/Pol_CompanyBranding
```

Valor (cadena):

```xml
<enabled/>
<data id="El_CompanyName" value="Contoso"/>
<data id="El_CustomAppSubtitle" value="TI Contoso"/>
<data id="El_CustomLogoPath" value="%ProgramData%\Contoso\logo.png"/>
```

</details>

#### Botón de soporte

En Intune: **Support button**.

Botón en el menú de la ventana y en la bandeja que abre el portal de incidencias o un correo. Acepta https:, http: y mailto:.

| Campo | Valor en el registro | Acepta | Viene con |
| --- | --- | --- | --- |
| Texto del botón | `CustomSupportLabel` | texto de hasta 48 caracteres | `Soporte de TI` |
| Dirección (por ejemplo https://soporte.contoso.com) | `CustomSupportUrl` | texto de hasta 260 caracteres | en blanco |

**No configurada:** No hay botón de soporte.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v CustomSupportLabel /t REG_SZ /d "Soporte de TI" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v CustomSupportUrl /t REG_SZ /d "https://suporte.contoso.com" /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_EnterpriseBranding/Pol_CompanySupportLink
```

Valor (cadena):

```xml
<enabled/>
<data id="El_CustomSupportLabel" value="Soporte de TI"/>
<data id="El_CustomSupportUrl" value="https://suporte.contoso.com"/>
```

</details>

#### Clic en el icono de la bandeja

En Intune: **Click on the tray icon**. También existe como valor predeterminado, que la persona puede cambiar.

Lo que hace un clic en el icono. El botón derecho siempre abre el menú.

| Opción (`TrayClickAction`) | Valor en el registro |
| --- | --- |
| Hacer una captura | `StartCapture` |
| Abrir la ventana de Atlas | `OpenHub` |
| Copiar texto de la pantalla | `QuickOcr` |
| Repetir la última área | `RepeatLastRegion` |

**No configurada:** Cada persona decide. Viene haciendo una captura.

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v TrayClickAction /t REG_SZ /d "OpenHub" /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_EnterpriseBranding/Pol_TrayClickAction
```

OMA-URI, valor predeterminado que la persona puede cambiar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_EnterpriseBranding_Recommended/Pol_TrayClickAction_Recommended
```

Valor (cadena):

```xml
<enabled/>
<data id="El_TrayClickAction" value="OpenHub"/>
```

</details>

#### Ocultar la página Actualizaciones

En Intune: **Hide the Updates page**.

Quita la página y los avisos de actualización de la ventana. No desactiva las actualizaciones: eso lo hacen las directivas de Actualizaciones.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | La página no aparece. |
| Deshabilitada | La página aparece. |
| No configurada | Lo mismo que Deshabilitada. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v HideUpdateSettings /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_EnterpriseBranding/Pol_HideUpdateSettings
```

Valor (cadena):

```xml
<enabled/>
```

</details>

#### Ocultar la página Acerca de

En Intune: **Hide the About page**.

Quita la página Acerca de del menú de la ventana.

| Estado | Qué ocurre |
| --- | --- |
| Habilitada | La página no aparece. |
| Deshabilitada | La página aparece. |
| No configurada | Lo mismo que Deshabilitada. |

<details>
<summary>Registro y OMA-URI</summary>

Registro, para probar en un equipo:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v HideAboutSection /t REG_DWORD /d 1 /f
```

OMA-URI, directiva obligatoria:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_EnterpriseBranding/Pol_HideAboutSection
```

Valor (cadena):

```xml
<enabled/>
```

</details>

<!-- /policies -->

---

| Anterior | Inicio | Siguiente |
| :--- | :---: | ---: |
| [← Directivas: paso a paso](Directivas-Paso-a-Paso) | [Manual](Inicio-ES) | [Problemas y preguntas frecuentes →](Solucion-de-Problemas-y-FAQ) |
