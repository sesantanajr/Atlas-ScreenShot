# Arquitetura

O Atlas ScreenShot 2 é um único executável nativo de 64 bits, escrito em Rust sobre as APIs do próprio Windows. Não há
runtime, WebView nem biblioteca gráfica embutida. O motivo da troca de linguagem está na
[ADR 0001](adr/0001-reescrita-em-rust.md).

## Onde está cada coisa

| Pasta | O que tem | Depende de |
|---|---|---|
| [`crates/core`](../crates/core) | Regras sem interface: configurações, políticas, versões, atualização, criptografia, HTTP, registro, nomes de arquivo | Só Windows |
| [`crates/ui`](../crates/ui) | Kit de interface: árvore de elementos, layout, desenho (Direct2D/DirectWrite), janelas, foco, animação, leitor de tela | Só Windows |
| [`crates/app`](../crates/app) | O programa: captura, seleção, anotação, editor, bandeja, atalhos, janela principal, instalador, linha de comando | `core`, `ui` |
| [`xtask`](../xtask) | Ferramentas do projeto: ícone, imagens do instalador, ZIP, somas, assinatura, licenças | `app`, `core`, `ui` |
| [`packaging`](../packaging) | MSI (WiX 5), modelos ADMX, scripts do Intune, montagem da versão | |
| [`tests`](../tests) | Testes com as versões 1.x de verdade e com o instalador de verdade | |

O caminho de uma captura dentro de `crates/app/src`:

```mermaid
flowchart LR
  K["keys.rs<br/>tecla"] --> A["app/shots.rs<br/>coordena"]
  A --> S["screen.rs<br/>copia a tela"]
  S --> O["overlay.rs<br/>escolher e anotar"]
  O --> M["markup.rs<br/>setas, texto, tarja…"]
  O --> E["editor.rs<br/>moldura e recorte"]
  O --> R["render.rs<br/>imagem final"]
  E --> R
  R --> J["jobs.rs<br/>PNG, arquivo, OCR"]
  J --> U["output.rs<br/>área de transferência, arquivo, arrastar"]
```

`render.rs` desenha tanto a prévia quanto o arquivo exportado. Por isso o que se vê é o que se salva.

## Um executável, vários papéis

O mesmo `AtlasScreenShot.exe` faz tudo; a linha de comando decide o papel. O `AtlasGuardian.exe` da 1.x deixou de existir.

| Papel | Comando | Quando existe |
|---|---|---|
| Aplicativo | nenhum, ou `--background` | Um por pessoa e por sessão do Windows |
| Companheiro | `--watchdog <pid>` | Só quando a política pede proteção; reabre o aplicativo se ele for encerrado |
| Atualizador do computador | `--update --silent` | Tarefa agendada, como SYSTEM, só quando é chamada |
| Ajudante da atualização | `AtlasUpdate.exe --apply-setup …` | Cópia temporária: um programa não pode ser trocado enquanto roda |
| Passos do instalador | `--setup-prepare`, `--setup-finish`, `--setup-rollback`, `--setup-remove` | Chamados pelo MSI, sem PowerShell |

As cópias conversam por objetos com nome do Windows (mutex, eventos e um *named pipe*). Os nomes são os da 1.x, para as
duas gerações se entenderem durante a troca. Todos têm permissão só para a pessoa, os administradores e o sistema. Como
os nomes são conhecidos, cada cópia também confere quem criou o objeto antes de confiar nele.

## Threads

- **Interface:** uma thread. Todo o estado (`model.rs`) vive nela, sem travas.
- **Teclado:** o gancho de baixo nível roda em uma thread própria, com prioridade alta. Ele só compara a tecla e avisa a
  interface; se a interface estiver ocupada, a digitação não atrasa.
- **Quem recebe o teclado (`climb`, em `window.rs`):** ao abrir uma captura, uma thread de vida curta fecha o menu do
  Windows que estiver com o teclado e pede a vez até conseguir. Ela não espera o primeiro desenho, que em um computador
  lento leva um segundo: o que alguém digitasse nesse tempo daria a outro programa o direito de continuar na frente.
  - Às vezes o Windows deixa o teclado com um menu que já fechou e não está mais na tela. Ele não ouve Esc, e o Windows
    recusa entregar o teclado a qualquer programa. Só um clique resolve: a captura o dá em si mesma, com um botão do mouse
    que não faz nada.
  - Se outra janela vier para a frente com a captura aberta, a thread volta. A que está por cima é de quem a abriu, e a
    captura espera; a que ficou atrás ninguém vê, e a captura pega o teclado de volta. Ela olha por um momento antes de
    decidir: um menu começa escondido, e uma janela que fica por cima só sobe depois de abrir.
- **Trabalhos (`jobs.rs`):** compressão, gravação, OCR e leitura de códigos.
- **Rede (`app/updates.rs`):** verificação e download.
- **Escutas (`instance.rs`):** pedidos de outras cópias, pedidos de saída e mudanças de política no registro. A 1.x lia o
  registro a cada 5 segundos; aqui o Windows avisa. O mesmo vigia acompanha as duas opções do Windows que tiram a tecla
  Print Screen e o ícone do Atlas, para desfazer a mudança onde uma política decide.

