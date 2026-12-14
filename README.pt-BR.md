![Atlas ScreenShot: capture, anote e compartilhe no Windows](docs/assets/atlas-screenshot-cover.svg)

<p align="center">
  <a href="README.md">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="README.es.md">🇪🇸 Español</a>
</p>

<p align="center">
  <b>Captura e anotação de tela gratuita e de código aberto para Windows 10 e 11.</b><br>
  Capture uma área, uma janela ou uma tela, anote, copie texto com OCR offline e compartilhe. Também instala, atualiza e é gerenciado em silêncio numa empresa, com Intune e 49 políticas ADMX.
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-x64.msi"><img src="docs/assets/download-msi-pt-BR.svg" alt="Baixar o Atlas ScreenShot 1.2.7, MSI para Windows x64" width="272"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-admx-policies.zip"><img src="docs/assets/download-admx-pt-BR.svg" alt="Baixar as políticas ADMX 1.2.7, 49 políticas para Intune e GPO" width="265"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki"><img src="docs/assets/open-wiki-pt-BR.svg" alt="Abrir a wiki do Atlas ScreenShot" width="258"></a>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/sesantanajr/Atlas-ScreenShot/build.yml?branch=main&style=flat-square&label=Windows%20CI" alt="CI do Windows"></a>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="https://img.shields.io/github/v/release/sesantanajr/Atlas-ScreenShot?style=flat-square&color=4F6BF6&label=Vers%C3%A3o" alt="Última versão"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/Licen%C3%A7a-MIT-10B981?style=flat-square" alt="Licença MIT"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0EA5E9?style=flat-square" alt="Windows 10 e 11, x64">
  <img src="https://img.shields.io/badge/.NET%208-autocontido-6366F1?style=flat-square" alt=".NET 8 autocontido">
  <img src="https://img.shields.io/badge/Intune-MSI%20%2B%2049%20ADMX-D99B26?style=flat-square" alt="Intune: MSI e 49 políticas ADMX">
</p>

<p align="center">
  <a href="#instalação">Instalação</a> ·
  <a href="#atualizações">Atualizações</a> ·
  <a href="#corporativo">Corporativo</a> ·
  <a href="#atalhos">Atalhos</a> ·
  <a href="#linha-de-comando">Linha de comando</a> ·
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki"><b>Wiki</b></a> ·
  <a href="CHANGELOG.md">Notas da versão</a>
</p>

<p align="center">
  <a href="docs/screenshots/dashboard-dark.png"><img src="docs/screenshots/dashboard-dark.png" alt="Janela principal do Atlas ScreenShot, tema escuro" width="82%"></a>
</p>

<details>
<summary><b>Mais imagens</b></summary>
<br>

<table>
  <tr>
    <td width="50%"><b>HUD de captura com lupa</b><br><a href="docs/screenshots/capture-hud.png"><img src="docs/screenshots/capture-hud.png" alt="HUD de captura com a barra de modos e a lupa" width="100%"></a></td>
    <td width="50%"><b>Barra de anotações</b><br><a href="docs/screenshots/capture-editor.png"><img src="docs/screenshots/capture-editor.png" alt="Barra de anotações sobre uma área capturada" width="100%"></a></td>
  </tr>
  <tr>
    <td width="50%"><b>Editor Studio</b><br><a href="docs/screenshots/studio-editor.png"><img src="docs/screenshots/studio-editor.png" alt="Editor Studio com fundo em degradê" width="100%"></a></td>
    <td width="50%"><b>Tema claro</b><br><a href="docs/screenshots/dashboard-light.png"><img src="docs/screenshots/dashboard-light.png" alt="Janela principal, tema claro" width="100%"></a></td>
  </tr>
  <tr>
    <td width="50%"><b>Atalhos</b><br><a href="docs/screenshots/settings-hotkeys.png"><img src="docs/screenshots/settings-hotkeys.png" alt="Aba Atalhos" width="100%"></a></td>
    <td width="50%"><b>Ajustes</b><br><a href="docs/screenshots/settings-capture.png"><img src="docs/screenshots/settings-capture.png" alt="Ajustes de Captura e Estilo" width="100%"></a></td>
  </tr>
  <tr>
    <td width="50%"><b>Atualizações, políticas e diagnóstico</b><br><a href="docs/screenshots/updates-intune.png"><img src="docs/screenshots/updates-intune.png" alt="Aba Sistema com atualizações automáticas e políticas ativas" width="100%"></a></td>
    <td width="50%"><b>Identidade da empresa</b><br><a href="docs/screenshots/corporate-branding.png"><img src="docs/screenshots/corporate-branding.png" alt="Nome da empresa, logotipo e link de suporte definidos por política" width="100%"></a></td>
  </tr>
