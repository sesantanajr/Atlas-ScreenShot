<p align="center">
  <a href="Troubleshooting-and-FAQ">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Solucion-de-Problemas-y-FAQ">🇪🇸 Español</a>
</p>

> [Início da Wiki](Inicio-PT) › **Capítulo 6: Solução de Problemas e FAQ**

# 6. Solução de Problemas e Perguntas Frequentes (FAQ)

---

## Perguntas Frequentes

### Por que o MSI da `v1.2.3` tem ~64 MB em vez de ~1 MB?
O Atlas ScreenShot `v1.2.3` embarca o runtime **`.NET 8.0 x64` 100% autossuficiente**, o host independente de resiliência **`AtlasGuardian.exe`**, o motor gráfico nativo **`SkiaSharp`** (Desfoque Gaussiano real, fundos Studio, precisão High-DPI 1:1 e exportação WebP), o **`ZXing.Net`** (leitor offline de QR Code) e os **50 modelos ADMX/ADML trilíngues**. Isso elimina dependências externas do Windows, remove chamadas ao `powershell.exe` no OCR e garante estabilidade corporativa absoluta.

### O Atlas ScreenShot envia capturas ou telemetria para a nuvem?
**Não.** Zero telemetria, zero analytics e zero upload na nuvem. O OCR (`Windows.Media.Ocr`) e o leitor QR (`ZXing.Net`) rodam 100% offline na memória local. A internet só é consultada via **HTTPS estrito** se a verificação de atualizações no GitHub estiver ativa.

### Como atualizar com segurança para a `v1.2.3` e baixar os 50 modelos ADMX?
Baixe **[`Atlas-ScreenShot-1.2.3-x64.msi`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-x64.msi)** e **[`Atlas-ScreenShot-1.2.3-admx-policies.zip`](https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-admx-policies.zip)** em [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest) e execute diretamente (ou `msiexec /i Atlas-ScreenShot-1.2.3-x64.msi /passive`).

---

## Problemas Comuns e Soluções Rápidas

### 1. Em notebooks modernos (Dell, Lenovo, HP, ASUS), `Fn+Print` abre a Ferramenta de Captura do Windows 11 ou não responde
Muitos firmwares de notebooks Windows 11 sintetizam **`Win+Shift+S`** (`VK_LWIN + VK_SHIFT + 0x53`) em vez de `VK_SNAPSHOT` ao pressionar `Fn+Print`:
- **Solução em 1 clique (`v1.2.3`):** abra a aba **Atalhos** e clique no perfil **`Fn + PrintScreen`** (ou ative a política ADMX **`InterceptWinShiftS = 1`** / propriedade MSI `INTERCEPTWINSHIFTS=1`). Use o **Testador de Teclas ao Vivo** na aba Atalhos para confirmar exatamente qual código seu teclado envia.
- **Thread STA Dedicada & Janelas de Administrador:** o hook `WH_KEYBOARD_LL` roda em thread dedicada em segundo plano (imune ao `LowLevelHooksTimeout` do Windows) combinado ao `Win32 RegisterHotKey` para funcionar inclusive sobre `gpedit.msc`, `regedit` e Gerenciador de Tarefas. Se o **OneDrive** interceptar a tecla, desative *"Salvar capturas de tela no OneDrive"*.

### 2. Como impedir encerramento pelo Gerenciador de Tarefas e evitar que o ícone suma nos ícones ocultos?
- **Resiliência Anti-Encerramento (`AtlasGuardian.exe`):** configure a política ADMX **`Pol_ProtectionProfile = 2` (`StrictEnterprise`)** (ou instale o MSI com `PROTECTIONPROFILE=2`). O `AtlasGuardian.exe` roda em grupo de processos separado (`CREATE_BREAKAWAY_FROM_JOB`), detecta encerramentos forçados via handle de kernel em `~150 ms`, relança o aplicativo imediatamente e conta ainda com a Tarefa Agendada automática `\AtlasScreenShot\AtlasScreenShot-Guardian`.
- **Ícone Sempre Visível na Bandeja:** habilitado por padrão via **`AlwaysShowTrayIcon = 1`** (promove `IsPromoted = 1` no Windows 11 e restaura o ícone automaticamente após reinícios do `explorer.exe`).

### 3. O OCR informa que nenhum texto foi encontrado
O OCR usa `Windows.Media.Ocr` nativo do Windows 10/11, que exige pelo menos um pacote de idioma OCR instalado. Verifique no PowerShell:
```powershell
Get-WindowsCapability -Online | Where-Object { $_.Name -like 'Language.OCR*' }
```

### 4. Precisão High-DPI (125%, 150%, 200%) e múltiplos monitores
A **`v1.2.3`** traz mapeamento físico 1:1 no `AnnotationCanvas` além de Per-Monitor V2 DPI — garantindo que desfoques, esmaecimentos, setas e recortes fiquem cirurgicamente alinhados aos pixels reais em telas 4K e notebooks com escala ampliada.

### 5. Arquivos de configuração, logs e diagnóstico JSON
> [!NOTE]
> - **Configurações locais:** `%APPDATA%\AtlasScreenShot\settings.json`
> - **Log de exceções de interface:** `%APPDATA%\AtlasScreenShot\error.log`
> - **Relatório JSON de saúde:** execute `AtlasScreenShot.exe --status` ou clique em **Sistema › Exportar Diagnóstico JSON**.

### 6. Restaurar padrões de fábrica
Encerre o Atlas ScreenShot, apague `%APPDATA%\AtlasScreenShot\settings.json` e reabra o aplicativo para recriar as configurações padrão limpas.

---

| Anterior | Início | Próximo |
| :--- | :---: | ---: |
| [← 5. Implantação Corporativa (Intune e ADMX)](Implantacao-Corporativa-Intune-e-ADMX) | [Início da Wiki](Inicio-PT) | — |
