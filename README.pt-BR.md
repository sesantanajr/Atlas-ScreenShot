![Atlas ScreenShot — Suíte moderna de captura de tela, anotação Studio, OCR e QR Code para Windows](docs/assets/atlas-screenshot-cover.svg)

<p align="center">
  <a href="README.md">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="README.es.md">🇪🇸 Español</a>
</p>

<p align="center">
  <b>Velocidade minimalista. Acabamento de estúdio. Feito para Desktop Pessoal, Notebook e Empresas.</b><br>
  Suíte 100% autossuficiente (<code>.NET 8 + SkiaSharp + ZXing + WinRT OCR</code>) e open-source de captura de tela, anotação e personalização corporativa para Windows 10 e Windows 11.
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-x64.msi"><img src="docs/assets/download-msi-pt-BR.svg" alt="Baixar Atlas ScreenShot 1.2.3 — MSI Windows x64" width="272"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-admx-policies.zip"><img src="docs/assets/download-admx-pt-BR.svg" alt="Baixar Pacote ADMX/ADML 1.2.3 — 50 Políticas Microsoft Intune e GPO" width="265"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-PT"><img src="docs/assets/open-wiki-pt-BR.svg" alt="Abrir Wiki e Manual de Uso do Atlas ScreenShot" width="258"></a>
</p>

<p align="center">
  <a href="#explore-os-recursos">Explorar Recursos</a> ·
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-PT"><b>Wiki e Manual de Uso</b></a> ·
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-admx-policies.zip"><b>Baixar ADMX/ADML (ZIP)</b></a> ·
  <a href="#como-usar-e-atalhos">Atalhos</a> ·
  <a href="#implantacao-no-microsoft-intune">Microsoft Intune e 50 ADMX</a> ·
  <a href="CHANGELOG.md">Notas da Versão (v1.2.3)</a>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/sesantanajr/Atlas-ScreenShot/build.yml?branch=main&style=flat-square&label=Windows%20CI" alt="Windows CI"></a>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="https://img.shields.io/github/v/release/sesantanajr/Atlas-ScreenShot?style=flat-square&color=4F6BF6&label=Vers%C3%A3o" alt="Última versão"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/Licen%C3%A7a-MIT-10B981?style=flat-square" alt="Licença MIT"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0EA5E9?style=flat-square" alt="Windows 10 e 11">
  <img src="https://img.shields.io/badge/.NET%208-Autossuficiente-6366F1?style=flat-square" alt=".NET 8 Autossuficiente">
  <img src="https://img.shields.io/badge/Intune-MSI%20%2B%2050%20ADMX-D99B26?style=flat-square" alt="Microsoft Intune MSI + 50 ADMX">
</p>

<p align="center">
  <img src="docs/assets/metrics-pt-BR.svg" alt="Principais Indicadores do Atlas ScreenShot v1.2.3" width="100%">
</p>

---

## Projetado para agilidade no dia a dia, notebooks e governança corporativa

O **Atlas ScreenShot v1.2.3** apresenta um **Hub de Comando Minimalista (`960×620`)** para **uso pessoal e corporativo**, aliado a um **Motor Híbrido `Win32 RegisterHotKey` + Thread Dedicada `WH_KEYBOARD_LL`** ultraestável, **blindagem anti-encerramento real via `AtlasGuardian.exe` desacoplado (~150ms)** e **ícone permanente na bandeja (imune aos ícones ocultos)**. Pressione `PrintScreen` (ou `Fn+Print` / `Win+Shift+S` de firmware em notebooks modernos, inclusive sobre janelas de Administrador), ajuste o recorte pelas **8 alças interativas**, repita a **Última Área (`Ctrl+Shift+R`)**, extraia textos via OCR (`Ctrl+Shift+O`) ou governe toda a frota por **50 políticas ADMX/ADML com recarga ao vivo, Modo Kiosk e DLP**.

