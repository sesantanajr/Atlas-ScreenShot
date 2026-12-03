![Atlas ScreenShot — Captura de tela e anotação leve em MSI para Windows e Microsoft Intune](docs/assets/atlas-screenshot-cover.jpg)

<p align="center">
  <strong>🇧🇷 Português (Brasil)</strong> · <a href="README.en.md">🇺🇸 English</a> · <a href="README.es.md">🇪🇸 Español</a>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="https://img.shields.io/github/v/release/sesantanajr/Atlas-ScreenShot?style=for-the-badge&color=2563EB" alt="Última versão"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/Licen%C3%A7a-MIT-10B981?style=for-the-badge" alt="Licença MIT"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0EA5E9?style=for-the-badge" alt="Windows 10/11">
  <img src="https://img.shields.io/badge/Intune-MSI%20%2B%20ADMX-D99B26?style=for-the-badge" alt="Microsoft Intune MSI + ADMX">
</p>

# Atlas ScreenShot

**Captura de tela e anotação moderna, ultraleve (< 2 MB) e 100% open-source para Windows 10/11 — pronta para substituir o PrintScreen nativo e para implantação corporativa silenciosa via MSI e políticas ADMX/ADML no Microsoft Intune.**

Criado por **Sergio Sant'Ana Júnior** ([LinkedIn](https://www.linkedin.com/in/sergiosantanacloud/)) · **Jornada 365** ([jornada365.cloud](https://jornada365.cloud))

---

## Por que o Atlas ScreenShot?

Inspirado na agilidade do **Screenshot HD**, o **Atlas ScreenShot** elimina assinaturas, anúncios, telemetria e dependências pesadas:

- **Substituição real da tecla `PrintScreen`:** intercepta o `PrintScreen` antes da Ferramenta de Captura do Windows (`WH_KEYBOARD_LL` + sincronização de `PrintScreenKeyForSnippingEnabled`) e abre imediatamente a seleção de área com a barra de anotações.
- **6 modos de captura + temporizador configurável (`0s` a `30s`):**
  - **Área Retangular** com lupa de precisão 8× e cópia de cor HEX (`C`)
  - **Área Circular / Elíptica** com fundo PNG transparente (`Shift` para círculo perfeito)
  - **Forma Livre (Laço)**
  - **Janela** (detecção automática DWM sem sombra extra)
  - **Uma Tela (Monitor Atual)**
  - **Todas as Telas** (multi-monitor Per-Monitor V2 DPI)
- **Anotações instantâneas e numeração sequencial configurável (`1, 2, 3...`):**
  - **Esmaecer (Foco / Spotlight):** destaca uma ou mais áreas mantendo o foco iluminado enquanto escurece suavemente o restante
  - **Desfocar (Blur)** e **Pixelizar (Mosaico)** para ocultar senhas, Tenant IDs, e-mails e dados sensíveis
  - **Setas**, **Retângulos**, **Círculos/Elipses**, **Linhas**, **Caneta livre**, **Marca-texto** e **Texto em balão**
  - **Passos sequenciais (`1, 2, 3...`) com número inicial configurável:** defina diretamente na barra flutuante (ou nas configurações/ADMX) em qual número a sequência começa (`1`, `2`, `3`, `5`, `10`...) com ajuste instantâneo e sincronia com Desfazer/Refazer (`Ctrl+Z` / `Ctrl+Y`)
- **Recursos extras de produtividade:** **OCR offline nativo** (extração de texto via Windows WinRT), **Fixar na Tela (Pin)** com ajuste de opacidade pela roda do mouse, **Editor expandido**, **Histórico recente** e **Iniciar com o Windows** silenciosamente na bandeja do sistema.
- **Três idiomas completos em tempo real:** **Português (Brasil)**, **Español** e **English** (na interface e nos templates ADML).
- **Corporativo de verdade (MSI + Intune + ADMX/ADML):** executável único sem pré-requisitos (usa o `.NET Framework 4.8` nativo do Windows 10/11), instalador **MSI x64 silencioso** e **17 políticas ADMX** compatíveis com **Microsoft Intune Import ADMX** e GPO.

---

## Capturas reais do aplicativo

> Todas as telas abaixo são renderizadas diretamente pelo executável compilado no Windows durante o pipeline de CI.

| Painel principal (Tema Escuro) | Painel principal (Tema Claro) |
|---|---|
| ![Painel principal escuro](docs/screenshots/dashboard-dark.png) | ![Painel principal claro](docs/screenshots/dashboard-light.png) |

