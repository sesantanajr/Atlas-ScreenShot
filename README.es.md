![Atlas ScreenShot — Captura de pantalla y anotación ligera en MSI para Windows y Microsoft Intune](docs/assets/atlas-screenshot-cover.jpg)

<p align="center">
  <a href="README.md">🇧🇷 Português (Brasil)</a> · <a href="README.en.md">🇺🇸 English</a> · <strong>🇪🇸 Español</strong>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="https://img.shields.io/github/v/release/sesantanajr/Atlas-ScreenShot?style=for-the-badge&color=2563EB" alt="Última versión"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/Licencia-MIT-10B981?style=for-the-badge" alt="Licencia MIT"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0EA5E9?style=for-the-badge" alt="Windows 10/11">
  <img src="https://img.shields.io/badge/Intune-MSI%20%2B%20ADMX-D99B26?style=for-the-badge" alt="Microsoft Intune MSI + ADMX">
</p>

# Atlas ScreenShot

**Aplicación moderna, ultraligera (< 2 MB) y 100% open-source de captura de pantalla y anotación para Windows 10/11 — diseñada para reemplazar la tecla PrintScreen de Windows y desplegarse silenciosamente mediante MSI y plantillas ADMX/ADML en Microsoft Intune.**

Creado por **Sergio Sant'Ana Júnior** ([LinkedIn](https://www.linkedin.com/in/sergiosantanacloud/)) · **Jornada 365** ([jornada365.cloud](https://jornada365.cloud))

---

## Características principales

- **Reemplazo nativo de la tecla `PrintScreen`:** intercepta `PrintScreen` antes que la Herramienta Recortes de Windows y abre al instante la selección con anotaciones.
- **6 modos de captura + temporizador (`0–30s`):** Área Rectangular (con lupa 8× y copia HEX), Área Circular (PNG transparente), Forma Libre, Ventana, Una Pantalla (Monitor) y Todas las Pantallas.
- **Motor completo de anotaciones:** Atenuar/Foco (*Spotlight*), Desenfocar (*Blur*), Pixelar, Flechas, Rectángulos, Círculos, Líneas, Lápiz, Resaltador, Texto y **Marcadores secuenciales `1, 2, 3...` con número inicial configurable** (`1`, `2`, `3`, `5`...) directamente desde la barra flotante o ADMX.
- **Productividad integrada:** **OCR offline** nativo de Windows 10/11, **Fijar en pantalla (Pin)**, Editor completo e **Inicio automático con Windows** en la bandeja del sistema.
- **Tres idiomas completos:** Español, Português (Brasil) e English (interfaz y plantillas ADML).
- **Instalador MSI x64 + 17 directivas ADMX:** sin dependencias externas, compatible con **Microsoft Intune (LOB MSI, Win32 y Importar ADMX)** y GPO.

---

## Instalación silenciosa (Microsoft Intune)

```powershell
msiexec /i Atlas-ScreenShot-1.0.0-x64.msi /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=es-ES THEME=Dark ACCENT=#3B82F6 CAPTUREMODE=Region DELAYSECONDS=0
```

Guías completas:
- [Guía de despliegue en Microsoft Intune](docs/INTUNE-DEPLOYMENT.md)
- [Referencia completa de directivas ADMX / GPO](docs/GROUP-POLICY-ADMX.md)

---

## Autor y Comunidad

<p align="center">
  <a href="https://jornada365.cloud">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/j365-blog-logo-dark.png">
      <source media="(prefers-color-scheme: light)" srcset="docs/assets/j365-blog-logo.png">
      <img src="docs/assets/j365-blog-logo.png" alt="Jornada 365" height="62">
    </picture>
  </a>
</p>

Creado por **Sergio Sant'Ana Júnior** — [Sergio Sant'Ana Júnior | LinkedIn](https://www.linkedin.com/in/sergiosantanacloud/) · [Jornada 365](https://jornada365.cloud)

Licencia [MIT](LICENSE).