</table>

<sub>As imagens foram feitas com a versão 1.2.6. O layout é o mesmo na 1.2.7.</sub>

</details>

## O que ele faz

- **Seis modos de captura:** retângulo, círculo, laço livre, janela, um monitor ou todos os monitores. Pressione `PrintScreen` e arraste. Configurações com vários monitores e DPIs diferentes funcionam no tamanho real dos pixels.
- **HUD de precisão:** lupa, 8 alças de redimensionamento, `Espaço` para mover a seleção, `Shift` para 1:1, `C` para copiar a cor `#HEX` sob o cursor e repetir a última área com uma tecla.
- **Anote na hora:** seta, retângulo, elipse, linha, caneta, marca-texto, texto, passos numerados, régua, destaque, desfoque e pixelização. Ferramentas de uma tecla.
- **Editor Studio:** fundos em degradê, margem, barra de janela, marca d'água e exportação para PNG, WebP, JPEG ou BMP.
- **OCR e QR offline:** copie o texto de qualquer captura ou direto da tela e leia QR Codes e códigos de barras. Nada sai do seu PC.
- **Também:** fixar uma captura sobre as outras janelas, conta-gotas de cor, captura com atraso, colar uma imagem da área de transferência para editar, arrastar capturas recentes para o chat ou o e-mail.
- **Privado por padrão:** sem telemetria, sem conta, sem nuvem. O único tráfego de rede é a verificação de atualizações no GitHub.
- **No seu idioma e do seu jeito:** português, inglês e espanhol, temas escuro e claro, cor de destaque, fica na bandeja do sistema.

## Instalação

Windows 10 (versão 1809) ou Windows 11, 64 bits. Escolha uma opção:

| Opção | Direitos de administrador | Atualizações | Baixar |
| --- | --- | --- | --- |
| **MSI** (recomendado) | Uma vez, para instalar | Silenciosas, em segundo plano, sem UAC | [`Atlas-ScreenShot-1.2.7-x64.msi`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-x64.msi) |
| **ZIP portátil** | Nenhum | O app troca os próprios arquivos, em silêncio | [`Atlas-ScreenShot-1.2.7-portable-x64.zip`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-portable-x64.zip) |
| **Políticas ADMX e scripts do Intune** | Para administradores | | [`Atlas-ScreenShot-1.2.7-admx-policies.zip`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-admx-policies.zip) |

**MSI:** abra o arquivo e siga o assistente (o assistente do MSI é sempre em português; o app segue o idioma escolhido). Ele instala em `C:\Program Files\Atlas ScreenShot`, inicia com o Windows e assume a tecla `PrintScreen`. Para atualizar, execute o MSI de novo.

**Instalação silenciosa** (scripts, Intune, outras ferramentas). Execute como administrador ou SYSTEM:

```text
msiexec /i Atlas-ScreenShot-1.2.7-x64.msi /qn /norestart /l*v "%TEMP%\atlas-install.log"
```

