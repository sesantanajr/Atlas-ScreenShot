<p align="center">
  <a href="Enterprise-Intune-and-ADMX-Policies">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Despliegue-Corporativo-Intune-y-ADMX">🇪🇸 Español</a>
</p>

> [Início da wiki](Inicio-PT) › **Corporativo: Intune e políticas ADMX**

# Corporativo: Intune e políticas ADMX

Implante o Atlas ScreenShot em muitos PCs, configure-o e bloqueie o que for preciso. Tudo aqui funciona com Intune, Política de Grupo (GPO) ou qualquer ferramenta capaz de instalar um MSI e gravar valores no registro.

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-x64.msi">
    <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-msi-pt-BR.svg" alt="Baixar o MSI 1.2.7" height="54">
  </a>
  &nbsp;&nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-admx-policies.zip">
    <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-admx-pt-BR.svg" alt="Baixar o ADMX 1.2.7 (ZIP com 49 políticas)" height="54">
  </a>
</p>

![Marca corporativa e políticas ativas](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/corporate-branding.png)

## O que você recebe

| Item | O que é |
| --- | --- |
| MSI | Instalação por máquina em `C:\Program Files\Atlas ScreenShot`. Autossuficiente: não há runtime .NET para implantar. Funciona com a instalação silenciosa e com as opções de [Atualizações e instalação silenciosa](Atualizacoes-e-Instalacao-Silenciosa#instalação-silenciosa) |
| Modelos ADMX | 49 políticas em 7 categorias, em inglês, português e espanhol. Revisão 1.26 |
| Tarefa de atualização | Atualizações silenciosas, sem UAC, como SYSTEM, para instalações MSI. Veja [Atualizações e instalação silenciosa](Atualizacoes-e-Instalacao-Silenciosa) |
| Guardian | O `AtlasGuardian.exe`, um pequeno programa auxiliar que reabre o app se alguém o encerrar à força, mais uma tarefa agendada que inicia o app quando o usuário entra no Windows |
| Scripts do Intune | Scripts de instalação, desinstalação, detecção, verificação de saúde, remediação e tarefa do Guardian em [`packaging/intune`](https://github.com/sesantanajr/Atlas-ScreenShot/tree/main/packaging/intune) |

A página da versão também tem o `SHA256SUMS.txt` e uma atestação de compilação. Veja [Primeiros passos](Instalacao-e-Primeiros-Passos#conferir-o-download-opcional).

## Como as configurações são resolvidas

O Atlas lê as configurações de vários lugares. Quando dois discordam, vence o de cima:

| Ordem | Origem | Onde | Observações |
| --- | --- | --- | --- |
| 1 | Política do dispositivo | `HKLM\Software\Policies\AtlasScreenShot` | Vence todas as outras |
| 2 | Política do usuário | `HKCU\Software\Policies\AtlasScreenShot` | Usada só para o que a política do dispositivo não define |
| 3 | As configurações do próprio usuário | `%APPDATA%\AtlasScreenShot\settings.json` | O que os usuários mudam no app |
| 4 | Padrões do MSI | `HKLM\Software\AtlasScreenShot\Defaults` | O ponto de partida de um usuário que ainda não tem `settings.json`. Gravados pelas propriedades do MSI |
| 5 | Padrões internos | No app | Usados quando nada acima define um valor |

As políticas são lidas a cada 5 segundos enquanto o app roda. Uma mudança vinda do Intune ou do `gpupdate /force` vale sem reiniciar.

Duas coisas para saber:

- Os padrões do MSI **não** são uma política. Eles são copiados para as primeiras configurações de um usuário novo. Depois disso, as escolhas do próprio usuário vencem. Para impor um valor, use uma política.
- O atalho de captura principal são dois valores de política (a predefinição e o texto personalizado). Um valor do dispositivo para qualquer um dos dois substitui os dois valores do usuário.

### Modo de aplicação

Defina `PolicyEnforcementMode` (no topo da árvore ADMX) para decidir o que uma política significa para o usuário:

| Valor | Nome | O que acontece |
| --- | --- | --- |
| `0` | Obrigatório (padrão) | Toda política configurada fica bloqueada. A configuração mostra o aviso "Gerenciado pela sua organização" e não pode ser mudada |
| `1` | Padrão inicial | As políticas são só valores iniciais. Os usuários podem mudá-los depois |
| `2` | Obrigatório, interface bloqueada (quiosque) | Igual ao `0`, e a barra de navegação fica oculta: os usuários só veem a página inicial. O menu da bandeja perde Configurações e Verificar Atualizações. Só vale enquanto ao menos uma política estiver ativa |

Mesmo no modo inicial, estas sempre são impostas, porque protegem o próprio app: o atalho principal (e a predefinição dele), Substituir PrintScreen, compatibilidade estendida do PrintScreen, Forçar PrintScreen, Interceptar Win+Shift+S, Bloquear atalhos, os 11 atalhos secundários, o perfil de proteção, Impedir saída, o watchdog e a DACL do processo.

## Opções de implantação no Intune

### Opção 1: MSI de linha de negócio

A forma mais rápida.

1. Baixe o `Atlas-ScreenShot-1.2.7-x64.msi` na [página da versão](https://github.com/sesantanajr/Atlas-ScreenShot/releases/tag/v1.2.7).
2. No centro de administração do Intune: **Apps › Windows › Adicionar › Aplicativo de linha de negócio**. Envie o MSI.
3. Defina os **argumentos de linha de comando**. Exemplo:
   ```text
   /qn /norestart PROTECTIONPROFILE=2 FORCEPRINTSCREEN=1 INTERCEPTWINSHIFTS=1 DEFAULTLANG=pt-BR THEME=Dark COMPANYNAME="Contoso" SUPPORTLABEL="Suporte TI" SUPPORTURL="https://suporte.contoso.com"
   ```
4. Atribua aos dispositivos como **Obrigatório**.

As propriedades estão listadas em [Atualizações e instalação silenciosa](Atualizacoes-e-Instalacao-Silenciosa#propriedades-públicas). As atualizações do Intune rodam a mesma linha de comando. Deixe só as opções que você realmente quer impor, porque tudo que está na linha de comando vence as opções lembradas da primeira instalação.

### Opção 2: app Win32 com o script wrapper

Use quando quiser Autopilot, dependências ou regras de detecção. Coloque o MSI, o `Install-AtlasScreenShot.ps1` e o `Uninstall-AtlasScreenShot.ps1` em uma pasta e empacote com o `IntuneWinAppUtil.exe`.

| Campo | Valor |
| --- | --- |
| Comando de instalação | `powershell.exe -ExecutionPolicy Bypass -File Install-AtlasScreenShot.ps1 -Language pt-BR -Theme Dark -CompanyName "Contoso"` |
| Comando de desinstalação | `powershell.exe -ExecutionPolicy Bypass -File Uninstall-AtlasScreenShot.ps1` |
| Comportamento da instalação | Sistema |
| Regra de detecção | `Detect-AtlasScreenShot.ps1`, ou o código de produto do MSI, ou o arquivo `C:\Program Files\Atlas ScreenShot\AtlasScreenShot.exe` |

O que os scripts fazem:

| Script | Finalidade |
| --- | --- |
| `Install-AtlasScreenShot.ps1` | Executa `msiexec /i /qn /norestart` com 17 propriedades (parâmetros como `-Language`, `-Theme`, `-Accent`, `-ProtectionProfile`, `-CompanyName`). Depois inicia a tarefa do Guardian para o app aparecer sem reiniciar. Log: `%ProgramData%\Microsoft\IntuneManagementExtension\Logs\AtlasScreenShot-Install.log` |
| `Uninstall-AtlasScreenShot.ps1` | Ativa o modo de manutenção para o Guardian não reabrir o app, remove as tarefas do Guardian, fecha o app, encontra o código do produto nas chaves de desinstalação do registro e executa `msiexec /x /qn /norestart`. Depois apaga o `HKLM\Software\AtlasScreenShot` |
| `Detect-AtlasScreenShot.ps1` | Regra de detecção. Confere se o app está instalado e se está ao menos na versão `-MinVersion` (1.2.7 por padrão. O Intune executa scripts de detecção sem parâmetros: para aceitar instalações mais antigas, mude o padrão no próprio script) |

> [!NOTE]
> O wrapper passa os próprios padrões a cada execução, então ele sobrepõe as opções lembradas pelo MSI. Use-o na primeira instalação, ou dê a ele os mesmos parâmetros sempre. Nas atualizações, o atualizador silencioso (abaixo) ou um simples `msiexec /i` mantém as opções gravadas.

### Remediações do Intune

Use uma remediação para acompanhar a saúde da frota, para atualizar PCs que raramente acessam o GitHub ou para forçar uma atualização agora.

1. **Dispositivos › Scripts e remediações › Remediações › Criar**.
2. Script de detecção: `Detect-AtlasScreenShotHealth.ps1`. Ele executa `AtlasScreenShot.exe --status`, lê o JSON e confere a versão (`-MinVersion`, padrão 1.2.7).
3. Script de remediação: `Remediate-AtlasScreenShot.ps1`. Ele executa `AtlasScreenShot.exe --update --silent`, compara a versão antes e depois e inicia a tarefa do Guardian.
4. Execute-os com o **PowerShell de 64 bits**, no contexto **Sistema**.

As atualizações por remediação ficam registradas em `C:\Windows\System32\config\systemprofile\AppData\Local\AtlasScreenShot\Logs`, e o resultado está em `HKLM\Software\AtlasScreenShot\Updater`.

### Script de plataforma para a tarefa do Guardian

O MSI já registra a `\AtlasScreenShot\AtlasScreenShot-Guardian`. Use o `Register-AtlasGuardianScheduledTask.ps1` (**Dispositivos › Scripts e remediações › Scripts de plataforma**, 64 bits, Sistema) só para repará-la ou para configurá-la em uma implantação portátil. Ele também define a reinicialização em caso de falha (`RestartCount` 999, a cada minuto). Execute com `-Unregister` para remover a tarefa.

## Importar os modelos ADMX

Baixe o `Atlas-ScreenShot-1.2.7-admx-policies.zip`. Ele contém a pasta `admx` (o `AtlasScreenShot.admx` e o `AtlasScreenShot.adml` dos três idiomas), os scripts do Intune e os dois guias. O MSI também copia os modelos para `C:\Program Files\Atlas ScreenShot\Policies`.

| Ferramenta | Passos |
| --- | --- |
| Intune | **Dispositivos › Gerenciar dispositivos › Configuração › Importar ADMX › Importar**. Envie o `AtlasScreenShot.admx` e o `en-US\AtlasScreenShot.adml`. Depois crie um perfil: **Windows 10 e posteriores › Modelos › Modelos administrativos importados** e abra **Atlas ScreenShot (Jornada 365)** |
| Política de Grupo (domínio) | Copie o `AtlasScreenShot.admx` para `\\<domínio>\SYSVOL\<domínio>\Policies\PolicyDefinitions` e os arquivos `.adml` para as pastas de idioma correspondentes (`en-US`, `pt-BR`, `es-ES`) |
| Política de Grupo (um PC) | Copie para `C:\Windows\PolicyDefinitions` e as pastas de idioma dele |

As políticas existem para o computador e para o usuário, e ficam em `Software\Policies\AtlasScreenShot`. Uma política booleana grava `1` quando habilitada e `0` quando desabilitada. Não configurada remove o valor, e a escolha do usuário volta a valer.

> [!IMPORTANT]
> O atualizador silencioso roda como SYSTEM e lê apenas o lado do **dispositivo** (HKLM). Defina as políticas de atualização (`EnableAutoUpdate`, `AutoUpdateMode`, `UpdateCheckIntervalHours`, `CustomUpdateUrl`) como políticas de computador.

## Catálogo de políticas

A referência completa do registro, com cada nome de valor e tipo, está no [guia de Política de Grupo](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/docs/GROUP-POLICY-ADMX.md). Esta é a visão geral. Os nomes em `código` são nomes de valores do registro.

### Captura e Atalhos

| Política | Valores e observações |
| --- | --- |
| Substituir a tecla PrintScreen padrão do Windows | `ReplacePrintScreen` |
| Tecla de atalho principal de captura | `PrimaryPrintHotkeyPreset`: `PrintScreen`, `Fn+PrintScreen`, `Ctrl+Shift+S`, `Ctrl+Shift+P`, `F12`, `F10`, `Alt+PrintScreen`, `Ctrl+PrintScreen`, `Shift+PrintScreen` ou `Custom`. Para `Custom`, o `PrimaryPrintHotkey` guarda o texto, por exemplo `Ctrl+Alt+K` |
| Teclas de atalho secundárias por modo de captura | `RegionHotkey`, `CircularHotkey`, `FreeformHotkey`, `RepeatLastRegionHotkey`, `WindowHotkey`, `MonitorHotkey`, `FullScreenHotkey`, `DelayedCaptureHotkey`, `QuickOcrHotkey`, `ColorPickerHotkey`, `OpenAppHotkey` |
| Modo de captura padrão | `DefaultCaptureMode`: `Region`, `Circular`, `Window`, `Monitor`, `FullScreen`, `Freeform` |
| Atraso padrão da captura | `DefaultDelaySeconds`: 0 a 30 |
| Fluxo pós-captura padrão | `PostCaptureWorkflow`: `Annotate`, `QuickCopy`, `QuickSaveAndCopy`, `OpenStudio` |
| Compatibilidade estendida do PrintScreen em notebooks | `AllowPrintScreenFallbacks` (`Fn+Print`, `Shift+Print`) |
| Forçar PrintScreen | `ForcePrintScreenKey` |
| Interceptar Win+Shift+S | `InterceptWinShiftS`, para notebooks cujo `Fn+Print` envia `Win+Shift+S` |
| Bloquear todos os atalhos | `LockHotkeys`. Os usuários não podem editar nenhum atalho |

### Aparência e Idioma

| Política | Valores e observações |
| --- | --- |
| Tema | `AppThemeMode`: `System`, `Dark`, `Light` |
| Cor de destaque | `ThemeAccentPreset`: uma de dez cores (`#3B82F6`, `#06B6D4`, `#D99B26`, `#10B981`, `#8B5CF6`, `#EF4444`, `#F43F5E`, `#6366F1`, `#F97316`, `#64748B`). O `ThemeAccentColor` aceita qualquer `#RRGGBB` |
| Idioma da interface | `AppLanguage`: `Auto`, `pt-BR`, `es-ES`, `en-US` |
| Fundo Studio padrão | `DefaultStudioBackdrop`: `None`, `Obsidian`, `Aurora`, `Oceanic`, `Emerald`, `Sunset`, `Slate` |
| Lupa, linhas guia de alinhamento, som de captura | `ShowMagnifierLoupe`, `ShowCrosshairGuides`, `PlayCaptureSound` |

### Inicialização e Salvamento

| Política | Valores e observações |
| --- | --- |
| Iniciar com o Windows | `StartWithWindows` |
| Copiar as capturas para a área de transferência | `AutoCopyToClipboard` |
| Salvar as capturas em disco | `AutoSaveCaptures` |
| Pasta de salvamento | `DefaultSaveFolder`. Variáveis de ambiente como `%OneDriveCommercial%` funcionam |
| Formato de imagem | `DefaultImageFormat`: `PNG`, `WEBP`, `JPEG`, `BMP` |
| Padrão do nome do arquivo | `DefaultFileNamePattern`. Tokens `{company}`, `{user}`, `{machine}`, `{date}`, `{time}`, `{seq}` |
| Qualidade de WebP e JPEG | `JpegQuality`: 50 a 100 (padrão 94) |

### Anotações e Governança

| Política | Valores e observações |
| --- | --- |
| Desabilitar o OCR | `DisableOcr`. Remove os botões, o atalho e a entrada na bandeja do OCR |
| Desabilitar o leitor de QR Code e códigos de barras | `DisableQrScanner` |
| Desabilitar a fixação na tela | `DisablePinToScreen` |
| Desabilitar o salvamento em disco (DLP) | `DisableSaveToDisk`. Veja [Prevenção de perda de dados](#prevenção-de-perda-de-dados-dlp-e-marca-dágua) |
| Impor marca d'água | `EnforceWatermark`, com `WatermarkTemplate` (padrão `{user} · {machine} · {date} {time}`) |
| Tamanho do histórico de capturas | `MaxHistoryItems`: 0 a 100 (padrão 24) |
| Primeiro número dos passos | `DefaultStepStartNumber`: 1 a 999 |
| Estilo de anotação | `DefaultStrokeColor` (`#RRGGBB`), `DefaultStrokeThickness` (1 a 12), `BeautyFrameByDefault` |
| Padrões de ocultação | `BlurStrength` (4 a 28), `DimOpacityPercent` (20 a 85) |

### Atualizações Automáticas (GitHub)

| Política | Valores e observações |
| --- | --- |
| Habilitar atualização automática | `EnableAutoUpdate`. Desligada, também força o modo `Disabled` |
| Comportamento da atualização | `AutoUpdateMode`: `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` |
| Intervalo de verificação | `UpdateCheckIntervalHours`: 1 a 720 (padrão 24) |
| Fonte da atualização | `CustomUpdateUrl`: `owner/repo` ou uma URL HTTPS. Veja [Atualizações e instalação silenciosa](Atualizacoes-e-Instalacao-Silenciosa#configurações-de-atualização) |

### Segurança e Persistência (Anti-Encerramento)

| Política | Valores e observações |
| --- | --- |
| Perfil de proteção | `ProtectionProfile`: 0, 1 ou 2. Veja [Perfis de proteção](#perfis-de-proteção) |
| Impedir que os usuários saiam do app | `PreventUserExit` |
| Watchdog Guardian | `EnableWatchdogGuardian` |
| DACL do processo | `ProtectProcessDacl` |
| Ícone da bandeja sempre visível | `AlwaysShowTrayIcon`. Mantém o ícone fora da área de ícones ocultos |

### Personalização Corporativa e Marca

| Política | Valores e observações |
| --- | --- |
| Marca da empresa | `CompanyName`, `CustomAppSubtitle`, `CustomLogoPath`. Veja [Identidade visual](#identidade-visual) |
| Link de suporte de TI | `CustomSupportLabel`, `CustomSupportUrl` (`https:`, `http:` ou `mailto:`) |
| Ação do clique simples na bandeja | `TrayClickAction`: `StartCapture`, `OpenHub`, `QuickOcr`, `RepeatLastRegion` |
| Ocultar as configurações de atualização | `HideUpdateSettings`. A aba Sistema mostra "Atualizações gerenciadas pela sua organização" |
| Ocultar a aba Sobre | `HideAboutSection` |

## Perfis de proteção

Uma única configuração, `ProtectionProfile`, ativa um conjunto de proteções. Os perfis mais altos incluem os mais baixos.

| Perfil | Nome na política | O que faz |
| --- | --- | --- |
| `0` | Padrão (Standard) | Nada extra. Os usuários podem sair do app |
| `1` | Bandeja Gerenciada (Managed Tray) | Os usuários não podem sair: o menu da bandeja mostra "Protegido por política corporativa" no lugar de Sair, e fechar a janela a envia para a bandeja. O app inicia com o Windows e o ícone da bandeja fica visível. `AtlasScreenShot.exe --quit` e `--uninstall` são recusados, a menos que executados elevados |
| `2` | Resiliência Máxima (Maximum Resilience) | Perfil 1, mais o **watchdog** (o `AtlasGuardian.exe` reabre o app em menos de um segundo se ele for encerrado à força) e a **DACL do processo** (usuários padrão perdem o direito de encerrar ou suspender o processo) |

Detalhes:

- **Guardian.** Ele roda separado do app (fora do job object dele), então encerrar a árvore de processos do app não encerra o Guardian. Se o app continua morrendo, o Guardian desacelera em vez de entrar em loop: no máximo 8 reaberturas em 5 minutos, depois uma pausa crescente de até 5 minutos. Os eventos vão para `%LOCALAPPDATA%\AtlasScreenShot\Logs\resilience.log`.
- **DACL.** Só os usuários padrão são restringidos. SYSTEM e administradores mantêm acesso total, então ferramentas como o agente do Intune e os administradores ainda conseguem encerrar o processo.
- **Paradas autorizadas.** Desligar o Windows, encerrar a sessão e a instalação do MSI não são tratados como ataques. O Guardian faz uma pausa enquanto uma instalação roda.
- **Configurações individuais.** `PreventUserExit`, `EnableWatchdogGuardian` e `ProtectProcessDacl` podem ser definidas uma a uma, e uma política individual vence o perfil. Definir `PreventUserExit` como habilitada, sem perfil ou com o perfil 2, também ativa o watchdog e a DACL. Escolha o perfil 1 para manter a proteção sem o Guardian.
- **As propriedades do MSI** `PROTECTIONPROFILE`, `PREVENTEXIT`, `ENABLEWATCHDOG` e `PROTECTDACL` só definem os valores iniciais, e um perfil pode elevá-los, mas nunca reduzi-los. Use as políticas para impor.
- **Tarefa agendada.** O MSI sempre registra a `\AtlasScreenShot\AtlasScreenShot-Guardian` (executa `AtlasGuardian.exe --ensure-running` ao entrar no Windows e a cada minuto, para o grupo Usuários). Com o watchdog desligado, o Guardian sai na hora. A tarefa também reabre o app depois de uma instalação.
- **PCs compartilhados.** Cada usuário conectado tem a própria cópia do app e o próprio Guardian. Eles agem só na própria sessão.

## Prevenção de perda de dados (DLP) e marca d'água

O `DisableSaveToDisk` transforma o Atlas em uma ferramenta somente de área de transferência:

- O botão Salvar desaparece (barra de captura, editor, menu de fixação), e **Abrir pasta** fica oculto.
- A bandeja de arrastar fica bloqueada e **Salvar cada captura** é forçado para desativado.
- Um fluxo que salva (`QuickSaveAndCopy`) passa a só copiar.

O `EnforceWatermark` carimba cada captura com o `WatermarkTemplate` (`{user}`, `{machine}`, `{date}`, `{time}`, `{company}`). Combine com `DisableOcr`, `DisableQrScanner` e `DisablePinToScreen` para fechar as outras formas de um print sair do app.

## Identidade visual

| Valor | Regra |
| --- | --- |
| `CompanyName` | Aparece no cabeçalho e na bandeja, e é usado pelo token `{company}` do nome de arquivo e da marca d'água |
| `CustomAppSubtitle` | Substitui a linha abaixo do nome do app |
| `CustomLogoPath` | PNG, ICO ou JPG em um disco local. As variáveis de ambiente são expandidas. Caminhos UNC e endereços `http:` e `file:` são ignorados. O arquivo precisa existir, ter menos de 5 MB e não estar vazio |
| `CustomSupportLabel`, `CustomSupportUrl` | Um botão de link no cabeçalho e na bandeja. O endereço deve começar com `https:`, `http:` ou `mailto:` |

Coloque o logotipo em uma pasta que os usuários padrão só possam ler, por exemplo `C:\ProgramData\Contoso\logo.png` com direitos somente de leitura, ou `C:\Program Files\Contoso\`. As propriedades do MSI `COMPANYNAME`, `SUPPORTLABEL` e `SUPPORTURL` definem o nome da empresa e o link de suporte como padrões. O MSI não tem propriedade para o logotipo e o subtítulo: use a política, ou grave você mesmo `CustomLogoPath` e `CustomAppSubtitle` em `HKLM\Software\AtlasScreenShot\Defaults`. Os usuários também podem definir logotipo e subtítulo em **Ajustes › Identidade, Bandeja e HUD**, a menos que uma política os bloqueie.

## Linha de comando para automação

| Comando | O que faz |
| --- | --- |
| `AtlasScreenShot.exe --version` | Imprime a versão |
| `AtlasScreenShot.exe --status` | Relatório de saúde em JSON: versão, tipo de instalação, modo de atualização, perfil de proteção, número de políticas ativas, estado do motor de atalhos |
| `AtlasScreenShot.exe --background` | Inicia oculto na bandeja |
| `AtlasScreenShot.exe --capture [Region\|Circular\|Window\|Monitor\|FullScreen\|Freeform]` | Inicia uma captura no app em execução (modo padrão se você omitir) |
| `AtlasScreenShot.exe --update [--silent]` | Verifica e instala uma atualização. Veja [Atualizações e instalação silenciosa](Atualizacoes-e-Instalacao-Silenciosa#verificar-ou-atualizar-manualmente) |
| `AtlasScreenShot.exe --quit` | Fecha o app em execução. Recusado enquanto `PreventUserExit` está ativo, a menos que elevado |
| `AtlasScreenShot.exe --install [--silent]` e `--uninstall` | Instalação e desinstalação por usuário. Veja [Atualizações e instalação silenciosa](Atualizacoes-e-Instalacao-Silenciosa#instalação-e-desinstalação-por-usuário) |

## Limites que você precisa conhecer

- **Não é à prova de adulteração.** O `PreventUserExit` e os perfis impedem saídas comuns e usuários comuns. Administradores, SYSTEM, o desligamento e o encerramento de sessão do Windows e a instalação do MSI continuam funcionando de propósito.
- **Conflitos de atalhos.** Se um atalho de política e um atalho local usam as mesmas teclas, o da política vence. Dois atalhos de política com as mesmas teclas são um erro de configuração, e o primeiro vence. A contagem aparece como `Conflicts` no estado do motor de atalhos do `--status` e de **Copiar Diagnóstico**.
- **Teclas que o Atlas não pode prometer.** Atalhos reservados do Windows, a área de trabalho segura (UAC, tela de entrada) e teclas tratadas só pelo firmware do notebook podem não chegar a nenhum app. Teste cada modelo.
- **Valores gerenciados não sobrescrevem os do usuário.** Uma política bloqueia uma configuração enquanto vale. Quando você a remove, o valor do próprio usuário volta.

## Comece por um piloto

Teste em um grupo pequeno antes de uma implantação ampla. As [notas de hardening corporativo](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/docs/ENTERPRISE-HARDENING.md) listam o que é testado antes de cada versão: atalhos como usuário padrão, saída e recuperação do Guardian, atualização, espelho de atualização, logotipo, idiomas, remoção de políticas. Use essa lista como checklist do seu piloto. O [guia de implantação com Intune](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/docs/INTUNE-DEPLOYMENT.md) repete as opções de implantação de forma mais curta.

---

| Anterior | Início | Próximo |
| :--- | :---: | ---: |
| [← Atualizações e instalação silenciosa](Atualizacoes-e-Instalacao-Silenciosa) | [Início da wiki](Inicio-PT) | [Problemas e perguntas frequentes →](Solucao-de-Problemas-e-FAQ) |
