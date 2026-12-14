<p align="center">
  <a href="Getting-Started-and-Installation">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Instalacion-y-Primeros-Pasos">🇪🇸 Español</a>
</p>

> [Início da wiki](Inicio-PT) › **Primeiros passos e instalação**

# Primeiros passos e instalação

Instale o Atlas ScreenShot, faça sua primeira captura e saiba onde ele guarda os arquivos.

## Requisitos

| | |
| --- | --- |
| Windows | Windows 10 versão 1809 ou mais recente, ou Windows 11. Apenas 64 bits (x64) |
| Runtime | Nada a instalar. O .NET 8 já vem junto |
| Internet | Opcional. Usada só para verificar atualizações no GitHub |
| OCR | Usa o mecanismo de OCR do Windows. É preciso ter ao menos um idioma de OCR do Windows instalado ([como conferir](Solucao-de-Problemas-e-FAQ#ocr-não-encontra-texto)) |
| Permissões | Portátil: um usuário padrão basta. MSI: administrador (prompt do UAC) |

## Escolha o tipo de instalação

| | MSI (recomendado) | ZIP portátil | Instalação por usuário |
| --- | --- | --- | --- |
| Onde | `C:\Program Files\Atlas ScreenShot`, para todos os usuários | Qualquer pasta que você escolher | `%LOCALAPPDATA%\Programs\Atlas ScreenShot`, só para você |
| Direitos de administrador | Sim | Não | Não |
| Arquivo | `Atlas-ScreenShot-1.2.7-x64.msi` | `Atlas-ScreenShot-1.2.7-portable-x64.zip` | Criada a partir do ZIP portátil com `--install` |
| Atualizações | Silenciosas, sem prompt do UAC (a partir da 1.2.7) | No próprio local, silenciosas | No próprio local, silenciosas |
| Modelos ADMX | Instalados em `Policies\` | [ZIP de ADMX](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-admx-policies.zip) à parte | ZIP de ADMX à parte |
| Como remover | Configurações › Aplicativos, ou `msiexec /x` | Apagar a pasta | Configurações › Aplicativos, ou `--uninstall` |

Na dúvida, use o MSI no seu próprio PC. Use o ZIP portátil quando você não pode instalar programas.

## Instalar com o MSI

<p>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.7/Atlas-ScreenShot-1.2.7-x64.msi"><img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-msi-pt-BR.svg" alt="Baixar o MSI do Atlas ScreenShot 1.2.7" width="290"></a>
</p>

1. Baixe o `Atlas-ScreenShot-1.2.7-x64.msi` (cerca de 65 MB) na [página de versões](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest).
2. Dê dois cliques nele e aprove o prompt do UAC.
3. No assistente, aceite a licença e escolha os recursos. **O assistente do MSI é sempre em português**, qualquer que seja o idioma do Windows. O app em si segue o seu idioma.

   | Recurso (como aparece) | O que significa | Padrão |
   | --- | --- | --- |
   | Atlas ScreenShot | O app e os modelos ADMX. Obrigatório | Ativado |
   | Iniciar automaticamente com o Windows | Abre o app oculto na bandeja quando você entra no Windows | Ativado |
   | Atalho na Área de Trabalho | Atalho na área de trabalho | Ativado |

4. Conclua o assistente. Deixe marcada a opção **Abrir e executar o Atlas ScreenShot agora** para abrir o app.

Para instalar sem nenhum assistente, veja [Atualizações e instalação silenciosa](Atualizacoes-e-Instalacao-Silenciosa#instalação-silenciosa).

> [!TIP]
> **Está atualizando, por exemplo de `1.2.6` para `1.2.7`?** Execute o novo MSI por cima do antigo, ou use `msiexec /i Atlas-ScreenShot-1.2.7-x64.msi /passive`. Suas configurações são mantidas. Se a versão antiga se atualizar sozinha para a 1.2.7, esse último passo ainda pode mostrar o prompt do UAC e uma janela do instalador. Veja [Atualizações e instalação silenciosa](Atualizacoes-e-Instalacao-Silenciosa#o-primeiro-salto-para-a-127).

### Conferir o download (opcional)

Cada versão tem um arquivo `SHA256SUMS.txt`. Compare o hash do seu arquivo com a linha correspondente:

```powershell
Get-FileHash .\Atlas-ScreenShot-1.2.7-x64.msi -Algorithm SHA256
```

Você também pode conferir a origem da compilação no GitHub com `gh attestation verify <arquivo> -R sesantanajr/Atlas-ScreenShot`.

## ZIP portátil

1. Baixe o `Atlas-ScreenShot-1.2.7-portable-x64.zip` e extraia em qualquer pasta.
2. Execute o `AtlasScreenShot.exe`. Não precisa de direitos de administrador. Deixe o `AtlasGuardian.exe` ao lado dele: só os [perfis de proteção](Implantacao-Corporativa-Intune-e-ADMX#perfis-de-proteção) o usam.
3. Opcional: instale só para o seu usuário.

   ```powershell
   AtlasScreenShot.exe --install            # janela de instalação pequena
   AtlasScreenShot.exe --install --silent   # sem janela
   ```

   Isso copia os dois programas para `%LOCALAPPDATA%\Programs\Atlas ScreenShot`, cria um atalho no menu Iniciar e uma entrada em Configurações › Aplicativos, e ativa o início com o Windows, a substituição do PrintScreen e as atualizações automáticas (a menos que uma política bloqueie). A janela de instalação também oferece um atalho na área de trabalho. A forma silenciosa não mostra janela e não cria esse atalho. Para desfazer, veja [Atualizações e instalação silenciosa](Atualizacoes-e-Instalacao-Silenciosa#instalação-e-desinstalação-por-usuário).

## Primeira execução

O Atlas ScreenShot fica na **bandeja do sistema**. Fechar a janela não encerra o app.

| Ação na bandeja | Resultado |
| --- | --- |
| Clique simples no ícone | Inicia uma captura. Em Ajustes › Identidade, Bandeja e HUD você pode trocar para abrir o painel, rodar OCR ou repetir a última área |
| Clique duplo | Abre a janela principal (o painel) |
| Clique com o botão direito | Menu: todos os modos de captura, repetir a última área, captura com atraso (2, 3, 5 ou 10 s), OCR de tela, conta-gotas de cor, abrir, configurações, verificar atualizações, sair |
| `PrintScreen` | Congela a tela e inicia o [HUD de captura](Modos-de-Captura-e-HUD) |

A janela principal tem cinco abas: **Capturar**, **Ajustes**, **Atalhos**, **Sistema** e **Sobre**.

Por padrão, o ícone da bandeja fica fora da área de ícones ocultos do Windows. Você pode desativar isso em Ajustes › Identidade, Bandeja e HUD.

> [!NOTE]
> Para assumir a tecla `PrintScreen`, o Atlas desativa a opção do Windows que abre a Ferramenta de Captura com essa tecla. Ele restaura o valor anterior quando você desativa "Substituir PrintScreen do Windows".

## Onde o Atlas guarda os arquivos

| O quê | Onde |
| --- | --- |
| Suas configurações | `%APPDATA%\AtlasScreenShot\settings.json`. Defina a variável de ambiente `ATLAS_SCREENSHOT_DATA` para usar outra pasta |
| Log de erros | `%APPDATA%\AtlasScreenShot\error.log` |
| Capturas salvas | `%USERPROFILE%\Pictures\Atlas ScreenShot` por padrão, quando o salvamento está ativo |
| Log do Guardian | `%LOCALAPPDATA%\AtlasScreenShot\Logs\resilience.log` |
| Downloads de atualização (portátil e por usuário) | `%LOCALAPPDATA%\AtlasScreenShot\Updates` |
| Padrões da máquina (MSI) | `HKLM\Software\AtlasScreenShot\Defaults` |
| Políticas | `HKLM` ou `HKCU`, em `Software\Policies\AtlasScreenShot` |

## Desinstalar

- **MSI:** Configurações › Aplicativos › Atlas ScreenShot › Desinstalar, ou `msiexec /x`. O seu `settings.json` continua no disco.
- **Portátil:** escolha **Sair** no menu da bandeja e apague a pasta.
- **Instalação por usuário:** Configurações › Aplicativos, ou `AtlasScreenShot.exe --uninstall`.

---

| Anterior | Início | Próximo |
| :--- | :---: | ---: |
| — | [Início da wiki](Inicio-PT) | [Modos de captura e HUD →](Modos-de-Captura-e-HUD) |