## Desenho

`crates/ui` monta uma árvore de elementos a cada mudança de estado, calcula o layout e pinta com Direct2D 1.1 e
DirectWrite. A apresentação usa DirectComposition, o que dá transparência e animação sem piscar.

- **Sem placa de vídeo utilizável** (RDP, VDI, driver com defeito): recua sozinho para o WARP, o renderizador por software
  do Windows. `ATLAS_GRAPHICS=software` força esse modo.
- **Escala:** a janela é ciente de DPI por monitor. Tudo no código está em pixels independentes; só `screen.rs` e
  `overlay.rs` lidam com pixels reais.
- **Acessibilidade (`uia.rs`):** cada elemento interativo aparece para leitores de tela com nome, papel, estado e ação. As mensagens curtas são lidas em voz alta quando aparecem.
  O contraste alto do Windows e a opção de reduzir animações são respeitados.

## Memória

Uma captura 4K crua ocupa 32 MB. Para o programa ficar pequeno o dia todo:

- existe uma só cópia da tela durante a seleção, e ela é liberada ao terminar;
- as capturas recentes ficam em PNG na memória, com uma miniatura para a lista;
- a placa de vídeo é liberada quando a última janela fecha.

Medido em um notebook com Windows 11 e uma tela de 1920 × 1080:

| Situação | 1.2.6 | 2.0.0 |
|---|---|---|
| Parado na bandeja, memória privada | 395 MB | 2,5 MB |
| Parado na bandeja, memória em uso (*working set*) | 182 MB | 15,8 MB |
| Durante a seleção, memória privada | — | 94 MB |
| Depois de capturar e fechar tudo, memória privada | — | 26 MB |

Para repetir as medições da 2.0: `cargo test --workspace --release --test real -- --nocapture`.

## Dados

| Arquivo | Conteúdo |
|---|---|
| `%APPDATA%\AtlasScreenShot\settings.json` | Escolhas da pessoa. Mesmo arquivo, nomes e valores da 1.x, com ou sem o BOM que ela gravava até a 1.2.6 |
| `%APPDATA%\AtlasScreenShot\state.json` | O que o programa lembra sozinho: posição da janela, última área, ferramenta, cores e tamanhos em uso, contador `{seq}`, quais opções a pessoa já escolheu e se o `settings.json` dela nunca misturou o que a empresa obrigava |
| `%LOCALAPPDATA%\AtlasScreenShot\Logs\atlas.log` | Registro de erros, até 256 KB. Sem nomes de arquivo nem teclas digitadas |
| `%LOCALAPPDATA%\AtlasScreenShot\Updates` | Downloads de atualização, apagados depois de usados |
| `HKLM\Software\AtlasScreenShot\Defaults` | Opções da instalação MSI |
| `HKLM\Software\AtlasScreenShot\Updater` | Resultado da última atualização silenciosa |
| `HKLM` e `HKCU\Software\Policies\AtlasScreenShot` | Políticas obrigatórias |
| `…\AtlasScreenShot\Recommended`, nas mesmas chaves | Valores padrão da empresa, que a pessoa pode mudar |

As capturas só vão para o disco quando a pessoa salva. Durante uma atualização, as recentes e o que estava sendo desenhado
passam por um arquivo temporário para não se perderem, e ele é apagado assim que a versão nova o lê. Com a política
`DisableSaveToDisk`, ou com `MaxHistoryItems` em 0, esse arquivo não existe, e o que está na tela se perde. A atualização
automática espera a pessoa não ter janela do Atlas aberta, e a que ela pede no programa pergunta antes de fechar um desenho
ou uma captura fixada. O instalador MSI não pergunta nada, nem o `--update` de uma cópia instalada por ele.

Um arquivo que existe e não pode ser lido não é o mesmo que um arquivo que não existe: uma cópia de segurança pode estar
com ele, ou a rede em que ele fica pode chegar depois da pessoa. Nesse caso (`files.rs`) o programa abre com os valores
padrão, avisa na janela e tenta de novo depois de meio segundo, e depois cada vez mais devagar, até uma vez a cada 10
segundos. Até conseguir, não grava por cima, não se atualiza e não assume a Print Screen. Cada escolha feita nesse tempo é
refeita, na mesma ordem, sobre o que estava no arquivo.

## Políticas

- **Uma só fonte.** `tools/policies/policies.mjs` descreve cada política uma vez, com os textos nos três idiomas. O gerador
  escreve o ADMX, os três ADML e as páginas de referência, e a esteira confere se estão em dia.
- **Quem decide.** Política obrigatória do computador, do usuário, escolha da pessoa, padrão do computador, do usuário,
  opções da instalação e, por fim, como o Atlas vem (`policy.rs`). `state.json` guarda o que a pessoa escolheu, para o
  padrão da empresa não passar por cima.
