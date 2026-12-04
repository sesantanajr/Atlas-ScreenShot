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

### Como atualizar com segurança da `v1.2.0` para a `v1.2.1`?
Baixe **`Atlas-ScreenShot-1.2.1-x64.msi`** em [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest) e execute diretamente (ou `msiexec /i Atlas-ScreenShot-1.2.1-x64.msi /passive`). A `v1.2.1` corrige definitivamente os loops de fechar/reabrir que existiam na `v1.2.0`.

---

## Problemas Comuns e Soluções Rápidas

### 1. A tecla `PrintScreen` ainda abre a Ferramenta de Captura ou o OneDrive
- Abra **Atlas ScreenShot › Teclas de Atalho** e confirme que **Substituir o botão PrintScreen padrão do Windows** está **ativado**.
- Em **Configurações do Windows › Acessibilidade › Teclado**, desative *"Usar a tecla Print Screen para abrir a captura de tela"*.
- Se o **OneDrive** interceptar o atalho, abra Configurações do OneDrive › **Sincronização e backup** e desative *"Salvar capturas de tela no OneDrive"*.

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