### Captura e anotações ao vivo (Esmaecer, Blur, Setas, Retângulo, Círculo e Passos `3 · 4 · 5`)
![Sobreposição de captura com barra de anotações](docs/screenshots/capture-editor.png)

| Captura, Modos e Temporizador | Teclas de Atalho e PrintScreen |
|---|---|
| ![Configurações de captura e tempo](docs/screenshots/settings-capture.png) | ![Configurações de atalhos e PrintScreen](docs/screenshots/settings-hotkeys.png) |

### Tela Sobre (Sergio Sant'Ana Júnior & Jornada 365)
![Tela Sobre com Sergio Sant'Ana Júnior e logo Jornada 365](docs/screenshots/about.png)

---

## Instalação rápida e Microsoft Intune

### 1. Instalação silenciosa via MSI (Intune LOB ou Win32)

Baixe `Atlas-ScreenShot-1.0.0-x64.msi` em [Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest):

```powershell
msiexec /i Atlas-ScreenShot-1.0.0-x64.msi /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=pt-BR THEME=Dark ACCENT=#3B82F6 CAPTUREMODE=Region DELAYSECONDS=0
```

| Propriedade MSI | Padrão | Valores aceitos |
|---|---|---|
| `AUTOSTART` | `1` | `1` (iniciar com o Windows na bandeja) ou `0` |
| `REPLACEPRINTSCREEN` | `1` | `1` (substituir PrintScreen do Windows) ou `0` |
| `DEFAULTLANG` | `Auto` | `Auto`, `pt-BR`, `es-ES`, `en-US` |
| `THEME` | `System` | `System`, `Dark`, `Light` |
| `ACCENT` | `#3B82F6` | Cor HEX `#RRGGBB` ou preset (`AtlasBlue`, `JornadaCyan`, `TitanGold`, `Emerald`, `Violet`, `Crimson`) |
| `CAPTUREMODE` | `Region` | `Region`, `Circular`, `Window`, `Monitor`, `FullScreen`, `Freeform` |
| `DELAYSECONDS` | `0` | `0` a `30` |

### 2. Gerenciamento via ADMX / ADML (Microsoft Intune e GPO)

Os arquivos em [`packaging/admx/`](packaging/admx/) (também instalados em `C:\Program Files\Atlas ScreenShot\Policies\`) são 100% compatíveis com **Intune > Dispositivos > Configuração > Importar ADMX** e com o **Central Store do Active Directory**:

- `AtlasScreenShot.admx`
- `pt-BR/AtlasScreenShot.adml`
- `es-ES/AtlasScreenShot.adml`
- `en-US/AtlasScreenShot.adml`

As políticas suportam **dois modos de governança**:
- **Obrigatório (`Enforced`):** aplica o padrão corporativo e bloqueia o controle correspondente na interface com aviso visual.
- **Padrão inicial (`SeedDefaults`):** pré-configura o ambiente corporativo na primeira execução, permitindo que o usuário personalize depois.

Consulte os guias completos:
- [Guia de Implantação no Microsoft Intune (LOB MSI, Win32 e ADMX)](docs/INTUNE-DEPLOYMENT.md)
- [Catálogo Completo de Políticas ADMX / Registro](docs/GROUP-POLICY-ADMX.md)

---

## Compilação local (Windows)

```powershell
dotnet test tests/AtlasScreenShot.Tests -c Release
dotnet build src/AtlasScreenShot/AtlasScreenShot.csproj -c Release
dotnet tool install --global wix --version 5.0.2
wix build packaging/msi/AtlasScreenShot.wxs -arch x64 -d Version=1.0.0 -d PublishDir=src/AtlasScreenShot/bin/Release/net48 -o dist/Atlas-ScreenShot-1.0.0-x64.msi
```

---

## Autor e Comunidade

<p align="center">
  <a href="https://jornada365.cloud">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/assets/j365-blog-logo-dark.png">
      <source media="(prefers-color-scheme: light)" srcset="docs/assets/j365-blog-logo.png">
      <img src="docs/assets/j365-blog-logo.png" alt="Jornada 365" height="62">
    </picture>
  </a>
</p>

Criado por **Sergio Sant'Ana Júnior** — [Sergio Sant'Ana Júnior | LinkedIn](https://www.linkedin.com/in/sergiosantanacloud/) · [Jornada 365](https://jornada365.cloud)

Distribuído sob a licença [MIT](LICENSE).
