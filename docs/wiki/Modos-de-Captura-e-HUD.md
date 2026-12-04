<p align="center">
  <a href="Capture-Modes-and-HUD">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Modos-de-Captura-Anotaciones-y-Studio">🇪🇸 Español</a>
</p>

# Modos de Captura e HUD Mica-Glass

Ao pressionar **`PrintScreen`** (ou clicar em **Nova Captura** no painel principal), o Atlas ScreenShot congela toda a área de trabalho em resolução física 1:1 e exibe a barra flutuante **Mica-Glass Command Dock**.

![HUD Mica-Glass e Lupa Óptica Circular](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/capture-hud.png)

---

## Conhecendo a Barra Flutuante de Pré-Seleção

No topo do monitor ativo, o HUD oferece acesso instantâneo sem sair da tela:

1. **Pílulas de Modo:** alterne na hora entre **Área**, **Círculo**, **Laço**, **Janela**, **Tela** e **Todas**.
2. **Chip de Atraso ao Vivo (`⏱ 0s`):** clique direto no HUD para alternar entre **`0s`**, **`3s`** e **`5s`** sem precisar abrir as Configurações.
3. **Conta-gotas:** copia a cor `#HEX` sob o cursor para a área de transferência (mesmo efeito da tecla **`C`**).
4. **Fechar (`×` / `Esc`):** cancela a captura imediatamente.
5. **Pílula de Dicas Separada:** exibe atalhos úteis discretamente abaixo da barra.

---

## Os 6 Modos de Captura + Conta-gotas de Cor

| Modo | Atalho Padrão | Melhor Uso |
| --- | --- | --- |
| **Área Retangular (`Region`)** | `PrintScreen` / `Ctrl+Shift+S` | Capturas do dia a dia com lupa circular, guias de alinhamento e 8 alças circulares |
| **Área Circular / Elíptica (`Circular`)** | `Ctrl+Shift+C` | Recortes circulares com fundo PNG transparente (segure **`Shift`** para círculo perfeito) |
| **Forma Livre (`Freeform`)** | HUD / Painel | Desenhar contornos livres ao redor de qualquer elemento irregular |
| **Janela (`Window`)** | `Alt+PrintScreen` | Detecta automaticamente a janela sob o cursor com bordas DWM limpas (sem sobra de sombra) |
| **Uma Tela / Monitor (`Monitor`)** | `Ctrl+Alt+PrintScreen` | Captura um monitor inteiro; em setups com 2+ telas, basta apontar o mouse para o monitor desejado e clicar |
| **Todas as Telas (`FullScreen`)** | `Ctrl+PrintScreen` | Captura toda a área virtual em setups multi-monitor |
| **Conta-gotas de Cor** | `Ctrl+Shift+P` | Lupa óptica circular `140×140`: **clique esquerdo** copia `#HEX`, **clique direito** copia `rgb(r, g, b)` |

---

## Dicas Profissionais durante a Seleção

- **Lupa Óptica Circular (`132×132`):** amplia os pixels sob o cursor com miras de duplo contraste (visíveis tanto em fundos brancos quanto pretos) e cápsula `#HEX · X, Y`.
- **Guias de Alinhamento Tracejadas:** linhas horizontais e verticais sutis percorrem o monitor ativo para alinhar cantos com precisão de pixel.
- **Segure `Espaço` ao Arrastar:** começou a seleção ligeiramente fora do lugar? Sem soltar o mouse, segure **`Espaço`** e mova o quadro inteiro antes de soltar!
- **Segure `Shift` ao Arrastar:** trava proporção **1:1** (quadrado perfeito ou círculo perfeito).
- **Pressione `C`:** copia imediatamente o código `#HEX` do pixel central.
- **Errou a área? Pressione `Ctrl+R`:** reabre a seleção sobre a mesma imagem congelada.

---

## Multi-Monitor e DPI Misto (Zero Distorção)

O motor Per-Monitor V2 DPI (`EnumDisplayMonitors` + `BitBlt` por monitor + `SetWindowPos`) garante captura 1:1 mesmo combinando escalas diferentes (ex.: notebook em 150% + monitor externo em 100%). A barra superior, a lupa e a barra de anotações sempre permanecem inteiras dentro do monitor onde o cursor está — nunca cortadas entre duas telas.

### Próximo Passo
Domine todas as ferramentas de edição em **[Anotações, Editor Studio, OCR e QR Code](Anotacoes-Editor-Studio-OCR-e-QR)**.
