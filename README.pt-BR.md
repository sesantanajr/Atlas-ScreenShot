![Atlas ScreenShot — Suíte moderna de captura de tela, anotação Studio, OCR e QR Code para Windows](docs/assets/atlas-screenshot-cover.svg)

<p align="center">
  <a href="README.md">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="README.es.md">🇪🇸 Español</a>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="https://img.shields.io/github/v/release/sesantanajr/Atlas-ScreenShot?style=for-the-badge&color=4F6BF6" alt="Última versão"></a>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/sesantanajr/Atlas-ScreenShot/build.yml?branch=main&style=for-the-badge&label=Windows%20CI" alt="Build Windows"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/Licen%C3%A7a-MIT-10B981?style=for-the-badge" alt="Licença MIT"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0EA5E9?style=for-the-badge" alt="Windows 10 e 11">
  <img src="https://img.shields.io/badge/.NET%208-Self--Contained-6366F1?style=for-the-badge" alt=".NET 8 Autossuficiente">
  <img src="https://img.shields.io/badge/Intune-MSI%20%2B%2028%20ADMX-D99B26?style=for-the-badge" alt="Microsoft Intune MSI e ADMX">
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><b>Baixar MSI x64</b></a> ·
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-PT"><b>Wiki e Manual de Uso</b></a> ·
  <a href="#recursos-completos">Recursos</a> ·
  <a href="#como-usar-e-atalhos">Como Usar e Atalhos</a> ·
  <a href="#instalacao-interativa-e-silenciosa">Instalação e Atualização</a> ·
  <a href="#implantacao-no-microsoft-intune">Corporativo e ADMX</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

---

# Atlas ScreenShot

**Suíte moderna, 100% independente (`.NET 8 + SkiaSharp + ZXing + WinRT OCR`, MSI autossuficiente de ~62 MB sem pré-requisitos externos) e open-source de captura de tela, anotação e acabamento de estúdio para Windows 10 e Windows 11 — projetada para substituir o `PrintScreen` nativo, oferecer HUD Mica-Glass com lupa óptica circular, operar com precisão 1:1 em múltiplos monitores com DPI misto, atualizar automaticamente pelo GitHub com verificação SHA-256 e escalar no Microsoft Intune via MSI e 28 políticas ADMX/ADML.**

| Independente e Autossuficiente | Experiência Studio Completa | Corporativo (Intune & GPO) |
| --- | --- | --- |
| Runtime **`.NET 8.0 x64` self-contained**, motor gráfico nativo **`SkiaSharp`** e leitor offline **`ZXing.Net`** (~62 MB MSI). Zero pré-requisitos no Windows, zero `powershell.exe`, zero telemetria. | **HUD Mica-Glass** com **41 ícones vetoriais SVG**, **Lupa Óptica Circular (`132×132`)**, atraso ao vivo `0s/3s/5s`, guias de alinhamento, arraste com Barra de Espaço, **Editor Studio (6 gradientes)**, Desfoque Gaussiano real, Régua em `px`, OCR WinRT (`<60 ms`), leitor QR offline, passos `1·2·3`, Colar e Editar (`Ctrl+V`) e exportação `WebP/PNG/JPEG/BMP`. | Instalador MSI interativo e silencioso (`/qn`) compatível com WDAC/AppLocker, **28 políticas ADMX/ADML** (`en-US`, `pt-BR`, `es-ES`), proteção anti-encerramento + Watchdog Guardian, auto-update GitHub governado e Proactive Remediations. |

---

## Wiki e Manual Completo de Uso

Acesse os guias passo a passo na **[Wiki do Atlas ScreenShot](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-PT)** (disponível em **English**, **Português** e **Español**):

