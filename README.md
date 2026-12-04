![Atlas ScreenShot — Captura de tela e anotação leve em MSI para Windows e Microsoft Intune](docs/assets/atlas-screenshot-cover.svg)

<p align="center">
  <strong>🇧🇷 Português (Brasil)</strong> · <a href="README.en.md">🇺🇸 English</a> · <a href="README.es.md">🇪🇸 Español</a>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="https://img.shields.io/github/v/release/sesantanajr/Atlas-ScreenShot?style=for-the-badge&color=2563EB" alt="Última versão"></a>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/sesantanajr/Atlas-ScreenShot/build.yml?branch=main&style=for-the-badge&label=Windows%20CI" alt="Build Windows"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/Licen%C3%A7a-MIT-10B981?style=for-the-badge" alt="Licença MIT"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0EA5E9?style=for-the-badge" alt="Windows 10 e 11">
  <img src="https://img.shields.io/badge/Intune-MSI%20%2B%2028%20ADMX-D99B26?style=for-the-badge" alt="Microsoft Intune MSI e ADMX">
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><b>Baixar MSI x64</b></a> ·
  <a href="#recursos-completos">Recursos</a> ·
  <a href="#instalacao-interativa-e-silenciosa">Instalação e Atualização</a> ·
  <a href="#implantacao-no-microsoft-intune">Microsoft Intune</a> ·
  <a href="docs/GROUP-POLICY-ADMX.md">Catálogo ADMX (28 políticas)</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

---

# Atlas ScreenShot

**Suíte moderna, autossuficiente (`.NET 8 + SkiaSharp + ZXing + WinRT OCR`, MSI completo de ~63 MB sem dependências externas) e 100% open-source de captura de tela, anotação e acabamento de estúdio para Windows 10 e Windows 11 — projetada para substituir o PrintScreen nativo, oferecer HUD de captura premium com lupa óptica circular, operar com precisão 1:1 em múltiplos monitores com DPI misto, atualizar automaticamente pelo GitHub e ser gerenciada de ponta a ponta no Microsoft Intune via MSI e 28 políticas ADMX/ADML.**

| Independente e Autossuficiente | Experiência Studio Completa | Corporativo (Intune & GPO) |
| --- | --- | --- |
| Runtime **`.NET 8.0 x64` self-contained** + motor gráfico nativo **`SkiaSharp`** + leitor **`ZXing.Net`** embutidos (~63 MB MSI). Zero pré-requisitos no Windows, zero PowerShell, zero telemetria. | HUD Obsidian-Glass com ícones vetoriais SVG, **lupa óptica circular**, 6 modos multi-monitor 1:1, **Editor Studio com 6 fundos gradientes**, Desfoque Gaussiano real, Régua em `px`, QR Code offline, OCR nativo WinRT (< 60 ms), passos `1·2·3` e exportação `WebP/PNG/JPEG`. | Instalador MSI interativo e silencioso (`/qn`) compatível com WDAC/AppLocker, **28 políticas ADMX/ADML** (`pt-BR`, `es-ES`, `en-US`), proteção anti-encerramento + Watchdog Guardian, auto-update GitHub governado e Proactive Remediations. |

---

<a id="recursos-completos"></a>
## Recursos completos

### Captura de precisão multi-monitor (Per-Monitor V2 DPI — Zero Distorção)
- **Motor físico multi-monitor (`EnumDisplayMonitors` + `SetWindowPos`):** captura cada monitor em resolução física nativa via `CreateDC("DISPLAY")`, bloqueia redimensionamentos indevidos de `WM_DPICHANGED` / `WM_GETMINMAXINFO` em setups com escalas mistas (ex.: notebook 150% + monitor 100%) e ancora a barra superior, lupa e barra de anotações sempre no monitor ativo — nunca divididas entre duas telas.
- **Substituição real da tecla `PrintScreen`:** interceptação em baixo nível (`WH_KEYBOARD_LL`) com sincronização automática de `PrintScreenKeyForSnippingEnabled`, abrindo imediatamente a área de seleção sem conflito com a Ferramenta de Captura do Windows.
- **6 modos de captura + Conta-gotas de cor:**
  - **Área Retangular** com **HUD Obsidian-Glass redesenhado** (ícones vetoriais SVG), **lupa óptica circular (`132×132`)** com mira de alto contraste, alças circulares de seleção, botão *Nova área (`Ctrl+R`)* e cópia de cor `#HEX` (`C`)
  - **Área Circular / Elíptica** com recorte transparente em PNG (`Shift` para círculo perfeito)
  - **Forma Livre (Laço)** para contornos irregulares
  - **Janela** com detecção automática de bordas DWM sem sombra excedente
  - **Uma Tela (Monitor):** seleção interativa ao passar o mouse e clicar sobre o monitor desejado em setups com 2+ telas
  - **Todas as Telas** (área virtual completa sem artefatos em zonas mortas)
  - **Conta-gotas de Cor (`Ctrl+Shift+P`):** lupa óptica circular 12× com cópia instantânea de `#HEX` (clique esquerdo) e `RGB` (clique direito)
