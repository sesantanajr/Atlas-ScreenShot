<p align="center">
  <a href="Policy-Reference">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Referencia-de-Directivas">🇪🇸 Español</a>
</p>

> [Manual](Inicio-PT) › [Corporativo](Implantacao-Corporativa-Intune-e-ADMX) › **Referência de políticas**

# Referência de políticas

O que cada política do Atlas faz, o que acontece em cada estado e o que ela grava no registro. Para importar os modelos, criar o primeiro perfil e copiar receitas prontas, comece em [Políticas: passo a passo](Politicas-Passo-a-Passo).

## Como ler esta página

- **Habilitado, Desabilitado e Não configurado** são os estados que o Intune e o Editor de Política de Grupo mostram. Nas políticas com campos, Desabilitado é o mesmo que Não configurado.
- **No Intune** traz o nome em inglês, porque o Intune só aceita os textos em inglês de um modelo importado.
- **Também como padrão (✓)** quer dizer que existe uma segunda política com o mesmo nome, na pasta *Valores padrão (a pessoa pode mudar)*. Ela define como a opção vem, e a escolha da pessoa vale mais.
- **Registro e OMA-URI** traz um exemplo pronto para copiar. Nas políticas de ligar e desligar, use `/d 0` e `<disabled/>` para desabilitar.

## Onde os valores ficam

| | Obrigatório | Valor padrão |
| --- | --- | --- |
| Computador | `HKLM\Software\Policies\AtlasScreenShot` | `HKLM\Software\Policies\AtlasScreenShot\Recommended` |
| Usuário | `HKCU\Software\Policies\AtlasScreenShot` | `HKCU\Software\Policies\AtlasScreenShot\Recommended` |

O nome e o tipo do valor são os mesmos nas quatro chaves. Uma mudança vale na hora, sem reiniciar o Atlas.

## Quem decide cada opção

Vale o primeiro que estiver definido:

1. Política obrigatória do computador
2. Política obrigatória do usuário
3. Escolha da pessoa
4. Valor padrão do computador
5. Valor padrão do usuário
6. [Opções do instalador](Atualizacoes-e-Instalacao-Silenciosa#opções-do-instalador)
7. Como o Atlas vem

## Todas as políticas

<!-- policies -->

São 53 políticas. As 36 marcadas com ✓ também existem como valor padrão.

- [Regra geral](#regra-geral)
- [Captura e atalhos](#captura-e-atalhos)
- [Aparência e idioma](#aparência-e-idioma)
- [Início e arquivos](#início-e-arquivos)
- [Anotações e proteção de dados](#anotações-e-proteção-de-dados)
- [Atualizações](#atualizações)
- [Manter o Atlas sempre ativo](#manter-o-atlas-sempre-ativo)
- [Marca e interface](#marca-e-interface)

### Regra geral

#### O que as políticas significam

No Intune: **What the policies mean**.

Decide se as políticas desta pasta são obrigatórias. Para escolher opção por opção, deixe em Obrigatório e use também a pasta “Valores padrão (a pessoa pode mudar)”.

Com Valor padrão, continuam obrigatórios os atalhos, a proteção e o que não tem opção no programa, como impedir salvar em disco. Quem abre o Atlas pela primeira vez leva consigo os valores que pode mudar: eles ficam mesmo depois que a política sai.

| Opção (`PolicyEnforcementMode`) | Valor no registro |
| --- | --- |
| Obrigatório: a pessoa não muda o que a política define | `0` |
| Valor padrão: a pessoa pode mudar, menos atalhos, proteção e bloqueios | `1` |
| Quiosque: obrigatório, e a janela só mostra a página de captura | `2` |

**Não configurado:** Vale Obrigatório.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v PolicyEnforcementMode /t REG_DWORD /d 0 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot/Pol_PolicyEnforcementMode
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_PolicyEnforcementMode" value="0"/>
```

</details>

### Captura e atalhos

Tecla Print Screen, atalhos, modo de captura e o que acontece depois de capturar.

| Política | Valor no registro | Também como padrão |
| --- | --- | --- |
| [Print Screen sempre abre o Atlas](#print-screen-sempre-abre-o-atlas) | `ForcePrintScreenKey` | ✓ |
| [Capturar com a tecla Print Screen](#capturar-com-a-tecla-print-screen) | `ReplacePrintScreen` | ✓ |
| [Capturar também com Win + Shift + S](#capturar-também-com-win--shift--s) | `InterceptWinShiftS` | ✓ |
| [Compatibilidade da Print Screen com notebooks](#compatibilidade-da-print-screen-com-notebooks) | `AllowPrintScreenFallbacks` | ✓ |
| [Travar todos os atalhos](#travar-todos-os-atalhos) | `LockHotkeys` |  |
| [Atalho principal](#atalho-principal) | `PrimaryPrintHotkeyPreset`, `PrimaryPrintHotkey` | ✓ |
| [Atalhos de cada ação](#atalhos-de-cada-ação) | `RegionHotkey` + 10 | ✓ |
| [Modo de captura padrão](#modo-de-captura-padrão) | `DefaultCaptureMode` | ✓ |
| [Atraso antes da captura](#atraso-antes-da-captura) | `DefaultDelaySeconds` | ✓ |
| [O que acontece depois de selecionar](#o-que-acontece-depois-de-selecionar) | `PostCaptureWorkflow` | ✓ |
| [Incluir o ponteiro do mouse](#incluir-o-ponteiro-do-mouse) | `IncludeCursor` | ✓ |
| [Miniatura depois da captura](#miniatura-depois-da-captura) | `ShowNotifications` | ✓ |

#### Print Screen sempre abre o Atlas

No Intune: **Print Screen always opens Atlas**. Também existe como valor padrão, que a pessoa pode mudar.

A tecla Print Screen abre o Atlas mesmo quando o atalho principal é outro.

É a política que faz do Atlas o programa de captura do computador: a opção que devolve a tecla ao Windows fica travada, e o Atlas desliga de novo a captura do próprio Windows na tecla Print Screen se alguém a ligar em Configurações › Acessibilidade › Teclado.

| Estado | O que acontece |
| --- | --- |
| Habilitado | Print Screen é sempre do Atlas. |
| Desabilitado | Print Screen só abre o Atlas quando é o atalho principal ou quando a política “Capturar com a tecla Print Screen” está habilitada. |
| Não configurado | Cada pessoa decide. Vem desligado. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ForcePrintScreenKey /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_ForcePrintScreenKey
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_ForcePrintScreenKey_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

#### Capturar com a tecla Print Screen

No Intune: **Capture with the Print Screen key**. Também existe como valor padrão, que a pessoa pode mudar.

Decide quem responde à tecla Print Screen: o Atlas ou a Ferramenta de Captura do Windows.

| Estado | O que acontece |
| --- | --- |
| Habilitado | Print Screen abre o Atlas. |
| Desabilitado | Print Screen continua com o Windows. |
| Não configurado | Cada pessoa decide. Vem ligado. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ReplacePrintScreen /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_ReplacePrintScreen
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_ReplacePrintScreen_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

#### Capturar também com Win + Shift + S

No Intune: **Also capture with Win + Shift + S**. Também existe como valor padrão, que a pessoa pode mudar.

Win + Shift + S passa a abrir o Atlas no lugar da Ferramenta de Captura. Muitos notebooks enviam essa combinação quando a pessoa aperta Fn + Print.

| Estado | O que acontece |
| --- | --- |
| Habilitado | Win + Shift + S abre o Atlas. |
| Desabilitado | Win + Shift + S continua com o Windows. |
| Não configurado | Cada pessoa decide. Vem desligado. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v InterceptWinShiftS /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_InterceptWinShiftS
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_InterceptWinShiftS_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

#### Compatibilidade da Print Screen com notebooks

No Intune: **Print Screen compatibility with laptops**. Também existe como valor padrão, que a pessoa pode mudar.

Reconhece Fn + Print, Shift + Print e os teclados que só avisam o Windows quando a tecla é solta.

| Estado | O que acontece |
| --- | --- |
| Habilitado | Essas teclas também abrem o Atlas. |
| Desabilitado | Só a combinação exata abre o Atlas. |
| Não configurado | Cada pessoa decide. Vem ligado. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v AllowPrintScreenFallbacks /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_AllowPrintScreenFallbacks
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_AllowPrintScreenFallbacks_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

#### Travar todos os atalhos

No Intune: **Lock every shortcut**.

Ninguém troca os atalhos nem as opções da tecla Print Screen no aplicativo.

| Estado | O que acontece |
| --- | --- |
| Habilitado | Os atalhos ficam travados: valem os definidos por política e, nos demais, os que já estavam em uso. |
| Desabilitado | Cada pessoa escolhe os atalhos que nenhuma política define. |
| Não configurado | O mesmo que Desabilitado. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v LockHotkeys /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_LockHotkeys
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

#### Atalho principal

No Intune: **Main shortcut**. Também existe como valor padrão, que a pessoa pode mudar.

Combinação que abre a captura no modo padrão. Escolha na lista ou escreva outra no campo de texto, que vale mais do que a lista. Fn + Print Screen liga também a compatibilidade com notebooks e Win + Shift + S.

| Opção (`PrimaryPrintHotkeyPreset`) | Valor no registro |
| --- | --- |
| Print Screen (recomendado) | `PrintScreen` |
| Fn + Print Screen (notebooks) | `Fn+PrintScreen` |
| Ctrl + Shift + S | `Ctrl+Shift+S` |
| Ctrl + Shift + P | `Ctrl+Shift+P` |
| F12 | `F12` |
| F10 | `F10` |
| Alt + Print Screen | `Alt+PrintScreen` |
| Ctrl + Print Screen | `Ctrl+PrintScreen` |
| Shift + Print Screen | `Shift+PrintScreen` |
| Outra, escrita no campo abaixo | `Custom` |

| Campo | Valor no registro | Aceita | Vem com |
| --- | --- | --- | --- |
| Outra combinação (opcional, por exemplo Ctrl+Alt+K) | `PrimaryPrintHotkey` | texto de até 64 caracteres | em branco |

**Não configurado:** Cada pessoa decide. Vem com Print Screen.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v PrimaryPrintHotkeyPreset /t REG_SZ /d "Custom" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v PrimaryPrintHotkey /t REG_SZ /d "Ctrl+Alt+K" /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_PrimaryPrintHotkey
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_PrimaryPrintHotkey_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_PrimaryPrintHotkeyPreset" value="Custom"/>
<data id="El_PrimaryPrintHotkey" value="Ctrl+Alt+K"/>
```

</details>

#### Atalhos de cada ação

No Intune: **Shortcuts of each action**. Também existe como valor padrão, que a pessoa pode mudar.

Um campo para cada ação. Escreva as teclas em inglês, com o sinal de mais: Ctrl+Shift+S, Alt+PrintScreen, F9. Um campo em branco não define nada, e a pessoa continua escolhendo aquele atalho. None deixa a ação sem atalho.

| Campo | Valor no registro | Aceita | Vem com |
| --- | --- | --- | --- |
| Capturar uma área | `RegionHotkey` | texto de até 64 caracteres | `Ctrl+Shift+S` |
| Capturar em círculo | `CircularHotkey` | texto de até 64 caracteres | `Ctrl+Shift+C` |
| Capturar em forma livre | `FreeformHotkey` | texto de até 64 caracteres | `Ctrl+Shift+L` |
| Repetir a última área | `RepeatLastRegionHotkey` | texto de até 64 caracteres | `Ctrl+Shift+R` |
| Capturar uma janela | `WindowHotkey` | texto de até 64 caracteres | `Alt+PrintScreen` |
| Capturar uma tela | `MonitorHotkey` | texto de até 64 caracteres | `Ctrl+Alt+PrintScreen` |
| Capturar todas as telas | `FullScreenHotkey` | texto de até 64 caracteres | `Ctrl+PrintScreen` |
| Capturar com atraso | `DelayedCaptureHotkey` | texto de até 64 caracteres | `Ctrl+Shift+D` |
| Copiar texto da tela | `QuickOcrHotkey` | texto de até 64 caracteres | `Ctrl+Shift+O` |
| Conta-gotas de cor | `ColorPickerHotkey` | texto de até 64 caracteres | `Ctrl+Shift+P` |
| Abrir a janela do Atlas | `OpenAppHotkey` | texto de até 64 caracteres | `Ctrl+Shift+A` |

**Não configurado:** Cada pessoa decide. Vêm com os valores que já aparecem nos campos.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v RegionHotkey /t REG_SZ /d "Ctrl+Shift+S" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v CircularHotkey /t REG_SZ /d "Ctrl+Shift+C" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v FreeformHotkey /t REG_SZ /d "Ctrl+Shift+L" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v RepeatLastRegionHotkey /t REG_SZ /d "Ctrl+Shift+R" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v WindowHotkey /t REG_SZ /d "Alt+PrintScreen" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v MonitorHotkey /t REG_SZ /d "Ctrl+Alt+PrintScreen" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v FullScreenHotkey /t REG_SZ /d "Ctrl+PrintScreen" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DelayedCaptureHotkey /t REG_SZ /d "Ctrl+Shift+D" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v QuickOcrHotkey /t REG_SZ /d "Ctrl+Shift+O" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ColorPickerHotkey /t REG_SZ /d "Ctrl+Shift+P" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v OpenAppHotkey /t REG_SZ /d "Ctrl+Shift+A" /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_SecondaryHotkeys
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_SecondaryHotkeys_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_RegionHotkey" value="Ctrl+Shift+S"/>
<data id="El_CircularHotkey" value="Ctrl+Shift+C"/>
<data id="El_FreeformHotkey" value="Ctrl+Shift+L"/>
<data id="El_RepeatLastRegionHotkey" value="Ctrl+Shift+R"/>
<data id="El_WindowHotkey" value="Alt+PrintScreen"/>
<data id="El_MonitorHotkey" value="Ctrl+Alt+PrintScreen"/>
<data id="El_FullScreenHotkey" value="Ctrl+PrintScreen"/>
<data id="El_DelayedCaptureHotkey" value="Ctrl+Shift+D"/>
<data id="El_QuickOcrHotkey" value="Ctrl+Shift+O"/>
<data id="El_ColorPickerHotkey" value="Ctrl+Shift+P"/>
<data id="El_OpenAppHotkey" value="Ctrl+Shift+A"/>
```

</details>

#### Modo de captura padrão

No Intune: **Default capture mode**. Também existe como valor padrão, que a pessoa pode mudar.

Modo usado pelo atalho principal e pelo clique no ícone da bandeja.

| Opção (`DefaultCaptureMode`) | Valor no registro |
| --- | --- |
| Área | `Region` |
| Círculo | `Circular` |
| Janela | `Window` |
| Uma tela | `Monitor` |
| Todas as telas | `FullScreen` |
| Forma livre | `Freeform` |

**Não configurado:** Cada pessoa decide. Vem com Área.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultCaptureMode /t REG_SZ /d "Window" /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_DefaultCaptureMode
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_DefaultCaptureMode_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_DefaultCaptureMode" value="Window"/>
```

</details>

#### Atraso antes da captura

No Intune: **Delay before the capture**. Também existe como valor padrão, que a pessoa pode mudar.

Segundos de espera antes de cada captura, de 0 a 30. Dá tempo de abrir um menu que precisa aparecer na imagem.

| Campo | Valor no registro | Aceita | Vem com |
| --- | --- | --- | --- |
| Segundos (0 a 30) | `DefaultDelaySeconds` | número de 0 a 30 | `0` |

**Não configurado:** Cada pessoa decide. Vem com 0.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultDelaySeconds /t REG_DWORD /d 3 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_DefaultDelaySeconds
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_DefaultDelaySeconds_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_DefaultDelaySeconds" value="3"/>
```

</details>

#### O que acontece depois de selecionar

No Intune: **What happens after the selection**. Também existe como valor padrão, que a pessoa pode mudar.

O que o Atlas faz quando a pessoa solta o mouse.

| Opção (`PostCaptureWorkflow`) | Valor no registro |
| --- | --- |
| Mostrar as ferramentas de anotação | `Annotate` |
| Copiar e terminar | `QuickCopy` |
| Salvar, copiar e terminar | `QuickSaveAndCopy` |
| Abrir no editor | `OpenStudio` |

**Não configurado:** Cada pessoa decide. Vem com as ferramentas de anotação.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v PostCaptureWorkflow /t REG_SZ /d "QuickCopy" /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_PostCaptureWorkflow
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_PostCaptureWorkflow_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_PostCaptureWorkflow" value="QuickCopy"/>
```

</details>

#### Incluir o ponteiro do mouse

No Intune: **Include the mouse pointer**. Desde a versão 2.0.2. Também existe como valor padrão, que a pessoa pode mudar.

Desenha o ponteiro do mouse na imagem. Útil para tutoriais.

| Estado | O que acontece |
| --- | --- |
| Habilitado | O ponteiro aparece nas capturas. |
| Desabilitado | O ponteiro nunca aparece. |
| Não configurado | Cada pessoa decide. Vem desligado. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v IncludeCursor /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_IncludeCursor
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_IncludeCursor_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

#### Miniatura depois da captura

No Intune: **Thumbnail after the capture**. Desde a versão 2.0.2. Também existe como valor padrão, que a pessoa pode mudar.

Cartão no canto da tela para editar, arrastar, fixar ou abrir a pasta. Os avisos de erro aparecem sempre.

| Estado | O que acontece |
| --- | --- |
| Habilitado | O cartão aparece depois de cada captura. |
| Desabilitado | A captura termina sem aviso. |
| Não configurado | Cada pessoa decide. Vem ligado. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ShowNotifications /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_CaptureHotkeys/Pol_ShowNotifications
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_CaptureHotkeys_Recommended/Pol_ShowNotifications_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

### Aparência e idioma

Idioma, tema, cor de destaque e o que aparece durante a seleção.

| Política | Valor no registro | Também como padrão |
| --- | --- | --- |
| [Idioma do aplicativo](#idioma-do-aplicativo) | `AppLanguage` | ✓ |
| [Tema claro ou escuro](#tema-claro-ou-escuro) | `AppThemeMode` | ✓ |
| [Cor de destaque](#cor-de-destaque) | `ThemeAccentPreset`, `ThemeAccentColor` | ✓ |
| [Lupa durante a seleção](#lupa-durante-a-seleção) | `ShowMagnifierLoupe` | ✓ |
| [Linhas guia durante a seleção](#linhas-guia-durante-a-seleção) | `ShowCrosshairGuides` | ✓ |
| [Som ao capturar](#som-ao-capturar) | `PlayCaptureSound` | ✓ |
| [Fundo da moldura no editor](#fundo-da-moldura-no-editor) | `DefaultStudioBackdrop` | ✓ |

#### Idioma do aplicativo

No Intune: **Language of the application**. Também existe como valor padrão, que a pessoa pode mudar.

Idioma das janelas, dos menus e das mensagens do Atlas.

| Opção (`AppLanguage`) | Valor no registro |
| --- | --- |
| Igual ao Windows | `Auto` |
| Português (Brasil) | `pt-BR` |
| Espanhol | `es-ES` |
| Inglês | `en-US` |

**Não configurado:** Cada pessoa decide. Vem igual ao idioma do Windows.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v AppLanguage /t REG_SZ /d "pt-BR" /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AppearanceLanguage/Pol_AppLanguage
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AppearanceLanguage_Recommended/Pol_AppLanguage_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_AppLanguage" value="pt-BR"/>
```

</details>

#### Tema claro ou escuro

No Intune: **Light or dark theme**. Também existe como valor padrão, que a pessoa pode mudar.

Tema das janelas do Atlas.

| Opção (`AppThemeMode`) | Valor no registro |
| --- | --- |
| Igual ao Windows | `System` |
| Escuro | `Dark` |
| Claro | `Light` |

**Não configurado:** Cada pessoa decide. Vem igual ao Windows.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v AppThemeMode /t REG_SZ /d "Dark" /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AppearanceLanguage/Pol_AppThemeMode
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AppearanceLanguage_Recommended/Pol_AppThemeMode_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_AppThemeMode" value="Dark"/>
```

</details>

#### Cor de destaque

No Intune: **Accent color**. Também existe como valor padrão, que a pessoa pode mudar.

Cor dos botões e das seleções. Escolha na lista ou escreva a cor da empresa em #RRGGBB, que vale mais do que a lista.

| Opção (`ThemeAccentPreset`) | Valor no registro |
| --- | --- |
| Azul (#3B82F6) | `#3B82F6` |
| Ciano (#06B6D4) | `#06B6D4` |
| Dourado (#D99B26) | `#D99B26` |
| Esmeralda (#10B981) | `#10B981` |
| Violeta (#8B5CF6) | `#8B5CF6` |
| Vermelho (#EF4444) | `#EF4444` |
| Rosa (#F43F5E) | `#F43F5E` |
| Índigo (#6366F1) | `#6366F1` |
| Laranja (#F97316) | `#F97316` |
| Cinza (#64748B) | `#64748B` |

| Campo | Valor no registro | Aceita | Vem com |
| --- | --- | --- | --- |
| Outra cor (opcional, por exemplo #2563EB) | `ThemeAccentColor` | texto de até 16 caracteres | em branco |

**Não configurado:** Cada pessoa decide. Vem com o azul do Atlas.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ThemeAccentPreset /t REG_SZ /d "#10B981" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ThemeAccentColor /t REG_SZ /d "#2563EB" /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AppearanceLanguage/Pol_ThemeAccentColor
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AppearanceLanguage_Recommended/Pol_ThemeAccentColor_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_ThemeAccentPreset" value="#10B981"/>
<data id="El_ThemeAccentColor" value="#2563EB"/>
```

</details>

#### Lupa durante a seleção

No Intune: **Loupe during the selection**. Também existe como valor padrão, que a pessoa pode mudar.

Amplia os pixels e mostra a cor sob o ponteiro.

| Estado | O que acontece |
| --- | --- |
| Habilitado | A lupa aparece. |
| Desabilitado | A lupa não aparece. |
| Não configurado | Cada pessoa decide. Vem ligado. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ShowMagnifierLoupe /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AppearanceLanguage/Pol_ShowMagnifierLoupe
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AppearanceLanguage_Recommended/Pol_ShowMagnifierLoupe_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

#### Linhas guia durante a seleção

No Intune: **Guide lines during the selection**. Também existe como valor padrão, que a pessoa pode mudar.

Cruz que atravessa a tela e ajuda a alinhar a área.

| Estado | O que acontece |
| --- | --- |
| Habilitado | As linhas aparecem. |
| Desabilitado | As linhas não aparecem. |
| Não configurado | Cada pessoa decide. Vem ligado. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ShowCrosshairGuides /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AppearanceLanguage/Pol_ShowCrosshairGuides
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AppearanceLanguage_Recommended/Pol_ShowCrosshairGuides_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

#### Som ao capturar

No Intune: **Capture sound**. Também existe como valor padrão, que a pessoa pode mudar.

Um clique discreto quando a captura termina.

| Estado | O que acontece |
| --- | --- |
| Habilitado | O som toca. |
| Desabilitado | Sem som. |
| Não configurado | Cada pessoa decide. Vem desligado. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v PlayCaptureSound /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AppearanceLanguage/Pol_PlayCaptureSound
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AppearanceLanguage_Recommended/Pol_PlayCaptureSound_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

#### Fundo da moldura no editor

No Intune: **Frame background in the editor**. Também existe como valor padrão, que a pessoa pode mudar.

Fundo colorido colocado em volta das capturas abertas no editor. Com um fundo definido, a moldura já vem ligada.

| Opção (`DefaultStudioBackdrop`) | Valor no registro |
| --- | --- |
| Nenhum | `None` |
| Obsidian (escuro) | `Obsidian` |
| Aurora (índigo e ciano) | `Aurora` |
| Oceanic (azul) | `Oceanic` |
| Emerald (verde) | `Emerald` |
| Sunset (âmbar e vermelho) | `Sunset` |
| Slate (cinza claro) | `Slate` |

**Não configurado:** Cada pessoa decide. Vem sem fundo.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultStudioBackdrop /t REG_SZ /d "Aurora" /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AppearanceLanguage/Pol_DefaultStudioBackdrop
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AppearanceLanguage_Recommended/Pol_DefaultStudioBackdrop_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_DefaultStudioBackdrop" value="Aurora"/>
```

</details>

### Início e arquivos

Início com o Windows, área de transferência, pasta, nome e formato dos arquivos.

| Política | Valor no registro | Também como padrão |
| --- | --- | --- |
| [Abrir com o Windows](#abrir-com-o-windows) | `StartWithWindows` | ✓ |
| [Abrir só na bandeja](#abrir-só-na-bandeja) | `StartMinimizedInTray` | ✓ |
| [Continuar ativo ao fechar a janela](#continuar-ativo-ao-fechar-a-janela) | `CloseToTray` | ✓ |
| [Copiar automaticamente](#copiar-automaticamente) | `AutoCopyToClipboard` | ✓ |
| [Salvar automaticamente](#salvar-automaticamente) | `AutoSaveCaptures` | ✓ |
| [Pasta das capturas](#pasta-das-capturas) | `DefaultSaveFolder` | ✓ |
| [Nome dos arquivos](#nome-dos-arquivos) | `DefaultFileNamePattern` | ✓ |
| [Formato da imagem](#formato-da-imagem) | `DefaultImageFormat` | ✓ |
| [Qualidade do JPEG](#qualidade-do-jpeg) | `JpegQuality` | ✓ |

#### Abrir com o Windows

No Intune: **Start with Windows**. Também existe como valor padrão, que a pessoa pode mudar.

Os atalhos só funcionam com o Atlas aberto. Com esta opção ele abre sozinho, na bandeja, quando a pessoa entra no Windows.

| Estado | O que acontece |
| --- | --- |
| Habilitado | O Atlas sempre abre com o Windows. |
| Desabilitado | O Atlas não abre sozinho, a não ser que a proteção exija. |
| Não configurado | Cada pessoa decide. Vem ligado. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v StartWithWindows /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_StartWithWindows
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_StartWithWindows_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

#### Abrir só na bandeja

No Intune: **Start in the tray only**. Desde a versão 2.0.2. Também existe como valor padrão, que a pessoa pode mudar.

Decide se a janela do Atlas aparece quando ele abre junto com o Windows.

| Estado | O que acontece |
| --- | --- |
| Habilitado | Só o ícone da bandeja aparece. |
| Desabilitado | A janela também abre. |
| Não configurado | Cada pessoa decide. Vem ligado. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v StartMinimizedInTray /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_StartMinimizedInTray
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_StartMinimizedInTray_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

#### Continuar ativo ao fechar a janela

No Intune: **Keep running when the window closes**. Desde a versão 2.0.2. Também existe como valor padrão, que a pessoa pode mudar.

Fechar a janela deixa o Atlas na bandeja, com os atalhos funcionando. As políticas de proteção já exigem isso.

| Estado | O que acontece |
| --- | --- |
| Habilitado | O Atlas continua na bandeja. |
| Desabilitado | Fechar a janela encerra o Atlas, e a pessoa não pode ligar “Sem opção de sair”. |
| Não configurado | Cada pessoa decide. Vem ligado. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v CloseToTray /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_CloseToTray
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_CloseToTray_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

#### Copiar automaticamente

No Intune: **Copy automatically**. Também existe como valor padrão, que a pessoa pode mudar.

Toda captura concluída vai para a área de transferência.

| Estado | O que acontece |
| --- | --- |
| Habilitado | A captura já fica pronta para colar. |
| Desabilitado | A pessoa copia quando quiser. |
| Não configurado | Cada pessoa decide. Vem ligado. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v AutoCopyToClipboard /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_AutoCopyToClipboard
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_AutoCopyToClipboard_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

#### Salvar automaticamente

No Intune: **Save automatically**. Também existe como valor padrão, que a pessoa pode mudar.

Guarda uma cópia de cada captura na pasta definida em “Pasta das capturas”.

| Estado | O que acontece |
| --- | --- |
| Habilitado | Toda captura vira um arquivo. |
| Desabilitado | Só vira arquivo o que a pessoa salvar. |
| Não configurado | Cada pessoa decide. Vem desligado. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v AutoSaveCaptures /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_AutoSaveCaptures
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_AutoSaveCaptures_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

#### Pasta das capturas

No Intune: **Folder of the captures**. Também existe como valor padrão, que a pessoa pode mudar.

Onde os arquivos são salvos. Aceita variáveis do Windows, por exemplo %OneDriveCommercial%\Capturas.

É a pasta do salvamento automático e a que se abre em “Salvar como”. Nessa janela, a pessoa ainda pode escolher outra.

| Campo | Valor no registro | Aceita | Vem com |
| --- | --- | --- | --- |
| Pasta | `DefaultSaveFolder` | texto de até 260 caracteres | `%USERPROFILE%\Pictures\Atlas ScreenShot` |

**Não configurado:** Cada pessoa decide. Vem com %USERPROFILE%\Pictures\Atlas ScreenShot.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultSaveFolder /t REG_SZ /d "%OneDriveCommercial%\Capturas" /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_DefaultSaveFolder
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_DefaultSaveFolder_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_DefaultSaveFolder" value="%OneDriveCommercial%\Capturas"/>
```

</details>

#### Nome dos arquivos

No Intune: **Name of the files**. Também existe como valor padrão, que a pessoa pode mudar.

Modelo do nome, sem a extensão. O Atlas troca {company}, {user}, {machine}, {date}, {time} e {seq} pelos valores do momento.

É o nome do salvamento automático e o que “Salvar como” sugere. Nessa janela, a pessoa ainda pode escrever outro.

| Campo | Valor no registro | Aceita | Vem com |
| --- | --- | --- | --- |
| Modelo do nome | `DefaultFileNamePattern` | texto de até 120 caracteres | `{company}_{date}_{time}_{seq}` |

**Não configurado:** Cada pessoa decide. Vem com o nome do Atlas, a data e a hora.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultFileNamePattern /t REG_SZ /d "{company}_{user}_{date}_{time}" /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_DefaultFileNamePattern
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_DefaultFileNamePattern_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_DefaultFileNamePattern" value="{company}_{user}_{date}_{time}"/>
```

</details>

#### Formato da imagem

No Intune: **Picture format**. Também existe como valor padrão, que a pessoa pode mudar.

PNG abre em qualquer lugar. WebP também não perde qualidade e ocupa menos. JPEG é o menor, com perda.

É o formato do salvamento automático e o que “Salvar como” sugere. Nessa janela, a pessoa ainda pode escolher outro.

| Opção (`DefaultImageFormat`) | Valor no registro |
| --- | --- |
| PNG | `PNG` |
| WebP | `WEBP` |
| JPEG | `JPEG` |
| BMP | `BMP` |

**Não configurado:** Cada pessoa decide. Vem com PNG.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultImageFormat /t REG_SZ /d "WEBP" /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_DefaultImageFormat
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_DefaultImageFormat_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_DefaultImageFormat" value="WEBP"/>
```

</details>

#### Qualidade do JPEG

No Intune: **JPEG quality**. Também existe como valor padrão, que a pessoa pode mudar.

De 50 a 100. Só vale para arquivos JPEG.

| Campo | Valor no registro | Aceita | Vem com |
| --- | --- | --- | --- |
| Qualidade (50 a 100) | `JpegQuality` | número de 50 a 100 | `94` |

**Não configurado:** Cada pessoa decide. Vem com 94.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v JpegQuality /t REG_DWORD /d 90 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_StartupStorage/Pol_JpegQuality
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_StartupStorage_Recommended/Pol_JpegQuality_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_JpegQuality" value="90"/>
```

</details>

### Anotações e proteção de dados

Marca d'água, bloqueio de salvar em disco, leitura de texto e códigos, e estilo das anotações.

| Política | Valor no registro | Também como padrão |
| --- | --- | --- |
| [Impedir salvar em disco](#impedir-salvar-em-disco) | `DisableSaveToDisk` |  |
| [Marca d'água em toda captura](#marca-dágua-em-toda-captura) | `EnforceWatermark` | ✓ |
| [Texto da marca d'água](#texto-da-marca-dágua) | `WatermarkTemplate` | ✓ |
| [Desativar a leitura de texto (OCR)](#desativar-a-leitura-de-texto-ocr) | `DisableOcr` |  |
| [Desativar a leitura de códigos](#desativar-a-leitura-de-códigos) | `DisableQrScanner` |  |
| [Desativar fixar na tela](#desativar-fixar-na-tela) | `DisablePinToScreen` |  |
| [Quantidade de capturas recentes](#quantidade-de-capturas-recentes) | `MaxHistoryItems` |  |
| [Primeiro número dos passos](#primeiro-número-dos-passos) | `DefaultStepStartNumber` | ✓ |
| [Estilo das anotações](#estilo-das-anotações) | `DefaultStrokeColor`, `DefaultStrokeThickness`, `BeautyFrameByDefault` | ✓ |
| [Intensidade de desfocar, pixelar e destacar](#intensidade-de-desfocar-pixelar-e-destacar) | `BlurStrength`, `DimOpacityPercent` | ✓ |

#### Impedir salvar em disco

No Intune: **Block saving to disk**.

Para ambientes com dados sigilosos. As capturas só vão para a área de transferência: sem salvar, sem abrir a pasta e sem arrastar para outros programas.

| Estado | O que acontece |
| --- | --- |
| Habilitado | O Atlas não salva nem exporta arquivos. A pessoa ainda pode colar a imagem em outro programa e salvar por ele. As capturas recentes não passam de uma versão para a outra. |
| Desabilitado | A pessoa pode salvar. |
| Não configurado | O mesmo que Desabilitado. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DisableSaveToDisk /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_DisableSaveToDisk
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

#### Marca d'água em toda captura

No Intune: **Watermark on every capture**. Também existe como valor padrão, que a pessoa pode mudar.

Carimba um texto no canto da imagem. Enquanto a política “Texto da marca d'água” não definir o texto, cada pessoa pode mudá-lo.

| Estado | O que acontece |
| --- | --- |
| Habilitado | Toda captura leva o carimbo, e ninguém o tira no editor. Só não há espaço para ele em uma imagem com menos de 90 pontos de largura e menos de 50 de altura. |
| Desabilitado | Nenhuma captura leva o carimbo. |
| Não configurado | Cada pessoa decide. Vem desligado. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v EnforceWatermark /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_EnforceWatermark
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AnnotationsGovernance_Recommended/Pol_EnforceWatermark_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

#### Texto da marca d'água

No Intune: **Text of the watermark**. Também existe como valor padrão, que a pessoa pode mudar.

O Atlas troca {company}, {user}, {machine}, {date} e {time} pelos valores do momento. Só aparece com a marca d'água ligada.

| Campo | Valor no registro | Aceita | Vem com |
| --- | --- | --- | --- |
| Texto | `WatermarkTemplate` | texto de até 160 caracteres | `{user} · {machine} · {date} {time}` |

**Não configurado:** Cada pessoa decide. Vem com usuário, computador, data e hora.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v WatermarkTemplate /t REG_SZ /d "{company} · {user} · {date} {time}" /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_WatermarkTemplate
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AnnotationsGovernance_Recommended/Pol_WatermarkTemplate_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_WatermarkTemplate" value="{company} · {user} · {date} {time}"/>
```

</details>

#### Desativar a leitura de texto (OCR)

No Intune: **Turn off text reading (OCR)**.

Tira os botões e o atalho que copiam o texto de uma imagem. A leitura é feita no próprio computador e nunca envia nada.

| Estado | O que acontece |
| --- | --- |
| Habilitado | Ninguém copia texto da tela com o Atlas. |
| Desabilitado | A leitura de texto funciona. |
| Não configurado | O mesmo que Desabilitado. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DisableOcr /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_DisableOcr
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

#### Desativar a leitura de códigos

No Intune: **Turn off code reading**.

Tira os botões que leem códigos QR e de barras. Não depende da política da leitura de texto.

| Estado | O que acontece |
| --- | --- |
| Habilitado | Ninguém lê códigos com o Atlas. |
| Desabilitado | A leitura de códigos funciona. |
| Não configurado | O mesmo que Desabilitado. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DisableQrScanner /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_DisableQrScanner
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

#### Desativar fixar na tela

No Intune: **Turn off pinning to the screen**.

Tira a opção de deixar uma captura flutuando sobre as outras janelas.

| Estado | O que acontece |
| --- | --- |
| Habilitado | Ninguém fixa capturas. |
| Desabilitado | Fixar na tela funciona. |
| Não configurado | O mesmo que Desabilitado. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DisablePinToScreen /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_DisablePinToScreen
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

#### Quantidade de capturas recentes

No Intune: **Number of recent captures**.

Capturas guardadas na página Recentes, de 0 a 100. Ficam só na memória e somem quando o Atlas fecha. Com 0, nada é guardado.

| Campo | Valor no registro | Aceita | Vem com |
| --- | --- | --- | --- |
| Capturas (0 a 100) | `MaxHistoryItems` | número de 0 a 100 | `24` |

**Não configurado:** São guardadas 24.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v MaxHistoryItems /t REG_DWORD /d 10 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_MaxHistoryItems
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_MaxHistoryItems" value="10"/>
```

</details>

#### Primeiro número dos passos

No Intune: **First step number**. Também existe como valor padrão, que a pessoa pode mudar.

Número em que a ferramenta de passos numerados começa, de 1 a 999.

| Campo | Valor no registro | Aceita | Vem com |
| --- | --- | --- | --- |
| Primeiro número (1 a 999) | `DefaultStepStartNumber` | número de 1 a 999 | `1` |

**Não configurado:** Cada pessoa decide. Vem com 1.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultStepStartNumber /t REG_DWORD /d 10 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_DefaultStepStartNumber
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AnnotationsGovernance_Recommended/Pol_DefaultStepStartNumber_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_DefaultStepStartNumber" value="10"/>
```

</details>

#### Estilo das anotações

No Intune: **Style of the markup**. Também existe como valor padrão, que a pessoa pode mudar.

Cor e espessura com que as setas, as formas e os números começam, e se cada captura no editor já vem com a moldura.

| Campo | Valor no registro | Aceita | Vem com |
| --- | --- | --- | --- |
| Cor (#RRGGBB) | `DefaultStrokeColor` | texto de até 16 caracteres | `#EF4444` |
| Espessura (1 a 12) | `DefaultStrokeThickness` | número de 1 a 12 | `3` |
| Usar a moldura em cada captura no editor | `BeautyFrameByDefault` | `1` (ligado) ou `0` (desligado) | `0` |

**Não configurado:** Cada pessoa decide. Vem em vermelho, com espessura 3 e sem moldura.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultStrokeColor /t REG_SZ /d "#EF4444" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DefaultStrokeThickness /t REG_DWORD /d 5 /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v BeautyFrameByDefault /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_DefaultAnnotationStyle
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AnnotationsGovernance_Recommended/Pol_DefaultAnnotationStyle_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_DefaultStrokeColor" value="#EF4444"/>
<data id="El_DefaultStrokeThickness" value="5"/>
<data id="El_BeautyFrameByDefault" value="true"/>
```

</details>

#### Intensidade de desfocar, pixelar e destacar

No Intune: **Strength of blur, pixelate and spotlight**. Também existe como valor padrão, que a pessoa pode mudar.

Força com que os efeitos começam. Desfocar e pixelar podem ser revertidos: para dados sigilosos, oriente as pessoas a usar a tarja (tecla K), que remove os pixels.

| Campo | Valor no registro | Aceita | Vem com |
| --- | --- | --- | --- |
| Desfocar e pixelar (4 a 28) | `BlurStrength` | número de 4 a 28 | `14` |
| Escurecimento em volta do destaque (20 a 85%) | `DimOpacityPercent` | número de 20 a 85 | `55` |

**Não configurado:** Cada pessoa decide. Vem com 14 e 55%.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v BlurStrength /t REG_DWORD /d 20 /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v DimOpacityPercent /t REG_DWORD /d 70 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AnnotationsGovernance/Pol_PrivacyRedactionDefaults
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_AnnotationsGovernance_Recommended/Pol_PrivacyRedactionDefaults_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_BlurStrength" value="20"/>
<data id="El_DimOpacityPercent" value="70"/>
```

</details>

### Atualizações

Se o Atlas se atualiza sozinho, com que frequência procura e de onde baixa. Defina estas políticas no computador: quem instala é uma tarefa do sistema, que não lê as políticas do usuário.

| Política | Valor no registro | Também como padrão |
| --- | --- | --- |
| [Permitir atualizações pelo Atlas](#permitir-atualizações-pelo-atlas) | `EnableAutoUpdate` |  |
| [Quando houver uma versão nova](#quando-houver-uma-versão-nova) | `AutoUpdateMode` | ✓ |
| [Horas entre as verificações](#horas-entre-as-verificações) | `UpdateCheckIntervalHours` | ✓ |
| [Outro endereço de atualização](#outro-endereço-de-atualização) | `CustomUpdateUrl` |  |

#### Permitir atualizações pelo Atlas

No Intune: **Allow updates by Atlas**.

Chave geral. Desabilite quando cada versão for enviada pelo Intune ou por outra ferramenta.

| Estado | O que acontece |
| --- | --- |
| Habilitado | O Atlas procura versões novas, do jeito definido em “Quando houver uma versão nova”. |
| Desabilitado | O Atlas nunca procura nem instala versões. |
| Não configurado | O mesmo que Habilitado. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v EnableAutoUpdate /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_UpdatesMaintenance/Pol_EnableAutoUpdate
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

#### Quando houver uma versão nova

No Intune: **When there is a new version**. Também existe como valor padrão, que a pessoa pode mudar.

O que o Atlas faz ao encontrar uma versão nova. Nas instalações por MSI a troca é feita pelo sistema, sem janelas e sem pedir administrador, quando ninguém está capturando.

| Opção (`AutoUpdateMode`) | Valor no registro |
| --- | --- |
| Instalar em silêncio | `AutoInstall` |
| Só avisar a pessoa | `NotifyOnly` |
| Só quando a pessoa verificar | `ManualOnly` |
| Nunca procurar | `Disabled` |

**Não configurado:** Instala em silêncio, e cada pessoa pode mudar.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v AutoUpdateMode /t REG_SZ /d "NotifyOnly" /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_UpdatesMaintenance/Pol_AutoUpdateMode
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_UpdatesMaintenance_Recommended/Pol_AutoUpdateMode_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_AutoUpdateMode" value="NotifyOnly"/>
```

</details>

#### Horas entre as verificações

No Intune: **Hours between checks**. Também existe como valor padrão, que a pessoa pode mudar.

De 1 a 720 horas (30 dias).

| Campo | Valor no registro | Aceita | Vem com |
| --- | --- | --- | --- |
| Horas (1 a 720) | `UpdateCheckIntervalHours` | número de 1 a 720 | `24` |

**Não configurado:** Uma vez por dia, e cada pessoa pode mudar.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v UpdateCheckIntervalHours /t REG_DWORD /d 12 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_UpdatesMaintenance/Pol_UpdateCheckIntervalHours
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_UpdatesMaintenance_Recommended/Pol_UpdateCheckIntervalHours_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_UpdateCheckIntervalHours" value="12"/>
```

</details>

#### Outro endereço de atualização

No Intune: **Another update address**.

Para quem guarda as versões em um servidor da empresa: um endereço https:// ou dono/repositório no GitHub. O servidor precisa seguir o formato descrito na documentação.

| Campo | Valor no registro | Aceita | Vem com |
| --- | --- | --- | --- |
| Endereço | `CustomUpdateUrl` | texto de até 260 caracteres | `sesantanajr/Atlas-ScreenShot` |

**Não configurado:** O Atlas usa a página oficial no GitHub.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v CustomUpdateUrl /t REG_SZ /d "https://atualizacoes.contoso.com/atlas" /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_UpdatesMaintenance/Pol_CustomUpdateUrl
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_CustomUpdateUrl" value="https://atualizacoes.contoso.com/atlas"/>
```

</details>

### Manter o Atlas sempre ativo

Impede que a pessoa feche o Atlas e o traz de volta se ele for encerrado. Desligar o Windows, sair da conta e atualizar o Atlas nunca são bloqueados.

| Política | Valor no registro | Também como padrão |
| --- | --- | --- |
| [Perfil de proteção](#perfil-de-proteção) | `ProtectionProfile` |  |
| [Tirar a opção de sair](#tirar-a-opção-de-sair) | `PreventUserExit` |  |
| [Reabrir se for encerrado](#reabrir-se-for-encerrado) | `EnableWatchdogGuardian` |  |
| [Impedir finalizar a tarefa](#impedir-finalizar-a-tarefa) | `ProtectProcessDacl` |  |
| [Ícone sempre visível na bandeja](#ícone-sempre-visível-na-bandeja) | `AlwaysShowTrayIcon` | ✓ |

#### Perfil de proteção

No Intune: **Protection profile**.

Liga de uma vez as proteções abaixo. Use Máximo para que o Atlas esteja sempre aberto. Uma política individual desta pasta vale mais do que o perfil.

O perfil Nenhum não desfaz a proteção que veio do instalador ou que a pessoa ligou. Para desfazer, desabilite “Tirar a opção de sair”.

| Opção (`ProtectionProfile`) | Valor no registro |
| --- | --- |
| 0 - Nenhum: a pessoa pode sair | `0` |
| 1 - Bandeja: sem opção de sair, abre com o Windows, ícone sempre visível | `1` |
| 2 - Máximo: o mesmo, e o Atlas volta sozinho e não pode ser finalizado sem administrador | `2` |

**Não configurado:** O mesmo que Nenhum.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ProtectionProfile /t REG_DWORD /d 2 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_SecurityPersistence/Pol_ProtectionProfile
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_ProtectionProfile" value="2"/>
```

</details>

#### Tirar a opção de sair

No Intune: **Remove the way to exit**.

Tira Sair do menu da bandeja, recusa --quit e --uninstall de quem não é administrador, abre o Atlas com o Windows e mantém o ícone visível. Sozinha, liga também as duas proteções seguintes, a não ser que o perfil seja 1.

| Estado | O que acontece |
| --- | --- |
| Habilitado | A pessoa não consegue sair do Atlas. |
| Desabilitado | A pessoa pode sair, mesmo com um perfil de proteção. |
| Não configurado | Vale o perfil de proteção. Sem perfil, a pessoa decide. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v PreventUserExit /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_SecurityPersistence/Pol_PreventUserExit
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

#### Reabrir se for encerrado

No Intune: **Reopen when it is ended**.

Um segundo processo do próprio Atlas espera e o abre de novo em cerca de um segundo. Se os dois forem encerrados, uma tarefa agendada do Windows abre o Atlas em até um minuto.

| Estado | O que acontece |
| --- | --- |
| Habilitado | O Atlas volta sozinho. |
| Desabilitado | O Atlas fica fechado até alguém abrir. |
| Não configurado | Vale o perfil de proteção. Sem perfil, a pessoa decide. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v EnableWatchdogGuardian /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_SecurityPersistence/Pol_EnableWatchdogGuardian
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

#### Impedir finalizar a tarefa

No Intune: **Block ending the task**.

Quem não é administrador recebe “Acesso negado” ao finalizar o Atlas no Gerenciador de Tarefas. O sistema e os administradores continuam podendo.

| Estado | O que acontece |
| --- | --- |
| Habilitado | Só um administrador finaliza a tarefa. |
| Desabilitado | Qualquer pessoa finaliza a tarefa. |
| Não configurado | Vale o perfil de proteção. Sem perfil, a pessoa decide. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v ProtectProcessDacl /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_SecurityPersistence/Pol_ProtectProcessDacl
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

#### Ícone sempre visível na bandeja

No Intune: **Icon always visible in the tray**. Também existe como valor padrão, que a pessoa pode mudar.

Mantém o ícone ao lado do relógio, fora do menu de ícones ocultos do Windows 11.

| Estado | O que acontece |
| --- | --- |
| Habilitado | O ícone volta para a barra se alguém o esconder. |
| Desabilitado | O Windows e a pessoa decidem. |
| Não configurado | Cada pessoa decide. Vem ligado. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v AlwaysShowTrayIcon /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_SecurityPersistence/Pol_AlwaysShowTrayIcon
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_SecurityPersistence_Recommended/Pol_AlwaysShowTrayIcon_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

### Marca e interface

Nome e logotipo da empresa, botão de suporte e partes da janela que podem ser escondidas.

| Política | Valor no registro | Também como padrão |
| --- | --- | --- |
| [Nome e logotipo da empresa](#nome-e-logotipo-da-empresa) | `CompanyName`, `CustomAppSubtitle`, `CustomLogoPath` |  |
| [Botão de suporte](#botão-de-suporte) | `CustomSupportLabel`, `CustomSupportUrl` |  |
| [Clique no ícone da bandeja](#clique-no-ícone-da-bandeja) | `TrayClickAction` | ✓ |
| [Esconder a página Atualizações](#esconder-a-página-atualizações) | `HideUpdateSettings` |  |
| [Esconder a página Sobre](#esconder-a-página-sobre) | `HideAboutSection` |  |

#### Nome e logotipo da empresa

No Intune: **Name and logo of the company**.

Aparecem no alto da janela e na bandeja. O nome também vale para {company} nos arquivos e na marca d'água. O logotipo é um PNG, JPEG ou ICO de até 5 MB em um disco local: endereços de rede são ignorados. Guarde-o em uma pasta que só administradores alterem.

| Campo | Valor no registro | Aceita | Vem com |
| --- | --- | --- | --- |
| Nome da empresa | `CompanyName` | texto de até 64 caracteres | em branco |
| Linha abaixo do nome (opcional) | `CustomAppSubtitle` | texto de até 96 caracteres | em branco |
| Arquivo do logotipo (opcional, por exemplo %ProgramData%\Contoso\logo.png) | `CustomLogoPath` | texto de até 260 caracteres | em branco |

**Não configurado:** Aparece o nome do Atlas.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v CompanyName /t REG_SZ /d "Contoso" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v CustomAppSubtitle /t REG_SZ /d "TI Contoso" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v CustomLogoPath /t REG_SZ /d "%ProgramData%\Contoso\logo.png" /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_EnterpriseBranding/Pol_CompanyBranding
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_CompanyName" value="Contoso"/>
<data id="El_CustomAppSubtitle" value="TI Contoso"/>
<data id="El_CustomLogoPath" value="%ProgramData%\Contoso\logo.png"/>
```

</details>

#### Botão de suporte

No Intune: **Support button**.

Botão no menu da janela e na bandeja que abre o portal de chamados ou um e-mail. Aceita https:, http: e mailto:.

| Campo | Valor no registro | Aceita | Vem com |
| --- | --- | --- | --- |
| Texto do botão | `CustomSupportLabel` | texto de até 48 caracteres | `Suporte de TI` |
| Endereço (por exemplo https://suporte.contoso.com) | `CustomSupportUrl` | texto de até 260 caracteres | em branco |

**Não configurado:** Não há botão de suporte.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v CustomSupportLabel /t REG_SZ /d "Suporte de TI" /f
reg add "HKLM\Software\Policies\AtlasScreenShot" /v CustomSupportUrl /t REG_SZ /d "https://suporte.contoso.com" /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_EnterpriseBranding/Pol_CompanySupportLink
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_CustomSupportLabel" value="Suporte de TI"/>
<data id="El_CustomSupportUrl" value="https://suporte.contoso.com"/>
```

</details>

#### Clique no ícone da bandeja

No Intune: **Click on the tray icon**. Também existe como valor padrão, que a pessoa pode mudar.

O que um clique no ícone faz. O botão direito sempre abre o menu.

| Opção (`TrayClickAction`) | Valor no registro |
| --- | --- |
| Fazer uma captura | `StartCapture` |
| Abrir a janela do Atlas | `OpenHub` |
| Copiar texto da tela | `QuickOcr` |
| Repetir a última área | `RepeatLastRegion` |

**Não configurado:** Cada pessoa decide. Vem fazendo uma captura.

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v TrayClickAction /t REG_SZ /d "OpenHub" /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_EnterpriseBranding/Pol_TrayClickAction
```

OMA-URI, valor padrão que a pessoa pode mudar:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_AtlasScreenShot_Recommended~Cat_EnterpriseBranding_Recommended/Pol_TrayClickAction_Recommended
```

Valor (cadeia de caracteres):

```xml
<enabled/>
<data id="El_TrayClickAction" value="OpenHub"/>
```

</details>

#### Esconder a página Atualizações

No Intune: **Hide the Updates page**.

Tira a página e os avisos de atualização da janela. Não desliga as atualizações: isso é com as políticas de Atualizações.

| Estado | O que acontece |
| --- | --- |
| Habilitado | A página não aparece. |
| Desabilitado | A página aparece. |
| Não configurado | O mesmo que Desabilitado. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v HideUpdateSettings /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_EnterpriseBranding/Pol_HideUpdateSettings
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

#### Esconder a página Sobre

No Intune: **Hide the About page**.

Tira a página Sobre do menu da janela.

| Estado | O que acontece |
| --- | --- |
| Habilitado | A página não aparece. |
| Desabilitado | A página aparece. |
| Não configurado | O mesmo que Desabilitado. |

<details>
<summary>Registro e OMA-URI</summary>

Registro, para testar em um computador:

```powershell
reg add "HKLM\Software\Policies\AtlasScreenShot" /v HideAboutSection /t REG_DWORD /d 1 /f
```

OMA-URI, política obrigatória:

```text
./Device/Vendor/MSFT/Policy/Config/AtlasScreenShot~Policy~Cat_AtlasScreenShot~Cat_EnterpriseBranding/Pol_HideAboutSection
```

Valor (cadeia de caracteres):

```xml
<enabled/>
```

</details>

<!-- /policies -->

---

| Anterior | Início | Próximo |
| :--- | :---: | ---: |
| [← Políticas: passo a passo](Politicas-Passo-a-Passo) | [Manual](Inicio-PT) | [Problemas e perguntas frequentes →](Solucao-de-Problemas-e-FAQ) |