- **[Instalação e Primeiros Passos](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Instalacao-e-Primeiros-Passos)** — Assistente MSI, executável portátil, comandos silenciosos e bandeja do sistema
- **[Modos de Captura e HUD Mica-Glass](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Modos-de-Captura-e-HUD)** — Substituição do PrintScreen, 6 modos, Lupa Óptica Circular, timer ao vivo e multi-monitor
- **[Anotações, Editor Studio, OCR e QR Code](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Anotacoes-Editor-Studio-OCR-e-QR)** — Esmaecer/Foco, Desfoque Gaussiano Skia, Régua `px`, passos `1·2·3`, OCR, QR Code, Fixar e Fundos Studio
- **[Atalhos, Configurações e Atualizações](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Atalhos-Configuracoes-e-Atualizacoes)** — 9 atalhos globais, temas/cores, padrões de arquivo e atualização automática SHA-256
- **[Implantação Corporativa (Intune e 28 ADMX)](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Implantacao-Corporativa-Intune-e-ADMX)** — MSI silencioso, políticas ADMX/ADML, proteção Watchdog e Proactive Remediations
- **[Solução de Problemas e FAQ](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Solucao-de-Problemas-e-FAQ)** — Conflito com PrintScreen/OneDrive, UAC em atualizações, DPI misto e logs

---

<a id="recursos-completos"></a>
## Recursos completos

### Captura de precisão multi-monitor e HUD Mica-Glass (Per-Monitor V2 DPI)
- **Substituição real da tecla `PrintScreen`:** interceptação em baixo nível (`WH_KEYBOARD_LL`) com sincronização de `PrintScreenKeyForSnippingEnabled`, abrindo a seleção instantaneamente sem conflito com a Ferramenta de Captura do Windows.
- **Motor físico multi-monitor (`EnumDisplayMonitors` + `SetWindowPos`):** captura cada monitor em resolução física nativa via `CreateDC("DISPLAY")`, bloqueia saltos de `WM_DPICHANGED` / `WM_GETMINMAXINFO` em monitores com escalas mistas (ex.: notebook 150% + monitor 100%) e ancora todas as barras no monitor ativo.
- **HUD Mica-Glass com 41 ícones vetoriais SVG:** barra flutuante com bordas especulares, **alternador de atraso ao vivo (`0s / 3s / 5s`)**, guias tracejadas de alinhamento, **Barra de Espaço para mover a seleção durante o arraste** e **Lupa Óptica Circular (`132×132`)** com mira de duplo contraste e leitura `#HEX · X, Y`.
- **6 modos de captura + Conta-gotas de cor:**
  - **Área Retangular** com lupa circular, 8 alças circulares, *Nova área (`Ctrl+R`)* e cópia `#HEX` (`C`)
  - **Área Circular / Elíptica** com recorte PNG transparente (segure `Shift` para círculo perfeito)
  - **Forma Livre (Laço)** para contornos irregulares
  - **Janela** com detecção automática de bordas DWM sem sombra excedente
  - **Uma Tela (Monitor)** com seleção interativa ao passar o mouse em setups com 2+ monitores
  - **Todas as Telas** (área virtual completa)
  - **Conta-gotas de Cor (`Ctrl+Shift+P`):** lupa circular `140×140` copiando `#HEX` (clique esquerdo) e `RGB` (clique direito)

