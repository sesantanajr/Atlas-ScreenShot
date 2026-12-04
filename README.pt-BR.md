![Atlas ScreenShot — Suíte moderna de captura de tela, anotação Studio, OCR e QR Code para Windows](docs/assets/atlas-screenshot-cover.svg)

<p align="center">
  <a href="README.md">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="README.es.md">🇪🇸 Español</a>
</p>

<p align="center">
  <b>Captura de precisão. Acabamento de estúdio. Zero dependências externas.</b><br>
  Suíte 100% autossuficiente (<code>.NET 8 + SkiaSharp + ZXing + WinRT OCR</code>) e open-source de captura de tela, anotação e governança corporativa para Windows 10 e Windows 11.
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.1/Atlas-ScreenShot-1.2.1-x64.msi"><img src="docs/assets/download-msi-pt-BR.svg" alt="Baixar Atlas ScreenShot 1.2.1 — MSI Windows x64" width="360"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-PT"><img src="docs/assets/open-wiki-pt-BR.svg" alt="Abrir Wiki e Manual de Uso do Atlas ScreenShot" width="340"></a>
</p>

<p align="center">
  <a href="#explore-os-recursos">Explorar Recursos</a> ·
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-PT"><b>Wiki e Manual de Uso</b></a> ·
  <a href="#como-usar-e-atalhos">Atalhos</a> ·
  <a href="#instalacao-e-atualizacoes">Instalação Silenciosa e Updates</a> ·
  <a href="#implantacao-no-microsoft-intune">Microsoft Intune e 28 ADMX</a> ·
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/tag/v1.2.1">Notas da Versão (v1.2.1)</a>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/sesantanajr/Atlas-ScreenShot/build.yml?branch=main&style=flat-square&label=Windows%20CI" alt="Windows CI"></a>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="https://img.shields.io/github/v/release/sesantanajr/Atlas-ScreenShot?style=flat-square&color=4F6BF6&label=Vers%C3%A3o" alt="Última versão"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/Licen%C3%A7a-MIT-10B981?style=flat-square" alt="Licença MIT"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0EA5E9?style=flat-square" alt="Windows 10 e 11">
  <img src="https://img.shields.io/badge/.NET%208-Autossuficiente-6366F1?style=flat-square" alt=".NET 8 Autossuficiente">
  <img src="https://img.shields.io/badge/Intune-MSI%20%2B%2028%20ADMX-D99B26?style=flat-square" alt="Microsoft Intune MSI + 28 ADMX">
</p>

<p align="center">
  <img src="docs/assets/metrics-pt-BR.svg" alt="Principais Indicadores do Atlas ScreenShot v1.2.1" width="100%">
</p>

---

## Projetado para velocidade no dia a dia e controle corporativo

O **Atlas ScreenShot** substitui o fluxo padrão do `PrintScreen` no Windows por um estúdio visual moderno e instantâneo. Pressione uma tecla para congelar uma ou múltiplas telas (mesmo com DPI misto) em resolução física 1:1, faça anotações vetoriais nítidas, oculte dados sensíveis com **SkiaSharp** nativo, extraia textos ou QR Codes 100% offline e aplique molduras de apresentação em segundos.

| Motor Nativo Independente | Captura e Edição de Estúdio | Governança Corporativa (Intune &amp; GPO) |
| --- | --- | --- |
| Traz **`.NET 8.0 x64`**, **`SkiaSharp`** e **`ZXing.Net`** embutidos em um MSI de ~62 MB. Zero downloads extras, zero `powershell.exe`, zero telemetria. | **HUD Mica-Glass** com **41 ícones vetoriais SVG**, **Lupa Óptica Circular (`132×132`)**, timer ao vivo `0s/3s/5s`, guias de alinhamento, arraste com Barra de Espaço, **6 fundos Studio**, Régua (`px`), passos `1·2·3`, Colar e Editar (`Ctrl+V`) e exportação `WebP/PNG/JPEG/BMP`. | MSI interativo e silencioso (`/qn`) compatível com WDAC/AppLocker, **28 políticas ADMX/ADML** (`en-US`, `pt-BR`, `es-ES`), proteção anti-encerramento + Watchdog Guardian, updates GitHub SHA-256 e Proactive Remediations. |

---

<a id="explore-os-recursos"></a>
## Explore a experiência

Todas as capturas abaixo são geradas automaticamente pelo executável Windows `v1.2.1` durante o CI. Clique em qualquer imagem para ampliar.

### 01 · Captura de precisão e HUD Mica-Glass em múltiplos monitores

