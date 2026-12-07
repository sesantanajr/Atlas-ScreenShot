<p align="center">
  <a href="Enterprise-Intune-and-ADMX-Policies">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Despliegue-Corporativo-Intune-y-ADMX">🇪🇸 Español</a>
</p>

> [Início da Wiki](Inicio-PT) › **Capítulo 5: Implantação Corporativa (Intune e 36 ADMX)**

# 5. Implantação Corporativa — Microsoft Intune, Personalização de Marca e 36 Políticas ADMX

O Atlas ScreenShot v1.2.2 foi projetado para ambientes corporativos Windows 10 e Windows 11 — oferecendo **MSI autossuficiente compatível com WDAC/AppLocker** (`C:\Program Files\Atlas ScreenShot\`), **36 políticas ADMX/ADML trilíngues com recarga automática a cada 5 segundos**, personalização completa da marca da empresa, motor híbrido `PrintScreen` para notebooks e estações elevadas, proteção anti-encerramento Watchdog e scripts de Intune Proactive Remediations.

<p align="center">
  <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/corporate-branding.png" alt="Personalização Corporativa ADMX e Tabela de Políticas Ativas" width="100%">
</p>

---

## 1. Implantação via Intune LOB MSI (Mais Rápida)

1. Baixe **`Atlas-ScreenShot-1.2.2-x64.msi`** em [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest).
2. No **Microsoft Intune admin center**, acesse **Apps › Windows › Add › Line-of-business app**.
3. Suba o `.msi` e informe as propriedades corporativas desejadas (incluindo marca opcional da empresa):
   ```text
   /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=pt-BR THEME=Dark ACCENT=4F6BF6 WORKFLOW=Annotate COMPANYNAME="Contoso Enterprise" SUPPORTLABEL="Suporte TI" SUPPORTURL="https://suporte.contoso.com" ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall PREVENTEXIT=1 ENABLEWATCHDOG=1
   ```
4. Atribua aos grupos de dispositivos ou usuários.

### Matriz de Propriedades Públicas MSI (16 Propriedades)

| Propriedade | Padrão | Valores Aceitos |
| --- | --- | --- |
| `AUTOSTART` | `1` | `1` (`HKLM\...\Run` com `--background`) ou `0` |
| `REPLACEPRINTSCREEN` | `1` | `1` (substituir PrintScreen nativo via motor híbrido) ou `0` |
| `DEFAULTLANG` | `Auto` | `Auto`, `en-US`, `pt-BR`, `es-ES` |
| `THEME` | `System` | `System`, `Dark`, `Light` |
| `ACCENT` | `4F6BF6` | Código HEX de 6 dígitos sem `#` |
| `CAPTUREMODE` | `Region` | `Region`, `Circular`, `Window`, `Monitor`, `FullScreen`, `Freeform` |
| `WORKFLOW` | `Annotate` | `Annotate`, `QuickCopy`, `QuickSaveAndCopy`, `OpenStudio` |
| `DELAYSECONDS` | `0` | `0` – `30` |
| `COMPANYNAME` | *(vazio)* | Nome da empresa exibido no cabeçalho, bandeja e token `{company}` |
| `SUPPORTLABEL` | *(vazio)* | Rótulo do botão de suporte (ex.: `Suporte TI`) |
| `SUPPORTURL` | *(vazio)* | URL `https://`, `http://` ou `mailto:` do portal de chamados |
| `ENABLEAUTOUPDATE` | `1` | `1` ou `0` |
| `AUTOUPDATEMODE` | `AutoInstall` | `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` |
| `PREVENTEXIT` | `0` | `1` (oculta *Sair* e bloqueia `Alt+F4` / `--quit` sem elevação) ou `0` |
| `ENABLEWATCHDOG` | `0` | `1` (guardião Watchdog de auto-recuperação) ou `0` |
| `PROTECTDACL` | `0` | `1` (omite `PROCESS_TERMINATE` para usuários padrão mantendo `SYSTEM`/Admins) ou `0` |

---

## 2. Personalização Corporativa e os 36 Modelos ADMX / ADML

Baixe **`Atlas-ScreenShot-1.2.2-admx-policies.zip`** (ou copie diretamente de `C:\Program Files\Atlas ScreenShot\Policies\`).

- **Microsoft Intune:** **Devices › Manage devices › Configuration › Import ADMX › Import** → envie `AtlasScreenShot.admx` e `en-US\AtlasScreenShot.adml` (além de `pt-BR` / `es-ES`). Em seguida crie um perfil **Templates › Imported Administrative templates**.
- **GPO Active Directory:** copie para `\\<domínio>\SYSVOL\<domínio>\Policies\PolicyDefinitions\`.
- **Recarga ao vivo (v1.2.2):** alterações aplicadas via `gpupdate /force` ou Microsoft Intune entram em vigor automaticamente em até **5 segundos**, sem reiniciar o aplicativo nem o Windows.

### Nova Categoria: Personalização Corporativa e Marca (`Cat_EnterpriseBranding`)
- **`Pol_CompanyBranding`:** define `CompanyName`, `CustomAppSubtitle` e `CustomLogoPath` (ex.: `%ProgramData%\Empresa\logo.png`) e habilita o token `{company}` em marcas d'água e nomes de arquivo (`Pol_DefaultFileNamePattern`).
- **`Pol_CompanySupportLink`:** adiciona um botão em 1 clique no cabeçalho e no menu da bandeja (`Suporte TI` → URL `https://` ou `mailto:`).
- **`Pol_HideUpdateSettings` / `Pol_HideAboutSection`:** oculta controles do GitHub (exibindo aviso *Gerenciado pela Organização*) ou a aba *Sobre* em estações enxutas.
- **`Pol_PrimaryPrintHotkey` (Dropdown + Personalizado) & `Pol_AllowPrintScreenFallbacks`:** escolha `PrintScreen`, `Ctrl+Shift+S` ou `F12` sem risco de erro de digitação; ativar `PrintScreen` habilita automaticamente a substituição nativa e os fallbacks para notebooks `Fn+Print` / `Shift+Print` / `WM_KEYUP`.

```mermaid
flowchart LR
  P1["1. Política HKLM<br/>(Intune Dispositivo / GPO)"] --> P2["2. Política HKCU<br/>(Intune Usuário / GPO)"]
  P2 --> P3["3. Padrões MSI<br/>(HKLM\Software\AtlasScreenShot\Defaults)"]
  P3 --> P4["4. Local settings.json"]
```

> [!IMPORTANT]
> **`PolicyEnforcementMode`:** Use **`0` (`Enforced`, padrão)** para bloquear os controles na interface ou **`1` (`SeedDefaults`)** para preencher padrões corporativos iniciais permitindo personalização posterior. Atalhos e proteção de saída/Guardian configurados permanecem obrigatórios. Atualizações são exclusivamente estáveis.

---

## 3. Proactive Remediations e Automação por CLI

Scripts prontos em `packaging/intune/` e `Atlas-ScreenShot-1.2.2-admx-policies.zip`:
- **`Detect-AtlasScreenShotHealth.ps1`:** consulta `AtlasScreenShot.exe --status` (JSON) e verifica conformidade de versão mínima.
- **`Remediate-AtlasScreenShot.ps1`:** dispara `AtlasScreenShot.exe --update --silent` em contexto `SYSTEM` (atualização silenciosa com SHA-256).
- **`Register-AtlasGuardianScheduledTask.ps1`:** registra Tarefa Agendada opcional com `RestartOnFailure` para persistência em nível de SO.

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