| PrintScreen Híbrido e Notebooks (`Fn+Print`) | Hub Minimalista e Atlas Studio | Blindagem `AtlasGuardian` e Governança (50 ADMX) |
| --- | --- | --- |
| **Dupla camada `Win32 RegisterHotKey` + Thread Dedicada `WH_KEYBOARD_LL`** funciona sobre janelas elevadas (UIPI), trata `WM_KEYUP` / `VK_PRINT` / `SysRq` e intercepta `Win+Shift+S` de firmware em notebooks (`Fn+Print`), além de permitir atalhos personalizados e teste ao vivo. | Hub minimalista `960×620` sem rolagem infinita, **Estúdio de Personalização** (marca, logo, link, som, lupa, ação da bandeja), **8 alças interativas pós-seleção**, **Repetir Última Área (`R`)**, **OCR Direto (`Ctrl+Shift+O`)**, **Arrastar e Soltar**, **6 Fundos Studio** e `WebP/PNG/JPEG/BMP`. | MSI `.NET 8 + SkiaSharp` autossuficiente (~64 MB), **50 políticas ADMX/ADML ao vivo** (`pt-BR`, `es-ES`, `en-US`), **`AtlasGuardian.exe` fora da árvore Job Object** (`CREATE_BREAKAWAY_FROM_JOB` + DACL + Tarefa OS), **Modo Kiosk (`EnforcedLockedUi`)**, **DLP (`DisableSaveToDisk`)** e **Ícone Sempre Visível** (`IsPromoted=1`). |

---

<a id="explore-os-recursos"></a>
## Explore a experiência

Todas as capturas abaixo são geradas automaticamente pelo executável Windows `v1.2.3` durante o CI. Clique em qualquer imagem para ampliar.

### 01 · Novo Hub Minimalista de Comando (Escuro e Claro)

Sem barras laterais pesadas ou janelas poluídas. Interface limpa e compacta (`960×620`) com navegação superior em pílulas, seletor de **Fluxo Pós-Captura** (*Anotar*, *Copiar Direto*, *Salvar*, *Studio*), **OCR Direto da Tela**, **Colar e Editar (`Ctrl+V`)**, `#HEX`, grade `3×2` de captura e **prateleira de Capturas Recentes com Arrastar e Soltar** direto para Teams, Slack, WhatsApp ou E-mail.

<table>
  <tr>
    <td width="50%"><b>Hub Minimalista — Tema Escuro Obsidian</b><br><a href="docs/screenshots/dashboard-dark.png"><img src="docs/screenshots/dashboard-dark.png" alt="Hub Minimalista em tema escuro" width="100%"></a></td>
    <td width="50%"><b>Hub Minimalista — Tema Claro Alabaster</b><br><a href="docs/screenshots/dashboard-light.png"><img src="docs/screenshots/dashboard-light.png" alt="Hub Minimalista em tema claro" width="100%"></a></td>
  </tr>
</table>

---

### 02 · HUD Mica-Glass, OCR Direto da Tela e Lupa Óptica Circular

Pressione **`PrintScreen`** para congelar um ou múltiplos monitores (mesmo com DPI misto) em resolução física 1:1. Alterne entre **Área**, **Círculo**, **Laço**, **Janela**, **Tela**, **Todas** ou **OCR Direto** no próprio HUD, segure **`Espaço`** para mover a seleção durante o arraste, segure **`Ctrl`** ao soltar para copiar em 1 passo ou pressione **`C`** para copiar a cor `#HEX` da **Lupa Óptica Circular (`132×132`)**.

<a href="docs/screenshots/capture-hud.png"><img src="docs/screenshots/capture-hud.png" alt="HUD Mica-Glass com botão OCR Direto e Lupa Óptica Circular 132x132" width="100%"></a>

---

### 03 · Barra Flutuante Compacta e Atlas Studio sem Bordas

Anote direto sobre a tela congelada (com atalhos de tecla única: `A` Seta, `R` Retângulo, `B` Blur, `S` Passos `1·2·3`, `M` Régua, `O` OCR) ou finalize no **Atlas Studio sem bordas** com zoom ao vivo, **6 fundos gradientes SkiaSharp**, barra de janela estilizada e **painel inline de OCR / QR Code** (zero janelas popup bloqueantes).

