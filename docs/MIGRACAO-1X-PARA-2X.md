# Da versão 1.x para a 2.0

A 2.0 trocou de linguagem, mas não de identidade: para o Windows, para o Intune e para as versões já instaladas ela é a
próxima versão do mesmo produto. **Quem instala a 2.0 é o atualizador antigo, em C#**, sem nenhum passo manual a mais.

## O que acontece em cada versão

| Versão instalada | Como chega à 2.0 | O que a pessoa vê |
|---|---|---|
| **1.2.7**, MSI | A tarefa do sistema baixa e instala | Nada |
| **1.2.1 a 1.2.6**, MSI | O próprio programa baixa e pede permissão uma vez | Um pedido do Windows (UAC) e uma barra de progresso |
| **1.1.0 e 1.2.0**, MSI | Em **Sistema › Verificar atualizações agora**, ou com o MSI/Intune | Um pedido do Windows (UAC) |
| **1.1.0 a 1.2.7**, portátil ou por usuário | Troca os próprios arquivos | Nada |
| **1.0.0** | Não tinha atualizador: instalar o MSI por cima | O instalador |

Da 2.0 em diante, toda atualização é silenciosa.

> [!IMPORTANT]
> Até a 1.2.6, se o pedido de permissão for recusado ou ninguém responder, o atualizador antigo **não tenta de novo**
> aquela versão. Isso não pode ser corrigido de fora: esses computadores precisam de um clique em **Verificar
> atualizações agora**, do MSI, ou do Intune.

## O que é mantido