### Motor gráfico SkiaSharp, Editor Studio, OCR WinRT e QR Code offline
- **Esmaecer / Foco (*Spotlight*):** destaca uma ou mais regiões iluminadas enquanto escurece suavemente o restante da imagem.
- **Privacidade com SkiaSharp nativo:** **Desfoque Gaussiano real (`SKImageFilter.CreateBlur`)** e **Pixelizar (Mosaico)** para ocultar senhas, chaves de API, Tenant IDs e dados sensíveis.
- **Objetos vetoriais editáveis e Régua de Pixels (`px`):** **Setas**, **Retângulos**, **Círculos/Elipses**, **Linhas**, **Régua / Medidor em pixels (`px`)**, **Caneta livre**, **Marca-texto** e **Texto em balão** (mover, redimensionar, Desfazer `Ctrl+Z` e Refazer `Ctrl+Y`).
- **Marcadores sequenciais `1, 2, 3...` com início configurável:** defina o número inicial (`1`, `2`, `3`, `5`, `10`...) na barra flutuante, no painel principal ou via ADMX.
- **Editor Studio e Colar e Editar (`Ctrl+V`):** pressione `Ctrl+V` (ou clique em **Colar e Editar**) no painel para abrir qualquer imagem da área de transferência no Editor Studio com **6 fundos gradientes** (*Obsidian*, *Aurora*, *Oceanic*, *Emerald*, *Sunset*, *Slate*), margem (`0 / 24 / 44 / 68 px`), sombra Skia realista, barra de janela estilo estúdio e marca d'água (`{user}`, `{machine}`, `{date}`, `{time}`).
- **OCR nativo WinRT (`< 60 ms`), Leitor de QR Code offline e Exportação moderna:** extração em memória via `Windows.Media.Ocr` (zero `powershell.exe`, seguro para AppLocker/CLM), leitura offline de QR/código de barras (`ZXing.Net`), **Fixar na Tela (Pin)** com opacidade pela roda do mouse e salvamento em **PNG**, **WebP**, **JPEG** ou **BMP**.
- **Interface Obsidian-Graphite & Alabaster em 3 idiomas:** alternância instantânea entre **English**, **Português (Brasil)** e **Español**, temas Escuro/Claro/Windows e acento Indigo-Sapphire (`#4F6BF6`) ou HEX personalizado.

---

<a id="como-usar-e-atalhos"></a>
## Como usar e atalhos de teclado

1. **Pressione `PrintScreen`** (ou clique em **Nova Captura** / clique simples na bandeja) para congelar a tela e abrir o HUD Mica-Glass.
2. **Arraste para selecionar** a área desejada — segure **`Espaço`** para mover o quadro no meio do arraste, segure **`Shift`** para quadrado/círculo perfeito ou pressione **`C`** para copiar a cor `#HEX`.
3. **Anote imediatamente** na barra flutuante (Esmaecer, Desfoque, Setas, Régua `px`, Passos `1·2·3`, OCR, QR) e pressione **`Enter`** para copiar, **`Ctrl+S`** para salvar ou clique em **Studio** para aplicar fundo gradiente.

| Ação | Atalho Padrão | Contexto |
| --- | --- | --- |
| Captura principal (modo padrão) | `PrintScreen` | Global |
| Capturar área retangular | `Ctrl+Shift+S` | Global |
| Capturar área circular | `Ctrl+Shift+C` | Global |
| Capturar janela sob o cursor | `Alt+PrintScreen` | Global |
| Capturar um monitor | `Ctrl+Alt+PrintScreen` | Global |
| Capturar todas as telas | `Ctrl+PrintScreen` | Global |
| Capturar com atraso (timer) | `Ctrl+Shift+D` | Global |
| Conta-gotas de cor (`#HEX` / `RGB`) | `Ctrl+Shift+P` | Global |
| Abrir painel do Atlas ScreenShot | `Ctrl+Shift+A` | Global |
| Colar imagem da área de transferência no Editor Studio | `Ctrl+V` | Painel Principal |
| Mover seleção durante o arraste | Segurar `Espaço` | HUD de Captura |
| Travar proporção 1:1 (quadrado / círculo) | Segurar `Shift` | HUD de Captura |
| Copiar cor `#HEX` sob o cursor | `C` | HUD de Captura |
| Selecionar nova área | `Ctrl+R` | Sobreposição |
| Copiar / Salvar / Desfazer / Refazer / Cancelar | `Enter` · `Ctrl+S` · `Ctrl+Z` · `Ctrl+Y` · `Esc` | Sobreposição |

---

## Capturas reais do aplicativo (`v1.2.1`)

> Todas as telas abaixo são geradas automaticamente pelo executável compilado em `windows-latest` durante o pipeline de CI.

<table>
  <tr>
    <td width="50%"><b>Painel principal (Tema Escuro Obsidian-Graphite)</b><br><img src="docs/screenshots/dashboard-dark.png" alt="Painel principal em tema escuro" width="100%"></td>
    <td width="50%"><b>Painel principal (Tema Claro Alabaster)</b><br><img src="docs/screenshots/dashboard-light.png" alt="Painel principal em tema claro" width="100%"></td>
  </tr>
