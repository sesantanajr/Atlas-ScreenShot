<p align="center">
  <a href="Troubleshooting-and-FAQ">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Solucion-de-Problemas-y-FAQ">🇪🇸 Español</a>
</p>

> [Manual](Inicio-PT) › **Problemas e perguntas frequentes**

# Problemas e perguntas frequentes

## Problemas

### O Print Screen não abre o Atlas

1. Confira se o ícone do Atlas está ao lado do relógio. Se não estiver, abra o Atlas pelo menu Iniciar.
2. Em **Atalhos**, ligue **Capturar com a tecla Print Screen**. Se já estiver ligada e quem abre é a Ferramenta de Captura, desligue e ligue de novo: o Atlas toma a tecla de volta.
3. Clique em **Testar** e pressione a tecla.
   - Se aparecer `Win+Shift+S`, ligue **Capturar também com Win + Shift + S**.
   - Se aparecer outra tecla, use-a como atalho principal.
   - Se nada aparecer, a tecla é tratada pelo próprio notebook. Use `Ctrl+Shift+S` ou escolha **Notebook sem Print** em **Perfil do teclado**.

O OneDrive e outros programas de captura também disputam essa tecla. Desligue neles a opção de salvar capturas.

### O atalho não funciona em uma janela específica

O Windows não entrega teclas a programas comuns quando a janela ativa roda como administrador, nem na tela de permissão (UAC) ou de bloqueio. Clique em outra janela ou no ícone do Atlas e tente de novo.

### Nenhum texto é encontrado

- Selecione só o texto, com uma pequena margem, e amplie a página se as letras forem muito pequenas.
- O reconhecimento usa os idiomas do Windows. Em **Configurações › Hora e idioma › Idioma e região**, acrescente o idioma do texto.

### Não encontro as imagens

Por padrão, as capturas são copiadas, não salvas. Use `Ctrl+S` na captura, ou ligue **Preferências › Arquivos › Salvar automaticamente**. **Recentes › Abrir pasta** mostra onde ficam.

### Uma opção está bloqueada ou não consigo sair

Sua empresa definiu essa regra. A página **Organização** mostra quais são. Fale com o suporte de TI.

### A atualização não funciona

Abra **Atualizações** e clique em **Verificar agora** ou **Atualizar agora**: o motivo aparece ali.