- **Controles rápidos de 1 clique e temporizador (`0s` a `30s`):** pílulas de atraso (`0s`, `3s`, `5s`, `10s`), stepper `- [ 1 ] +` do passo inicial e chip *Cursor* direto no painel principal.

### Motor gráfico SkiaSharp, anotações, OCR nativo, QR Code e Editor Studio
- **Esmaecer / Foco (*Spotlight*):** destaca uma ou mais regiões iluminadas enquanto escurece suavemente o restante da imagem.
- **Privacidade com SkiaSharp nativo:** **Desfoque Gaussiano real (`SKImageFilter.CreateBlur`)** e **Pixelizar (Mosaico)** rápidos para ocultar senhas, Tenant IDs, e-mails e dados sensíveis.
- **Objetos vetoriais editáveis e Régua de Pixels (`px`):** **Setas**, **Retângulos**, **Círculos/Elipses**, **Linhas**, **Régua / Medidor em pixels (`px`)**, **Caneta livre**, **Marca-texto** e **Texto em balão** (com mover, redimensionar, Desfazer `Ctrl+Z` e Refazer `Ctrl+Y`).
- **Marcadores sequenciais `1, 2, 3...` com início configurável:** defina diretamente na barra flutuante (ou nas configurações/ADMX) o número inicial (`1`, `2`, `3`, `5`, `10`...) com incremento automático e sincronia ao desfazer.
- **Editor Studio com Fundos Gradientes:** envolva qualquer captura em 6 presets profissionais (*Obsidian*, *Aurora*, *Oceanic*, *Emerald*, *Sunset*, *Slate*), margem configurável (`0/24/44/68 px`), sombras realistas renderizadas em SkiaSharp e barra de título estilo estúdio.
- **OCR nativo WinRT em memória (< 60 ms) e Leitor de QR Code / Código de Barras offline:** extração instantânea de texto via `Windows.Media.Ocr` (zero `powershell.exe`, compatível com AppLocker/CLM) e decodificação offline via `ZXing.Net`.
- **Exportação moderna e Fixar na Tela (Pin):** salve em **PNG**, **WebP** (compressão moderna via SkiaSharp), **JPEG** ou **BMP**, aplique marca d'água corporativa (`{user}`, `{machine}`, `{date}`, `{time}`) e fixe capturas flutuantes sempre no topo com ajuste de opacidade pela roda do mouse.

### Interface moderna Obsidian-Graphite em 3 idiomas
- **Português (Brasil)**, **Español** e **English** com alternância instantânea em tempo real (inclusive na bandeja do sistema e nos modelos ADML).
- Janela Fluent sem bordas com paleta neutra **Obsidian-Graphite** (Escuro) e **Alabaster** (Claro), opção **Seguir o Windows** e **cor de destaque Indigo-Sapphire (`#4F6BF6`) personalizável** (também gerenciável via ADMX).

---

## Capturas reais do aplicativo

> Todas as telas abaixo são geradas automaticamente pelo executável compilado em `windows-latest` durante o pipeline de CI.

<table>
  <tr>
    <td width="50%"><b>Painel principal (Tema Escuro)</b><br><img src="docs/screenshots/dashboard-dark.png" alt="Painel principal em tema escuro" width="100%"></td>
    <td width="50%"><b>Painel principal (Tema Claro)</b><br><img src="docs/screenshots/dashboard-light.png" alt="Painel principal em tema claro" width="100%"></td>
  </tr>
</table>

### Novo HUD de Captura Obsidian-Glass e Lupa Óptica Circular (Pré-Seleção)
![Novo HUD de captura Obsidian-Glass e lupa óptica circular](docs/screenshots/capture-hud.png)

### Barra Flutuante Studio com Ícones Vetoriais SVG (Esmaecer, Skia Blur, Régua `px`, QR, Setas e Passos `3 · 4 · 5`)
![Sobreposição de captura com barra flutuante de anotações](docs/screenshots/capture-editor.png)

<table>
  <tr>
    <td width="50%"><b>Atualizações Automáticas (GitHub) e Governança Intune</b><br><img src="docs/screenshots/updates-intune.png" alt="Atualizações automáticas pelo GitHub e políticas Intune" width="100%"></td>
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
Ao executar `Atlas-ScreenShot-<versão>-x64.msi`, o assistente gráfico exibe:
1. Boas-vindas e termos da licença MIT;
2. Seleção de recursos (**Aplicativo + ADMX**, **Iniciar automaticamente com o Windows**, **Atalho na Área de Trabalho**);
3. **Barra de progresso em tempo real**;
4. **Tela de conclusão** com a opção **`[x] Abrir e executar o Atlas ScreenShot agora`** e o botão **Concluir / Finalizar**.

