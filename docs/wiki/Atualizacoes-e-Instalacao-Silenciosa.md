<p align="center">
  <a href="Updates-and-Silent-Install">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Actualizaciones-e-Instalacion-Silenciosa">🇪🇸 Español</a>
</p>

> [Início da wiki](Inicio-PT) › **Atualizações e instalação silenciosa**

# Atualizações e instalação silenciosa

Como o Atlas ScreenShot se atualiza sozinho e como instalá-lo sem nenhum assistente.

## Resumo

| Sua instalação | Como atualiza | Prompt do UAC |
| --- | --- | --- |
| MSI (Program Files) | Silenciosa, por uma tarefa agendada que roda como SYSTEM (novidade da 1.2.7) | Nenhum |
| ZIP portátil ou instalação por usuário | O app troca os próprios arquivos no mesmo local, em silêncio | Nenhum |
| Da 1.2.6 ou anterior para a 1.2.7 | A versão antiga faz essa atualização | Possivelmente, uma vez. Veja [o primeiro salto](#o-primeiro-salto-para-a-127) |

- Só são instaladas versões **estáveis**. Rascunhos, pré-lançamentos e tags `-beta` ou `-rc` são ignorados. Não existe canal de atualização.
- Cada pacote é conferido contra o SHA-256 do `SHA256SUMS.txt` da mesma versão antes de ser instalado. Os downloads usam somente HTTPS.
- Nada é enviado ao GitHub além do pedido dos arquivos da versão.

## Como as atualizações funcionam

### Instalações MSI (1.2.7 e posteriores)

```mermaid
flowchart LR
  A["O app encontra uma nova versão estável<br/>e nenhuma janela está aberta"] --> B["Inicia a tarefa<br/>AtlasScreenShot-Updater<br/>(roda como SYSTEM)"]
  B --> C["Baixa o MSI<br/>confere o SHA-256"]
  C --> D["O instalador fecha o app<br/>msiexec /qn"]
  D --> E["O app volta à bandeja<br/>em cerca de um minuto"]
```

1. O app procura uma nova versão alguns segundos depois de abrir e, depois, a cada 24 horas por padrão.
2. Quando encontra uma versão estável mais nova e **nada está aberto** (nenhuma captura, nenhum editor, nenhuma janela principal), ele inicia a tarefa agendada sob demanda `\AtlasScreenShot\AtlasScreenShot-Updater`. Não há prompt do UAC, nem janela do instalador, nem notificação. Se algo estiver aberto, o app espera e verifica de novo a cada 30 segundos.
3. A tarefa roda como SYSTEM: `AtlasScreenShot.exe --update --silent`. Ela baixa o MSI e confere o SHA-256 dele contra o `SHA256SUMS.txt`.
4. O instalador fecha o app e instala a nova versão com `msiexec /qn`.
5. O app volta sozinho à bandeja em cerca de um minuto.

| Detalhe da tarefa | Valor |
| --- | --- |
| Nome | `\AtlasScreenShot\AtlasScreenShot-Updater` |
| Roda como | SYSTEM |
| Comando | `"C:\Program Files\Atlas ScreenShot\AtlasScreenShot.exe" --update --silent` |
| Quando inicia | Só sob demanda. Não há agendamento |
| Quem pode iniciar | Qualquer usuário conectado. Administradores e SYSTEM têm controle total |

**Por que é seguro deixar a tarefa aberta a todos os usuários.** A tarefa só instala a versão estável mais recente da fonte de atualização configurada, depois da conferência do SHA-256. Ela lê as configurações somente do HKLM (políticas e padrões do MSI), nunca do usuário que a iniciou. Um usuário não consegue fazê-la instalar outro arquivo nem usar outra fonte.

Uma versão que falha na verificação não é baixada de novo por 24 horas (erros de rede e de tempo esgotado não contam). O app tenta uma vez por versão e, se continuar na versão antiga, tenta de novo depois de 12 horas.

Se a tarefa foi removida ou não consegue iniciar, a aba **Sistema** mostra **Atualizar agora**, que pede o UAC (como a 1.2.6 funcionava).

**Resultado e logs.** O último resultado é gravado em `HKLM\Software\AtlasScreenShot\Updater` e aparece na aba **Sistema**, em Atualização Automática pelo GitHub.

| Valor | Conteúdo |
| --- | --- |
| `State` | `up-to-date`, `disabled`, `skipped`, `installing`, `installed` ou `failed`. O `installing` é gravado quando o msiexec começa; como o instalador encerra o atualizador, ele costuma ser o último estado de uma atualização que deu certo (confira a versão instalada) |
| `Version`, `Message` | A versão em questão e um texto curto |
| `LogPath` | O log do msiexec dessa execução |
| `LastRunUtc` | Quando rodou |

Os logs da execução como SYSTEM ficam em `C:\Windows\System32\config\systemprofile\AppData\Local\AtlasScreenShot\Logs`.

Para rodar uma atualização agora em um PC (como administrador): `schtasks /run /tn "\AtlasScreenShot\AtlasScreenShot-Updater"`.

### Instalações portáteis e por usuário

Essas cópias se atualizam sozinhas, no mesmo local e em silêncio, como antes. Como na atualização do MSI, ela só começa quando nenhuma janela do Atlas está aberta (o app verifica a cada 30 segundos), porque a atualização fecha o app. O app baixa o ZIP, confere o SHA-256 e troca o `AtlasScreenShot.exe` e o `AtlasGuardian.exe` na própria pasta. Se alguma etapa falhar, os dois arquivos são restaurados. Os arquivos antigos (`*.old`) são removidos depois que a nova versão roda por dois minutos. A pasta precisa permitir gravação para o usuário.

### O primeiro salto para a 1.2.7

Ao ir da **1.2.6 ou anterior** para a 1.2.7, quem faz a atualização é a versão **antiga**, porque a tarefa silenciosa só existe depois que a 1.2.7 está instalada. O atualizador antigo ainda pode mostrar o prompt do UAC e a janela de progresso do instalador. Isso acontece uma vez. Toda atualização depois da 1.2.7 é silenciosa.

Você também pode pular a espera: instale o MSI da 1.2.7 manualmente ou envie pelo Intune.

## Configurações de atualização

| Configuração | No app (aba Sistema) | Política | Propriedade do MSI |
| --- | --- | --- | --- |
| Atualizações automáticas ligadas ou desligadas | Habilitar verificação e atualização automática pelo GitHub | `EnableAutoUpdate` | `ENABLEAUTOUPDATE` |
| Modo de atualização | Modo de atualização | `AutoUpdateMode` | `AUTOUPDATEMODE` |
| Horas entre as verificações | Intervalo (horas) | `UpdateCheckIntervalHours` (1 a 720, padrão 24) | Nenhuma |
| Fonte da atualização | Nenhum | `CustomUpdateUrl` | Nenhuma |
| Ocultar os controles de atualização | Nenhum | `HideUpdateSettings` | Nenhuma |

Modos de atualização:

| `AutoUpdateMode` | Significado |
| --- | --- |
| `AutoInstall` (padrão) | Verifica e instala em silêncio, em segundo plano |
| `NotifyOnly` | Verifica e mostra uma notificação. Nada é instalado |
| `ManualOnly` | Sem verificações automáticas. Use **Verificar atualizações agora** |
| `Disabled` | Sem nenhuma verificação de atualização. Para PCs atualizados pelo Intune |

**Fonte da atualização.** Por padrão, o app usa `sesantanajr/Atlas-ScreenShot` no GitHub. O `CustomUpdateUrl` aceita `owner/repo` ou uma URL `https://`: um repositório do GitHub ou um espelho interno. Ele não pode ser definido no arquivo de configurações do usuário, somente por política. Um espelho deve responder a `/releases/latest` com um redirecionamento para `/releases/tag/v<versão>` e servir `/releases/download/v<versão>/` com `Atlas-ScreenShot-<versão>-x64.msi`, `Atlas-ScreenShot-<versão>-portable-x64.zip` e `SHA256SUMS.txt`.

## Verificar ou atualizar manualmente

| Comando | O que faz |
| --- | --- |
| `AtlasScreenShot.exe --update` | Procura uma versão estável mais nova e a instala |
| `AtlasScreenShot.exe --update --silent` | O mesmo, sem janela. Rode como SYSTEM ou elevado para uma atualização MSI totalmente silenciosa. A tarefa SYSTEM roda exatamente isto |
| `AtlasScreenShot.exe --status` | Imprime o relatório de saúde em JSON (versão, tipo de instalação, modo de atualização, políticas) |

O Intune pode rodar a atualização como uma remediação: veja [Corporativo](Implantacao-Corporativa-Intune-e-ADMX#remediações-do-intune).

## Instalação silenciosa

```text
msiexec /i Atlas-ScreenShot-1.2.7-x64.msi /qn /norestart /l*v "%TEMP%\atlas-install.log"
```

Execute em um prompt elevado ou como SYSTEM. Adicione as propriedades públicas (abaixo) depois das opções. Coloque entre aspas os valores com espaços:

```text
msiexec /i Atlas-ScreenShot-1.2.7-x64.msi /qn /norestart /l*v "%TEMP%\atlas-install.log" COMPANYNAME="Contoso" THEME=Dark PREVENTEXIT=1
```

O código de saída `0` significa sucesso e `3010` significa sucesso com reinicialização pendente.

### Propriedades públicas

Essas são as opções do MSI. Elas definem os **padrões da máquina** em `HKLM\Software\AtlasScreenShot\Defaults`: os valores iniciais de cada usuário que ainda não tem configurações salvas. Uma política ainda tem prioridade sobre elas. Para impor um valor, use as [políticas ADMX](Implantacao-Corporativa-Intune-e-ADMX#como-as-configurações-são-resolvidas).

| Propriedade | Padrão | Valores aceitos | Gravada como |
| --- | --- | --- | --- |
| `AUTOSTART` | `1` | `1` ou `0`. Iniciar com o Windows: adiciona a entrada `Run` da máquina (`AtlasScreenShot.exe --background`) | `AutoStart` |
| `REPLACEPRINTSCREEN` | `1` | `1` ou `0`. O Atlas toma a tecla `PrintScreen` | `ReplacePrintScreen` |
| `DEFAULTLANG` | `Auto` | `Auto`, `en-US`, `pt-BR`, `es-ES` | `DefaultLanguage` |
| `THEME` | `System` | `System`, `Dark`, `Light` | `ThemeMode` |
| `ACCENT` | `4F6BF6` | Seis dígitos hexadecimais, por exemplo `3B82F6` | `AccentColor` |
| `CAPTUREMODE` | `Region` | `Region`, `Circular`, `Window`, `Monitor`, `FullScreen`, `Freeform` | `DefaultCaptureMode` |
| `DELAYSECONDS` | `0` | `0` a `30` | `DefaultDelaySeconds` |
| `WORKFLOW` | `Annotate` | `Annotate`, `QuickCopy`, `QuickSaveAndCopy`, `OpenStudio` | `PostCaptureWorkflow` |
| `JPEGQUALITY` | `94` | `50` a `100` (WebP e JPEG) | `JpegQuality` |
| `TRAYCLICKACTION` | `StartCapture` | `StartCapture`, `OpenHub`, `QuickOcr`, `RepeatLastRegion` | `TrayClickAction` |
| `ALWAYSSHOWTRAY` | `1` | `1` ou `0`. Mantém o ícone da bandeja fora da área de ícones ocultos | `AlwaysShowTrayIcon` |
| `FORCEPRINTSCREEN` | `0` | `1` ou `0`. O `PrintScreen` sempre captura | `ForcePrintScreenKey` |
| `INTERCEPTWINSHIFTS` | `0` | `1` ou `0`. Para notebooks cujo `Fn+Print` envia `Win+Shift+S` | `InterceptWinShiftS` |
| `LOCKHOTKEYS` | `0` | `1` ou `0`. Os usuários não podem mudar os atalhos | `LockHotkeys` |
| `DISABLESAVETODISK` | `0` | `1` ou `0`. Modo somente área de transferência (DLP) | `DisableSaveToDisk` |
| `DISABLEQR` | `0` | `1` ou `0`. Desativa o leitor de QR Code | `DisableQrScanner` |
| `ENABLEAUTOUPDATE` | `1` | `1` ou `0` | `EnableAutoUpdate` |
| `AUTOUPDATEMODE` | `AutoInstall` | `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` | `AutoUpdateMode` |
| `PROTECTIONPROFILE` | `0` | `0` Standard, `1` Managed Tray, `2` Maximum Resilience. Um perfil mais alto também eleva `PREVENTEXIT`, `ENABLEWATCHDOG`, `PROTECTDACL` e `AUTOSTART` | `ProtectionProfile` |
| `PREVENTEXIT` | `0` | `1` ou `0`. Os usuários não podem sair pela bandeja | `PreventUserExit` |
| `ENABLEWATCHDOG` | `0` | `1` ou `0`. O Guardian reabre o app se ele for encerrado à força | `EnableWatchdogGuardian` |
| `PROTECTDACL` | `0` | `1` ou `0`. Usuários padrão não conseguem encerrar o processo | `ProtectProcessDacl` |
| `COMPANYNAME` | vazio | Texto exibido como marca e usado no token `{company}` | `CompanyName` |
| `SUPPORTLABEL` | vazio | Texto do botão rápido | `CustomSupportLabel` |
| `SUPPORTURL` | vazio | Link `https:`, `http:` ou `mailto:` desse botão | `CustomSupportUrl` |

O pacote também declara `GUARDIANTASK`, mas nada o lê: a tarefa agendada do Guardian é sempre registrada. Os detalhes das opções de proteção estão em [Corporativo](Implantacao-Corporativa-Intune-e-ADMX#perfis-de-proteção).

### Suas opções são lembradas na atualização

A partir da 1.2.7, o MSI guarda as opções que você escolheu na instalação.

- Cada propriedade é gravada em `HKLM\Software\AtlasScreenShot\Defaults`.
- Uma atualização ou reinstalação que não informa uma propriedade **mantém** o valor gravado. Isso inclui as atualizações silenciosas, que rodam o `msiexec` sem propriedades.
- Um valor informado na linha de comando **vence** e é gravado.
- O padrão da tabela vale só quando não existe nenhum dos dois.
- Antes da 1.2.7, toda atualização redefinia todas as opções para os padrões.

O instalador da 1.2.7 lê os mesmos valores do registro, então também aproveita as opções de uma instalação 1.2.6 existente.

Para mudar uma opção depois, execute o MSI de novo com o novo valor, por exemplo `msiexec /i Atlas-ScreenShot-1.2.7-x64.msi /qn /norestart THEME=Light`. Um valor vazio na linha de comando não apaga um valor gravado: apague as opções de texto (`COMPANYNAME`, `SUPPORTLABEL`, `SUPPORTURL`) no registro, ou desinstale antes.

> [!NOTE]
> O script de instalação do Intune `Install-AtlasScreenShot.ps1` passa 17 propriedades a cada execução (idioma, tema, cor de destaque, modo de captura, atraso, fluxo, qualidade JPEG, início com o Windows, opções do PrintScreen, perfil de proteção, bandeja, salvamento e QR), usando os próprios padrões quando você não define um parâmetro. Esses valores sempre vencem os gravados. Para manter as opções gravadas durante uma atualização, chame o `msiexec` sem elas. O mesmo vale para os argumentos de linha de comando de um app de linha de negócio do Intune. As propriedades de texto (`COMPANYNAME`, `SUPPORTLABEL`, `SUPPORTURL`) só são passadas quando você dá um valor a elas.

### Depois de uma instalação silenciosa

Se `AUTOSTART=1` (o padrão), o app abre **oculto na bandeja** para cada usuário conectado em cerca de um minuto.

Como funciona: o instalador grava o horário da instalação em `HKLM\Software\AtlasScreenShot\LastSetupUtcTicks`. A tarefa agendada do Guardian (`\AtlasScreenShot\AtlasScreenShot-Guardian`, registrada pelo MSI) roda ao entrar no Windows e a cada minuto, para cada usuário. Quando vê uma instalação mais nova do que a última que tratou para aquele usuário, e com menos de 12 horas, ela inicia o `AtlasScreenShot.exe --background` uma vez, a menos que o app já esteja rodando. Um usuário que entra mais de 12 horas depois da instalação recebe o app pelo início normal com o Windows.

Com `AUTOSTART=0`, o app não inicia sozinho. Os usuários o abrem pelo menu Iniciar.

A instalação silenciosa também cria o atalho na área de trabalho. No assistente, você pode desmarcar essa opção.

### Desinstalação silenciosa

```text
msiexec /x Atlas-ScreenShot-1.2.7-x64.msi /qn /norestart
```

Você também pode usar o código do produto no lugar do arquivo MSI. O código pode mudar de uma versão para outra, então procure-o:

```powershell
$app = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue |
  Where-Object DisplayName -eq 'Atlas ScreenShot' | Select-Object -First 1
msiexec /x $app.PSChildName /qn /norestart
```

A desinstalação fecha o app e remove as tarefas agendadas do Guardian e do Updater. O seu `settings.json` não é tocado.

### Scripts do Intune

A pasta [`packaging/intune`](https://github.com/sesantanajr/Atlas-ScreenShot/tree/main/packaging/intune) tem scripts prontos: o `Install-AtlasScreenShot.ps1` e o `Uninstall-AtlasScreenShot.ps1` encapsulam `msiexec /qn` e `msiexec /x`, e os outros cuidam de detecção, verificação de saúde, remediação e da tarefa do Guardian. Eles estão descritos em [Corporativo](Implantacao-Corporativa-Intune-e-ADMX#opções-de-implantação-no-intune). O script de desinstalação também apaga o `HKLM\Software\AtlasScreenShot`, então uma instalação futura recomeça dos padrões.

### Instalação e desinstalação por usuário

Para a cópia portátil (sem MSI e sem direitos de administrador):

| Comando | O que faz |
| --- | --- |
| `AtlasScreenShot.exe --install --silent` | Copia o `AtlasScreenShot.exe` e o `AtlasGuardian.exe` para `%LOCALAPPDATA%\Programs\Atlas ScreenShot`, cria um atalho no menu Iniciar e uma entrada em Configurações › Aplicativos, e ativa o início com o Windows, a substituição do PrintScreen e as atualizações automáticas (a menos que uma política bloqueie). Não mostra janela, não abre o app e não cria atalho na área de trabalho. Código de saída `1` em caso de falha |
| `AtlasScreenShot.exe --uninstall` | Fecha o app e remove a entrada de início, a entrada de Configurações › Aplicativos e os atalhos. A pasta é apagada cerca de dois segundos depois. O seu `settings.json` permanece. Código de saída `1` quando é bloqueado: com `PreventUserExit` ativo, só um administrador pode executá-lo |

A entrada de Configurações › Aplicativos usa `AtlasScreenShot.exe --uninstall --silent` como comando de desinstalação silenciosa. Se a cópia roda de `Program Files` (instalação MSI), o `--install` não copia nada. Use `msiexec /x` para remover uma instalação MSI.

---

| Anterior | Início | Próximo |
| :--- | :---: | ---: |
| [← Atalhos e configurações](Atalhos-Configuracoes-e-Atualizacoes) | [Início da wiki](Inicio-PT) | [Corporativo: Intune e ADMX →](Implantacao-Corporativa-Intune-e-ADMX) |