- **Não foi possível verificar agora:** falta internet, ou o acesso ao GitHub está bloqueado.
- **O Windows pede a permissão de um administrador:** a tarefa que atualiza o Atlas não está disponível, ou quem instalou desligou as atualizações. Aceite, ou instale o MSI mais novo por cima.
- **"A versão… está pronta":** a cópia portátil nova já está no lugar e abre quando você fechar as janelas do Atlas. Clique em **Reiniciar o Atlas** para não esperar.
- **"A versão… já está instalada":** outro programa estava lendo o Atlas durante a instalação. Ela entra em uso quando você **reiniciar** o Windows. Até lá, a anterior continua funcionando.
- **"Atualizações gerenciadas pela sua organização":** sua empresa decide quando o Atlas muda de versão.
- **Parado em "Instalando a versão…" por um ou dois minutos:** acontece uma única vez, ao sair da 2.0.0, em computadores com muitos programas abertos. O Atlas volta sozinho.
- **Ainda está na 1.x?** Veja [Da versão 1.x para a 2](Atualizacoes-e-Instalacao-Silenciosa#da-versão-1x-para-a-2).

### Minhas preferências voltaram ao padrão

É um defeito da versão 1. Até a 1.2.6, acontecia sempre que o programa abria, inclusive durante a troca por uma versão nova. Na 1.2.7, uma vez, ao substituir uma anterior. A versão 2 mantém o que você escolher. Se a 1.2.7 guardou uma cópia das preferências antigas, tente recuperá-las:

1. Saia do Atlas pelo ícone ao lado do relógio.
2. Abra a pasta `%APPDATA%\AtlasScreenShot`.
3. Apague `settings.json` e troque o nome de `settings.unreadable.json` para `settings.json`.
4. Abra o Atlas. Se as opções continuarem no padrão, a cópia foi feita depois que a versão antiga as apagou.

### A janela diz que minhas preferências ainda não puderam ser lidas

O arquivo existe, mas outro programa está com ele, como uma cópia de segurança, ou ele fica em uma rede que ainda não respondeu. O Atlas tenta de novo sozinho e nada se perde: o que você mudar nesse tempo é mantido. Se o aviso não sair, veja se a pasta `%APPDATA%\AtlasScreenShot` abre no Explorador de Arquivos.

### A janela aparece em branco, piscando ou com cores estranhas

Pode ser o driver de vídeo. Para usar o desenho por software, execute isto, saia do Atlas e abra-o de novo:

```powershell
setx ATLAS_GRAPHICS software
```

Para voltar ao normal:

```powershell
[Environment]::SetEnvironmentVariable("ATLAS_GRAPHICS", $null, "User")
```

### As cores saem lavadas em um monitor HDR

É um limite conhecido: a captura usa cores comuns. Desligue o HDR em **Configurações › Sistema › Tela** quando a cor for importante.

### O antivírus bloqueou o Atlas

Programas novos que leem a tela e o teclado costumam gerar esse alerta. [Confira se o arquivo é o oficial](Instalacao-e-Primeiros-Passos#conferir-o-download), marque-o como permitido e envie uma amostra ao fabricante do antivírus como falso positivo.

### Voltar ao padrão

**Preferências › Sistema › Restaurar tudo**.

## Pedir ajuda

Em **Organização**, clique em **Copiar relatório** e cole o resultado em um [novo relato](https://github.com/sesantanajr/Atlas-ScreenShot/issues/new/choose). O relatório tem versões, opções e políticas; não tem imagens, textos capturados nem o seu nome. O arquivo `%LOCALAPPDATA%\AtlasScreenShot\Logs\atlas.log` guarda os erros.

Falhas de segurança não devem ser relatadas em público: siga a [política de segurança](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/SECURITY.md).

## Perguntas frequentes

### Como mudo o idioma?

Clique no nome do idioma, no canto de baixo da janela do Atlas, à esquerda. Ele muda na hora. Se houver um cadeado, a sua empresa escolheu o idioma.

### O Atlas envia minhas capturas para algum lugar?

Não. Captura, texto e códigos são processados no seu computador. O único acesso à internet é a consulta de versão nova, que você pode desligar.

### As capturas recentes ficam gravadas?

Não. Elas ficam na memória e somem quando o Atlas é encerrado, a não ser que você as salve. Há duas passagens rápidas pelo disco: quando o Atlas se atualiza, por um arquivo apagado logo depois, e quando você arrasta para outro programa uma captura que não salvou, por um PNG em `%TEMP%\AtlasScreenShot`, apagado na primeira vez que o Atlas abre depois de um dia. Onde a empresa impede salvar em disco, nenhuma das duas acontece.

### O que é aquele segundo processo do Atlas?

É o companheiro que reabre o Atlas quando a empresa pede proteção, ou quando você liga **Reabrir se for encerrado**. Sem isso, há um só processo.

### Por que a versão 2 é tão menor?

A versão 1 levava junto o .NET inteiro. A 2 foi reescrita em Rust e usa o que já existe no Windows. O instalador caiu de 62 MB para cerca de 2 MB.

### Posso voltar para a versão 1?

Sim. Desinstale a versão 2 e instale o MSI da 1.2.7. Se a remoção terminar com o código `3010`, reinicie o Windows antes de instalar. As preferências continuam. Desligue as atualizações automáticas, ou ela voltará para a 2.

### Funciona em Windows ARM ou de 32 bits?

No Windows 11 em ARM, sim: o programa é de 64 bits (x64) e roda pela emulação do próprio Windows. Cada versão é instalada e testada assim antes de sair. Em 32 bits, não.

### Funciona em Área de Trabalho Remota e VDI?

Sim. Sem placa de vídeo, o Atlas desenha por software sozinho.

---

| Anterior | Início | Próximo |
| :--- | :---: | ---: |
| [← Referência de políticas](Referencia-de-Politicas) | [Manual](Inicio-PT) | |
