<p align="center">
  <a href="Troubleshooting-and-FAQ">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Solucion-de-Problemas-y-FAQ">🇪🇸 Español</a>
</p>

> [Início da wiki](Inicio-PT) › **Problemas e perguntas frequentes**

# Problemas e perguntas frequentes

Encontre o seu sintoma e siga a correção.

| Sintoma | Vá para |
| --- | --- |
| O `Fn+Print` abre a Ferramenta de Captura ou não faz nada | [Fn+Print](#fnprint-abre-a-ferramenta-de-captura-ou-não-faz-nada) |
| O `PrintScreen` ainda faz outra coisa | [PrintScreen](#o-printscreen-ainda-faz-outra-coisa) |
| Um atalho não faz nada em algumas janelas | [Atalhos em algumas janelas](#um-atalho-não-faz-nada-em-algumas-janelas) |
| O OCR mostra "Nenhum texto legível" | [OCR](#ocr-não-encontra-texto) |
| O ícone da bandeja sumiu | [Ícone da bandeja](#o-ícone-da-bandeja-sumiu) |
| Nada é salvo em disco | [Salvamento](#as-capturas-não-são-salvas) |
| As configurações estão bloqueadas ou o app não fecha | [PCs gerenciados](#as-configurações-estão-bloqueadas-ou-o-app-não-fecha) |
| Uma atualização não instala | [Atualizações](#uma-atualização-não-instala) |
| O Windows avisa antes de executar o instalador | [SmartScreen](#o-windows-avisa-antes-de-executar-o-instalador) |
| Quero recomeçar dos padrões | [Redefinir](#voltar-aos-padrões) |

## Correções

### Fn+Print abre a Ferramenta de Captura ou não faz nada

Muitos notebooks enviam `Win+Shift+S` quando você pressiona `Fn+Print`, então o Windows recebe a tecla antes do Atlas.

1. Abra **Atalhos** e clique no perfil **Notebook (Fn+Print Híbrido)**. Isso ativa **Notebook moderno (interceptar Win+Shift+S)**.
2. Ainda nada? Clique em **Testar Tecla / Fn+Print** e pressione as teclas. Ele mostra exatamente o que o Windows recebe. Se não mostrar nada, o firmware do teclado trata essa tecla e nenhum app consegue vê-la. Use o perfil **Notebook (Ctrl+Shift+S / F12)**.
3. Para muitos PCs, defina a política `InterceptWinShiftS` ou a propriedade do MSI `INTERCEPTWINSHIFTS=1`. Veja [Corporativo](Implantacao-Corporativa-Intune-e-ADMX#catálogo-de-políticas).

### O PrintScreen ainda faz outra coisa

- Confira **Substituir PrintScreen do Windows** em Atalhos. Quando está ativado, o Atlas desativa a opção do Windows que abre a Ferramenta de Captura com o `PrintScreen`, e restaura essa opção se você desativar a substituição.
- Se o **OneDrive** estiver com a opção de salvar no OneDrive os prints que você captura ativada, ele pode tomar a tecla. Desative essa opção nas configurações do OneDrive.
- Outro programa pode estar usando o mesmo atalho (gravadores de tela, ferramentas de área de transferência). Feche-o, ou escolha outro atalho no Atlas.
- Ative **Forçar PrintScreen sempre ativo** se você definiu outro atalho principal e ainda quer que o `PrintScreen` capture.

### Um atalho não faz nada em algumas janelas

O Windows não repassa algumas teclas a nenhum app na área de trabalho segura (prompts do UAC, telas de entrada e de bloqueio). Os atalhos reservados do Windows e as teclas tratadas pelo firmware do notebook estão no mesmo grupo. O Atlas registra os atalhos no Windows (`RegisterHotKey`) e também observa o teclado com um gancho, então eles funcionam sobre quase todos os apps. Se um falhar só em um programa específico, esse programa pode estar capturando as teclas: tente outra combinação.

### OCR não encontra texto

O OCR usa o reconhecimento de texto do Windows. A mensagem é "Nenhum texto legível foi encontrado na imagem capturada."

1. Capture uma área maior, com texto mais nítido e de maior contraste.
2. Confirme que o Windows tem um idioma de OCR para o seu texto. O Atlas usa primeiro os idiomas do seu Windows e, depois, qualquer reconhecedor instalado. Liste os instalados no PowerShell:
   ```powershell
   Get-WindowsCapability -Online | Where-Object { $_.Name -like 'Language.OCR*' }
   ```
3. Adicione o idioma que falta em **Configurações › Hora e idioma › Idioma e região**. Escolha o idioma e os recursos opcionais dele (reconhecimento de texto), ou execute `Add-WindowsCapability -Online -Name <nome>` como administrador, com um nome da lista acima.

### O ícone da bandeja sumiu

O Windows pode mover ícones novos para a área de ícones ocultos. Arraste o ícone para a barra de tarefas. O Atlas pede ao Windows que o mantenha visível, e o `AlwaysShowTrayIcon` (ativado por padrão) e a política de mesmo nome fazem o mesmo em PCs gerenciados. Se você fechou o app na bandeja por engano, abra-o pelo menu Iniciar.

### As capturas não são salvas

Por padrão, o Atlas **copia** para a área de transferência e **não salva** em disco. Escolha **Salvar** na barra de captura ou no editor, ou ative **Salvar cada captura** em Ajustes. Se o botão Salvar não aparece, a sua organização pode ter ativado o modo somente área de transferência (`DisableSaveToDisk`).

### As configurações estão bloqueadas ou o app não fecha

O aviso "Gerenciado pela sua organização" significa que uma política controla aquela configuração. Fale com a equipe de TI. Para ver quais políticas estão ativas, abra **Sistema › Políticas Administrativas (ADMX / GPO)**. Se **Sair** foi trocado por "Protegido por política corporativa", um administrador ativou a proteção contra saída (veja [Perfis de proteção](Implantacao-Corporativa-Intune-e-ADMX#perfis-de-proteção)).

### Uma atualização não instala

1. Abra **Sistema** e leia a linha de status de **Atualização Automática pelo GitHub**. Em uma instalação MSI, ela também mostra o resultado da última atualização em segundo plano: quando funcionou, ou o motivo da falha.
2. Confira o modo de atualização. `NotifyOnly` e `ManualOnly` nunca instalam sozinhos, e `Disabled` (ou `EnableAutoUpdate` desligado) desativa as atualizações. Políticas podem definir isso. Veja [Atualizações e instalação silenciosa](Atualizacoes-e-Instalacao-Silenciosa#configurações-de-atualização).
3. O PC precisa de acesso HTTPS a `github.com` (ou ao seu `CustomUpdateUrl`). Confira o proxy e o firewall.
4. Uma atualização MSI em segundo plano só começa quando nenhuma janela do Atlas está aberta. Feche a janela principal, o editor e qualquer captura, e espere um minuto. Ou clique em **Atualizar agora**.
5. Depois da 1.2.7, o app volta à bandeja em cerca de um minuto. Se não voltar, abra-o pelo menu Iniciar e leia o resultado em `HKLM\Software\AtlasScreenShot\Updater` e os logs em `C:\Windows\System32\config\systemprofile\AppData\Local\AtlasScreenShot\Logs`.
6. Se o download falhou na conferência do SHA-256, o Atlas não tenta essa versão de novo por 24 horas. Baixe o MSI manualmente e compare o SHA-256 dele com o `SHA256SUMS.txt`.
7. A atualização da 1.2.6 ou anterior pode mostrar um prompt do UAC uma vez. Veja [o primeiro salto para a 1.2.7](Atualizacoes-e-Instalacao-Silenciosa#o-primeiro-salto-para-a-127).

### O Windows avisa antes de executar o instalador

O SmartScreen pode avisar sobre um arquivo baixado da internet, principalmente quando a versão não tem assinatura de código. Veja a [política de assinatura de código](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/CODE_SIGNING_POLICY.md). Baixe somente da [página de versões](https://github.com/sesantanajr/Atlas-ScreenShot/releases), compare o SHA-256 com o `SHA256SUMS.txt` e escolha **Mais informações › Executar assim mesmo**. Instalações enviadas pelo Intune com `msiexec /qn` não mostram nenhum prompt.

### Voltar aos padrões

Feche o Atlas (menu da bandeja › Sair), apague o `%APPDATA%\AtlasScreenShot\settings.json` e abra o app de novo. O botão **Restaurar padrões** em Atalhos redefine só os atalhos. As políticas não são afetadas.

## Logs e diagnóstico

| O quê | Onde |
| --- | --- |
| Configurações | `%APPDATA%\AtlasScreenShot\settings.json` |
| Log de erros | `%APPDATA%\AtlasScreenShot\error.log` |
| Log do Guardian | `%LOCALAPPDATA%\AtlasScreenShot\Logs\resilience.log` |
| Atualização MSI silenciosa (SYSTEM) | `C:\Windows\System32\config\systemprofile\AppData\Local\AtlasScreenShot\Logs` e `HKLM\Software\AtlasScreenShot\Updater` |
| Relatório de saúde (JSON) | `AtlasScreenShot.exe --status`, ou **Sistema › Copiar Diagnóstico** |
| Log do instalador | O caminho que você passa ao `msiexec /l*v` |

Ao relatar um problema, inclua a versão, a build do Windows e a saída de **Copiar Diagnóstico**.

## Perguntas frequentes

### O Atlas envia capturas ou telemetria?

Não. O Atlas não tem telemetria, análise de uso nem envio para a nuvem. O OCR e a leitura de QR rodam no seu PC. O único tráfego de rede é a verificação e o download de atualizações do GitHub, ou do endereço em `CustomUpdateUrl`, por HTTPS.

### Quais versões do Windows funcionam?

Windows 10 versão 1809 ou mais recente e Windows 11, 64 bits.

### Por que o MSI tem cerca de 65 MB?

Ele leva tudo junto: o runtime do .NET (para você não precisar instalar mais nada), o mecanismo de imagem para desfoque, WebP e exportação 1:1, o leitor de QR, o Guardian e os modelos ADMX.

### Precisa de direitos de administrador?

O MSI precisa, uma vez, porque instala em Program Files e registra as tarefas agendadas. O ZIP portátil e a instalação por usuário não precisam.

### Posso usar o Atlas sem instalar?

Sim. Extraia o ZIP portátil e execute o `AtlasScreenShot.exe`. Ele guarda as configurações em `%APPDATA%\AtlasScreenShot` e se atualiza na própria pasta.

### Como obtenho uma versão de pré-lançamento ou uma mais antiga?

O app instala só a versão estável mais recente, e não existe canal de atualização. Baixe qualquer versão na [página de versões](https://github.com/sesantanajr/Atlas-ScreenShot/releases) e instale manualmente.

### Onde relato um bug ou um problema de segurança?

Bugs e ideias: [issues do GitHub](https://github.com/sesantanajr/Atlas-ScreenShot/issues). Problemas de segurança: siga o [SECURITY.md](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/SECURITY.md) e não abra uma issue pública.

---

| Anterior | Início | Próximo |
| :--- | :---: | ---: |
| [← Corporativo: Intune e ADMX](Implantacao-Corporativa-Intune-e-ADMX) | [Início da wiki](Inicio-PT) | — |
