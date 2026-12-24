![Atlas ScreenShot: capture, marque e compartilhe](docs/assets/cover-pt-BR.png)

<p align="center">
  <a href="README.md">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="README.es.md">🇪🇸 Español</a>
</p>

<p align="center">
  <b>Captura e anotação de tela gratuita e de código aberto para Windows 10 e 11.</b><br>
  Um programa de 2 MB que abre na hora, nunca envia suas capturas para a internet e se atualiza sozinho, em silêncio.
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="docs/assets/download-msi-pt-BR.svg" alt="Baixar para Windows 10 e 11" width="260"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Implantacao-Corporativa-Intune-e-ADMX"><img src="docs/assets/download-admx-pt-BR.svg" alt="Para empresas: MSI, Intune e 53 políticas ADMX" width="260"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-PT"><img src="docs/assets/open-wiki-pt-BR.svg" alt="Abrir o manual na wiki" width="260"></a>
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/sesantanajr/Atlas-ScreenShot/build.yml?branch=main&style=flat-square&label=testes" alt="Testes automáticos"></a>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest"><img src="https://img.shields.io/github/v/release/sesantanajr/Atlas-ScreenShot?style=flat-square&color=4F6BF6&label=vers%C3%A3o" alt="Última versão"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/licen%C3%A7a-MIT-10B981?style=flat-square" alt="Licença MIT"></a>
</p>

## O que ele faz

- **Captura do jeito que você precisa.** Pressione `Print Screen` e clique em uma janela ou arraste uma área. Também captura uma tela, todas as telas, um círculo ou um contorno livre, com lupa e medidas em pixels.
- **Anota na hora.** Setas, formas, texto, passos numerados, marca-texto, foco de luz, régua, desfoque e **tarja**, que apaga de verdade o que está embaixo.
- **Lê textos e códigos.** Copie o texto de qualquer coisa na tela e leia QR Codes e códigos de barras, sem internet.
- **Apresenta bem.** O editor recorta e coloca a captura sobre um fundo, com margem, cantos arredondados e sombra.
- **Leva para onde você quiser.** Área de transferência, arquivo, arrastar para o Teams ou o e-mail, ou fixar sobre as outras janelas.
- **Fica fora do caminho.** Parado na bandeja, ocupa menos de 3 MB de memória privada. Sem conta, sem telemetria, sem nuvem.
- **Fala a sua língua.** Português, inglês e espanhol, à escolha na instalação ou na janela. Tema claro e escuro, contraste alto e leitor de tela.

<p align="center">
  <img src="docs/screenshots/pt-BR/capture.png" alt="Uma captura sendo anotada com seta, passos numerados, texto e tarja" width="94%">
</p>

<details>
<summary><b>Mais imagens</b></summary>
<br>

| | |
| --- | --- |
| **Janela principal**<br><img src="docs/screenshots/pt-BR/home-dark.png" alt="Janela principal, tema escuro"> | **Tema claro**<br><img src="docs/screenshots/pt-BR/home-light.png" alt="Janela principal, tema claro"> |
| **Editor com moldura**<br><img src="docs/screenshots/pt-BR/editor.png" alt="Editor com fundo e sombra"> | **Atalhos**<br><img src="docs/screenshots/pt-BR/shortcuts.png" alt="Página de atalhos"> |
| **Atualizações**<br><img src="docs/screenshots/pt-BR/updates.png" alt="Página de atualizações"> | **Políticas da empresa**<br><img src="docs/screenshots/pt-BR/organization.png" alt="Página com as políticas em vigor"> |
| **Atalhos decididos pela empresa**<br><img src="docs/screenshots/pt-BR/shortcuts-managed.png" alt="Página de atalhos com cadeados"> | **Políticas no Windows**<br><img src="docs/screenshots/pt-BR/gpedit-language.png" alt="Política de idioma no Editor de Política de Grupo"> |

</details>

## Instalação

Windows 11 (recomendado: 24H2 ou mais novo) ou Windows 10 (1809 ou mais novo), 64 bits. Não é preciso instalar mais nada.

| Opção | Administrador | Para quem |
| --- | --- | --- |
| **Instalador** `Atlas-ScreenShot-<versão>-x64.msi` | Uma vez, para instalar | A maioria das pessoas e as empresas |
| **Portátil** `Atlas-ScreenShot-<versão>-portable-x64.zip` | Não | Quem não pode instalar programas. Extraia e abra o `AtlasScreenShot.exe` |

As duas opções estão na [página da última versão](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest). Já usa o Atlas 1.x? Quase todas as versões [se atualizam sozinhas](docs/MIGRACAO-1X-PARA-2X.md), e suas preferências são mantidas.

