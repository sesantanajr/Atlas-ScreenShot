<p align="center">
  <a href="Getting-Started-and-Installation">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Instalacion-y-Primeros-Pasos">🇪🇸 Español</a>
</p>

> [Manual](Inicio-PT) › **Primeiros passos**

# Primeiros passos

O Atlas funciona no Windows 11 (recomendado: 24H2 ou mais novo) e no Windows 10 (1809 ou mais novo), de 64 bits. Não é preciso instalar mais nada.

## Escolha como usar

| Opção | Administrador | Atualizações | Indicada para |
| --- | --- | --- | --- |
| [Instalador](#instalar) | Só para instalar | Silenciosas | A maioria das pessoas e as empresas |
| [Cópia portátil](#cópia-portátil) | Não | Silenciosas | Quem não pode instalar programas |

## Instalar

1. Na [página da última versão](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest), baixe o arquivo que termina em `-x64.msi`.
2. Abra-o e escolha o **seu idioma**: português, espanhol ou inglês. A instalação continua nele, e o Atlas também.
3. Escolha se o Atlas abre com o Windows e se cria um atalho na área de trabalho. O Windows pede a permissão de um administrador uma única vez.

Ao terminar, o Atlas fica ao lado do relógio, pronto para usar.

> [!NOTE]
> Se o Windows mostrar "O Windows protegeu o computador", o instalador ainda não tem assinatura digital reconhecida. [Confira o download](#conferir-o-download) e, se estiver certo, escolha **Mais informações › Executar assim mesmo**.

### Conferir o download

Compare o resultado deste comando com a linha do arquivo em `SHA256SUMS.txt`, na página da versão:

```powershell
Get-FileHash .\Atlas-ScreenShot-2.0.2-x64.msi
```

## Cópia portátil

1. Baixe o arquivo que termina em `-portable-x64.zip`.
2. Extraia o conteúdo para uma pasta sua, por exemplo em Documentos.
3. Abra o `AtlasScreenShot.exe`.

Para ter atalho no menu Iniciar e a entrada em Configurações › Aplicativos, sem pedir administrador, use **Organização › Instalar neste computador**.

## Já usa o Atlas 1.x?

Ele se atualiza para a versão 2 sozinho e mantém preferências e atalhos. Conforme a versão, o Windows pode pedir a permissão de um administrador uma última vez. Veja [o que esperar de cada versão](Atualizacoes-e-Instalacao-Silenciosa#da-versão-1x-para-a-2).

## Primeira captura

Pressione `Print Screen`. A tela escurece e a janela sob o ponteiro fica em destaque:

- **clique** para capturar a janela destacada;
- **arraste** para capturar uma área.

As ferramentas de anotação aparecem junto da seleção. `Enter` copia a imagem, e basta colar onde quiser.

![Captura com anotações](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/pt-BR/capture.png)

> [!TIP]
> Se o `Print Screen` abrir a Ferramenta de Captura do Windows ou não fizer nada, veja [O Print Screen não abre o Atlas](Solucao-de-Problemas-e-FAQ#o-print-screen-não-abre-o-atlas).

## Conhecer a janela principal

Clique com o botão direito no ícone ao lado do relógio e escolha **Abrir esta janela**, ou pressione `Ctrl+Shift+A`.

![Janela principal](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/pt-BR/home-dark.png)

| Página | Para quê |
| --- | --- |
| **Capturar** | Começar uma captura em qualquer modo e decidir o que acontece depois |
| **Recentes** | Editar, copiar, salvar, fixar ou arrastar as capturas desta sessão |
| **Atalhos** | Trocar as teclas e testar o teclado |
| **Preferências** | Arquivos, anotações, aparência e início com o Windows |
| **Atualizações** | Versão instalada e como atualizar |
| **Organização** | Políticas da empresa e diagnóstico |

O **idioma** e o tema claro ou escuro mudam na hora, no canto de baixo da janela, à esquerda.

Fechar a janela não encerra o Atlas: os atalhos continuam funcionando. Para encerrar, use **Sair do Atlas** no menu do ícone.

## Onde ficam os arquivos

| O quê | Onde |
| --- | --- |
| Imagens salvas | `Imagens\Atlas ScreenShot`, ou a pasta que você escolher |
| Preferências | `%APPDATA%\AtlasScreenShot\settings.json` |
| Registro de erros | `%LOCALAPPDATA%\AtlasScreenShot\Logs\atlas.log` |

As **capturas recentes ficam só na memória** e somem quando o Atlas é encerrado, a não ser que você as salve. Só ao arrastar uma delas para outro programa o Atlas cria um PNG, em `%TEMP%\AtlasScreenShot`, e o apaga na primeira vez que abre depois de um dia.

## Desinstalar

Em **Configurações › Aplicativos › Aplicativos instalados**, procure Atlas ScreenShot e escolha **Desinstalar**. A tecla `Print Screen` volta para o Windows. Suas imagens e preferências ficam; para apagar as preferências também, exclua a pasta `%APPDATA%\AtlasScreenShot`.

---

| Anterior | Início | Próximo |
| :--- | :---: | ---: |
| [← Início](Inicio-PT) | [Manual](Inicio-PT) | [Capturar a tela →](Modos-de-Captura-e-HUD) |
