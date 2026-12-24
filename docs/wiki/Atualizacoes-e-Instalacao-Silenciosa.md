<p align="center">
  <a href="Updates-and-Silent-Install">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Actualizaciones-e-Instalacion-Silenciosa">🇪🇸 Español</a>
</p>

> [Manual](Inicio-PT) › **Atualizações e instalação silenciosa**

# Atualizações e instalação silenciosa

O Atlas se atualiza sozinho, sem janelas nem perguntas. Você não precisa fazer nada.

## Como funciona

1. Uma vez por dia, o Atlas pergunta ao GitHub se há versão nova. Nada sobre você é enviado.
2. Se houver, ele espera até que não exista captura, editor nem imagem fixada abertos.
3. O pacote é baixado por HTTPS e conferido. Se não for idêntico ao publicado, é descartado.
4. O Atlas fecha, é atualizado e volta para a bandeja em poucos segundos. As capturas recentes são mantidas. Só ao sair da 2.0.0, e só essa vez, isso pode levar cerca de dois minutos em computadores com muitos programas abertos.

Se a instalação falhar, a versão anterior continua funcionando, e o Atlas tenta de novo mais tarde. Para saber o motivo, clique em **Atualizar agora** na página **Atualizações**.

![Página de atualizações](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/pt-BR/updates.png)

### Escolher o comportamento

Em **Atualizações › Quando houver uma versão nova**:

| Opção | O que faz |
| --- | --- |
| **Instalar em silêncio** | Procura e instala (padrão) |
| **Só avisar** | Procura e mostra um aviso. Você decide quando instalar |
| **Só quando eu verificar** | Só procura quando você clica em **Verificar agora** |
| **Nunca procurar** | Não procura. Use quando outra ferramenta atualiza o computador |

## Da versão 1.x para a 2