<table>
  <tr>
    <td width="50%"><b>Barra Flutuante Compacta (Ideal para Notebooks)</b><br><a href="docs/screenshots/capture-editor.png"><img src="docs/screenshots/capture-editor.png" alt="Barra Flutuante Studio com Desfoque SkiaSharp, Régua 426px, Esmaecer e Passos 3-4-5" width="100%"></a></td>
    <td width="50%"><b>Atlas Studio sem Bordas e Painel OCR Inline</b><br><a href="docs/screenshots/studio-editor.png"><img src="docs/screenshots/studio-editor.png" alt="Atlas Studio com fundo Aurora e painel inline de OCR" width="100%"></a></td>
  </tr>
</table>

---

### 04 · Motor Híbrido PrintScreen (Desktop, Notebook `Fn+Print` e UIPI) e Ajustes Limpos

Projetado para nunca falhar em desktops, notebooks compactos ou estações corporativas: **Win32 `RegisterHotKey` + Thread STA Dedicada `WH_KEYBOARD_LL` (`WM_KEYUP` / `VK_PRINT` / `SysRq` / `Win+Shift+S`)**, 3 perfis em 1 clique (**Desktop `PrintScreen`**, **Notebook Moderno `Fn + PrintScreen`** e **Compacto `Ctrl+Shift+S / F12`**), testador de teclas ao vivo, controle de qualidade `WebP/JPEG` (`50–100%`) e exportação nativa em `PNG`, `WebP`, `JPEG` ou `BMP`.

<table>
  <tr>
    <td width="50%"><b>Atalhos Híbridos e Perfis para Notebook</b><br><a href="docs/screenshots/settings-hotkeys.png"><img src="docs/screenshots/settings-hotkeys.png" alt="Atalhos Híbridos e Perfis para Desktop e Notebook" width="100%"></a></td>
    <td width="50%"><b>Preferências Horizontais, Fluxo e Estilo</b><br><a href="docs/screenshots/settings-capture.png"><img src="docs/screenshots/settings-capture.png" alt="Preferências horizontais de captura, fluxo pós-captura e estilo" width="100%"></a></td>
  </tr>
</table>

---

### 05 · Personalização Corporativa via ADMX/ADML, Governança e Assistente

Empresas podem personalizar, blindar e padronizar o Atlas ScreenShot via **50 políticas ADMX/ADML (`v1.2.3`) com recarga ao vivo a cada 5s** (sem reiniciar o PC): exiba o nome e logotipo da organização no cabeçalho, botão **Suporte TI / Helpdesk** em 1 clique, token `{company}` em arquivos e marcas d'água, resiliência anti-encerramento **`AtlasGuardian.exe`**, **Modo Quiosque (`EnforcedLockedUi`)**, **DLP Somente Clipboard (`DisableSaveToDisk`)** e ocultação do card de updates quando gerenciado pelo Intune.

<table>
  <tr>
    <td width="50%"><b>Personalização Corporativa e Políticas ADMX</b><br><a href="docs/screenshots/corporate-branding.png"><img src="docs/screenshots/corporate-branding.png" alt="Personalização Corporativa ADMX com badge da empresa, Suporte TI e tabela de políticas" width="100%"></a></td>
    <td width="50%"><b>Updates SHA-256, Persistência e Diagnóstico</b><br><a href="docs/screenshots/updates-intune.png"><img src="docs/screenshots/updates-intune.png" alt="Atualizações automáticas SHA-256, segurança e diagnóstico" width="100%"></a></td>
  </tr>
</table>

<details>
<summary><b>Ver Assistente de Instalação Interativo (v1.2.3)</b></summary>
<br>
<a href="docs/screenshots/installer-wizard.png"><img src="docs/screenshots/installer-wizard.png" alt="Conclusão do assistente de instalação" width="620"></a>
</details>

---

<a id="como-usar-e-atalhos"></a>
## Comece em três passos e atalhos essenciais

