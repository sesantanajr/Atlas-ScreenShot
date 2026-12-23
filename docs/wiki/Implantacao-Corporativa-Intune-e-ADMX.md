<p align="center">
  <a href="Enterprise-Intune-and-ADMX-Policies">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Despliegue-Corporativo-Intune-y-ADMX">🇪🇸 Español</a>
</p>

> [Manual](Inicio-PT) › **Corporativo: Intune e ADMX**

# Corporativo: Intune e ADMX

Instale o Atlas em muitos computadores, defina como ele funciona e mantenha-o atualizado, com Intune, Política de Grupo ou qualquer ferramenta que instale um MSI.

## O caminho mais curto

1. Baixe o MSI e o pacote `-admx-policies.zip` na [página da última versão](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest).
2. [Publique o MSI no Intune](#publicar-no-intune) para um grupo piloto.
3. [Importe os modelos ADMX](#importar-os-modelos-admx) e crie um perfil com as políticas que você precisa.
4. Confira um computador com `AtlasScreenShot.exe --status` ou na página **Organização**.
5. Amplie para os demais grupos. As próximas versões chegam sozinhas.

## Publicar no Intune

### Como aplicativo de linha de negócios

Em **Aplicativos › Windows › Adicionar › Aplicativo de linha de negócios**, envie o MSI. Nos argumentos de linha de comando, coloque só as opções que quiser definir:

```text
/qn /norestart DEFAULTLANG=pt-BR COMPANYNAME="Contoso"
```

Todas as opções estão em [Opções do instalador](Atualizacoes-e-Instalacao-Silenciosa#opções-do-instalador).

### Como aplicativo Win32

Indicado para Autopilot, dependências e regras de detecção. Empacote o MSI e os [scripts](https://github.com/sesantanajr/Atlas-ScreenShot/tree/main/packaging/intune) com o `IntuneWinAppUtil.exe`.

| Campo | Valor |
| --- | --- |
| Instalação | `powershell.exe -ExecutionPolicy Bypass -File Install-AtlasScreenShot.ps1 -Language pt-BR -CompanyName "Contoso"` |
| Desinstalação | `powershell.exe -ExecutionPolicy Bypass -File Uninstall-AtlasScreenShot.ps1` |
| Comportamento | Sistema |
| Detecção | `Detect-AtlasScreenShot.ps1`, em 64 bits |

O script de instalação só passa ao MSI o que você escreve. O que já estava configurado continua.

### Correções (Remediations)

`Detect-AtlasScreenShotHealth.ps1` confere se o Atlas responde e se a versão é a mínima. `Remediate-AtlasScreenShot.ps1` atualiza na hora. Execute os dois como sistema, em 64 bits.

## Vindo da versão 1.x

- **Na 1.2.7**, a atualização é silenciosa.
- **Na 1.2.6 ou anterior**, a versão antiga pede a permissão de um administrador. Envie o MSI pelo Intune para que ninguém veja o pedido.
- `AtlasGuardian.exe` não existe mais. Atualize regras de AppLocker, WDAC e antivírus que citem esse arquivo ou o hash do `AtlasScreenShot.exe`.
- As políticas da 1.x continuam valendo, sem reimportar o modelo.

## Atualizações sob controle

| Quero | Defina |
| --- | --- |
| Que tudo se atualize sozinho | Nada: é o padrão |
| Testar antes de liberar | `AutoUpdateMode` = `Disabled` nos demais, e publique o MSI quando aprovar |
| Usar um servidor próprio | `CustomUpdateUrl` = `https://…` |
| Esconder as opções de atualização | `HideUpdateSettings` |

São políticas **do computador**: quem instala é uma tarefa do sistema, que ignora as políticas e preferências do usuário. O último resultado fica em `HKLM\Software\AtlasScreenShot\Updater`.

**Servidor próprio.** Ele precisa redirecionar `/releases/latest` para `/releases/tag/vX.Y.Z` e servir, em `/releases/download/vX.Y.Z/`, o MSI, o ZIP portátil e o `SHA256SUMS.txt`. Copie também o `SHA256SUMS.txt.sig`, se existir. Também vale `dono/repositório`, para uma cópia no GitHub.

## Importar os modelos ADMX

| Ferramenta | Passos |
| --- | --- |
| Intune | **Dispositivos › Configuração › Importar ADMX**. Envie `AtlasScreenShot.admx` e `en-US\AtlasScreenShot.adml`. Depois crie um perfil com **Modelos administrativos importados** |
| Domínio | Copie o `.admx` e as pastas de idioma para `\\dominio\SYSVOL\dominio\Policies\PolicyDefinitions` |
| Um computador | Copie para `C:\Windows\PolicyDefinitions` |

Os modelos também ficam em `C:\Program Files\Atlas ScreenShot\Policies`.

## Quem decide cada opção

De cima para baixo, vale o primeiro que estiver definido:

1. Política do computador: `HKLM\Software\Policies\AtlasScreenShot`
2. Política do usuário: `HKCU\Software\Policies\AtlasScreenShot`
3. Escolha da pessoa
4. Opções do instalador
5. Padrão do Atlas

Uma mudança de política vale na hora, sem reiniciar o Atlas. Ao remover a política, a escolha da pessoa volta.

`PolicyEnforcementMode` muda o que uma política significa:

| Valor | Efeito |
| --- | --- |
| `0` | Obrigatória. A opção aparece com cadeado (padrão) |
| `1` | Sugestão: vale como valor inicial, e a pessoa pode mudar. Atalhos e proteção continuam obrigatórios |
| `2` | Obrigatória, e só a página de captura aparece (quiosque) |

![Página Organização](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/pt-BR/organization.png)

## Principais políticas

São 49. A lista completa, com nomes e tipos de registro, está na [referência de políticas](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/docs/GROUP-POLICY-ADMX.md) (em inglês).

### Proteger dados

| Política | Efeito |
| --- | --- |
| `DisableSaveToDisk` | Só área de transferência: sem salvar, sem abrir pasta e sem arrastar para fora |
| `EnforceWatermark` e `WatermarkTemplate` | Marca d'água em toda captura, por exemplo `{user} · {machine} · {date} {time}` |
| `DisableOcr` | Sem copiar texto da tela |
| `DisableQrScanner` | Sem leitura de códigos |
| `DisablePinToScreen` | Sem fixar na tela |
| `MaxHistoryItems` = `0` | Sem capturas recentes |

### Padronizar

| Política | Efeito |
| --- | --- |
| `PrimaryPrintHotkeyPreset` | Atalho principal. Use `Custom` com `PrimaryPrintHotkey` para outra combinação |
| `LockHotkeys` | Ninguém troca os atalhos |
| `DefaultSaveFolder` | Pasta das capturas. Aceita variáveis, como `%OneDriveCommercial%\Capturas` |
| `DefaultFileNamePattern` | Nome dos arquivos: `{company}`, `{user}`, `{machine}`, `{date}`, `{time}`, `{seq}` |
| `DefaultImageFormat` | `PNG`, `WEBP`, `JPEG` ou `BMP` |
| `AppLanguage` e `AppThemeMode` | Idioma e tema |

### Colocar a sua marca

| Política | Efeito |
| --- | --- |
| `CompanyName` e `CustomAppSubtitle` | Nome e linha de apoio no alto da janela |
| `CustomLogoPath` | PNG, JPEG ou ICO em um disco local, com menos de 5 MB. Endereços de rede são ignorados. Use uma pasta que só administradores possam alterar |
| `CustomSupportLabel` e `CustomSupportUrl` | Botão de suporte na janela e na bandeja |
| `HideAboutSection` | Esconde a página Sobre |

## Manter o Atlas sempre ativo

`ProtectionProfile` liga um conjunto de proteções:

| Perfil | O que acontece |
| --- | --- |
| `0` | Nada além do normal: a pessoa pode sair |
| `1` | Sem opção de sair, e o Atlas abre com o Windows |
| `2` | O mesmo, e mais: um segundo processo reabre o Atlas se ele for encerrado, e quem não é administrador não consegue finalizar a tarefa |

`PreventUserExit`, `EnableWatchdogGuardian` e `ProtectProcessDacl` ajustam cada item. Definir só `PreventUserExit` equivale ao perfil 2.

Isso evita o encerramento comum, não o de um administrador. Desligar o Windows, sair da conta e atualizar o Atlas continuam funcionando. Os detalhes estão em [proteção](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/docs/ENTERPRISE-HARDENING.md) (em inglês).

---

| Anterior | Início | Próximo |
| :--- | :---: | ---: |
| [← Atualizações e instalação silenciosa](Atualizacoes-e-Instalacao-Silenciosa) | [Manual](Inicio-PT) | [Problemas e perguntas frequentes →](Solucao-de-Problemas-e-FAQ) |