- Preferências, atalhos e políticas. O `settings.json` é o mesmo arquivo, com os mesmos nomes e valores. Vindo da 1.2.6 ou
  anterior, veja [As preferências das versões antigas](#as-preferências-das-versões-antigas).
- Opções da instalação MSI (`HKLM\Software\AtlasScreenShot\Defaults`).
- Nome e pasta do executável, atalhos do menu Iniciar, entrada em Configurações › Aplicativos e nomes das tarefas.
- Todas as opções de linha de comando e os campos do `--status`.
- As políticas ADMX, com os mesmos nomes de valor. Só reimporte o modelo se quiser usar as políticas criadas depois da 1.x.

## O que muda

| Antes | Agora |
|---|---|
| `AtlasGuardian.exe` ao lado do programa | Não existe mais. O próprio `AtlasScreenShot.exe` faz esse papel. Ajuste regras de AppLocker, WDAC ou antivírus que citem o arquivo |
| Tarefa do Guardian a cada minuto, sempre | Só ao entrar no Windows. A cada minuto apenas onde a política exige proteção |
| 478 arquivos e 197 MB na pasta de instalação (1.2.6) | Oito arquivos e 4 MB |
| WebP com perda, com a qualidade do JPEG | WebP sem perda. A opção de qualidade vale só para JPEG |
| Registro de erros em `%APPDATA%\AtlasScreenShot\error.log` | `%LOCALAPPDATA%\AtlasScreenShot\Logs\atlas.log` |
| Desligar "Iniciar com o Windows" não funcionava em instalações MSI | Funciona |
| Reparar o MSI com outras opções mudava as opções do computador | Só instalar ou atualizar grava as opções. Para mudar depois, use as políticas |

Se a troca da 1.2.7 para a 2.0 falhar, a 1.2.7 volta inteira, menos a tarefa do Guardian, que ela mesma apaga ao começar a
sair. O programa volta a abrir na próxima entrada no Windows, e a tarefa volta na próxima instalação.

Para voltar à 1.2.7, desinstale a 2.0 e instale o MSI antigo. Se a remoção terminar com o código 3010, reinicie o Windows
antes de instalar. As preferências servem nas duas direções. O instalador não aceita a versão antiga por cima da nova.

## As preferências das versões antigas

Da 1.0.0 à 1.2.6, o programa gravava o `settings.json` com uma marca no começo (BOM) que ele mesmo não conseguia ler. A
cada vez que abria, **todas as preferências voltavam ao padrão**, sem aviso. A 1.2.7 grava sem a marca, mas também não lê o
arquivo de uma versão anterior: ao substituí-la, volta ao padrão mais uma vez e guarda uma cópia em
`settings.unreadable.json`. A 2.0 lê os dois formatos.

O que a pessoa encontra ao abrir a 2.0 pela primeira vez:

| Direto da | Pelo aplicativo ou com o MSI aberto à mão | Com o MSI do Intune, ou na cópia portátil |
|---|---|---|
| 1.2.7 | Todas as preferências | Todas as preferências |
| 1.2.3 a 1.2.6 | **As padrão, uma última vez** | As que valiam quando ela foi fechada |
| 1.0.0 a 1.2.2 | As que valiam quando ela foi fechada | As que valiam quando ela foi fechada |

A diferença está na saída da versão antiga. O instalador a abre com `--quit`, na conta de quem instala, para pedir que o
programa feche, e da 1.2.3 à 1.2.6 abrir já basta para o arquivo voltar ao padrão. O Intune instala com a conta do sistema,
que tem outra pasta de preferências.

Quem passou pela 1.2.7 encontra as preferências da 1.2.7. As anteriores podem estar na cópia: feche o Atlas, apague
`settings.json` e dê esse nome a `settings.unreadable.json`. Se a troca foi da 1.2.3 à 1.2.6 pelo aplicativo, a cópia também
só tem as opções padrão.

As opções da instalação MSI e as políticas não dependem desse arquivo e não foram afetadas.

## Recomendações para a TI

1. Publique primeiro para um grupo piloto: `AutoUpdateMode` = `Disabled` nos demais, ou um espelho com `CustomUpdateUrl`.
2. Computadores na 1.2.6 ou anterior: envie o MSI pelo Intune. É o único caminho sem pedido de permissão.
3. Permita `AtlasScreenShot.exe` 2.0 no antivírus e nas regras de execução antes da troca, pelo certificado ou pelo hash.
4. A regra de detecção por versão continua igual, com o número novo: `C:\Program Files\Atlas ScreenShot\AtlasScreenShot.exe`,
   versão 2.0.2.

## O contrato

O que as versões 1.x esperam encontrar. Mudar qualquer item impede computadores antigos de se atualizarem.

| Item | Valor |
|---|---|
| Endereço que anuncia a versão | `https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest`, que redireciona para `/releases/tag/vX.Y.Z` |
| Etiqueta | `v` e três números. Com sufixo (`-beta`) a versão é ignorada |
| Arquivos | `Atlas-ScreenShot-X.Y.Z-x64.msi`, `Atlas-ScreenShot-X.Y.Z-portable-x64.zip`, `SHA256SUMS.txt` |
| `SHA256SUMS.txt` | Uma linha por arquivo: 64 dígitos hexadecimais, dois espaços, nome |
| ZIP portátil | `AtlasScreenShot.exe` na raiz |
| MSI | `UpgradeCode` `{8A365F40-7C91-4E2B-9A15-365A71A50001}`, por máquina, mesma pasta e mesmas propriedades públicas |
| Executável | Aceita `--background`, `--after-update`, `--status`, `--version`, `--update --silent`, `--quit` |
| Objetos do Windows | Mutex, eventos e *pipe* com os nomes da 1.x, para uma geração fechar a outra |

A [ADR 0001](adr/0001-reescrita-em-rust.md) registra esse compromisso.

## Como isso é testado

- **`tests/legacy`** compila o código-fonte original do atualizador de cada uma das nove versões 1.x com atualizador, sem
  alterar uma linha, e o faz atualizar para os arquivos da versão nova: 54 cenários, incluindo pacote adulterado.
- **`crates/core`** lê os arquivos de preferências que o código original da 1.0.0, da 1.2.6 e da 1.2.7 gravou, com quase
  todas as opções alteradas, e confere cada valor. Também confere que a 1.2.7 aceita o arquivo gravado pela 2.0.
- **`tests/install`**, na esteira do GitHub, instala a 1.0.0, a 1.2.6, a 1.2.7, a 2.0.0 e a 2.0.1 publicadas, deixa cada
  uma se atualizar e confere o resultado: as escolhas da pessoa, quanto tempo ela ficou sem o programa e se o Windows pediu para
  reiniciar. A 1.0.0 também é atualizada pelas páginas do instalador, com o mouse e com o programa aberto. Um instalador
  que falha no último passo prova que a versão antiga volta inteira.