</table>

### Novo HUD de Captura Mica-Glass, Guias de Alinhamento e Lupa Óptica Circular (`132×132`)
![Novo HUD de captura Mica-Glass e lupa óptica circular](docs/screenshots/capture-hud.png)

### Barra Flutuante Studio com Ícones Vetoriais SVG (Esmaecer, Skia Blur, Régua `px`, QR, Setas e Passos `3 · 4 · 5`)
![Sobreposição de captura com barra flutuante de anotações](docs/screenshots/capture-editor.png)

<table>
  <tr>
    <td width="50%"><b>Atualizações Automáticas pelo GitHub</b><br><img src="docs/screenshots/updates-intune.png" alt="Atualizações automáticas pelo GitHub" width="100%"></td>
    <td width="50%"><b>Assistente de Instalação (Progresso, Auto-Início e Finalizar)</b><br><img src="docs/screenshots/installer-wizard.png" alt="Assistente de instalação com conclusão e opção de executar" width="100%"></td>
  </tr>
  <tr>
    <td width="50%"><b>Teclas de Atalho e Substituição do PrintScreen</b><br><img src="docs/screenshots/settings-hotkeys.png" alt="Configuração de atalhos e PrintScreen" width="100%"></td>
    <td width="50%"><b>Captura, Modos Padrão e Temporizador</b><br><img src="docs/screenshots/settings-capture.png" alt="Configurações de captura e temporizador" width="100%"></td>
  </tr>
</table>

---

<a id="instalacao-interativa-e-silenciosa"></a>
## Instalação (interativa ou silenciosa) e atualização automática

### 1. Instalação interativa (MSI com progresso e conclusão)
Ao executar `Atlas-ScreenShot-1.2.1-x64.msi` (~62 MB autossuficiente), o assistente gráfico exibe:
1. Boas-vindas e termos da licença MIT;
2. Seleção de recursos (**Aplicativo + ADMX**, **Iniciar automaticamente com o Windows**, **Atalho na Área de Trabalho**);
3. **Barra de progresso em tempo real**;
4. **Tela de conclusão** com **`[x] Abrir e executar o Atlas ScreenShot agora`** e o botão **Concluir / Finalizar**.

### 2. Instalação e atualização silenciosa via linha de comando
```powershell
# Instalação silenciosa via MSI (pronto para Intune LOB / Win32 / SCCM)
msiexec /i Atlas-ScreenShot-1.2.1-x64.msi /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=pt-BR THEME=Dark ACCENT=4F6BF6 CAPTUREMODE=Region DELAYSECONDS=0 ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall PREVENTEXIT=1 ENABLEWATCHDOG=1

# Atualização rápida interativa com barra de progresso
msiexec /i Atlas-ScreenShot-1.2.1-x64.msi /passive /norestart

# Autoinstalação silenciosa por usuário (executável portátil)
AtlasScreenShot.exe --install --silent

# Atualização silenciosa sob demanda a partir do GitHub (com validação SHA-256)
AtlasScreenShot.exe --update --silent

# Diagnóstico JSON para inventário e Intune Proactive Remediations
AtlasScreenShot.exe --status
```

### 3. Atualização automática pelo GitHub (SHA-256 + UAC inteligente)
O Atlas ScreenShot verifica novas releases no GitHub com fallback de redirecionamento e valida o hash **SHA-256** contra `SHA256SUMS.txt` antes de aplicar:
- **Sessões comuns de usuário (MSI):** notifica de forma discreta e solicita elevação UAC apenas ao clicar em **Atualizar agora** (permanecendo aberto se o UAC for cancelado — sem loops de reinicialização).
- **Sessões elevadas / SYSTEM / Intune (`--update --silent`) e modo Portátil:** aplica a atualização silenciosamente coordenando janela de manutenção com o Watchdog.

---

<a id="implantacao-no-microsoft-intune"></a>
## Implantação e gerenciamento no Microsoft Intune

