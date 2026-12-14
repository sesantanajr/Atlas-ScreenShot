<p align="center">
  <a href="Shortcuts-Settings-and-Updates">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Atajos-Configuracion-y-Actualizaciones">🇪🇸 Español</a>
</p>

> [Início da wiki](Inicio-PT) › **Atalhos e configurações**

# Atalhos e configurações

Mude os atalhos globais, o comportamento padrão e a aparência do Atlas ScreenShot. As mudanças valem na hora. Não é preciso reiniciar.

## Atalhos

Abra a aba **Atalhos**. São 12 atalhos globais.

![Aba Atalhos](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/settings-hotkeys.png)

| Ação | Padrão |
| --- | --- |
| Captura principal (usa o seu modo de captura padrão) | `PrintScreen`. Em notebooks: também `Fn+Print` e `Shift+Print` |
| OCR direto (copiar texto da tela) | `Ctrl+Shift+O` |
| Área retangular | `Ctrl+Shift+S` |
| Área circular | `Ctrl+Shift+C` |
| Forma livre (laço) | `Ctrl+Shift+L` |
| Repetir a última área | `Ctrl+Shift+R` |
| Janela | `Alt+PrintScreen` |
| Um monitor | `Ctrl+Alt+PrintScreen` |
| Todos os monitores | `Ctrl+PrintScreen` |
| Captura com atraso | `Ctrl+Shift+D` |
| Conta-gotas de cor | `Ctrl+Shift+P` |
| Abrir o Atlas ScreenShot | `Ctrl+Shift+A` |

**Para mudar um atalho:** clique no campo dele e pressione a nova combinação. Pressione `Backspace` para limpar. Aparece um aviso se duas ações usarem a mesma combinação.

**Perfis rápidos** (botões acima da lista):

| Perfil | O que faz |
| --- | --- |
| Desktop (PrintScreen) | Volta todos os atalhos ao padrão. Para teclado completo |
| Notebook (Fn+Print Híbrido) | Mantém o `PrintScreen` como atalho principal e ativa as quatro opções abaixo, inclusive a interceptação do `Win+Shift+S`. Use quando o `Fn+Print` abre a Ferramenta de Captura do Windows ou não faz nada |
| Notebook (Ctrl+Shift+S / F12) | Ativa as mesmas quatro opções, torna o `Ctrl+Shift+S` o atalho principal, o `F12` a área retangular, e o `Ctrl+Shift+W`, `Ctrl+Shift+M` e `Ctrl+Shift+F` janela, monitor e todos os monitores. Para teclados sem uma tecla `PrintScreen` utilizável |

**Opções:**

| Opção | O que faz |
| --- | --- |
| Substituir PrintScreen do Windows | O Atlas toma a tecla do Windows (padrão: ativado) |
| Forçar PrintScreen sempre ativo | `PrintScreen` e `Fn+Print` capturam mesmo quando você define outro atalho principal |
| Notebook Fn+Print / Shift+Print / KeyUp | Compatibilidade estendida para notebooks: também aceita `Fn+Print`, `Shift+Print` e eventos de soltar a tecla (padrão: ativado) |
| Notebook moderno (interceptar Win+Shift+S) | Alguns notebooks enviam `Win+Shift+S` no lugar do `Fn+Print`. O Atlas captura isso (padrão: desativado) |

O botão **Testar Tecla / Fn+Print** mostra exatamente quais teclas o Windows recebe, o que ajuda quando uma tecla do notebook não faz nada. **Restaurar padrões** redefine somente os atalhos.