**Instalação silenciosa**, como administrador:

```powershell
msiexec /i Atlas-ScreenShot-2.0.2-x64.msi /qn /norestart
```

Todas as opções do instalador estão em [Atualizações e instalação silenciosa](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Atualizacoes-e-Instalacao-Silenciosa).

**Conferir o download:** compare o resultado abaixo com a linha do arquivo em `SHA256SUMS.txt`, ou use `gh attestation verify Atlas-ScreenShot-2.0.2-x64.msi -R sesantanajr/Atlas-ScreenShot`.

```powershell
Get-FileHash .\Atlas-ScreenShot-2.0.2-x64.msi
```

## Atualizações silenciosas

O Atlas procura uma versão nova uma vez por dia. Quando encontra, espera você terminar o que está fazendo, instala sem janelas nem perguntas e volta para a bandeja. Cada pacote é conferido antes de ser usado e, se a instalação falhar, a versão anterior continua funcionando.

Prefere decidir? Em **Atualizações** escolha **Só avisar**, **Só quando eu verificar** ou **Nunca procurar**.

## Para empresas

- **MSI de 2 MB** com 25 opções de instalação, pronto para o Intune, com [scripts de instalação, detecção, saúde e correção](packaging/intune).
- **53 políticas** ADMX em português, inglês e espanhol. Elas travam a opção, e 36 também existem como valor padrão, que a pessoa pode mudar. Valem na hora.
- **Idioma:** fixo para todos, ou um idioma inicial que cada pessoa pode mudar.
- **Print Screen sempre com o Atlas:** se alguém devolver a tecla à Ferramenta de Captura, o Atlas a toma de volta.
- **Sempre ativo:** impede sair, reabre se for encerrado e dificulta o fim da tarefa, em dois níveis.
- **Proteção de dados:** só área de transferência, marca d'água obrigatória, sem OCR, sem QR, sem fixar.
- **Sua marca:** nome, logotipo e botão de suporte.

| Para | Leia |
| --- | --- |
| Instalar pelo Intune | [Corporativo: Intune e ADMX](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Implantacao-Corporativa-Intune-e-ADMX) |
| Criar as políticas, com imagens de cada passo | [Políticas: passo a passo](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Politicas-Passo-a-Passo) |
| Saber o que cada política faz | [Referência de políticas](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Referencia-de-Politicas) |
| Revisar a segurança | [Proteção](docs/ENTERPRISE-HARDENING.md) (em inglês) |

## Atalhos

Todos podem ser trocados em **Atalhos**.

| Ação | Padrão |
| --- | --- |
| Capturar | `Print Screen` |
| Uma área | `Ctrl+Shift+S` |
| Uma janela | `Alt+Print Screen` |
| Uma tela | `Ctrl+Alt+Print Screen` |
| Todas as telas | `Ctrl+Print Screen` |
| Forma livre | `Ctrl+Shift+L` |
| Círculo | `Ctrl+Shift+C` |
| Repetir a última área | `Ctrl+Shift+R` |
| Capturar com atraso | `Ctrl+Shift+D` |
| Copiar texto da tela | `Ctrl+Shift+O` |
| Conta-gotas de cor | `Ctrl+Shift+P` |
| Abrir o Atlas | `Ctrl+Shift+A` |

## Documentação

| Para | Leia |
| --- | --- |
| Usar o programa | [Manual na wiki](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Inicio-PT) |
| Resolver um problema | [Problemas e perguntas frequentes](https://github.com/sesantanajr/Atlas-ScreenShot/wiki/Solucao-de-Problemas-e-FAQ) |
| Migrar da 1.x | [Da versão 1.x para a 2.0](docs/MIGRACAO-1X-PARA-2X.md) |
| Entender o código | [Arquitetura](docs/ARQUITETURA.md) e [por que Rust](docs/adr/0001-reescrita-em-rust.md) |
| Publicar uma versão | [Guia de publicação](docs/PUBLICACAO.md) |
| Ver o que mudou | [Notas das versões](CHANGELOG.md) |

## Compilar

Com o [Rust](https://rustup.rs) instalado:

```powershell
cargo run --package atlas-screenshot
```

O restante (testes, MSI, imagens) está em [CONTRIBUTING.md](CONTRIBUTING.md).

## Licença

[MIT](LICENSE), da [Jornada 365](https://jornada365.cloud). As licenças do que vai dentro do programa estão em [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). Encontrou uma falha de segurança? Veja a [política de segurança](SECURITY.md).
