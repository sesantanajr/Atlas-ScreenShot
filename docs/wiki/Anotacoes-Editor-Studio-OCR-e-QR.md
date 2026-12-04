<p align="center">
  <a href="Annotations-Studio-OCR-and-QR">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Anotaciones-Editor-Studio-OCR-y-QR">🇪🇸 Español</a>
</p>

> [Início da Wiki](Inicio-PT) › **Capítulo 3: Anotações, Editor Studio, OCR e QR Code**

# 3. Anotações, Editor Studio, OCR e QR Code

Ao soltar o mouse após selecionar a área, surge a **Barra Flutuante Studio** — equipada com ícones vetoriais SVG, processamento nativo **SkiaSharp**, **OCR WinRT offline** e leitor de **QR Code (`ZXing.Net`)**.

![Barra Flutuante Studio e Anotações](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/capture-editor.png)

---

## Linha 1 — Ferramentas de Anotação e Ações Inteligentes

### Foco e Privacidade (SkiaSharp Nativo)
- **Selecionar / Mover:** clique em qualquer seta, forma, passo ou rótulo já criado para mover ou ajustar.
- **Esmaecer / Foco (*Spotlight*):** desenhe uma ou mais regiões iluminadas enquanto escurece suavemente todo o entorno.
- **Desfoque Gaussiano (`SkiaSharp`):** aplica `SKImageFilter.CreateBlur` real para ocultar chaves de API, senhas, Tenant IDs e dados pessoais.
- **Pixelizar (Mosaico):** ofuscação nítida em blocos de mosaico.

### Desenho Vetorial e Régua de Pixels (`px`)
- **Seta, Retângulo, Elipse e Linha:** objetos vetoriais em 9 cores curadas e 3 espessuras rápidas (**`S` / `M` / `L`**).
- **Régua Arquitetural (`Measure`):** arraste entre dois elementos para exibir a distância exata em pixels com marcas laterais e selo central **`px`** — excelente para revisões de UI/UX.
- **Caneta Livre, Marca-texto e Texto em Balão:** traço suave, destaque semitransparente e rótulos de alto contraste.

### Passos Sequenciais (`1, 2, 3...`) com Início Configurável
Clique em **`1·2`** para marcar etapas numeradas em sequência:
- Escolha qualquer número inicial na hora em **`Início #: - [ 6 ] +`** na Linha 2 (por exemplo, iniciar do **`3`** para produzir `3, 4, 5...` na continuação de um tutorial).
- Ao desfazer (`Ctrl+Z`), o contador volta automaticamente; clique em **`↻`** para restaurar o número inicial padrão.

> [!IMPORTANT]
> **Inteligência 100% Offline:** Tanto o **OCR** (`Windows.Media.Ocr`, `< 60 ms`, zero `powershell.exe`) quanto o **Leitor de QR / Códigos de Barras** (`ZXing.Net`) rodam inteiramente em memória local — nenhuma imagem sai do seu computador.

### Ações Inteligentes (Lado Direito)
- **Nova Área (`Ctrl+R`)** · **Desfazer (`Ctrl+Z`)** · **Refazer (`Ctrl+Y`)**
- **OCR:** extrai todo texto legível direto para a área de transferência.
- **QR Code:** decodifica QR Codes, URLs e códigos de barras offline copiando o resultado.
- **Fixar na Tela (`Pin`):** mantém a captura flutuando sempre no topo (gire a **roda do mouse** para opacidade, arraste para mover, duplo clique fecha).
- **Editor Studio:** abre a janela completa do Studio Editor.
- **Salvar (`Ctrl+S`)** (`PNG`, `WebP`, `JPEG`, `BMP`) · **Copiar (`Enter`)** · **Cancelar (`Esc`)**

---

## Atlas Studio sem Bordas, OCR Direto (`Ctrl+Shift+O`) e Colar (`Ctrl+V`)

<p align="center">
  <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/studio-editor.png" alt="Atlas Studio sem Bordas com Fundo Aurora e Painel OCR Inline" width="100%">
</p>

> [!TIP]
> Precisa copiar texto de uma imagem, vídeo ou janela bloqueada? Pressione **`Ctrl+Shift+O`** (ou clique em **OCR Tela** no Hub / botão **OCR** no HUD) e arraste sobre o texto para copiá-lo em `< 60 ms` offline! Já copiou uma imagem? Pressione **`Ctrl+V`** no Hub para editá-la direto no **Atlas Studio**!

No Atlas Studio sem bordas, use a faixa interativa **Fundo Studio**, o zoom (`- / 100% / +`) e o painel **OCR/QR inline** (sem janelas popup bloqueantes):

| Recurso | Opções |
| --- | --- |
| **Fundos Gradientes** | `Nenhum`, `Obsidian`, `Aurora`, `Oceanic`, `Emerald`, `Sunset`, `Slate` (padrão configurável via ADMX) |
| **Margem (Padding)** | `0 px`, `24 px`, `44 px`, `68 px` |
| **Barra de Janela** | Pontos de janela estilo estúdio e sombra Skia realista |
| **Marca d'água** | Carimbo opcional ou via ADMX com `{company} · {user} · {machine} · {date} {time}` |
| **Exportação** | `PNG`, **`WebP`** (compressão moderna e leve), `JPEG`, `BMP` |

---

| Anterior | Início | Próximo |
| :--- | :---: | ---: |
| [← 2. Modos de Captura e HUD](Modos-de-Captura-e-HUD) | [Início da Wiki](Inicio-PT) | [4. Atalhos, Configurações e Atualizações →](Atalhos-Configuracoes-e-Atualizacoes) |
