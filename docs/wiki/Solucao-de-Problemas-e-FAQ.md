<p align="center">
  <a href="Troubleshooting-and-FAQ">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Atajos-Actualizaciones-e-Intune-ADMX">🇪🇸 Español</a>
</p>

# Solução de Problemas e Perguntas Frequentes (FAQ)

---

## Perguntas Frequentes

### Por que o MSI da `v1.2.1` tem ~62 MB em vez de ~1 MB?
A partir da `v1.2.1`, o Atlas ScreenShot inclui um runtime **100% autossuficiente `.NET 8.0 x64`**, o motor gráfico nativo **`SkiaSharp`** (Desfoque Gaussiano real, Editor Studio com fundos gradientes e codificação WebP) e o **`ZXing.Net`** (leitor offline de QR Code e códigos de barras). Isso elimina qualquer dependência externa do Windows, dispensa `powershell.exe` no OCR e traz máxima estabilidade.

### O aplicativo envia capturas ou dados para a internet?
**Não.** Zero telemetria, zero envio para nuvem. Tanto o OCR (`Windows.Media.Ocr`) quanto o leitor de QR Code (`ZXing.Net`) rodam 100% offline em memória. A rede só é consultada caso as atualizações automáticas pelo GitHub estejam habilitadas.

### Como atualizar da `v1.2.0` para a `v1.2.1` sem problemas?
Baixe e execute o **`Atlas-ScreenShot-1.2.1-x64.msi`** em [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest) (ou rode `msiexec /i Atlas-ScreenShot-1.2.1-x64.msi /passive`). A `v1.2.1` corrige definitivamente o comportamento de fechar/reabrir que existia na `v1.2.0` e passa a gerenciar elevação UAC e janela de manutenção do Watchdog automaticamente.

---

## Problemas Comuns e Soluções

### 1. A tecla `PrintScreen` ainda abre a Ferramenta de Captura ou o OneDrive
- Abra **Atlas ScreenShot -> Teclas de Atalho** e confirme que **Substituir o botão PrintScreen padrão do Windows** está **ativado**.
- Em **Configurações do Windows -> Acessibilidade -> Teclado**, desative *"Usar a tecla Print Screen para abrir a captura de tela"*.
- Se o **OneDrive** interceptar a tecla, abra as configurações do OneDrive -> **Sincronização e backup** e desative *"Salvar capturas de tela no OneDrive"*.

### 2. O OCR informa que nenhum texto foi detectado
O OCR nativo usa `Windows.Media.Ocr`, que depende de pelo menos um pacote de idioma OCR instalado no Windows (geralmente presente por padrão). Para conferir via PowerShell:
```powershell
Get-WindowsCapability -Online | Where-Object { $_.Name -like 'Language.OCR*' }
```

### 3. Captura em 2 ou mais monitores com escalas diferentes (DPI misto)
Certifique-se de usar a versão **`v1.2.1` ou superior**. O motor Per-Monitor V2 DPI fixa a janela de sobreposição 1:1 nas coordenadas físicas virtuais e mantém todas as barras dentro do monitor ativo.

### 4. Onde ficam as configurações e os logs de diagnóstico?
- **Configurações do usuário:** `%APPDATA%\AtlasScreenShot\settings.json`
- **Log de erros (se ocorrer alguma exceção de interface):** `%APPDATA%\AtlasScreenShot\error.log`
- **Relatório JSON completo:** execute `AtlasScreenShot.exe --status` ou clique em **Atualizações -> Exportar Diagnóstico JSON**.

### 5. Restaurar configurações padrão
Feche o Atlas ScreenShot, remova `%APPDATA%\AtlasScreenShot\settings.json` e abra novamente para recriar os padrões limpos.
