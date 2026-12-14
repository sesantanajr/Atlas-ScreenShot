<p align="center">
  <a href="Shortcuts-Settings-and-Updates">🇺🇸 English</a> · <a href="Atalhos-Configuracoes-e-Atualizacoes">🇧🇷 Português (Brasil)</a> · <strong>🇪🇸 Español</strong>
</p>

> [Inicio de la wiki](Inicio-ES) › **Atajos y configuración**

# Atajos y configuración

Cambia los atajos globales, el comportamiento predeterminado y el aspecto de Atlas ScreenShot. Los cambios se aplican al instante. No hace falta reiniciar.

## Atajos

Abre la pestaña **Atajos**. Hay 12 atajos globales.

![Pestaña Atajos](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/settings-hotkeys.png)

| Acción | Predeterminado |
| --- | --- |
| Captura principal (usa tu modo de captura predeterminado) | `PrintScreen`. En portátiles, también `Fn+Print` y `Shift+Print` |
| OCR directo (copiar texto de la pantalla) | `Ctrl+Shift+O` |
| Área rectangular | `Ctrl+Shift+S` |
| Área circular | `Ctrl+Shift+C` |
| Lazo de forma libre | `Ctrl+Shift+L` |
| Repetir la última área | `Ctrl+Shift+R` |
| Ventana | `Alt+PrintScreen` |
| Un monitor | `Ctrl+Alt+PrintScreen` |
| Todos los monitores | `Ctrl+PrintScreen` |
| Captura con retraso | `Ctrl+Shift+D` |
| Cuentagotas de color | `Ctrl+Shift+P` |
| Abrir Atlas ScreenShot | `Ctrl+Shift+A` |

**Para cambiar uno:** haz clic en su campo y pulsa la nueva combinación. Pulsa `Backspace` para borrarla. Aparece una advertencia si dos acciones usan la misma combinación.

**Perfiles rápidos** (botones sobre la lista):

| Perfil | Qué hace |
| --- | --- |
| Escritorio (PrintScreen) | Devuelve todos los atajos a su valor predeterminado. Para un teclado completo |
| Portátil (Fn+Print Híbrido) | Mantiene `PrintScreen` como atajo principal y activa los cuatro interruptores de abajo, incluida la interceptación de `Win+Shift+S`. Úsalo cuando `Fn+Print` abre la herramienta de Recortes de Windows o no hace nada |
| Portátil (Ctrl+Shift+S / F12) | Activa los mismos cuatro interruptores, deja `Ctrl+Shift+S` como atajo principal, `F12` como área rectangular, y `Ctrl+Shift+W`, `Ctrl+Shift+M`, `Ctrl+Shift+F` para ventana, monitor y todos los monitores. Para teclados sin una tecla `PrintScreen` utilizable |

**Interruptores:**

| Interruptor | Qué hace |
| --- | --- |
| Reemplazar PrintScreen de Windows | Atlas le quita la tecla a Windows (predeterminado: activado) |
| Forzar PrintScreen siempre activo | `PrintScreen` y `Fn+Print` capturan incluso cuando defines otro atajo principal |
| Portátil Fn+Print / Shift+Print / KeyUp | Acepta también `Fn+Print`, `Shift+Print` y los eventos de tecla soltada (predeterminado: activado) |
| Portátil moderno (interceptar Win+Shift+S) | Algunos portátiles envían `Win+Shift+S` con `Fn+Print`. Atlas captura eso en su lugar (predeterminado: desactivado) |

El botón **Probar Tecla / Fn+Print** muestra exactamente qué teclas recibe Windows, lo que ayuda cuando una tecla del portátil no hace nada. **Restaurar predeterminados** restablece solo los atajos.

