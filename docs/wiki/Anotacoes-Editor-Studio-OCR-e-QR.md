<p align="center">
  <a href="Annotations-Studio-OCR-and-QR">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Modos-de-Captura-Anotaciones-y-Studio">🇪🇸 Español</a>
</p>

# Anotações, Editor Studio, OCR e QR Code

Assim que você solta o mouse para confirmar a seleção, a **Barra Flutuante Studio** aparece logo abaixo (ou acima) da captura com ícones vetoriais SVG e edição instantânea.

![Barra Flutuante Studio e Anotações](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/capture-editor.png)

---

## Linha 1 — Ferramentas de Anotação e Ações Inteligentes

### Foco e Privacidade (SkiaSharp Nativo)
- **Selecionar / Mover:** clique em qualquer seta, forma, passo ou texto já desenhado para reposicionar ou ajustar.
- **Esmaecer / Foco (*Spotlight*):** destaque uma ou mais áreas iluminadas enquanto escurece suavemente o restante da imagem — perfeito para manuais e apresentações.
- **Desfoque Gaussiano (`SkiaSharp`):** aplica desfoque Gaussiano real (`SKImageFilter.CreateBlur`) para ocultar senhas, chaves de API, e-mails e Tenant IDs.
- **Pixelizar (Mosaico):** oculta dados sensíveis em blocos de mosaico nítidos.

### Formas, Desenho e Régua em Pixels (`px`)
- **Seta, Retângulo, Elipse e Linha:** objetos vetoriais limpos com seleção de cor e 3 espessuras rápidas (**`S` / `M` / `L`**).
- **Régua / Medidor (`px`):** arraste entre quaisquer dois pontos para desenhar uma linha de medição arquitetural com a distância exata em pixels centralizada — ideal para revisões de UI/UX.
- **Caneta Livre e Marca-texto:** desenho suave à mão livre e destaque semitransparente.
- **Texto em Balão:** rótulos com alto contraste legíveis sobre qualquer fundo.

### Passos Sequenciais (`1, 2, 3...`) com Número Inicial Configurável
Clique no botão **`1·2`** para inserir marcadores numerados em sequência:
- Altere o número inicial **na hora** em **`Início #: - [ 6 ] +`** na Linha 2 (por exemplo, iniciar do **`3`** para gerar `3, 4, 5...` ao continuar um passo a passo em várias imagens!).
- Ao desfazer (`Ctrl+Z`), o contador retrocede automaticamente; clique em `↻` para voltar ao número inicial padrão.
- Você também pode ajustar o passo inicial diretamente no painel principal ou via política ADMX.

### Ações Inteligentes (Lado Direito da Barra)
- **Nova Área (`Ctrl+R`):** refaz a seleção sobre a mesma tela congelada.
- **Desfazer (`Ctrl+Z`) / Refazer (`Ctrl+Y`):** histórico completo de anotações.
- **OCR Nativo (`Windows.Media.Ocr`):** extrai textos diretamente em memória (**`< 60 ms`**, 100% offline, zero `powershell.exe`) e copia automaticamente para a área de transferência.
- **Leitor de QR Code / Código de Barras (`ZXing.Net`):** decodifica QR Codes, URLs e códigos de barras offline e copia o conteúdo para a área de transferência.
- **Fixar na Tela (`Pin`):** mantém a captura flutuando sempre no topo sobre outras janelas. Use a **roda do mouse** para ajustar a transparência, arraste para mover ou dê duplo clique para fechar.
- **Abrir no Editor Studio:** abre a janela completa do Editor Studio para aplicar fundos gradientes e acabamento visual.
- **Salvar (`Ctrl+S`) / Copiar (`Enter`):** salve em **PNG**, **WebP**, **JPEG** ou **BMP**, ou copie na hora.

---

## Linha 2 — Estilo Rápido e Acabamento

- **9 Cores Studio Curadas:** a cor ativa recebe anel branco luminoso.
- **Espessura (`S` · `M` · `L`):** alternância rápida em 1 clique.
- **Controle de Passos (`- [ # ] + ↻`):** ajuste imediato da numeração sequencial.
- **Moldura Studio:** envolve a imagem em cartão arredondado com sombra Skia realista e moldura suave.
- **Marca d'água:** aplica carimbo configurável (`{user} · {machine} · {date} {time}`).

---

## Editor Studio e Colar e Editar (`Ctrl+V`)

Precisa melhorar uma imagem que já está na sua área de transferência?
1. Abra o painel do Atlas ScreenShot e clique em **Colar e Editar** (ou pressione **`Ctrl+V`** no painel).
2. O **Atlas Studio Editor** abre com a faixa interativa **Fundo Studio**:
   - **7 Fundos Prontos:** `Nenhum`, `Obsidian`, `Aurora`, `Oceanic`, `Emerald`, `Sunset` e `Slate`
   - **Margem:** pílulas de `0`, `24`, `44` ou `68 px`
   - **Barra de janela:** adiciona os pontos de janela estilo estúdio no topo da imagem
   - **Exportação Moderna:** salve em **PNG**, **WebP** (arquivos menores e nítidos para web/docs), **JPEG** ou **BMP**.

### Próximo Passo
Configure atalhos, temas e atualizações em **[Atalhos, Configurações e Atualizações](Atalhos-Configuracoes-e-Atualizacoes)**.