### 2. Instalação e atualização silenciosa via linha de comando
```powershell
# Instalação silenciosa via MSI (pronto para Intune LOB / Win32 / SCCM)
msiexec /i Atlas-ScreenShot-1.2.1-x64.msi /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=pt-BR THEME=Dark ACCENT=4F6BF6 CAPTUREMODE=Region DELAYSECONDS=0 ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall PREVENTEXIT=1 ENABLEWATCHDOG=1

# Autoinstalação silenciosa por usuário (executável portátil)
AtlasScreenShot.exe --install --silent

# Atualização silenciosa sob demanda a partir do GitHub (com validação SHA-256)
AtlasScreenShot.exe --update --silent

# Diagnóstico JSON para inventário e Intune Proactive Remediations
AtlasScreenShot.exe --status
```

### 3. Atualização automática pelo GitHub (com SHA-256 e controle ADMX)
O Atlas ScreenShot verifica novas releases no GitHub sem depender exclusivamente de cotas da API REST (usa fallback de redirecionamento + `SHA256SUMS.txt`), valida o hash **SHA-256** do pacote antes de aplicar e executa a atualização **silenciosamente**:
- **Instalações MSI (Program Files):** baixa o novo `.msi`, valida o SHA-256 e aplica via `msiexec /qn /norestart`, reabrindo na bandeja.
- **Instalações portáteis / por usuário:** substitui o executável atomicamente sem exigir elevação UAC.

Todo o comportamento (`AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled`, intervalo de horas, canal `Stable`/`Preview` e espelho interno HTTPS) é controlável via **ADMX/ADML**.

---

<a id="implantacao-no-microsoft-intune"></a>
## Implantação e gerenciamento no Microsoft Intune

| Cenário | Arquivos / Comandos |
| --- | --- |
| **Intune LOB (MSI)** | Suba `Atlas-ScreenShot-1.2.1-x64.msi` com argumentos `/qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=pt-BR PREVENTEXIT=1 ENABLEWATCHDOG=1` |
| **Intune Win32 (`.intunewin`)** | Use `packaging/intune/Install-AtlasScreenShot.ps1`, `Uninstall-AtlasScreenShot.ps1` e `Detect-AtlasScreenShot.ps1` |
| **Intune Import ADMX** | Importe `packaging/admx/AtlasScreenShot.admx` + `AtlasScreenShot.adml` (`en-US`, `pt-BR`, `es-ES`) — **28 políticas** sob `Software\Policies\AtlasScreenShot` (incluindo `PreventUserExit`, `EnableWatchdogGuardian` e `ProtectProcessDacl`) |
| **Proactive Remediations** | Use `Detect-AtlasScreenShotHealth.ps1` e `Remediate-AtlasScreenShot.ps1` (consulta `AtlasScreenShot.exe --status` e dispara `--update --silent`) |
| **Persistência em nível de SO** | Use `packaging/intune/Register-AtlasGuardianScheduledTask.ps1` para registrar Tarefa Agendada com `RestartOnFailure` (usuários padrão não conseguem desativar no Gerenciador de Tarefas) |

### Propriedades MSI suportadas

| Propriedade | Padrão | Valores aceitos |
| --- | --- | --- |
| `AUTOSTART` | `1` | `1` (iniciar com o Windows na bandeja) ou `0` |
| `REPLACEPRINTSCREEN` | `1` | `1` (substituir PrintScreen padrão) ou `0` |
| `DEFAULTLANG` | `Auto` | `Auto`, `pt-BR`, `es-ES`, `en-US` |
| `THEME` | `System` | `System`, `Dark`, `Light` |
| `ACCENT` | `4F6BF6` | Código HEX sem `#` (ex.: `4F6BF6`, `3B82F6`, `06B6D4`, `D99B26`, `10B981`) |
| `CAPTUREMODE` | `Region` | `Region`, `Circular`, `Window`, `Monitor`, `FullScreen`, `Freeform` |
| `DELAYSECONDS` | `0` | `0` a `30` |
| `ENABLEAUTOUPDATE` | `1` | `1` (habilitado) ou `0` (somente Intune) |
| `AUTOUPDATEMODE` | `AutoInstall` | `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` |
| `PREVENTEXIT` | `0` | `1` (remove *Sair* da bandeja e bloqueia `Alt+F4` / `--quit`) ou `0` |
| `ENABLEWATCHDOG` | `0` | `1` (auto-recuperação <1s contra encerramento no Gerenciador de Tarefas) ou `0` |
| `PROTECTDACL` | `0` | `1` (remove `PROCESS_TERMINATE` de usuários padrão na DACL mantendo `SYSTEM`/Admins) ou `0` |

Documentação detalhada:
- [Guia de Implantação no Microsoft Intune (LOB MSI, Win32, ADMX e Remediations)](docs/INTUNE-DEPLOYMENT.md)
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
- Código-fonte auditável, zero telemetria, conferência criptográfica `SHA256SUMS.txt` e atestado de proveniência GitHub (`gh attestation verify`). Consulte [SECURITY.md](SECURITY.md) e [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md).
