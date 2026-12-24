<p align="center">
  <a href="Enterprise-Intune-and-ADMX-Policies">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Despliegue-Corporativo-Intune-y-ADMX">🇪🇸 Español</a>
</p>

> [Manual](Inicio-PT) › **Corporativo: Intune e ADMX**

# Corporativo: Intune e ADMX

Instale o Atlas em muitos computadores, decida como ele funciona e mantenha-o atualizado, com Intune, Política de Grupo ou qualquer ferramenta que instale um MSI.

| Quero | Vá para |
| --- | --- |
| Instalar em todos os computadores | [Instalar pelo Intune](#instalar-pelo-intune) |
| Criar as políticas, com cada passo e imagens | [Políticas: passo a passo](Politicas-Passo-a-Passo) |
| Copiar uma configuração pronta | [Receitas](Politicas-Passo-a-Passo#receitas) |
| Saber o que cada política faz | [Referência de políticas](Referencia-de-Politicas) |
| Decidir quem atualiza o Atlas | [Atualizações sob controle](#atualizações-sob-controle) |

## O caminho mais curto

1. Na [página da última versão](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest), baixe o MSI e o `-admx-policies.zip`, que traz os modelos e os scripts.
2. [Publique o Atlas no Intune](#instalar-pelo-intune) para um grupo piloto.
3. [Importe o modelo e crie o perfil](Politicas-Passo-a-Passo#parte-a-intune). Comece por uma [receita](Politicas-Passo-a-Passo#receitas).
4. Em um computador do piloto, [confira se chegou](Politicas-Passo-a-Passo#confira-se-chegou).
5. Amplie para os demais grupos.

## Versões do Windows

O Atlas funciona no Windows 10 1809 ou mais novo, em 64 bits, e não precisa de .NET nem de outro componente.

| Windows | O que esperar |
| --- | --- |
| Windows 11 24H2 ou mais novo | Recomendado. Na 24H2, a Microsoft já encerrou o suporte das edições Home e Pro. O da Enterprise e da Education vai até 12/10/2027 |
| Windows 11 em Arm | Funciona, pela emulação do Windows |
| Windows 10 22H2 | Funciona. A Microsoft encerrou o suporte em 14/10/2025, e só recebe correções quem tem o [ESU](https://learn.microsoft.com/pt-br/windows/whats-new/extended-security-updates) |

Antes de sair, cada versão do Atlas é instalada, atualizada, controlada por políticas e removida em máquinas virtuais limpas do GitHub, com Windows 11 25H2 em Arm, Windows Server 2025, que tem a mesma base do Windows 11 24H2, e Windows Server 2022. O Windows 10 não faz parte desses testes automáticos: se a sua empresa ainda usa, inclua um no piloto.

## Instalar pelo Intune

### Aplicativo Win32

É o tipo recomendado: tem regras de detecção, dependências e notificações, e acompanha o Autopilot.

1. Crie duas pastas, `atlas` e `pronto`. Em `atlas`, coloque só o MSI e, da pasta `intune` do pacote, `Install-AtlasScreenShot.ps1` e `Uninstall-AtlasScreenShot.ps1`: tudo o que estiver nela vai para o aplicativo.
2. Gere o arquivo `.intunewin` com a [ferramenta da Microsoft](https://learn.microsoft.com/pt-br/intune/app-management/deployment/create-win32-package):

   ```powershell
   .\IntuneWinAppUtil.exe -c .\atlas -s Install-AtlasScreenShot.ps1 -o .\pronto -q
   ```

3. No [centro de administração](https://intune.microsoft.com), vá em **Aplicativos › Todos os aplicativos › Criar**, escolha **Aplicativo Windows (Win32)** e envie o arquivo.
4. Preencha estes campos e deixe os outros como estão:

   | Etapa | Campo | Valor |
   | --- | --- | --- |
   | Programa | Comando de instalação | `powershell.exe -NoProfile -ExecutionPolicy Bypass -File Install-AtlasScreenShot.ps1 -Language pt-BR -CompanyName "Contoso"` |
   | Programa | Comando de desinstalação | `powershell.exe -NoProfile -ExecutionPolicy Bypass -File Uninstall-AtlasScreenShot.ps1` |
   | Programa | Comportamento de instalação | **Sistema** |
   | Programa | Comportamento de reinicialização do dispositivo | **Nenhuma ação específica** |
   | Requisitos | Arquitetura do sistema operacional | 64 bits e, se a empresa tiver computadores Arm com Windows 11, ARM64 |
   | Requisitos | Sistema operacional mínimo | Windows 10 1809, ou a versão mínima da sua empresa |
   | Regras de detecção | Script de detecção personalizado | `Detect-AtlasScreenShot.ps1` |
   | Atribuições | Obrigatório | O grupo piloto |

O script de instalação só passa ao MSI o que você escreve no comando. O que já estava configurado continua. O de detecção aceita a versão escrita nele ou uma mais nova, então o Atlas pode se atualizar sem que o Intune o instale de novo. O código `3010` diz que a versão nova está instalada e entra em uso [quando o Windows reiniciar](Atualizacoes-e-Instalacao-Silenciosa#instalação-silenciosa); para os scripts, esse computador já está em dia.

> **Já publicou a 2.0.0 ou a 2.0.1 com estes scripts?** Neles, a desinstalação pedida pelo Intune respondia que deu certo e não removia nada. Gere o pacote de novo com os scripts da 2.0.2.

### Aplicativo de linha de negócios

Mais simples: envie o próprio MSI. Use quando não precisar de nenhuma [opção do instalador](Atualizacoes-e-Instalacao-Silenciosa#opções-do-instalador), porque este tipo só aceita um argumento. Idioma, nome da empresa e o resto podem vir das [políticas](Politicas-Passo-a-Passo).

1. Em **Aplicativos › Todos os aplicativos › Criar**, escolha **Aplicativo de linha de negócios** e envie o MSI.
2. Em **Argumentos de linha de comando**, escreva `/qn`, para instalar sem janelas. O Atlas nunca reinicia o computador, então nada mais é preciso.
3. Em **Ignorar versão do aplicativo**, escolha **Sim**, porque o Atlas se atualiza sozinho.

**Prefira o Win32 se um dia puder querer remover o Atlas pelo Intune.** Neste tipo, o Windows só encontra a versão exata que ele instalou: depois que o Atlas se atualiza sozinho, a atribuição **Desinstalar** não remove nada. Se você já publicou assim, retire as atribuições do aplicativo e envie `Uninstall-AtlasScreenShot.ps1` em **Dispositivos › Gerenciar dispositivos › Scripts e correções › Scripts de plataforma**, com **Não** nas credenciais conectadas e na [verificação de assinatura](https://learn.microsoft.com/pt-br/intune/device-management/tools/run-powershell-scripts-windows). Depois, exclua o script do Intune.

Não misture os dois tipos em computadores que passam pelo Autopilot: a Microsoft [avisa](https://learn.microsoft.com/pt-br/intune/device-enrollment/windows/setup-status-page) que as instalações podem falhar.

### Correções

Opcional. O Intune confere de tempos em tempos se o Atlas está instalado, responde e tem a versão mínima, e atualiza o que estiver antigo. Quem instala um Atlas que falta é a atribuição **Obrigatório** do aplicativo, não a correção. E ela não atualiza onde **Permitir atualizações pelo Atlas** está desabilitada. [Exige](https://learn.microsoft.com/pt-br/intune/device-management/tools/deploy-remediations) uma licença do Windows Enterprise E3 ou E5, Education A3 ou A5, ou VDA.

Em **Dispositivos › Gerenciar dispositivos › Scripts e correções › Criar pacote de script**, envie `Detect-AtlasScreenShotHealth.ps1` como detecção e `Remediate-AtlasScreenShot.ps1` como correção. Não use as credenciais da pessoa conectada: os dois rodam como sistema.

## Quem decide cada opção

De cima para baixo, vale o primeiro que estiver definido:

1. Política obrigatória do computador
2. Política obrigatória do usuário
3. Escolha da pessoa
4. Valor padrão do computador
5. Valor padrão do usuário
6. [Opções do instalador](Atualizacoes-e-Instalacao-Silenciosa#opções-do-instalador)
7. Como o Atlas vem

Uma **política obrigatória** trava a opção, que aparece com um cadeado. Um **valor padrão** só define como a opção vem: vale para quem nunca mexeu nela, e a pessoa pode mudar. As duas valem na hora, sem reiniciar o Atlas. Ao retirar a política, volta a escolha da pessoa.

![Página Atalhos com a tecla Print Screen decidida pela empresa](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/pt-BR/shortcuts-managed.png)

Quem não é administrador não consegue alterar as chaves de política do Windows. Um administrador do computador consegue, até a sua ferramenta aplicar as políticas de novo.

## Manter o Atlas sempre ativo

A política **Perfil de proteção** (`ProtectionProfile`) liga um conjunto de proteções:

| Perfil | O que acontece |
| --- | --- |
| `0` | A pessoa pode sair do Atlas |
| `1` | Sem opção de sair, e o Atlas abre com o Windows. Se for encerrado, volta em até um minuto |
| `2` | O mesmo, e mais: um segundo processo reabre o Atlas em cerca de um segundo, e quem não é administrador não consegue finalizar a tarefa |

`PreventUserExit`, `EnableWatchdogGuardian` e `ProtectProcessDacl` ajustam cada item. Definir só `PreventUserExit` equivale ao perfil 2.

Isso evita o encerramento comum, não o de um administrador. Desligar o Windows, sair da conta e atualizar o Atlas continuam funcionando. Os detalhes estão em [proteção](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/docs/ENTERPRISE-HARDENING.md) (em inglês).

## Atualizações sob controle

| Quero | Política do computador |
| --- | --- |
| Que tudo se atualize sozinho | Nenhuma: é o padrão |
| Testar antes de liberar | **Permitir atualizações pelo Atlas** desabilitada em todos os grupos, menos no piloto. Quando aprovar, publique o MSI para os demais |
| Usar um servidor próprio | **Outro endereço de atualização**, com `https://…` |
| Esconder a página de atualizações | **Esconder a página Atualizações** |

Quem instala é uma tarefa do sistema, que só obedece às políticas do computador. O último resultado fica em `HKLM\Software\AtlasScreenShot\Updater`.

**Servidor próprio.** Ele precisa redirecionar `/releases/latest` para `/releases/tag/vX.Y.Z` e servir, em `/releases/download/vX.Y.Z/`, o MSI, o ZIP portátil e o `SHA256SUMS.txt`. Copie também o `SHA256SUMS.txt.sig`, se existir. Também vale `dono/repositório`, para uma cópia no GitHub.

## Vindo de uma versão anterior

- **Da 2.0.0:** a primeira atualização pode levar cerca de dois minutos em computadores com muitos programas abertos. É só essa vez.
- **Da 1.2.7:** a atualização é silenciosa.
- **Da 1.2.6 ou anterior:** a versão antiga pede a permissão de um administrador. Envie o MSI pelo Intune para que ninguém veja o pedido.
- `AtlasGuardian.exe` não existe mais desde a 2.0. Atualize regras de AppLocker, WDAC e antivírus que citem esse arquivo ou o hash do `AtlasScreenShot.exe`.
- As políticas da 1.x continuam valendo, sem importar o modelo de novo.

---

| Anterior | Início | Próximo |
| :--- | :---: | ---: |
| [← Atualizações e instalação silenciosa](Atualizacoes-e-Instalacao-Silenciosa) | [Manual](Inicio-PT) | [Políticas: passo a passo →](Politicas-Passo-a-Passo) |
