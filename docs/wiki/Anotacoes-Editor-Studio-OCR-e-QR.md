<p align="center">
  <a href="Annotations-Studio-OCR-and-QR">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Anotaciones-Editor-Studio-OCR-y-QR">🇪🇸 Español</a>
</p>

> [Início da wiki](Inicio-PT) › **Anotações, Studio, OCR e QR**

# Anotações, Studio, OCR e QR

Marque uma captura, esconda dados privados, dê um acabamento profissional, copie o texto dela e leia QR Codes. O OCR e a leitura de QR funcionam offline: nenhuma imagem sai do seu PC.

## Barra de anotações

Depois de selecionar uma área, a barra de anotações aparece ao lado dela (quando o seu [fluxo pós-captura](Modos-de-Captura-e-HUD#o-que-acontece-ao-soltar-o-mouse) é *Anotar*, o padrão). Pressione a letra indicada abaixo para escolher uma ferramenta. As mesmas teclas valem no editor Studio.

![Barra de anotações](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/capture-editor.png)

| Tecla | Ferramenta | Observações |
| --- | --- | --- |
| `V` | Selecionar / Mover | Clique em um item para movê-lo ou redimensioná-lo. `Delete` ou `Backspace` remove |
| `A` | Seta | |
| `R` | Retângulo | |
| `E` | Elipse | |
| `L` | Linha | |
| `P` | Caneta livre | |
| `H` | Marca-texto | Marcador translúcido |
| `T` | Texto | |
| `S` | Marcadores de passos 1, 2, 3... | Selos numerados automaticamente. Defina o número inicial na barra (**Início #:**). O botão de reiniciar (**Reiniciar contagem**) recomeça a contagem |
| `M` | Régua | Arraste entre duas bordas para mostrar a distância em pixels |
| `D` | Esmaecer (foco) | Escurece tudo que fica fora das áreas que você desenhar |
| `B` | Desfocar | Desfoque gaussiano para esconder tokens, senhas e dados pessoais |
| `X` | Pixelizar | Mosaico em blocos, para o mesmo fim |
| `O` | OCR | Copia o texto encontrado na imagem |
| `Q` | QR / código de barras | Decodifica o código e copia o resultado |

Cores e espessura: escolha uma das cores da paleta e a espessura `S`, `M` ou `L`. Os padrões (cor, espessura, intensidade do desfoque, opacidade do esmaecimento, número inicial dos passos) ficam em **Ajustes › Captura e Estilo**. A intensidade do desfoque vai de 4 a 28 (padrão 14). A opacidade do esmaecimento vai de 20% a 85% (padrão 55%).

| Ação | Teclas |
| --- | --- |
| Desfazer / refazer | `Ctrl+Z` / `Ctrl+Y` |
| Copiar para a área de transferência | `Enter` (ou `Ctrl+C`) |
| Salvar | `Ctrl+S`. Formatos: PNG, WebP, JPEG, BMP |
| Selecionar uma nova área | `Ctrl+R` |
| Cancelar | `Esc` |

A barra também tem **Fixar na tela**, **Abrir no editor** e dois botões: **Moldura Studio** (uma moldura de apresentação com sombra) e **Marca d'água**.

## Editor Studio

O editor Studio é uma janela completa para uma imagem. Abra-o pela barra de anotações, pelo fluxo *Studio*, com **Editar** em uma captura recente, ou com `Ctrl+V` na aba Capturar para editar uma imagem que você já copiou (**Colar e Editar**).

![Editor Studio](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/studio-editor.png)

| Opção | Escolhas |
| --- | --- |
| Fundo Studio | Nenhum (limpo), Obsidian, Aurora, Oceanic, Emerald, Sunset, Slate. O padrão pode ser definido em Ajustes ou por política |
| Margem | 0, 24, 44 ou 68 px |
| Barra de janela | Adiciona os pontinhos de uma janela no topo |
| Marca d'água | Carimba um texto a partir de um modelo. Tokens: `{company}`, `{user}`, `{machine}`, `{date}`, `{time}`. Modelo padrão: `{user} · {machine} · {date} {time}`. Uma política pode torná-la obrigatória |
| Zoom | `Ctrl` + roda do mouse, ou os botões `-`, `100%` e `+` |
| Traço | `S`, `M`, `L` e as cores da barra de ferramentas |

Pressione `O` ou `Q` no Studio para abrir o **painel lateral de inspeção**. Ele mostra o texto ou o resultado do código sem atrapalhar o seu trabalho. `Esc` fecha o painel.

## OCR e QR

| | OCR | QR e códigos de barras |
| --- | --- | --- |
| Mecanismo | OCR nativo do Windows (`Windows.Media.Ocr`) | ZXing.Net |
| Onde | `Ctrl+Shift+O` na tela, o botão **OCR Tela** na aba Capturar, `O` em uma captura, no Studio ou em uma imagem fixada | `Q` em uma captura ou no Studio |
| Resultado | O texto é copiado para a área de transferência | O conteúdo decodificado é copiado para a área de transferência |
| Precisa de | Um pacote de idioma de OCR do Windows ([como conferir](Solucao-de-Problemas-e-FAQ#ocr-não-encontra-texto)) | Nada |
| Pode ser desativado por política | `DisableOcr` | `DisableQrScanner` |

Para copiar o texto de qualquer coisa na tela, pressione `Ctrl+Shift+O` e arraste sobre ele. Não há etapa de anotação.

## Fixar na tela

Fixa uma captura como um cartão pequeno que fica sempre por cima, útil como referência.

| Para... | Faça isto |
| --- | --- |
| Mover | Arraste |
| Mudar a opacidade (25% a 100%) | Roda do mouse |
| Dar zoom (50% a 250%) | `Ctrl` + roda do mouse |
| Copiar o texto da imagem | `O`, ou o menu do botão direito |
| Fechar | `Esc`, ou clique duplo |

O menu do botão direito também copia ou salva a imagem. *Salvar* fica oculto quando uma política bloqueia o salvamento em disco. A fixação pode ser desativada com `DisablePinToScreen`.

---

| Anterior | Início | Próximo |
| :--- | :---: | ---: |
| [← Modos de captura e HUD](Modos-de-Captura-e-HUD) | [Início da wiki](Inicio-PT) | [Atalhos e configurações →](Atalhos-Configuracoes-e-Atualizacoes) |