- **Valem na hora**, no programa aberto, e quem vier de uma política retirada encontra as escolhas que tinha feito.
- **Proteção.** Só o sistema muda a tarefa que reabre o Atlas. Se a política chega depois da instalação, o programa da
  pessoa chama a tarefa da atualização, que confere as políticas e ajusta a outra. Quem chama não escolhe nada.

## Atualização

A pessoa não vê nada: a atualização espera não haver captura, editor nem imagem fixada, instala e volta para a bandeja.

```mermaid
sequenceDiagram
  participant App as Aplicativo
  participant T as Tarefa (SYSTEM)
  participant G as GitHub ou espelho
  participant M as Windows Installer
  App->>G: Há versão nova?
  App->>T: Atualize
  T->>G: SHA256SUMS.txt e MSI
  T->>T: Confere o SHA-256 e, se houver chave, a assinatura
  T->>M: msiexec /qn, por uma cópia temporária
  M->>App: Feche
  M->>M: Troca os arquivos
  alt Deu certo
    M->>App: Abre a versão nova em cada sessão
  else Falhou
    M->>M: Volta à versão anterior
    M->>App: Abre a versão anterior
  end
```

- **MSI:** a tarefa lê só o que um administrador pode escrever (HKLM). Quem a chama não escolhe o quê nem de onde.
- **Arquivos em uso:** antes de o Windows Installer olhar os arquivos, `--quit` fecha o Atlas de todas as pessoas e espera
  cada processo terminar. Onde uma política o mantém aberto, ele aceita sair por causa de uma marca em HKLM, que vale 45
  segundos e que só um administrador escreve. Uma cópia que não responde é encerrada. Com um arquivo em uso, o Windows
  Installer demora mais e pode pedir para reiniciar o computador.
- **Programas dos outros:** numa instalação sem janelas, o Windows Installer encerra quem estiver lendo um arquivo do
  Atlas e, se for um comando, tudo que estiver no mesmo console. A ação `LeaveOthersOpen` do pacote
  (`MSIRMSHUTDOWN=2`) impede isso. Com páginas, a dos arquivos em uso pergunta antes de fechar alguém.
- **Uma instalação de cada vez:** se o Windows estiver instalando outra coisa, o Atlas continua aberto até chegar a vez
  dele, e a página diz que é o próximo.
- **Portátil e por usuário:** baixa o ZIP, confere, executa a versão nova uma vez para ver se ela responde, troca o
  arquivo e espera um sinal de vida. Sem o sinal, a versão anterior volta.
- **Instalação que falha:** nova tentativa em 12 horas, ou em 24 se o arquivo não era o da versão. Falha de rede não conta.
- **Versão que não abre:** na quarta vez seguida que o programa quebra ao abrir, ele procura uma versão mais nova antes
  de qualquer outra coisa (`updater::rescue`).

O contrato com as versões 1.x está em [MIGRACAO-1X-PARA-2X.md](MIGRACAO-1X-PARA-2X.md) e a publicação em
[PUBLICACAO.md](PUBLICACAO.md).

## Dependências

Poucas, e nenhuma em C: `windows` (chamadas ao Windows), `serde`/`serde_json`, `image-webp` (gravar WebP), `rxing` (QR e
códigos de barras) e `miniz_oxide` (ZIP). HTTPS, criptografia, PNG, JPEG e OCR são do próprio Windows, que os corrige
pelo Windows Update. A lista completa, com licenças, está em [THIRD-PARTY-NOTICES.md](../THIRD-PARTY-NOTICES.md).

## Testes

| O quê | Onde | Como rodar |
|---|---|---|
| Regras (configurações, políticas, versões, atualização) | `crates/core` | `cargo test --workspace --lib` |
| Modelos ADMX/ADML coerentes nos três idiomas | `crates/core/tests/admx.rs` | `cargo test --workspace` |
| Interface sem abrir janelas, com mouse e teclado simulados | `crates/app/tests/{overlay,editor,hub,shots,languages}.rs` | `cargo test --workspace` |
| O programa de verdade, em uma área de trabalho oculta | `crates/app/tests/real.rs` | `cargo test --workspace --test real` |
| Atualização de ponta a ponta da cópia portátil | `crates/app/tests/update.rs` | `cargo test --workspace --test update` |
| O atualizador original de cada versão 1.x aceita os pacotes novos | `tests/legacy` | `tests/legacy/run.ps1 -Release dist` |
| Conteúdo, textos e decisões do MSI, sem instalar | `packaging/msi/check.ps1` | `packaging/msi/check.ps1 -Msi … -Version …` |
| Instalar em silêncio e pelas páginas, atualizar das versões publicadas, com e sem a proteção, falhar de propósito, reparar e remover, em três Windows | `tests/install` | Só na esteira do GitHub |
| As políticas pelo componente do Windows que recebe as ordens do Intune, uma por uma, e o que uma pessoa sem direitos de administrador consegue fazer | `tests/install/policies.ps1` | Só na esteira do GitHub |

Os testes usam `ATLAS_SANDBOX=1`: nunca encontram o Atlas instalado nem mudam os atalhos ou as configurações do Windows
de quem os executa.
