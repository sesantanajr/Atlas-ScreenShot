<p align="center">
  <a href="Enterprise-Intune-and-ADMX-Policies">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Despliegue-Corporativo-Intune-y-ADMX">🇪🇸 Español</a>
</p>

> [Início da Wiki](Inicio-PT) › **Capítulo 5: Implantação Corporativa (Intune e 49 ADMX)**

# 5. Implantação Corporativa — Microsoft Intune, Resiliência Guardian, DLP e 49 Políticas ADMX (`v1.2.6`)

O Atlas ScreenShot **v1.2.6** foi arquitetado para governança corporativa de ponta no Windows 10 e Windows 11 — entregando **MSI autossuficiente compatível com WDAC/AppLocker** (`C:\Program Files\Atlas ScreenShot\`), **guardião dedicado `AtlasGuardian.exe`** (`CREATE_BREAKAWAY_FROM_JOB` + Tarefa Agendada automática `\AtlasScreenShot\AtlasScreenShot-Guardian` com recuperação em `~150 ms`), **visibilidade permanente na bandeja (`AlwaysShowTrayIcon`)**, **49 políticas ADMX/ADML trilíngues (`revision="1.23"`)** com recarga ao vivo a cada 5s, modo Quiosque (`PolicyEnforcementMode = 2`), DLP Somente Área de Transferência (`DisableSaveToDisk`) e interceptação `Fn+Print` (`InterceptWinShiftS`) para notebooks modernos.

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.6/Atlas-ScreenShot-1.2.6-x64.msi">
    <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-msi-pt-BR.svg" alt="Baixar MSI 1.2.6" height="54">
  </a>
  &nbsp;&nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.6/Atlas-ScreenShot-1.2.6-admx-policies.zip">
    <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-admx-pt-BR.svg" alt="Baixar ADMX 1.2.6 (49 Políticas ZIP)" height="54">
  </a>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/corporate-branding.png" alt="Personalização Corporativa ADMX e Tabela de Políticas Ativas" width="100%">
</p>

---

## 1. Implantação via Intune LOB MSI (Mais Rápida)

1. Baixe **[`Atlas-ScreenShot-1.2.6-x64.msi`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.6/Atlas-ScreenShot-1.2.6-x64.msi)** e **[`Atlas-ScreenShot-1.2.6-admx-policies.zip`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.6/Atlas-ScreenShot-1.2.6-admx-policies.zip)**.
2. No **Microsoft Intune admin center**, acesse **Apps › Windows › Add › Line-of-business app**.
3. Suba o `.msi` e informe as propriedades corporativas desejadas (incluindo perfil de proteção, `Fn+Print`, bandeja visível e marca opcional):
   ```text
   /qn /norestart AUTOSTART=1 PROTECTIONPROFILE=2 FORCEPRINTSCREEN=1 INTERCEPTWINSHIFTS=1 ALWAYSSHOWTRAY=1 DEFAULTLANG=pt-BR THEME=Dark ACCENT=4F6BF6 WORKFLOW=Annotate COMPANYNAME="Contoso Enterprise" SUPPORTLABEL="Suporte TI" SUPPORTURL="https://suporte.contoso.com" ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall
   ```
4. Atribua aos grupos de dispositivos ou usuários.

### Matriz de Propriedades Públicas MSI (`v1.2.6` — 23 Propriedades)

| Propriedade | Padrão | Valores Aceitos |
| --- | --- | --- |
| `AUTOSTART` | `1` | `1` (`HKLM\...\Run` com `--background` + Tarefa Agendada Guardian) ou `0` |
| `PROTECTIONPROFILE` | `0` | `0` (`StandardUser`), `1` (`ManagedResilient`), **`2` (`StrictEnterprise`: Anti-Exit + `AtlasGuardian.exe` + DACL)** |
| `FORCEPRINTSCREEN` | `0` | `1` (força `PrintScreen` bloqueando alterações do usuário) ou `0` |
| `INTERCEPTWINSHIFTS` | `0` | `1` (intercepta `Win+Shift+S` emitido por `Fn+Print` em notebooks modernos) ou `0` |
| `ALWAYSSHOWTRAY` | `1` | `1` (promove ícone na bandeja do Windows 11 `IsPromoted=1` fora dos ocultos) ou `0` |
| `REPLACEPRINTSCREEN` | `1` | `1` (substituir PrintScreen nativo via motor híbrido) ou `0` |
| `DEFAULTLANG` | `Auto` | `Auto`, `en-US`, `pt-BR`, `es-ES` |
| `THEME` | `System` | `System`, `Dark`, `Light` |
| `ACCENT` | `4F6BF6` | Código HEX de 6 dígitos sem `#` |
| `CAPTUREMODE` | `Region` | `Region`, `Circular`, `Window`, `Monitor`, `FullScreen`, `Freeform` |
| `WORKFLOW` | `Annotate` | `Annotate`, `QuickCopy`, `QuickSaveAndCopy`, `OpenStudio` |
| `DELAYSECONDS` | `0` | `0` – `30` |
| `JPEGQUALITY` | `92` | `50` – `100` (qualidade de compressão `WebP` e `JPEG`) |
| `DISABLESAVETODISK` | `0` | `1` (DLP Somente Área de Transferência: bloqueia salvar arquivos em disco) ou `0` |
| `DISABLEQR` | `0` | `1` (desativa o leitor offline de QR Code / códigos de barras) ou `0` |
| `COMPANYNAME` | *(vazio)* | Nome da empresa exibido no cabeçalho, bandeja e token `{company}` |
| `SUPPORTLABEL` | *(vazio)* | Rótulo do botão de suporte (ex.: `Suporte TI`) |
| `SUPPORTURL` | *(vazio)* | URL `https://`, `http://` ou `mailto:` do portal de chamados |
| `ENABLEAUTOUPDATE` | `1` | `1` ou `0` |
| `AUTOUPDATEMODE` | `AutoInstall` | `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` |
| `PREVENTEXIT` | `0` | `1` (oculta *Sair* e bloqueia `Alt+F4` / `--quit` sem elevação) ou `0` |
| `ENABLEWATCHDOG` | `0` | `1` (guardião `AtlasGuardian.exe` de auto-recuperação em `~150 ms`) ou `0` |
| `PROTECTDACL` | `0` | `1` (endurece DACL omitindo `PROCESS_TERMINATE` para usuários padrão, reversível) ou `0` |

---

## 2. Governança, Resiliência e os 49 Modelos ADMX / ADML (`v1.2.6`)

Baixe **[`Atlas-ScreenShot-1.2.6-admx-policies.zip`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.6/Atlas-ScreenShot-1.2.6-admx-policies.zip)** (ou copie diretamente de `C:\Program Files\Atlas ScreenShot\Policies\`).

- **Microsoft Intune:** **Devices › Manage devices › Configuration › Import ADMX › Import** → envie `AtlasScreenShot.admx` (`revision="1.23"`, 100% compatível com o validador XSD do Intune) e `en-US\AtlasScreenShot.adml` (além de `pt-BR` / `es-ES`). Em seguida crie um perfil **Templates › Imported Administrative templates**.
- **GPO Active Directory:** copie para `\\<domínio>\SYSVOL\<domínio>\Policies\PolicyDefinitions\`.
- **Recarga ao vivo (5 segundos):** alterações aplicadas via `gpupdate /force` ou Microsoft Intune entram em vigor automaticamente em até **5 segundos** (inclusive reversão imediata de DACL, atalhos e visibilidade da bandeja).

### Destaques das 49 Políticas ADMX na `v1.2.6`
- **Resiliência Dupla & Anti-Encerramento (`Pol_ProtectionProfile` = `2`):** ativa simultaneamente `PreventUserExit`, o processo guardião independente **`AtlasGuardian.exe`** (desanexado via `CREATE_BREAKAWAY_FROM_JOB` para sobreviver ao *"Finalizar árvore de processos"* do Gerenciador de Tarefas do Windows 11 e relançar o app em `~150 ms`), a Tarefa Agendada de logon `\AtlasScreenShot\AtlasScreenShot-Guardian` e o endurecimento reversível de DACL.
- **Ícone Permanente na Bandeja (`Pol_AlwaysShowTrayIcon`):** promove automaticamente o ícone na barra de tarefas do Windows 11 (`HKCU\Control Panel\NotifyIconSettings\...\IsPromoted = 1`) e monitora `TaskbarCreated` em janela top-level para nunca sumir nos ícones ocultos.
- **PrintScreen Forçado & Notebooks `Fn+Print` (`Pol_ForcePrintScreenKey` + `Pol_InterceptWinShiftS` + `Pol_LockHotkeys`):** força a captura na tecla `PrintScreen`, intercepta `Win+Shift+S` disparado por firmwares de notebooks modernos ao pressionar `Fn+Print` e trava os 12 atalhos globais contra edição.
- **DLP e Estilo Padrão (`v1.2.6`):** `Pol_DisableSaveToDisk` (modo Somente Clipboard sem gravação em disco), `Pol_DisableQrScanner`, `Pol_JpegQuality` (`50–100%`), `Pol_DefaultAnnotationStyle` (cor `#RRGGBB`, espessura `S/M/L` e Beauty Frame padrão) e `Pol_PrivacyRedactionDefaults` (intensidade do desfoque Gaussiano e opacidade do esmaecimento).
- **Personalização de Marca (`Cat_EnterpriseBranding`):** `Pol_CompanyBranding` (`CompanyName`, `CustomAppSubtitle`, `CustomLogoPath`, `CustomTrayIconPath`, `CustomTrayTooltip`), `Pol_CompanySupportLink` e `Pol_HideUpdateSettings` / `Pol_HideAboutSection`.

```mermaid
flowchart LR
  P1["1. Política HKLM<br/>(Intune Dispositivo / GPO)"] --> P2["2. Política HKCU<br/>(Intune Usuário / GPO)"]
  P2 --> P3["3. Padrões MSI<br/>(HKLM\Software\AtlasScreenShot\Defaults)"]
  P3 --> P4["4. Local settings.json"]
```

> [!IMPORTANT]
> **`PolicyEnforcementMode`:** Use **`0` (`Enforced`, padrão)** para bloquear apenas os controles gerenciados, **`1` (`SeedDefaults`)** para preencher padrões iniciais permitindo personalização pelo usuário, ou **`2` (`EnforcedLockedUi` — Modo Quiosque)** para ocultar as abas *Atalhos*, *Ajustes* e *Sistema* no Hub e na bandeja. Atalhos e proteção de saída/Guardian configurados por política são sempre obrigatórios, inclusive em `SeedDefaults`. As atualizações instalam somente versões estáveis.

---

## 3. Proactive Remediations e Automação por CLI

Scripts prontos em `packaging/intune/` e no pacote **`Atlas-ScreenShot-1.2.6-admx-policies.zip`**:
- **`Detect-AtlasScreenShotHealth.ps1`:** consulta `AtlasScreenShot.exe --status` (JSON completo com estado do `AtlasGuardian`, motor de atalhos, DLP e versão mínima).
- **`Remediate-AtlasScreenShot.ps1`:** dispara `AtlasScreenShot.exe --update --silent` em contexto `SYSTEM` (atualização silenciosa HTTPS + SHA-256).
- **`Register-AtlasGuardianScheduledTask.ps1`:** registra/repara a Tarefa Agendada `\AtlasScreenShot\AtlasScreenShot-Guardian` apontando para `AtlasGuardian.exe` com `RestartOnFailure`.

```powershell
AtlasScreenShot.exe --background          # Inicia silenciosamente na bandeja
AtlasScreenShot.exe --capture Region      # Dispara captura imediata
AtlasScreenShot.exe --version             # Imprime versão semântica
AtlasScreenShot.exe --status              # Emite diagnóstico JSON estruturado
AtlasScreenShot.exe --update --silent     # Atualização silenciosa GitHub + SHA-256
AtlasScreenShot.exe --quit                # Encerra a instância em execução
```

Catálogo completo de chaves: [GROUP-POLICY-ADMX.md](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/docs/GROUP-POLICY-ADMX.md).

---

| Anterior | Início | Próximo |
| :--- | :---: | ---: |
| [← 4. Atalhos, Configurações e Atualizações](Atalhos-Configuracoes-e-Atualizacoes) | [Início da Wiki](Inicio-PT) | [6. Solução de Problemas e FAQ →](Solucao-de-Problemas-e-FAQ) |