A versão antiga encontra e instala a nova. Preferências, atalhos e políticas são mantidos. Só da 1.2.3 à 1.2.6, com instalador, [as preferências podem voltar ao padrão](Solucao-de-Problemas-e-FAQ#minhas-preferências-voltaram-ao-padrão) uma última vez.

| Versão instalada | O que esperar |
| --- | --- |
| **1.2.7**, instalador | Silenciosa |
| **1.2.1 a 1.2.6**, instalador | O Windows pede a permissão de um administrador uma última vez |
| **1.1.0 e 1.2.0**, instalador | Clique em **Verificar atualizações agora**, na aba Sistema, ou instale o MSI por cima |
| **1.1.0 ou mais nova**, portátil | Silenciosa |
| **1.0.0** | Não se atualiza sozinha: instale o MSI por cima |

> [!IMPORTANT]
> Até a 1.2.6, se o pedido de permissão for recusado ou ficar sem resposta, a versão antiga não pede de novo. Nesse caso, clique em **Verificar atualizações agora** ou instale o MSI por cima.

## Instalação silenciosa

Em um terminal de administrador, ou como sistema:

```powershell
msiexec /i Atlas-ScreenShot-2.0.2-x64.msi /qn /norestart
```

O Atlas abre na bandeja, para quem estiver conectado, assim que a instalação termina. Se algo falhar, repita com `/l*v instalacao.log` para gerar um registro.

No PowerShell, esse comando volta antes do fim. Para esperar, ver o código de saída e já deixar o Atlas configurado:

```powershell
(Start-Process msiexec.exe -Wait -PassThru -ArgumentList '/i Atlas-ScreenShot-2.0.2-x64.msi /qn /norestart THEME=Dark DEFAULTLANG=pt-BR COMPANYNAME="Contoso Brasil"').ExitCode
```

O código `0` é sucesso. O `3010` também, e diz que falta reiniciar o Windows. O instalador nunca o reinicia sozinho.

A instalação fecha o Atlas e o abre de novo. Outro programa que esteja lendo um arquivo do Atlas nessa hora, como um script ou um inventário, continua aberto. O Windows só fecha programas que sabem voltar sozinhos, e os abre de novo.

Se esse programa não soltar o arquivo, o código é `3010`: a versão nova está instalada, e a anterior continua em uso até alguém **reiniciar** o Windows. Desligar e ligar pode não bastar. O Atlas avisa na página **Atualizações**, e não é preciso instalar de novo. Quando o Atlas se atualiza sozinho, ele espera até dez minutos pelo outro programa antes de começar.

**Ao sair da 1.x é diferente**, porque a versão antiga não abre mais depois da troca: a instalação silenciosa fecha quem estiver lendo. O Windows só permite fechar programas da mesma sessão. Se quem instala é o Intune ou a tarefa do Atlas, que trabalham como sistema, um programa aberto pela pessoa fica. Se ele não soltar o arquivo, o código é `3010`, e o Atlas só abre depois de reiniciar o Windows.

### Opções do instalador

São **valores iniciais** para quem usa o Atlas pela primeira vez no computador; cada pessoa pode mudá-los depois. O idioma que alguém escolhe nas páginas da instalação também vale para essa pessoa. Para impor um valor, use [políticas](Implantacao-Corporativa-Intune-e-ADMX).

| Opção | Padrão | Valores |
| --- | --- | --- |
| `AUTOSTART` | `1` | Abrir com o Windows |
| `REPLACEPRINTSCREEN` | `1` | Capturar com `Print Screen` |
| `FORCEPRINTSCREEN` | `0` | `Print Screen` sempre captura |
| `INTERCEPTWINSHIFTS` | `0` | Capturar também com `Win+Shift+S` |
| `CAPTUREMODE` | `Region` | `Region`, `Window`, `Monitor`, `FullScreen`, `Freeform`, `Circular` |
| `WORKFLOW` | `Annotate` | `Annotate`, `QuickCopy`, `QuickSaveAndCopy`, `OpenStudio` |
| `DELAYSECONDS` | `0` | `0` a `30` |
| `JPEGQUALITY` | `94` | `50` a `100` |
| `DEFAULTLANG` | `Auto` | `Auto`, `pt-BR`, `en-US`, `es-ES` |
| `THEME` | `System` | `System`, `Light`, `Dark` |
| `ACCENT` | `4F6BF6` | Cor em hexadecimal, sem `#` |
| `TRAYCLICKACTION` | `StartCapture` | `StartCapture`, `OpenHub`, `QuickOcr`, `RepeatLastRegion` |
| `ALWAYSSHOWTRAY` | `1` | Ícone sempre visível |
| `DISABLESAVETODISK` | `0` | Só área de transferência |
| `DISABLEQR` | `0` | Sem leitura de códigos |
| `ENABLEAUTOUPDATE` | `1` | Procurar atualizações |
| `AUTOUPDATEMODE` | `AutoInstall` | `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` |
| `PROTECTIONPROFILE` | `0` | `0`, `1` ou `2`. Veja [perfis de proteção](Implantacao-Corporativa-Intune-e-ADMX#manter-o-atlas-sempre-ativo) |
| `PREVENTEXIT` | `0` | Impedir sair |
| `ENABLEWATCHDOG` | `0` | Reabrir se for encerrado |
| `PROTECTDACL` | `0` | Dificultar o fim da tarefa |
| `COMPANYNAME` | vazio | Nome da empresa |
| `SUPPORTLABEL` | vazio | Texto do botão de suporte |
| `SUPPORTURL` | vazio | Endereço do botão: `https:`, `http:` ou `mailto:` |
| `GUARDIANTASK` | `1` | `0` não cria a tarefa que abre o Atlas quando alguém entra no Windows |

Sem indicação, `1` liga e `0` desliga. O instalador **lembra as opções**: uma atualização mantém o que foi escolhido antes, e só muda o que estiver na linha de comando.

`DISABLESAVETODISK` e `DISABLEQR` são a exceção: valem para todos no computador, e ninguém as muda no programa. `LOCKHOTKEYS`, da 1.x, ainda é aceita, mas não trava nada: para isso, use a política **Travar todos os atalhos**.

### Desinstalar

```powershell
msiexec /x Atlas-ScreenShot-2.0.2-x64.msi /qn /norestart
```

## Sem administrador

A cópia portátil também se instala por linha de comando, só para a pessoa conectada:

```powershell
.\AtlasScreenShot.exe --install --silent
```

```powershell
.\AtlasScreenShot.exe --uninstall
```

## Linha de comando

| Comando | O que faz |
| --- | --- |
| `--capture` | Captura agora. Aceita um modo: `--capture Window` |
| `--background` | Abre só o ícone ao lado do relógio |
| `--update` | Procura e instala uma versão nova. Com `--silent`, sem janelas |
| `--status` | Mostra um diagnóstico em JSON |
| `--quit` | Fecha o Atlas |
| `--language es-ES` | Troca o idioma do Atlas para quem executa: `pt-BR`, `es-ES`, `en-US` ou `Auto` |
| `--start-with-windows on` | Liga (`on`) ou desliga (`off`) o início com o Windows para quem executa |
| `--version` | Mostra a versão |
| `--help` | Mostra esta lista |

---

| Anterior | Início | Próximo |
| :--- | :---: | ---: |
| [← Atalhos e preferências](Atalhos-Configuracoes-e-Atualizacoes) | [Manual](Inicio-PT) | [Corporativo: Intune e ADMX →](Implantacao-Corporativa-Intune-e-ADMX) |