| Cenário | Arquivos / Comandos |
| --- | --- |
| **Intune LOB (MSI)** | Suba `Atlas-ScreenShot-1.2.1-x64.msi` com `/qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=pt-BR PREVENTEXIT=1 ENABLEWATCHDOG=1` |
| **Intune Win32 (`.intunewin`)** | Use `packaging/intune/Install-AtlasScreenShot.ps1`, `Uninstall-AtlasScreenShot.ps1` e `Detect-AtlasScreenShot.ps1` |
| **Intune Import ADMX** | Importe `packaging/admx/AtlasScreenShot.admx` + `AtlasScreenShot.adml` (`en-US`, `pt-BR`, `es-ES`) — **28 políticas** sob `Software\Policies\AtlasScreenShot` |
| **Proactive Remediations** | Use `Detect-AtlasScreenShotHealth.ps1` e `Remediate-AtlasScreenShot.ps1` (`--status` + `--update --silent`) |
| **Persistência em nível de SO** | Use `packaging/intune/Register-AtlasGuardianScheduledTask.ps1` para Tarefa Agendada com `RestartOnFailure` |

### Propriedades MSI suportadas

| Propriedade | Padrão | Valores aceitos |
| --- | --- | --- |
| `AUTOSTART` | `1` | `1` (iniciar com o Windows na bandeja) ou `0` |
| `REPLACEPRINTSCREEN` | `1` | `1` (substituir PrintScreen padrão) ou `0` |
| `DEFAULTLANG` | `Auto` | `Auto`, `en-US`, `pt-BR`, `es-ES` |
| `THEME` | `System` | `System`, `Dark`, `Light` |
| `ACCENT` | `4F6BF6` | Código HEX sem `#` (ex.: `4F6BF6`, `06B6D4`, `D99B26`, `10B981`) |
| `CAPTUREMODE` | `Region` | `Region`, `Circular`, `Window`, `Monitor`, `FullScreen`, `Freeform` |
| `DELAYSECONDS` | `0` | `0` a `30` |
| `ENABLEAUTOUPDATE` | `1` | `1` (habilitado) ou `0` (somente política) |
| `AUTOUPDATEMODE` | `AutoInstall` | `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` |
| `PREVENTEXIT` | `0` | `1` (remove *Sair* da bandeja e bloqueia `Alt+F4` / `--quit`) ou `0` |
| `ENABLEWATCHDOG` | `0` | `1` (auto-recuperação Watchdog contra encerramento forçado) ou `0` |
| `PROTECTDACL` | `0` | `1` (remove `PROCESS_TERMINATE` de usuários padrão mantendo `SYSTEM`/Admins) ou `0` |

Documentação detalhada:
- [Wiki do Atlas ScreenShot (Manuais Completos)](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-PT)
- [Guia de Implantação no Microsoft Intune](docs/INTUNE-DEPLOYMENT.md)
- [Catálogo Completo das 28 Políticas ADMX / Registro](docs/GROUP-POLICY-ADMX.md)
- [Política de Assinatura de Código e SmartScreen](CODE_SIGNING_POLICY.md)

---

## Compilação local (Windows)

```powershell
dotnet test tests/AtlasScreenShot.Tests -c Release
dotnet publish src/AtlasScreenShot/AtlasScreenShot.csproj -c Release -r win-x64 --self-contained true -p:PublishSingleFile=false -o publish/msi
dotnet tool install --global wix --version 5.0.2
wix extension add -g WixToolset.UI.wixext/5.0.2
$pub = (Resolve-Path publish/msi).Path
wix build packaging/msi/AtlasScreenShot.wxs -ext WixToolset.UI.wixext -culture pt-BR -arch x64 -pdbtype none -b "PublishDir=$pub" -d Version=1.2.1 -o dist/Atlas-ScreenShot-1.2.1-x64.msi
```

---

## Licença e Segurança

- Distribuído sob a licença [MIT](LICENSE).
- Código-fonte auditável, zero telemetria, OCR e QR 100% offline, conferência criptográfica `SHA256SUMS.txt` e atestado de proveniência GitHub (`gh attestation verify`). Consulte [SECURITY.md](SECURITY.md) e [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md).
