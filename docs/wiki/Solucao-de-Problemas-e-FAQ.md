<p align="center">
  <a href="Troubleshooting-and-FAQ">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Solucion-de-Problemas-y-FAQ">🇪🇸 Español</a>
</p>

> [Início da Wiki](Inicio-PT) › **Capítulo 6: Solução de Problemas e FAQ**

# 6. Solução de Problemas e Perguntas Frequentes (FAQ)

---

## Perguntas Frequentes

### Por que o MSI da `v1.2.1` tem ~62 MB em vez de ~1 MB?
A partir da `v1.2.1`, o Atlas ScreenShot inclui o runtime **`.NET 8.0 x64` 100% autossuficiente**, o motor gráfico nativo **`SkiaSharp`** (Desfoque Gaussiano real, fundos Studio e exportação WebP) e o **`ZXing.Net`** (leitor offline de QR Code). Isso elimina dependências externas do Windows, remove chamadas ao `powershell.exe` no OCR e traz máxima estabilidade.

### O Atlas ScreenShot envia capturas ou telemetria para a nuvem?
**Não.** Zero telemetria, zero analytics e zero upload na nuvem. O OCR (`Windows.Media.Ocr`) e o leitor QR (`ZXing.Net`) rodam 100% offline na memória local. A internet só é consultada se a verificação de atualizações no GitHub estiver ativa.

### Como atualizar com segurança para a `v1.2.2`?
Baixe **`Atlas-ScreenShot-1.2.2-x64.msi`** em [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest) e execute diretamente (ou `msiexec /i Atlas-ScreenShot-1.2.2-x64.msi /passive`). A `v1.2.2` traz o novo motor híbrido `PrintScreen`, recarga ADMX ao vivo, personalização corporativa (36 políticas) e o Hub Minimalista.

---

## Problemas Comuns e Soluções Rápidas

### 1. A tecla `PrintScreen`, `Fn+Print` ou `Ctrl+Fn+Print` não respondia após configurar política ADMX
Na versão **`v1.2.2`**, o motor de atalhos foi completamente reconstruído com **dupla camada híbrida (`Win32 RegisterHotKey` + `WH_KEYBOARD_LL`)**:
- **Funciona sobre janelas de Administrador (`gpedit.msc`, `regedit`, Gerenciador de Tarefas, PowerShell Admin):** a camada `Win32 RegisterHotKey` não é bloqueada pelo UIPI do Windows.
- **Notebooks com `Fn+Print` / `Ctrl+Fn+Print`:** o hook agora trata eventos `WM_KEYUP` / `WM_SYSKEYUP`, `VK_PRINT` (`0x2A`) e scan codes `SysRq` (`0x54`), além de habilitar fallback automático em `Shift+PrintScreen`.
- **Recarga ADMX ao vivo:** alterações no Registro (`HKLM\Software\Policies\AtlasScreenShot` / `HKCU\...`) são aplicadas automaticamente em até **5 segundos** após `gpupdate /force` ou sincronização do Intune, sem reiniciar o aplicativo.
- **Verificação rápida:** abra a aba **Atalhos** e confirme o selo verde **`Win32 HotKey + Hook`**, ou rode `AtlasScreenShot.exe --status` para inspecionar `hotkeyEngine` e `osHotkeysRegistered`. Se o **OneDrive** ainda interceptar a tecla, desative *"Salvar capturas de tela no OneDrive"* nas configurações do OneDrive.

### 2. O OCR informa que nenhum texto foi encontrado
O OCR usa `Windows.Media.Ocr` nativo do Windows 10/11, que exige pelo menos um pacote de idioma OCR instalado. Verifique no PowerShell:
```powershell
Get-WindowsCapability -Online | Where-Object { $_.Name -like 'Language.OCR*' }
```

### 3. Alinhamento em múltiplos monitores com DPI misto
Garanta estar na versão **`v1.2.1` ou superior**. O motor Per-Monitor V2 fixa a sobreposição 1:1 nas coordenadas físicas virtuais e mantém cada barra flutuante dentro do monitor ativo.

### 4. Arquivos de configuração, logs e diagnóstico JSON
> [!NOTE]
> - **Configurações locais:** `%APPDATA%\AtlasScreenShot\settings.json`
> - **Log de exceções de interface:** `%APPDATA%\AtlasScreenShot\error.log`
> - **Relatório JSON de saúde:** execute `AtlasScreenShot.exe --status` ou clique em **Atualizações › Exportar Diagnóstico JSON**.

### 5. Restaurar padrões de fábrica
Encerre o Atlas ScreenShot, apague `%APPDATA%\AtlasScreenShot\settings.json` e reabra o aplicativo para recriar as configurações padrão limpas.

---

| Anterior | Início | Próximo |
| :--- | :---: | ---: |
| [← 5. Implantação Corporativa (Intune e ADMX)](Implantacao-Corporativa-Intune-e-ADMX) | [Início da Wiki](Inicio-PT) | — |