Pressione **`PrintScreen`** para congelar toda a área virtual em resolução física 1:1 (`EnumDisplayMonitors` + `SetWindowPos`, sem distorção mesmo combinando notebook em 150% com monitor externo em 100%). Alterne instantaneamente entre **Área**, **Círculo**, **Laço**, **Janela**, **Tela** e **Todas**, mude o atraso (`0s / 3s / 5s`) direto no HUD, segure **`Espaço`** para mover a seleção no meio do arraste ou pressione **`C`** para copiar a cor `#HEX` ampliada na **Lupa Óptica Circular (`132×132`)**.

<a href="docs/screenshots/capture-hud.png"><img src="docs/screenshots/capture-hud.png" alt="HUD Mica-Glass, guias de alinhamento tracejadas e Lupa Óptica Circular 132x132" width="100%"></a>

---

### 02 · Anote, oculte dados sensíveis, meça em pixels e leia OCR / QR

Ao soltar o mouse, a **Barra Flutuante Studio** aparece ancorada dentro do monitor ativo. Destaque áreas importantes com **Esmaecer / Foco**, proteja chaves de API e senhas com **Desfoque Gaussiano real (SkiaSharp)** ou **Mosaico**, meça distâncias exatas com a **Régua Arquitetural (`px`)**, aplique **passos sequenciais `1 · 2 · 3`** começando de qualquer número (`3 · 4 · 5...`), extraia textos em **`< 60 ms`** com OCR WinRT offline ou leia QR Codes via **`ZXing.Net`**.

<a href="docs/screenshots/capture-editor.png"><img src="docs/screenshots/capture-editor.png" alt="Barra Flutuante Studio com Desfoque SkiaSharp, Régua 426px, Esmaecer, Setas e Passos 3-4-5" width="100%"></a>

---

### 03 · Temas Escuro Obsidian-Graphite e Claro Alabaster

Painel Fluent sem bordas com **41 ícones vetoriais SVG sob medida**, pílulas rápidas de atraso (`0s / 3s / 5s / 10s`), stepper de numeração (`- [ 1 ] +`), botão **Colar e Editar (`Ctrl+V`)** para abrir imagens da área de transferência direto no Editor Studio, **Conta-gotas circular `140×140`** e troca imediata entre **English**, **Português** e **Español**.

<table>
  <tr>
    <td width="50%"><b>Tema Escuro Obsidian-Graphite</b><br><a href="docs/screenshots/dashboard-dark.png"><img src="docs/screenshots/dashboard-dark.png" alt="Painel principal em tema escuro" width="100%"></a></td>
    <td width="50%"><b>Tema Claro Alabaster</b><br><a href="docs/screenshots/dashboard-light.png"><img src="docs/screenshots/dashboard-light.png" alt="Painel principal em tema claro" width="100%"></a></td>
  </tr>
</table>

---

### 04 · Atalhos globais, substituição do PrintScreen e regras de saída

Intercepte o **`PrintScreen`** em baixo nível (`WH_KEYBOARD_LL`) antes da Ferramenta de Captura do Windows, personalize todos os **9 atalhos globais**, ajuste atrasos de `0` a `30s`, configure cópia e salvamento automáticos com variáveis (`%OneDriveCommercial%`, `%USERPROFILE%`) e salve em **`PNG`**, **`WebP`**, **`JPEG`** ou **`BMP`**.

<table>
  <tr>
    <td width="50%"><b>Teclas de Atalho e PrintScreen</b><br><a href="docs/screenshots/settings-hotkeys.png"><img src="docs/screenshots/settings-hotkeys.png" alt="Configuração de atalhos globais" width="100%"></a></td>
    <td width="50%"><b>Modo Padrão, Temporizador e Formato</b><br><a href="docs/screenshots/settings-capture.png"><img src="docs/screenshots/settings-capture.png" alt="Configurações de captura e salvamento" width="100%"></a></td>
  </tr>
</table>

---

### 05 · Assistente de instalação e atualizações criptográficas SHA-256

Instale interativamente pelo assistente gráfico MSI (barra de progresso, *Iniciar com o Windows*, *Atalho na Área de Trabalho* e *Abrir e executar agora*) ou silenciosamente via `/qn`. O atualizador integrado confere **`SHA256SUMS.txt`**, trata o UAC do Windows sem loops e coordena a janela de manutenção com o Watchdog.

<table>
  <tr>
    <td width="50%"><b>Assistente de Instalação (Progresso e Finalizar)</b><br><a href="docs/screenshots/installer-wizard.png"><img src="docs/screenshots/installer-wizard.png" alt="Conclusão do assistente de instalação" width="100%"></a></td>
    <td width="50%"><b>Atualizações Automáticas pelo GitHub</b><br><a href="docs/screenshots/updates-intune.png"><img src="docs/screenshots/updates-intune.png" alt="Tela de atualizações automáticas" width="100%"></a></td>
  </tr>
</table>

---

