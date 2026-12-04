<p align="center">
  <a href="Enterprise-Intune-and-ADMX-Policies">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Atajos-Actualizaciones-e-Intune-ADMX">🇪🇸 Español</a>
</p>

# Implantação Corporativa — Microsoft Intune e 28 Políticas ADMX

O Atlas ScreenShot foi arquitetado para implantação corporativa sem toque no Windows 10 e Windows 11, com instalação compatível com **WDAC/AppLocker** (`C:\Program Files\Atlas ScreenShot\`), propriedades públicas MSI, **28 políticas ADMX/ADML** (`en-US`, `pt-BR`, `es-ES`), proteção anti-encerramento Watchdog e scripts de Proactive Remediations.

---

## 1. Implantação via Intune LOB (MSI)

1. Baixe **`Atlas-ScreenShot-1.2.1-x64.msi`** em [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest).
2. No **Microsoft Intune admin center**, acesse **Apps > Windows > Add > Line-of-business app**.
3. Envie o `.msi` e informe os argumentos corporativos desejados:
   ```text
   /qn /norestart AUTOSTART=1 REPLACEPRINTSCREEN=1 DEFAULTLANG=pt-BR THEME=Dark ACCENT=4F6BF6 CAPTUREMODE=Region DELAYSECONDS=0 ENABLEAUTOUPDATE=1 AUTOUPDATEMODE=AutoInstall PREVENTEXIT=1 ENABLEWATCHDOG=1
   ```
4. Atribua aos grupos de dispositivos ou usuários.

### Propriedades MSI Suportadas

| Propriedade | Padrão | Valores Aceitos |
| --- | --- | --- |
| `AUTOSTART` | `1` | `1` (inicia minimizado via `HKLM\...\Run`) ou `0` |
| `REPLACEPRINTSCREEN` | `1` | `1` (substitui PrintScreen nativo) ou `0` |
| `DEFAULTLANG` | `Auto` | `Auto`, `en-US`, `pt-BR`, `es-ES` |
| `THEME` | `System` | `System`, `Dark`, `Light` |
| `ACCENT` | `4F6BF6` | Código HEX de 6 dígitos sem `#` |
| `CAPTUREMODE` | `Region` | `Region`, `Circular`, `Window`, `Monitor`, `FullScreen`, `Freeform` |
| `DELAYSECONDS` | `0` | `0` – `30` |
| `ENABLEAUTOUPDATE` | `1` | `1` ou `0` |
| `AUTOUPDATEMODE` | `AutoInstall` | `AutoInstall`, `NotifyOnly`, `ManualOnly`, `Disabled` |
| `PREVENTEXIT` | `0` | `1` (oculta *Sair* na bandeja e bloqueia `Alt+F4` / `--quit` sem elevação) ou `0` |
| `ENABLEWATCHDOG` | `0` | `1` (guardião Watchdog de auto-recuperação) ou `0` |
| `PROTECTDACL` | `0` | `1` (remove `PROCESS_TERMINATE` para usuários padrão mantendo `SYSTEM`/Admins) ou `0` |

---

## 2. Importando as 28 Políticas ADMX / ADML

Baixe `Atlas-ScreenShot-1.2.1-admx-policies.zip` (ou copie de `C:\Program Files\Atlas ScreenShot\Policies\`).

- **Microsoft Intune:** **Devices > Manage devices > Configuration > Import ADMX > Import** -> importe `AtlasScreenShot.admx` e `en-US\AtlasScreenShot.adml` (e `pt-BR` / `es-ES` conforme necessário). Em seguida crie um perfil **Templates > Imported Administrative templates**.
- **GPO Active Directory:** copie para `\\<domínio>\SYSVOL\<domínio>\Policies\PolicyDefinitions\`.

### Ordem de Precedência e Modos de Aplicação
1. `HKLM\Software\Policies\AtlasScreenShot` *(Política de Computador — maior prioridade)*
2. `HKCU\Software\Policies\AtlasScreenShot` *(Política de Usuário)*
3. `HKLM\Software\AtlasScreenShot\Defaults` *(Semeado pelas propriedades do MSI)*
4. `%AppData%\AtlasScreenShot\settings.json` *(Configuração Local do Usuário)*

Defina **`PolicyEnforcementMode`** como **`0` (`Enforced`)** para travar as opções na interface ou **`1` (`SeedDefaults`)** para apenas sugerir padrões iniciais permitindo edição posterior.

---

## 3. Proactive Remediations e Linha de Comando (CLI)

Os scripts prontos estão em `packaging/intune/` e em `Atlas-ScreenShot-1.2.1-admx-policies.zip`:
- **`Detect-AtlasScreenShotHealth.ps1`:** executa `AtlasScreenShot.exe --status`, lê o JSON de saúde e verifica versão mínima.
- **`Remediate-AtlasScreenShot.ps1`:** executa `AtlasScreenShot.exe --update --silent` em contexto `SYSTEM` para baixar, validar SHA-256 e atualizar silenciosamente.
- **`Register-AtlasGuardianScheduledTask.ps1`:** registra Tarefa Agendada com `RestartOnFailure` para persistência em nível de SO.

```powershell
AtlasScreenShot.exe --background          # Inicia silenciosamente na bandeja
AtlasScreenShot.exe --capture Region      # Dispara captura imediata
AtlasScreenShot.exe --version             # Imprime a versão instalada
AtlasScreenShot.exe --status              # Emite diagnóstico JSON estruturado
AtlasScreenShot.exe --update --silent     # Atualiza silenciosamente via GitHub + SHA-256
AtlasScreenShot.exe --quit                # Encerra a instância em execução
```

Catálogo completo das 28 chaves: [GROUP-POLICY-ADMX.md](https://github.com/sesantanajr/Atlas-ScreenShot/blob/main/docs/GROUP-POLICY-ADMX.md).