1. **Instale:** Clique em **Baixar MSI 1.2.3** acima e conclua o assistente (ou extraia o ZIP portátil).
2. **Capture ou Extraia Texto:** Pressione **`PrintScreen`** (`Fn+Print` em notebooks) para capturar ou **`Ctrl+Shift+O`** para arrastar sobre qualquer texto na tela e copiá-lo automaticamente via OCR offline.
3. **Entregue:** Anote (`A`, `R`, `B`, `S`), segure **`Ctrl`** ao soltar para cópia direta em 1 passo, pressione **`Enter`** para copiar, **`Ctrl+S`** para salvar ou arraste miniaturas direto para Teams, Slack ou E-mail.

<details>
<summary><b>Ver tabela completa de atalhos (20+ atalhos)</b></summary>

| Ação | Atalho Padrão | Contexto |
| --- | --- | --- |
| Captura principal (modo padrão) | `PrintScreen` (`Fn+Print` / `Shift+Print`) | Global (Win32 HotKey + Hook) |
| Extrair texto da tela (OCR Direto offline) | `Ctrl+Shift+O` | Global |
| Capturar área retangular / circular / laço livre / repetir última área | `Ctrl+Shift+S` · `Ctrl+Shift+C` · `Ctrl+Shift+L` · `Ctrl+Shift+R` | Global |
| Janela / Uma Tela / Todas as Telas | `Alt+PrintScreen` · `Ctrl+Alt+PrintScreen` · `Ctrl+PrintScreen` | Global |
| Atraso (timer) / Conta-gotas / Abrir Hub | `Ctrl+Shift+D` · `Ctrl+Shift+P` · `Ctrl+Shift+A` | Global |
| Colar imagem no Atlas Studio | `Ctrl+V` | Hub Minimalista |
| Mover seleção / Travar 1:1 / Copiar `#HEX` | Segurar `Espaço` · Segurar `Shift` · `C` | HUD de Captura |
| Copiar imediato / Forçar anotações ao soltar | Segurar `Ctrl` · Segurar `Alt` | HUD de Captura |
| Ferramentas de anotação (tecla única) | `V` Selecionar · `D` Esmaecer · `B` Blur · `X` Pixel · `A` Seta · `R` Retângulo · `E` Elipse · `L` Linha · `M` Régua · `P` Caneta · `H` Marca-texto · `T` Texto · `S` Passos · `O` OCR | Overlay e Studio |
| Copiar / Salvar / Nova área / Desfazer / Refazer / Fechar | `Enter` · `Ctrl+S` · `Ctrl+R` · `Ctrl+Z` · `Ctrl+Y` · `Esc` | Overlay e Studio |

</details>

---

<a id="instalacao-e-atualizacoes"></a>
<a id="implantacao-no-microsoft-intune"></a>
## 06 · Implantação corporativa — Microsoft Intune e 50 políticas ADMX

```mermaid
flowchart LR
  A["Política HKLM<br/>(Intune Dispositivo / GPO)"] --> B["Política HKCU<br/>(Intune Usuário / GPO)"]
  B --> C["Padrões MSI da Máquina<br/>(HKLM\Software\AtlasScreenShot\Defaults)"]
  C --> D["Configuração Local<br/>(%AppData%\AtlasScreenShot\settings.json)"]
  D --> E["Configuração Efetiva ao Vivo<br/>(Recarrega a cada 5s · Zero reinício)"]
```

```powershell
# Instalação silenciosa via MSI com Blindagem AtlasGuardian e Personalização Corporativa (Intune LOB / Win32 / SCCM)
msiexec /i Atlas-ScreenShot-1.2.3-x64.msi /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 FORCEPRINTSCREEN=1 INTERCEPTWINSHIFTS=1 ALWAYSSHOWTRAY=1 PROTECTIONPROFILE=2 DEFAULTLANG=pt-BR THEME=Dark ACCENT=4F6BF6 WORKFLOW=Annotate COMPANYNAME="Contoso Enterprise" SUPPORTLABEL="Suporte TI" SUPPORTURL="https://suporte.contoso.com" ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall PREVENTEXIT=1 ENABLEWATCHDOG=1 PROTECTDACL=1

# Atualização rápida interativa com barra de progresso
msiexec /i Atlas-ScreenShot-1.2.3-x64.msi /passive /norestart

# Atualização silenciosa SHA-256 e diagnóstico JSON (Intune Proactive Remediations)
AtlasScreenShot.exe --update --silent
AtlasScreenShot.exe --status
```