### 06 · Editor Studio, Fixar na Tela e Molduras de Apresentação

Clique em **Studio** na barra flutuante — ou pressione **`Ctrl+V`** no painel — para finalizar capturas para documentação, blogs e apresentações:
- **6 Fundos Gradientes:** `Obsidian`, `Aurora`, `Oceanic`, `Emerald`, `Sunset` e `Slate` (além de `Nenhum`)
- **Margens e Sombras SkiaSharp:** pílulas de `0`, `24`, `44` ou `68 px`, sombra realista suave e opção de barra de janela estilo estúdio
- **Fixar na Tela (`Pin`):** flutua a captura sempre no topo sobre qualquer janela (use a roda do mouse para ajustar a transparência)
- **Marca d'água Corporativa:** suporte aos tokens `{user}`, `{machine}`, `{date}` e `{time}`

---

<a id="como-usar-e-atalhos"></a>
## Comece em três passos e atalhos essenciais

1. **Instale:** Clique em **Baixar MSI 1.2.1** acima e conclua o assistente (ou extraia o ZIP portátil).
2. **Capture:** Pressione **`PrintScreen`** em qualquer lugar — arraste para selecionar, segure **`Espaço`** para ajustar a posição ou pressione **`C`** para copiar o `#HEX`.
3. **Entregue:** Anote, desfoque ou extraia texto/QR e pressione **`Enter`** para copiar ou **`Ctrl+S`** para salvar (`PNG`, `WebP`, `JPEG`, `BMP`).

<details>
<summary><b>Ver tabela completa de atalhos (15 atalhos)</b></summary>

| Ação | Atalho Padrão | Contexto |
| --- | --- | --- |
| Captura principal (modo padrão) | `PrintScreen` | Global |
| Capturar área retangular | `Ctrl+Shift+S` | Global |
| Capturar área circular (PNG transparente) | `Ctrl+Shift+C` | Global |
| Capturar janela sob o cursor | `Alt+PrintScreen` | Global |
| Capturar um monitor | `Ctrl+Alt+PrintScreen` | Global |
| Capturar todas as telas | `Ctrl+PrintScreen` | Global |
| Capturar com atraso (timer) | `Ctrl+Shift+D` | Global |
| Conta-gotas de cor (`#HEX` / `RGB`) | `Ctrl+Shift+P` | Global |
| Abrir painel do Atlas ScreenShot | `Ctrl+Shift+A` | Global |
| Colar imagem da área de transferência no Editor Studio | `Ctrl+V` | Painel Principal |
| Mover a seleção durante o arraste | Segurar `Espaço` | HUD de Captura |
| Travar proporção 1:1 (quadrado / círculo) | Segurar `Shift` | HUD de Captura |
| Copiar cor `#HEX` sob o cursor | `C` | HUD de Captura |
| Selecionar nova área | `Ctrl+R` | Barra de Anotações |
| Copiar / Salvar / Desfazer / Refazer / Cancelar | `Enter` · `Ctrl+S` · `Ctrl+Z` · `Ctrl+Y` · `Esc` | Barra de Anotações |

</details>

---

<a id="instalacao-e-atualizacoes"></a>
<a id="implantacao-no-microsoft-intune"></a>
## 07 · Implantação corporativa — Microsoft Intune e 28 políticas ADMX

```mermaid
flowchart LR
  A["Política HKLM<br/>(Intune Dispositivo / GPO)"] --> B["Política HKCU<br/>(Intune Usuário / GPO)"]
  B --> C["Padrões MSI da Máquina<br/>(HKLM\Software\AtlasScreenShot\Defaults)"]
  C --> D["Configuração Local<br/>(%AppData%\AtlasScreenShot\settings.json)"]
  D --> E["Configuração Efetiva<br/>(Enforced ou SeedDefaults)"]
```

```powershell
# Instalação silenciosa via MSI (Intune LOB / Win32 / SCCM)
msiexec /i Atlas-ScreenShot-1.2.1-x64.msi /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=pt-BR THEME=Dark ACCENT=4F6BF6 CAPTUREMODE=Region DELAYSECONDS=0 ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall PREVENTEXIT=1 ENABLEWATCHDOG=1

# Atualização rápida interativa com barra de progresso
msiexec /i Atlas-ScreenShot-1.2.1-x64.msi /passive /norestart

# Atualização silenciosa SHA-256 e diagnóstico JSON (Intune Proactive Remediations)
AtlasScreenShot.exe --update --silent
AtlasScreenShot.exe --status
```