Coloque opções depois, por exemplo `THEME=Dark DEFAULTLANG=pt-BR COMPANYNAME="Contoso" PROTECTIONPROFILE=2`. Em seguida, o app inicia oculto na bandeja para os usuários conectados em cerca de um minuto. Desinstalação silenciosa: `msiexec /x Atlas-ScreenShot-1.2.7-x64.msi /qn /norestart`. Todas as opções: [Atualizações e instalação silenciosa](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Atualizacoes-e-Instalacao-Silenciosa#propriedades-públicas).

**Portátil:** extraia em qualquer pasta e execute `AtlasScreenShot.exe`. As configurações ficam em `%APPDATA%\AtlasScreenShot`. Para criar um atalho no menu Iniciar e uma entrada em Configurações › Aplicativos só para o usuário atual, execute `AtlasScreenShot.exe --install`.

**Confira o download.** Compare o hash do arquivo com a linha correspondente de [`SHA256SUMS.txt`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/SHA256SUMS.txt):

```powershell
Get-FileHash .\Atlas-ScreenShot-1.2.7-x64.msi -Algorithm SHA256
```

A procedência do build pode ser verificada com `gh attestation verify <arquivo> -R sesantanajr/Atlas-ScreenShot`.

## Atualizações

O Atlas consulta as versões no GitHub e instala só versões **estáveis**. Cada arquivo é conferido com o `SHA256SUMS.txt` antes de ser executado. Não há canal de atualização nem telemetria.

- **Instalações MSI atualizam em silêncio (novidade da 1.2.7).** Quando encontra uma versão nova e nenhuma janela do Atlas está aberta, o app inicia uma tarefa agendada que roda como SYSTEM (`AtlasScreenShot-Updater`). Sem UAC, sem janela do instalador, sem notificação. O instalador fecha o app, instala com `msiexec /qn` e o app volta para a bandeja em cerca de um minuto. As opções da sua instalação são mantidas.
- **Cópias portáteis** trocam os próprios arquivos no lugar, também em silêncio.
- **O primeiro salto para a 1.2.7** é feito pela versão antiga. Saindo da 1.2.6 ou anterior, você pode ver o UAC e a janela do instalador uma vez. Toda atualização depois da 1.2.7 é silenciosa.
- **Controle** no app (aba Sistema) ou por políticas: `EnableAutoUpdate`, `AutoUpdateMode` (`AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled`), `UpdateCheckIntervalHours` e `CustomUpdateUrl` para um espelho interno.

Detalhes e solução de problemas: [Atualizações e instalação silenciosa](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Atualizacoes-e-Instalacao-Silenciosa).

## Corporativo

- **MSI para Intune ou qualquer ferramenta de implantação.** Autocontido, sem runtime do .NET para instalar, com 25 opções de padrões (idioma, tema, perfil de proteção, identidade visual e mais). Scripts de instalação, desinstalação, detecção, verificação de saúde e remediação ficam em [`packaging/intune`](packaging/intune).
- **49 políticas ADMX** em português, inglês e espanhol, para o Intune (Importar ADMX) e a Política de Grupo. A política do dispositivo vence a do usuário, e as mudanças valem em até 5 segundos, sem reiniciar.
- **Modos de aplicação:** configurações travadas, padrões sugeridos ou um modo quiosque que esconde os ajustes.
- **Perfis de proteção:** impedem o usuário de sair do app e, se quiser, trazem o app de volta em menos de um segundo se alguém o encerrar (o Guardian) e bloqueiam o encerramento do processo por usuários padrão.
- **Prevenção de perda de dados:** modo só área de transferência (sem salvar em disco), marca d'água obrigatória e chaves para desligar OCR, leitura de QR e fixar na tela.
- **Identidade visual:** nome da empresa, logotipo, subtítulo e um link de suporte de TI.

Guias: [Corporativo: Intune e ADMX](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Implantacao-Corporativa-Intune-e-ADMX), [referência de Política de Grupo](docs/GROUP-POLICY-ADMX.md), [guia de implantação no Intune](docs/INTUNE-DEPLOYMENT.md), [notas de reforço corporativo](docs/ENTERPRISE-HARDENING.md). Esses três documentos estão em inglês.

## Atalhos

Todos os atalhos são globais e podem ser mudados na aba **Atalhos** (ou travados por política).

| Ação | Padrão |
| --- | --- |
| Capturar no modo padrão | `PrintScreen` (notebooks: também `Fn+Print`, `Shift+Print`) |
| Área retangular | `Ctrl+Shift+S` |
| Área circular | `Ctrl+Shift+C` |
| Laço livre | `Ctrl+Shift+L` |
| Repetir a última área | `Ctrl+Shift+R` |
| Janela | `Alt+PrintScreen` |
| Um monitor | `Ctrl+Alt+PrintScreen` |
| Todos os monitores | `Ctrl+PrintScreen` |
| Captura com atraso | `Ctrl+Shift+D` |
| OCR: copiar texto da tela | `Ctrl+Shift+O` |
| Conta-gotas de cor | `Ctrl+Shift+P` |
| Abrir o Atlas ScreenShot | `Ctrl+Shift+A` |

Se o `Fn+Print` abrir a Ferramenta de Captura do Windows, veja [Problemas e perguntas frequentes](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Solucao-de-Problemas-e-FAQ#fnprint-abre-a-ferramenta-de-captura-ou-não-faz-nada).

## Linha de comando

| Comando | O que faz |
| --- | --- |
| `AtlasScreenShot.exe --background` | Inicia oculto na bandeja |
| `AtlasScreenShot.exe --capture [Region\|Circular\|Window\|Monitor\|FullScreen\|Freeform]` | Inicia uma captura no app em execução |
| `AtlasScreenShot.exe --update [--silent]` | Procura e instala uma atualização |
| `AtlasScreenShot.exe --status` | Mostra um relatório de saúde em JSON |
| `AtlasScreenShot.exe --version` | Mostra a versão |
| `AtlasScreenShot.exe --quit` | Fecha o app em execução |
| `AtlasScreenShot.exe --install [--silent]` / `--uninstall` | Instalação e desinstalação por usuário da cópia portátil |

## Documentação

A [wiki](https://github.com/sesantanajr/Atlas-ScreenShot/wiki) é o manual do usuário, em português, inglês e espanhol.

| Página | O que tem |
| --- | --- |
| [Primeiros passos](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Instalacao-e-Primeiros-Passos) | Requisitos, tipos de instalação, primeiro uso, onde ficam os arquivos |
| [Modos de captura e HUD](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Modos-de-Captura-e-HUD) | Os seis modos, o HUD e dicas de precisão |
| [Anotações, Studio, OCR e QR](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Anotacoes-Editor-Studio-OCR-e-QR) | Ferramentas, editor, reconhecimento de texto e QR, fixar na tela |
| [Atalhos e configurações](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Atalhos-Configuracoes-e-Atualizacoes) | Todos os atalhos e ajustes |
| [Atualizações e instalação silenciosa](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Atualizacoes-e-Instalacao-Silenciosa) | Como as atualizações funcionam, opções do MSI, instalação e desinstalação silenciosas |
| [Corporativo: Intune e ADMX](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Implantacao-Corporativa-Intune-e-ADMX) | Implantação, políticas, perfis de proteção |
| [Problemas e perguntas frequentes](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Solucao-de-Problemas-e-FAQ) | Soluções para problemas comuns |

## Compilar a partir do código

Você precisa do Windows, do SDK do .NET 8 e, para o MSI, do WiX 5.

```powershell
dotnet test tests/AtlasScreenShot.Tests -c Release

dotnet publish src/AtlasScreenShot/AtlasScreenShot.csproj -c Release -r win-x64 --self-contained true -o publish/msi
dotnet publish src/AtlasGuardian/AtlasGuardian.csproj -c Release -r win-x64 --self-contained true -o publish/msi

dotnet tool install --global wix --version 5.0.2
wix extension add -g WixToolset.UI.wixext/5.0.2
New-Item -ItemType Directory -Force dist | Out-Null
wix build packaging/msi/AtlasScreenShot.wxs -ext WixToolset.UI.wixext -culture pt-BR -arch x64 -pdbtype none -b "PublishDir=$PWD\publish\msi" -d Version=1.2.7 -o dist\Atlas-ScreenShot-1.2.7-x64.msi
```

`python3 tools/validate_repo.py` confere se os três idiomas continuam em sincronia e se os arquivos ADMX, ADML e XAML são válidos. O fluxo de release em [`.github/workflows/build.yml`](.github/workflows/build.yml) gera o MSI, o ZIP portátil, o ZIP de políticas e o `SHA256SUMS.txt`.

## Contribuição, segurança e licença

- [Como contribuir](CONTRIBUTING.md). Todo texto da interface vai nos três arquivos de idioma.
- [Política de segurança](SECURITY.md): relate vulnerabilidades em particular.
- [Política de assinatura de código](CODE_SIGNING_POLICY.md).
- [Licença MIT](LICENSE), da [Jornada 365](https://jornada365.cloud).