Atlas registra los atajos en Windows (`RegisterHotKey`) y además vigila el teclado con un hook de bajo nivel. No puede anular los atajos que Windows se reserva, el escritorio seguro (avisos de UAC, pantalla de inicio de sesión) ni las teclas que solo gestiona el firmware del portátil. Consulta [Solución de problemas](Solucion-de-Problemas-y-FAQ#fnprint-abre-la-herramienta-de-recortes-o-no-hace-nada).

Las teclas de anotación y las del HUD durante una captura están en [Modos de captura y HUD](Modos-de-Captura-y-HUD#consejos-de-precisión) y en [Anotaciones, Studio, OCR y QR](Anotaciones-Editor-Studio-OCR-y-QR#barra-de-anotaciones).

## Ajustes

La pestaña **Ajustes** tiene dos subpestañas.

![Pestaña Ajustes](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/settings-capture.png)

### Captura y Estilo

| Ajuste | Predeterminado |
| --- | --- |
| Modo de captura predeterminado para el atajo principal | Área |
| Retraso antes de capturar | 0 s (rango de 0 a 30 s) |
| Incluir el cursor del ratón | Desactivado |
| Tras capturar: Anotar, Copiar, Guardar o Studio | Anotar |
| Copiar cada captura al portapapeles | Activado |
| Guardar cada captura en la carpeta de guardado | Desactivado |
| Carpeta de guardado | `%USERPROFILE%\Pictures\Atlas ScreenShot`. Funcionan variables de entorno como `%OneDriveCommercial%` |
| Patrón de nombre de archivo | `Atlas_{date}_{time}_{seq}`. Tokens: `{company}`, `{user}`, `{machine}`, `{date}`, `{time}`, `{seq}` |
| Formato de imagen | PNG. Otros: WebP, JPEG, BMP |
| Calidad de WebP y JPEG | 94 (rango de 50 a 100) |
| Valores predeterminados de anotación | Color, grosor, primer número de paso, opacidad del atenuado, intensidad del desenfoque, fondo Studio, marco de presentación |
| Marca de agua | Desactivada. La plantilla y los tokens se describen en [Editor Studio](Anotaciones-Editor-Studio-OCR-y-QR#editor-studio) |
| Idioma | Automático (sigue a Windows). También English, Português, Español. Los botones **PT / ES / EN** de la barra superior lo cambian en cualquier momento |
| Tema | Seguir el tema de Windows. También Oscuro o Claro. El botón del sol en la barra superior lo alterna |
| Color de acento | `#4F6BF6`. Nueve colores predefinidos o cualquier `#RRGGBB` |
| Iniciar con Windows | Activado |
| Iniciar minimizado en la bandeja | Activado |
| Seguir activo en la bandeja al cerrar la ventana | Activado |
| Notificaciones al copiar o guardar | Activado |

### Identidad, Bandeja y HUD

| Ajuste | Predeterminado |
| --- | --- |
| Nombre de marca, subtítulo y logotipo (PNG, ICO o JPG) | Vacío |
| Botón de acceso rápido (texto y URL: `https:`, `http:` o `mailto:`) | Vacío |
| Un clic en el icono de la bandeja | Iniciar captura. Otras opciones: abrir el panel principal, OCR directo, repetir la última área |
| Mantener siempre visible el icono de la bandeja | Activado |
| Mostrar la lupa, mostrar las guías de alineación | Activado |
| Reproducir un sonido tras la captura | Desactivado |

Los ajustes bloqueados por tu organización muestran el aviso "Administrado por tu organización" y no se pueden editar. Consulta [Empresas](Despliegue-Corporativo-Intune-y-ADMX).

## Pestaña Sistema

| Tarjeta | Qué contiene |
| --- | --- |
| Actualización Automática desde GitHub | Versión instalada, interruptor de activación, modo de actualización, intervalo de comprobación y **Buscar actualizaciones ahora**. Consulta [Actualizaciones e instalación silenciosa](Actualizaciones-e-Instalacion-Silenciosa) |
| Seguridad y Persistencia (Anti-Cierre) | Perfil de resiliencia e interruptores. Consulta [Perfiles de protección](Despliegue-Corporativo-Intune-y-ADMX#perfiles-de-protección) |
| Instalación y Diagnóstico | **Asistente Local** (la ventana de instalación pequeña) y **Copiar Diagnóstico** (el mismo JSON que `--status`) |
| Directivas Administrativas (ADMX / GPO) | Las directivas activas en este equipo, su origen y su valor |

![Pestaña Sistema](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/updates-intune.png)

---

| Anterior | Inicio | Siguiente |
| :--- | :---: | ---: |
| [← Anotaciones, Studio, OCR y QR](Anotaciones-Editor-Studio-OCR-y-QR) | [Inicio de la wiki](Inicio-ES) | [Actualizaciones e instalación silenciosa →](Actualizaciones-e-Instalacion-Silenciosa) |