| Canal de Implantação | Arquivos e Uso |
| --- | --- |
| **Intune LOB (MSI)** | Suba `Atlas-ScreenShot-1.2.1-x64.msi` com propriedades silenciosas (`AUTOSTART`, `REPLACEPRINTSCREEN`, `PREVENTEXIT`, `ENABLEWATCHDOG`, `PROTECTDACL`) |
| **Intune Win32 (`.intunewin`)** | Scripts prontos em [`packaging/intune/`](packaging/intune/) (`Install-AtlasScreenShot.ps1`, `Uninstall-AtlasScreenShot.ps1`, `Detect-AtlasScreenShot.ps1`) |
| **Intune Import ADMX / GPO** | **28 políticas** em [`packaging/admx/`](packaging/admx/) (`en-US`, `pt-BR`, `es-ES`) cobrindo atalhos, tema, captura, marca d'água, OCR/Pin, updates e anti-encerramento |
| **Proactive Remediations** | `Detect-AtlasScreenShotHealth.ps1` + `Remediate-AtlasScreenShot.ps1` + tarefa opcional `Register-AtlasGuardianScheduledTask.ps1` |

<details>
<summary><b>Ver todas as 12 propriedades públicas do MSI</b></summary>

| Propriedade | Padrão | Valores Aceitos |
| --- | --- | --- |
| `AUTOSTART` | `1` | `1` (iniciar minimizado com o Windows) ou `0` |
| `REPLACEPRINTSCREEN` | `1` | `1` (substituir PrintScreen nativo) ou `0` |
| `DEFAULTLANG` | `Auto` | `Auto`, `en-US`, `pt-BR`, `es-ES` |
| `THEME` | `System` | `System`, `Dark`, `Light` |
| `ACCENT` | `4F6BF6` | Código HEX de 6 dígitos sem `#` (ex.: `4F6BF6`, `06B6D4`, `10B981`) |
| `CAPTUREMODE` | `Region` | `Region`, `Circular`, `Window`, `Monitor`, `FullScreen`, `Freeform` |
| `DELAYSECONDS` | `0` | `0` – `30` |
| `ENABLEAUTOUPDATE` | `1` | `1` (habilitado) ou `0` (somente política) |
| `AUTOUPDATEMODE` | `AutoInstall` | `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` |
| `PREVENTEXIT` | `0` | `1` (oculta *Sair* na bandeja e bloqueia `Alt+F4` / `--quit`) ou `0` |
| `ENABLEWATCHDOG` | `0` | `1` (guardião Watchdog de auto-recuperação) ou `0` |
| `PROTECTDACL` | `0` | `1` (remove `PROCESS_TERMINATE` para usuários padrão mantendo `SYSTEM`/Admins) ou `0` |

</details>

---

## Artefatos da release e documentação

| Artefato | Finalidade |
| --- | --- |
| **`Atlas-ScreenShot-1.2.1-x64.msi`** (~62 MB) | Instalador x64 autossuficiente completo (`.NET 8 + SkiaSharp + ZXing + ADMX/ADML`), compatível com WDAC/AppLocker |
| **`Atlas-ScreenShot-1.2.1-portable-x64.zip`** (~74 MB) | Executável único portátil self-contained com autoinstalador (`--install`) |
| **`Atlas-ScreenShot-1.2.1-admx-policies.zip`** | 28 modelos ADMX/ADML (`en-US`, `pt-BR`, `es-ES`) + scripts Intune e guias |
| **`SHA256SUMS.txt`** | Manifesto criptográfico SHA-256 + atestado de proveniência GitHub (`gh attestation verify`) |

**Central de Documentação:** [Wiki e Manual Oficial](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-PT) · [Guia Microsoft Intune](docs/INTUNE-DEPLOYMENT.md) · [Referência das 28 Políticas ADMX](docs/GROUP-POLICY-ADMX.md) · [Changelog](CHANGELOG.md) · [Segurança](SECURITY.md) · [Assinatura de Código](CODE_SIGNING_POLICY.md)

<details>
<summary><b>Compilação local (Windows x64)</b></summary>

```powershell
dotnet test tests/AtlasScreenShot.Tests -c Release
dotnet publish src/AtlasScreenShot/AtlasScreenShot.csproj -c Release -r win-x64 --self-contained true -p:PublishSingleFile=false -o publish/msi
dotnet tool install --global wix --version 5.0.2
wix extension add -g WixToolset.UI.wixext/5.0.2
$pub = (Resolve-Path publish/msi).Path
wix build packaging/msi/AtlasScreenShot.wxs -ext WixToolset.UI.wixext -culture pt-BR -arch x64 -pdbtype none -b "PublishDir=$pub" -d Version=1.2.1 -o dist/Atlas-ScreenShot-1.2.1-x64.msi
```

</details>

---

## Licença e Segurança

Distribuído sob a licença [MIT](LICENSE). Código-fonte aberto e auditável, OCR e QR 100% offline, zero telemetria, conferência criptográfica `SHA256SUMS.txt` e atestado de proveniência GitHub.
