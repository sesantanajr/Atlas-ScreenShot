<p align="center">
  <a href="Capture-Modes-and-HUD">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Modos-de-Captura-y-HUD">🇪🇸 Español</a>
</p>

> [Início da wiki](Inicio-PT) › **Modos de captura e HUD**

# Modos de captura e HUD

Como iniciar uma captura, escolher o modo e ajustar a área antes de soltar o mouse.

Pressione **`PrintScreen`**. O Atlas congela todos os monitores no tamanho real em pixels e mostra o **HUD de captura** no monitor onde está o cursor. Arraste para selecionar. Pressione `Esc` para cancelar a qualquer momento.

![HUD de captura com a lupa circular](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/capture-hud.png)

## Modos de captura

| Modo | Atalho padrão | O que faz |
| --- | --- | --- |
| Área retangular | `PrintScreen`, `Ctrl+Shift+S` | Arraste um retângulo. O `PrintScreen` usa o seu *modo de captura padrão*, que é Área retangular, a menos que você mude |
| Área circular | `Ctrl+Shift+C` | Círculo ou elipse com cantos transparentes. Segure `Shift` para um círculo perfeito |
| Forma livre (laço) | `Ctrl+Shift+L` | Desenhe qualquer contorno ao redor da área |
| Janela | `Alt+PrintScreen` | Passe o mouse sobre uma janela e clique. A captura usa a moldura visível da janela |
| Uma tela (monitor) | `Ctrl+Alt+PrintScreen` | Passe o mouse sobre o monitor que você quer e clique |
| Todas as telas | `Ctrl+PrintScreen` | Todos os monitores em uma única imagem |
| Última área | `Ctrl+Shift+R`, ou `R` no HUD | Captura de novo as coordenadas exatas da sua região anterior |
| Captura com atraso | `Ctrl+Shift+D` | Modo padrão depois de uma contagem de pelo menos 3 segundos. Use para abrir menus e dicas de tela antes |
| OCR direto | `Ctrl+Shift+O` | Arraste sobre um texto para copiá-lo para a área de transferência. Veja [OCR](Anotacoes-Editor-Studio-OCR-e-QR#ocr-e-qr) |
| Conta-gotas de cor | `Ctrl+Shift+P` | Clique para copiar o `#HEX`, clique com o botão direito para copiar `rgb(r, g, b)`, `Esc` para cancelar |

Todos os atalhos podem ser mudados na aba **Atalhos** ([detalhes](Atalhos-Configuracoes-e-Atualizacoes#atalhos)).

## O HUD

| Controle | Para que serve |
| --- | --- |
| Botões de modo: Área, Círculo, Laço, Janela, Tela, Todas | Troque de modo sem sair da captura. As teclas `1` a `6` fazem o mesmo, nessa ordem |
| Botão OCR | Muda para o OCR direto. Tecla `O` |
| Botão de atraso | Clique para alternar o atraso `0s` → `3s` → `5s` → `0s` |
| Conta-gotas | Copia a cor `#HEX` sob o cursor. Tecla `C` |
| Fechar | Cancela a captura. Tecla `Esc` |

Outras teclas do HUD: `R` seleciona a última área, `L` mostra ou oculta a lupa, `G` mostra ou oculta as linhas guia de alinhamento. A lupa e as linhas guia também podem ser desativadas em Ajustes › Identidade, Bandeja e HUD.

## Dicas de precisão

| Para... | Faça isto |
| --- | --- |
| Mover a seleção enquanto arrasta | Segure `Espaço` |
| Obter um quadrado ou círculo perfeito | Segure `Shift` enquanto arrasta |
| Copiar a cor sob o cursor | Pressione `C` |
| Copiar na hora ao soltar | Segure `Ctrl` ao soltar o mouse |
| Abrir a barra de anotações mesmo que o seu fluxo pule essa etapa | Segure `Alt` ao soltar o mouse |
| Redimensionar depois de selecionar | Arraste uma das 8 alças (não vale para Círculo e Laço) |
| Mover a seleção depois de selecionar | Segure `Alt` e arraste |
| Ajustar em 1 px ou 10 px | Setas, ou `Ctrl` + setas |
| Redimensionar pelo teclado | `Shift` + setas |
| Recomeçar a seleção na mesma tela congelada | `Ctrl+R` |

A lupa é um magnificador circular de 132 × 132 que mostra a cor `#HEX` e as coordenadas do ponteiro.

## O que acontece ao soltar o mouse

Depende do seu **fluxo pós-captura**. Escolha na aba Capturar (linha **Fluxo:**) ou em Ajustes.

| Fluxo | Resultado |
| --- | --- |
| Anotar (padrão) | A barra de anotações abre ao lado da seleção |
| Copiar | Copia a imagem para a área de transferência |
| Salvar | Salva na sua pasta de salvamento e copia |
| Studio | Abre a imagem no [editor Studio](Anotacoes-Editor-Studio-OCR-e-QR#editor-studio) |

`Ctrl` ao soltar sempre copia na hora. `Alt` ao soltar sempre abre a barra de anotações. O fluxo *Salvar* fica oculto quando uma política bloqueia o salvamento em disco.

## Vários monitores e escalas diferentes

O Atlas reconhece o DPI de cada monitor. Ele lê cada monitor no tamanho de pixels dele, então uma tela de notebook a 150% ao lado de um monitor externo a 100% gera capturas nítidas. A opção *Incluir o ponteiro do mouse na captura* (**Cursor** na aba Capturar) adiciona o ponteiro às capturas.

---

| Anterior | Início | Próximo |
| :--- | :---: | ---: |
| [← Primeiros passos e instalação](Instalacao-e-Primeiros-Passos) | [Início da wiki](Inicio-PT) | [Anotações, Studio, OCR e QR →](Anotacoes-Editor-Studio-OCR-e-QR) |