O Atlas registra os atalhos no Windows (`RegisterHotKey`) e também observa o teclado com um gancho de baixo nível. Ele não consegue sobrepor atalhos reservados do Windows, a área de trabalho segura (prompts do UAC, tela de entrada) nem teclas tratadas só pelo firmware do notebook. Veja [Problemas e perguntas frequentes](Solucao-de-Problemas-e-FAQ#fnprint-abre-a-ferramenta-de-captura-ou-não-faz-nada).

Durante uma captura, as teclas de anotação e as teclas do HUD estão em [Modos de captura e HUD](Modos-de-Captura-e-HUD#dicas-de-precisão) e [Anotações, Studio, OCR e QR](Anotacoes-Editor-Studio-OCR-e-QR#barra-de-anotações).

## Ajustes

A aba **Ajustes** tem duas subabas.

![Aba Ajustes](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/settings-capture.png)

### Captura e Estilo

| Configuração | Padrão |
| --- | --- |
| Modo de captura padrão para o atalho principal | Área retangular |
| Atraso antes de capturar | 0 s (de 0 a 30 s) |
| Incluir o ponteiro do mouse | Desativado |
| Depois da captura: Anotar, Copiar, Salvar ou Studio | Anotar |
| Copiar cada captura para a área de transferência | Ativado |
| Salvar cada captura na pasta de salvamento | Desativado |
| Pasta de salvamento | `%USERPROFILE%\Pictures\Atlas ScreenShot`. Variáveis de ambiente como `%OneDriveCommercial%` funcionam |
| Padrão do nome do arquivo | `Atlas_{date}_{time}_{seq}`. Tokens: `{company}`, `{user}`, `{machine}`, `{date}`, `{time}`, `{seq}` |
| Formato de imagem | PNG. Outros: WebP, JPEG, BMP |
| Qualidade de WebP e JPEG | 94 (de 50 a 100) |
| Padrões de anotação | Cor, espessura, número inicial dos passos, opacidade do esmaecimento, intensidade do desfoque, fundo Studio, moldura de apresentação |
| Marca d'água | Desativada. O modelo e os tokens estão em [Editor Studio](Anotacoes-Editor-Studio-OCR-e-QR#editor-studio) |
| Idioma | Automático (idioma do Windows). Também English, Português, Español. Os botões **PT / ES / EN** na barra superior trocam o idioma a qualquer momento |
| Tema | Seguir o tema do Windows. Também Escuro ou Claro. O botão de tema na barra superior alterna |
| Cor de destaque | `#4F6BF6`. Nove cores prontas ou qualquer `#RRGGBB` |
| Iniciar automaticamente com o Windows | Ativado |
| Iniciar minimizado na bandeja do sistema | Ativado |
| Manter ativo na bandeja ao fechar a janela | Ativado |
| Notificação ao copiar ou salvar capturas | Ativado |

### Identidade, Bandeja e HUD

| Configuração | Padrão |
| --- | --- |
| Nome da marca, subtítulo e logotipo (PNG, ICO ou JPG) | Vazios |
| Botão rápido (texto e URL: `https:`, `http:` ou `mailto:`) | Vazio |
| Clique simples no ícone da bandeja | Iniciar captura. Outras: abrir o painel, OCR direto, repetir a última área |
| Manter o ícone da bandeja sempre visível | Ativado |
| Mostrar a lupa e as linhas guia de alinhamento | Ativado |
| Som ao concluir a captura | Desativado |

As configurações bloqueadas pela sua organização mostram o aviso "Gerenciado pela sua organização" e não podem ser editadas. Veja [Corporativo](Implantacao-Corporativa-Intune-e-ADMX).

## Aba Sistema

| Cartão | O que tem |
| --- | --- |
| Atualização Automática pelo GitHub | Versão atual, chave liga/desliga, modo de atualização, intervalo de verificação e **Verificar atualizações agora**. Veja [Atualizações e instalação silenciosa](Atualizacoes-e-Instalacao-Silenciosa) |
| Segurança e Persistência (Anti-Encerramento) | Perfil de resiliência e opções. Veja [Perfis de proteção](Implantacao-Corporativa-Intune-e-ADMX#perfis-de-proteção) |
| Instalação e Diagnóstico | **Assistente Local** (a janela de instalação pequena) e **Copiar Diagnóstico** (o mesmo JSON do `--status`) |
| Políticas Administrativas (ADMX / GPO) | As políticas ativas neste PC, a origem e o valor de cada uma |

![Aba Sistema](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/updates-intune.png)

---

| Anterior | Início | Próximo |
| :--- | :---: | ---: |
| [← Anotações, Studio, OCR e QR](Anotacoes-Editor-Studio-OCR-e-QR) | [Início da wiki](Inicio-PT) | [Atualizações e instalação silenciosa →](Atualizacoes-e-Instalacao-Silenciosa) |
