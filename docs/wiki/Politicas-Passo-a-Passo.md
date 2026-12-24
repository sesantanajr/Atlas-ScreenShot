<p align="center">
  <a href="Policies-Step-by-Step">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Directivas-Paso-a-Paso">🇪🇸 Español</a>
</p>

> [Manual](Inicio-PT) › [Corporativo](Implantacao-Corporativa-Intune-e-ADMX) › **Políticas: passo a passo**

# Políticas: passo a passo

Do arquivo baixado até a regra valendo no computador da pessoa. Escolha o caminho:

| Você administra com | Siga |
| --- | --- |
| Microsoft Intune | [Parte A](#parte-a-intune) |
| Política de Grupo, em um domínio ou em um só computador | [Parte B](#parte-b-política-de-grupo) |
| Outro MDM, ou Intune sem importar o modelo | [Parte C](#parte-c-oma-uri) |

Depois, [confira se chegou](#confira-se-chegou) e copie uma das [receitas](#receitas). O que cada política faz está na [referência](Referencia-de-Politicas).

## Antes de começar

1. Na [página da última versão](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest), baixe `Atlas-ScreenShot-<versão>-admx-policies.zip` e extraia. Você vai usar a pasta `admx`:

   | Arquivo | Para quê |
   | --- | --- |
   | `AtlasScreenShot.admx` | As políticas |
   | `en-US\AtlasScreenShot.adml` | Os textos em inglês, os únicos que o Intune aceita |
   | `pt-BR\AtlasScreenShot.adml` | Os textos em português, para a Política de Grupo |

2. Separe um grupo piloto, com poucos computadores.
3. O Atlas pode ser instalado antes ou depois das políticas: elas valem assim que as duas coisas estiverem no computador. Os valores padrão, que a pessoa pode mudar, precisam da versão 2.0.2 ou mais nova. As anteriores os ignoram.

### Computador ou usuário?

Cada política existe nos dois lugares. Na dúvida, use **computador**: vale para todos que entram nele, vence a do usuário e é a única que as [atualizações](#atualizações-sob-controle) seguem. Use **usuário** quando a regra é de uma equipe, em qualquer computador que ela use.

## Parte A: Intune

Você precisa da função **Gerenciador de Política e Perfis**. As telas de cada passo estão na [página da Microsoft](https://learn.microsoft.com/pt-br/intune/device-configuration/settings-catalog/import-custom-admx-templates).

### 1. Importe o modelo

1. Abra o [centro de administração do Intune](https://intune.microsoft.com).
2. Vá em **Dispositivos › Gerenciar dispositivos › Configuração**, abra a guia **Importar ADMX** e clique em **Importar**.
3. Em **Arquivo ADMX**, escolha `AtlasScreenShot.admx`.
4. Em **Arquivo ADML para o idioma padrão**, escolha o da pasta `en-US`.
5. Clique em **Avançar** e em **Criar**.
6. Clique em **Atualizar** até o status mostrar **Disponível**.

### 2. Crie o perfil

1. Em **Dispositivos › Gerenciar dispositivos › Configuração**, clique em **Criar › Nova política**.
2. Em **Plataforma**, escolha **Windows 10 e posteriores**. Em **Tipo de perfil**, escolha **Modelos › Modelos administrativos importados (versão prévia)**. Clique em **Criar**.
3. Dê um nome, por exemplo `Atlas ScreenShot: padrão da empresa`, e avance.
4. Em **Configurações**, abra **Configuração do Computador › Atlas ScreenShot**. Os nomes aparecem em inglês; a referência mostra os dois.
5. Abra uma política, marque **Habilitado**, preencha os campos e confirme. Os que dizem “opcional” podem ficar em branco. Comece por uma [receita](#receitas).
6. Em **Atribuições**, escolha o grupo piloto: de **dispositivos** para políticas do computador, de **usuários** para as do usuário.
7. Revise e clique em **Criar**.

### 3. Não espere a sincronização

O Intune avisa os computadores ligados e, fora isso, cada um consulta a cada 8 horas, mais ou menos. Para testar agora, no computador, abra **Configurações › Contas › Acessar trabalho ou escola**, clique na sua organização, em **Informações** e em **Sincronizar**.

### Quando sair um modelo novo

Os nomes e os valores das políticas nunca mudam, e o modelo antigo continua funcionando com o Atlas novo. Só troque o modelo se precisar de uma política nova. O Intune não substitui um modelo em uso: anote o que o perfil define, exclua o perfil, exclua o modelo, importe o novo e crie o perfil de novo. Faça tudo de uma vez: enquanto o perfil novo não chega, os computadores que sincronizam ficam sem as regras.

## Parte B: Política de Grupo

### Em um domínio

1. Copie `AtlasScreenShot.admx` e as pastas de idioma para o repositório central:

   ```text
   \\contoso.com\SYSVOL\contoso.com\Policies\PolicyDefinitions
   ```

   Se essa pasta não existir, não a crie só para o Atlas, porque o editor deixaria de mostrar os outros modelos. Copie para `C:\Windows\PolicyDefinitions` do computador em que você edita as políticas.
2. Abra o **Gerenciamento de Política de Grupo** (`gpmc.msc`), crie um objeto e vincule-o à unidade organizacional dos computadores.
3. Edite o objeto e abra **Configuração do Computador › Políticas › Modelos Administrativos › Atlas ScreenShot**.
4. Abra uma política, marque **Habilitado**, preencha os campos e clique em **OK**.

### Em um só computador

Serve para experimentar uma política antes de levá-la à empresa. Precisa do Windows Pro, Enterprise ou Education.

1. Abra o PowerShell como administrador. Os modelos já vêm com o Atlas:

   ```powershell
   Copy-Item "$env:ProgramFiles\Atlas ScreenShot\Policies\*" "$env:WINDIR\PolicyDefinitions" -Recurse -Force
   ```

2. Abra o editor:

   ```powershell
   gpedit.msc
   ```

3. Abra **Configuração do Computador › Modelos Administrativos › Atlas ScreenShot**.

   ![Pasta do Atlas ScreenShot no Editor de Política de Grupo Local](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/pt-BR/gpedit-folder.png)

4. Abra uma política, marque **Habilitado**, preencha os campos e clique em **OK**. O texto à direita diz o que muda em cada estado.

   ![Política Idioma do aplicativo habilitada com Português (Brasil)](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/pt-BR/gpedit-language.png)

Das 53 políticas, 36 também existem como valor padrão. Elas estão na pasta **Valores padrão (a pessoa pode mudar)**:

![Pasta Valores padrão no Editor de Política de Grupo Local](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/pt-BR/gpedit-defaults.png)

O Atlas aberto obedece na hora. Para não esperar em outro computador do domínio, execute nele `gpupdate /force`.

## Parte C: OMA-URI

Use quando a ferramenta não importa modelos. São um item para o modelo e um para cada política.

1. No Intune, em **Dispositivos › Gerenciar dispositivos › Configuração**, crie uma política para **Windows 10 e posteriores** com **Modelos › Personalizado**.
2. Acrescente o modelo:

   | Campo | Valor |
   | --- | --- |
   | Nome | `Atlas: modelo` |
   | OMA-URI | `./Device/Vendor/MSFT/Policy/ConfigOperations/ADMXInstall/AtlasScreenShot/Policy/AtlasScreenShotAdmx` |
   | Tipo de dados | Cadeia de caracteres |
   | Valor | Todo o conteúdo do arquivo `AtlasScreenShot.admx` |

3. Acrescente cada política. Na [referência](Referencia-de-Politicas), abra **Registro e OMA-URI** e copie o endereço e o valor. O tipo também é cadeia de caracteres.
4. Atribua ao grupo piloto.

Escreva sempre todos os campos da política. Se faltar um, o Windows recusa a política inteira. Um campo opcional em branco vai com `value=""`. Para uma política do usuário, troque `./Device` por `./User` no endereço dela; o do modelo não muda.

Antes de cada versão sair, os exemplos da referência são aplicados e removidos, um por um, no componente do Windows que recebe as ordens do Intune. A tela do Intune em si não faz parte desse teste: por isso o grupo piloto.

## Confira se chegou

No computador da pessoa, a página **Organização** do Atlas mostra as políticas em vigor, de onde veio cada uma e quais a pessoa pode mudar. No modo quiosque essa página não existe: use o diagnóstico.

![Página Organização com as políticas em vigor](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/pt-BR/organization.png)

O diagnóstico diz o mesmo em texto. Execute-o como a pessoa que está no computador: executado pelo sistema, ele só mostra as políticas do computador.

```powershell
& "$env:ProgramFiles\Atlas ScreenShot\AtlasScreenShot.exe" --status | Out-String
```

| Campo | O que diz |
| --- | --- |
| `activePolicyCount` | Valores que o Atlas está seguindo. Uma política com três campos conta três |
| `recommendedPolicyCount` | Quantos deles são padrão, que a pessoa pode mudar |
| `unknownPolicies` | Nomes que não existem, quase sempre por erro de digitação |
| `windowsOpensSnippingWithPrintScreen` | `true` se a tecla ainda abre a Ferramenta de Captura; `null` se ninguém nunca mudou essa opção do Windows |
| `protectionTaskEveryMinute` | `true` se o Windows confere a cada minuto se o Atlas está aberto |

O que o Windows gravou:

```powershell
Get-ItemProperty "HKLM:\Software\Policies\AtlasScreenShot", "HKLM:\Software\Policies\AtlasScreenShot\Recommended" -ErrorAction SilentlyContinue
```

## Receitas

Os nomes são os da pasta **Atlas ScreenShot**, com o nome do registro ao lado. Onde não há outra indicação, o estado é **Habilitado**.

### Idioma

| Quero | Política | Valor |
| --- | --- | --- |
| Um idioma fixo, que ninguém muda | Aparência e idioma › **Idioma do aplicativo** (`AppLanguage`) | O idioma |
| O idioma do Windows, sem que ninguém mude | A mesma | **Igual ao Windows** |
| Um idioma para começar, que a pessoa pode mudar | Valores padrão (a pessoa pode mudar) › Aparência e idioma › **Idioma do aplicativo** | O idioma |
| Que cada pessoa escolha | Nenhuma | |

Com o idioma fixo, a opção aparece com um cadeado, e `--language` é recusado. Ao retirar a política, volta o que a pessoa tinha escolhido.

### O Atlas como programa da tecla Print Screen

| Política | Valor | Para quê |
| --- | --- | --- |
| Captura e atalhos › **Print Screen sempre abre o Atlas** (`ForcePrintScreenKey`) | | A tecla é do Atlas. Se alguém ligar a Ferramenta de Captura em **Configurações › Acessibilidade › Teclado**, o Atlas desliga de novo |
| Captura e atalhos › **Capturar também com Win + Shift + S** (`InterceptWinShiftS`) | | A outra combinação da Ferramenta de Captura também abre o Atlas |
| Captura e atalhos › **Travar todos os atalhos** (`LockHotkeys`) | | Ninguém troca os atalhos no aplicativo |
| Início e arquivos › **Abrir com o Windows** (`StartWithWindows`) | | A tecla só funciona com o Atlas aberto |
| Manter o Atlas sempre ativo › **Perfil de proteção** (`ProtectionProfile`) | **2** | O Atlas não fecha |

![Política Print Screen sempre abre o Atlas habilitada](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/pt-BR/gpedit-enabled.png)

No Atlas da pessoa, as opções aparecem com um cadeado:

![Página Atalhos com a tecla Print Screen decidida pela empresa](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/pt-BR/shortcuts-managed.png)

Nenhuma política do próprio Windows precisa mudar, nem a **Tornar a tecla Print Screen acessível**: nos testes com o Windows 11 25H2, o Atlas abriu com ela em qualquer estado.

A Ferramenta de Captura continua instalada e abre pelo menu Iniciar. Se a sua empresa não a quer, remova o aplicativo **Ferramenta de Captura** com a sua ferramenta de gerenciamento.

### Ninguém fecha o Atlas

Em **Manter o Atlas sempre ativo**, habilite **Perfil de proteção** (`ProtectionProfile`) com o valor **2**.

- **Sair do Atlas** some do menu da bandeja, e o ícone fica sempre visível.
- Quem não é administrador recebe **Acesso negado** no Gerenciador de Tarefas.
- Se o Atlas for encerrado mesmo assim, ele volta em cerca de um segundo; se tudo for encerrado de uma vez, em até um minuto.
- Desligar o Windows, sair da conta e atualizar continuam normais.

Um administrador sempre consegue parar o Atlas: pode tirar a política ou desinstalar. Por isso a regra funciona quando as pessoas usam contas comuns.

### Proteger dados

Todas em **Anotações e proteção de dados**:

| Política | Valor | Para quê |
| --- | --- | --- |
| **Impedir salvar em disco** (`DisableSaveToDisk`) | | Só copiar |
| **Marca d'água em toda captura** (`EnforceWatermark`) | | Mostra de quem é a imagem |
| **Texto da marca d'água** (`WatermarkTemplate`) | `{user} · {machine} · {date} {time}` | |
| **Quantidade de capturas recentes** (`MaxHistoryItems`) | `0` | Nada fica na memória |
| **Desativar a leitura de texto (OCR)** (`DisableOcr`) | | Opcional |

### A marca da empresa

Em **Marca e interface**, habilite **Nome e logotipo da empresa** e **Botão de suporte**. O logotipo precisa estar em um disco do computador, em uma pasta que só administradores alterem.

### Atualizações sob controle

Em **Atualizações**, sempre na configuração do **computador**:

| Quero | Política | Valor |
| --- | --- | --- |
| Que o Atlas se atualize sozinho | Nenhuma | |
| Publicar cada versão pelo Intune | **Permitir atualizações pelo Atlas** (`EnableAutoUpdate`) | **Desabilitado** |
| Baixar de um servidor da empresa | **Outro endereço de atualização** (`CustomUpdateUrl`) | `https://…` |

## Se algo não funcionar

| O que você vê | O que fazer |
| --- | --- |
| O Intune recusa o modelo com erro de namespace | O modelo já foi importado. Veja [quando sair um modelo novo](#quando-sair-um-modelo-novo) |
| O modelo do Atlas não aparece no editor | O `.admx` precisa estar em `PolicyDefinitions`, e o `.adml`, na pasta do idioma. Feche e abra o editor |
| O perfil mostra erro em uma política OMA-URI | Falta um campo no valor, ou o número está fora do limite. Copie o exemplo da referência |
| O registro tem o valor, e o Atlas não obedece | Veja `unknownPolicies` no `--status` e a versão do Atlas |
| A pessoa consegue mudar o que deveria estar travado | A política está na pasta **Valores padrão**, ou **O que as políticas significam** está como valor padrão |
| O Atlas ainda pode ser fechado | A pessoa é administradora do computador, ou o perfil não é `2`. Com `1`, a tarefa pode ser finalizada, e o Atlas volta em até um minuto |
| O computador não recebeu nada do Intune | Sincronize e veja o relatório do perfil. No computador, abra o Visualizador de Eventos em **Logs de Aplicativos e Serviços › Microsoft › Windows › DeviceManagement-Enterprise-Diagnostics-Provider › Admin** |

---

| Anterior | Início | Próximo |
| :--- | :---: | ---: |
| [← Corporativo: Intune e ADMX](Implantacao-Corporativa-Intune-e-ADMX) | [Manual](Inicio-PT) | [Referência de políticas →](Referencia-de-Politicas) |