| Canal de Implantação | Arquivos e Uso |
| --- | --- |
| **Intune LOB (MSI)** | Suba [`Atlas-ScreenShot-1.2.3-x64.msi`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-x64.msi) com propriedades silenciosas (`AUTOSTART`, `REPLACEPRINTSCREEN`, `FORCEPRINTSCREEN`, `INTERCEPTWINSHIFTS`, `ALWAYSSHOWTRAY`, `PROTECTIONPROFILE`, `DISABLESAVETODISK`, `COMPANYNAME`, `SUPPORTURL`, `WORKFLOW`, `PREVENTEXIT`, `ENABLEWATCHDOG`, `PROTECTDACL`) |
| **Intune Win32 (`.intunewin`)** | Scripts prontos em [`packaging/intune/`](packaging/intune/) (`Install-AtlasScreenShot.ps1` com inicialização imediata na sessão ativa, `Uninstall-AtlasScreenShot.ps1`, `Detect-AtlasScreenShot.ps1`) |
| **Intune Import ADMX / GPO** | **[Baixe `Atlas-ScreenShot-1.2.3-admx-policies.zip`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-admx-policies.zip)** (ou acesse [`packaging/admx/`](packaging/admx/)) — **50 políticas com recarga ao vivo** (`en-US`, `pt-BR`, `es-ES`) cobrindo `Pol_ProtectionProfile`, Modo Kiosk (`EnforcedLockedUi`), DLP (`DisableSaveToDisk`), presets de PrintScreen/notebooks, estilo de anotação/blur e updates HTTPS |
| **Proactive Remediations** | `Detect-AtlasScreenShotHealth.ps1` + `Remediate-AtlasScreenShot.ps1` + tarefa automática `AtlasGuardian.exe` (`Register-AtlasGuardianScheduledTask.ps1`) |

---

## Artefatos da release e documentação

| Artefato (Download Direto) | Finalidade |
| --- | --- |
| **[`Atlas-ScreenShot-1.2.3-x64.msi`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-x64.msi)** (~64 MB) | Instalador x64 autossuficiente completo (`.NET 8 + AtlasGuardian.exe + SkiaSharp + ZXing + 50 ADMX/ADML`), compatível com WDAC/AppLocker |
| **[`Atlas-ScreenShot-1.2.3-admx-policies.zip`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-admx-policies.zip)** | Pacote com as **50 políticas ADMX/ADML (`v1.2.3`)** (`en-US`, `pt-BR`, `es-ES`) + scripts Intune e guias de implantação |
| **[`Atlas-ScreenShot-1.2.3-portable-x64.zip`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-portable-x64.zip)** (~76 MB) | Pacote portátil self-contained (`AtlasScreenShot.exe` + `AtlasGuardian.exe`) com autoinstalador (`--install`) |
| **[`SHA256SUMS.txt`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/SHA256SUMS.txt)** | Manifesto criptográfico SHA-256 + atestado de proveniência GitHub (`gh attestation verify`) |

**Central de Documentação:** [Wiki e Manual Oficial](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-PT) · [Baixar Pacote ADMX (ZIP)](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-admx-policies.zip) · [Guia Microsoft Intune](docs/INTUNE-DEPLOYMENT.md) · [Referência das 50 Políticas ADMX](docs/GROUP-POLICY-ADMX.md) · [Changelog](CHANGELOG.md) · [Segurança](SECURITY.md) · [Assinatura de Código](CODE_SIGNING_POLICY.md)

---

## Licença e Segurança

Distribuído sob a licença [MIT](LICENSE). Código-fonte aberto e auditable, OCR e QR 100% offline, zero telemetria, conferência criptográfica `SHA256SUMS.txt` e atestado de proveniência GitHub.
