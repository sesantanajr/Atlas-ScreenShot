<p align="center">
  <a href="Capture-Modes-and-HUD">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Modos-de-Captura-y-HUD">🇪🇸 Español</a>
</p>

> [Início da Wiki](Inicio-PT) › **Capítulo 2: Modos de Captura e HUD Mica-Glass**

# 2. Modos de Captura e HUD Mica-Glass

Ao pressionar **`PrintScreen`**, toda a área de trabalho é congelada em resolução física 1:1 e surge o **HUD Mica-Glass Command Dock** ancorado de forma limpa dentro do monitor onde o mouse está posicionado.

![HUD Mica-Glass e Lupa Óptica Circular](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/capture-hud.png)

---

## Anatomia da Barra Flutuante de Pré-Seleção

| Controle | Finalidade |
| --- | --- |
| **6 Pílulas de Modo + OCR** | Alternância instantânea entre **Área**, **Círculo**, **Laço**, **Janela**, **Tela**, **Todas** ou **OCR Direto** (`Ctrl+Shift+O`) |
| **Chip de Atraso ao Vivo (`⏱ 0s`)** | Clique direto no HUD para alternar **`0s` → `3s` → `5s` → `0s`** sem abrir as Configurações |
| **Ícone Conta-gotas** | Copia a cor `#HEX` ampliada na lupa circular (igual à tecla **`C`**) |
| **Fechar (`×` / `Esc`)** | Cancela a captura sem alterar sua área de transferência |
| **Pílula de Dicas Separada** | Exibe atalhos úteis em tempo real abaixo da barra principal |

---

## Os 6 Modos de Captura + Conta-gotas Dedicado

| Modo | Atalho Padrão | Melhor Uso |
| --- | --- | --- |
| **Área Retangular (`Region`)** | `PrintScreen` / `Ctrl+Shift+S` | Capturas diárias com lupa circular `132×132`, guias de alinhamento e 8 alças circulares |
| **Área Circular / Elíptica (`Circular`)** | `Ctrl+Shift+C` | Avatares, selos e recortes redondos com PNG transparente (segure **`Shift`** para círculo perfeito) |
| **Forma Livre (`Freeform`)** | `Ctrl+Shift+L` / Pílula HUD | Contornos à mão livre ao redor de elementos irregulares |
| **Repetir Última Área** | `Ctrl+Shift+R` / Tecla `R` no HUD | Reaplica instantaneamente as coordenadas exatas do último recorte |
| **Janela (`Window`)** | `Alt+PrintScreen` | Detecta automaticamente a janela sob o cursor com bordas DWM limpas (sem sobra de sombra) |
| **Uma Tela / Monitor (`Monitor`)** | `Ctrl+Alt+PrintScreen` | Captura um monitor inteiro; em setups com 2+ telas, aponte o mouse para o monitor desejado e clique |
| **Todas as Telas (`FullScreen`)** | `Ctrl+PrintScreen` | Captura toda a área de trabalho virtual multi-monitor |
| **OCR Direto na Tela** | `Ctrl+Shift+O` / Pílula `OCR` no HUD | Arraste sobre qualquer texto da tela para extrair e copiar offline diretamente na área de transferência |
| **Conta-gotas de Cor** | `Ctrl+Shift+P` | Lupa óptica circular dedicada `140×140`: **clique esquerdo** copia `#HEX`, **clique direito** copia `rgb(r, g, b)` |

---

## Truques Profissionais de Seleção

> [!TIP]
> **Segure `Espaço` enquanto arrasta** para mover o retângulo inteiro pela tela sem soltar o botão do mouse — ideal quando o canto inicial ficou alguns pixels fora do alvo!

- **Lupa Óptica Circular (`132×132`):** amplia os pixels sob o cursor com miras de duplo contraste (nítidas tanto sobre branco puro quanto sobre preto puro) e cápsula `#HEX · X, Y`.
- **Guias de Alinhamento Tracejadas:** linhas horizontais e verticais percorrem o monitor ativo para alinhar cantos com exatidão de pixel.
- **Segure `Shift` ao arrastar:** trava proporção **1:1** (quadrado perfeito ou círculo perfeito).
- **Pressione `C` antes de confirmar:** copia imediatamente o código `#HEX` do pixel central.
- **8 Alças Interativas Pós-Seleção e Ajuste Fino (`v1.2.3`):** após soltar o mouse, arraste qualquer uma das **8 alças circulares** para ajustar o recorte (as anotações já desenhadas mantêm o alinhamento!), segure **`Alt + Arraste`** para reposicionar o quadro ou use as **Setas** (`1px`) / **`Ctrl + Setas`** (`10px`) / **`Shift + Setas`** (redimensionar).
- **Aceleradores no HUD:** teclas `1–6` trocam o modo, `O` ativa OCR Direto, `R` repete a Última Área, `L` alterna a lupa, `G` alterna as linhas guia e `C` copia o `#HEX`.
- **Segure `Ctrl` ou `Alt` ao soltar o mouse:** substitua seu Fluxo Pós-Captura na hora — segure **`Ctrl`** para copiar imediatamente ou **`Alt`** para abrir a barra de anotações.
- **Pressione `Ctrl+R` após confirmar:** refaz a seleção sobre a mesma imagem congelada.

---

## Precisão Multi-Monitor com DPI Misto (Per-Monitor V2)

O Atlas ScreenShot enumera cada monitor com `EnumDisplayMonitors`, captura cada tela em resolução física via `CreateDC("DISPLAY")` e fixa a janela de sobreposição via `SetWindowPos`, bloqueando saltos de `WM_DPICHANGED`. Mesmo combinando um **notebook em 150%** com um **monitor externo em 100%**, as capturas mantêm proporção 1:1 e nenhuma barra fica dividida entre duas telas.

---

| Anterior | Início | Próximo |
| :--- | :---: | ---: |
| [← 1. Instalação e Primeiros Passos](Instalacao-e-Primeiros-Passos) | [Início da Wiki](Inicio-PT) | [3. Anotações, Studio, OCR e QR →](Anotacoes-Editor-Studio-OCR-e-QR) |
