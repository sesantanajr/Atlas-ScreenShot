<p align="center">
  <a href="Getting-Started-and-Installation">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Instalacion-y-Primeros-Pasos">🇪🇸 Español</a>
</p>

# Instalação e Primeiros Passos

O Atlas ScreenShot `v1.2.1` é distribuído como uma suíte **100% independente para Windows x64** (runtime `.NET 8.0` + `SkiaSharp` + `ZXing.Net` + OCR WinRT nativo já embutidos). Não é necessário instalar nenhum runtime extra nem módulos PowerShell.

---

## Requisitos do Sistema

| Requisito | Suportado |
| --- | --- |
| Sistema Operacional | Windows 10 (1809+) ou Windows 11 (64 bits / x64) |
| Runtime Externo | **Nenhum necessário** (`.NET 8.0` autossuficiente embutido) |
| Acesso à Internet | Opcional (usado apenas para consultar atualizações no GitHub Releases) |
| OCR Offline | Usa o pacote de OCR nativo do Windows 10/11 (`Windows.Media.Ocr`) |

---

## Opção 1 — Instalador MSI Interativo (Recomendado)

1. Baixe **`Atlas-ScreenShot-1.2.1-x64.msi`** (~62 MB) em [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest).
2. Execute o `.msi` para abrir o assistente de instalação.
3. Selecione os recursos opcionais desejados:
   - **Atlas ScreenShot + Modelos ADMX** *(obrigatório)*
   - **Iniciar automaticamente com o Windows** *(inicia silenciosamente na bandeja do sistema)*
   - **Atalho na Área de Trabalho** *(opcional)*
4. Aguarde a barra de progresso atingir 100%, mantenha **`[x] Abrir e executar o Atlas ScreenShot agora`** marcado e clique em **Finalizar**.

![Assistente de Instalação](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/installer-wizard.png)

> **Atualizando a partir de uma versão anterior (ex.: `1.2.0` -> `1.2.1`)?** Basta executar o novo `.msi` diretamente (ou `msiexec /i Atlas-ScreenShot-1.2.1-x64.msi /passive`). Ele substitui a versão anterior de forma limpa preservando suas configurações.

---

## Opção 2 — Edição Portátil (Executável Único)

1. Baixe **`Atlas-ScreenShot-1.2.1-portable-x64.zip`** em [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest).
2. Extraia `AtlasScreenShot.exe` em qualquer pasta e execute diretamente — sem precisar de permissão de administrador.
3. Para instalar por usuário em `%LOCALAPPDATA%\Programs\Atlas ScreenShot` com atalhos no Menu Iniciar:
   ```powershell
   # Assistente gráfico local
   AtlasScreenShot.exe --install

   # Instalação silenciosa por usuário
   AtlasScreenShot.exe --install --silent
   ```

---

## Bandeja do Sistema e Sua Primeira Captura

Quando ativo, o Atlas ScreenShot permanece leve na **Bandeja do Sistema**:
- **Clique simples esquerdo** no ícone da bandeja -> inicia imediatamente uma captura no modo padrão (`Área Retangular`).
- **Duplo clique** no ícone da bandeja -> abre o **Painel do Atlas ScreenShot** (um debounce de 220 ms garante que o duplo clique nunca dispare uma captura por engano).
- **Clique direito** -> abre o menu rápido com todos os 6 modos, atraso (`2s`, `3s`, `5s`, `10s`), Conta-gotas, Configurações e Atualizações.
- **Tecla `PrintScreen`** em qualquer lugar do Windows -> congela a tela e abre instantaneamente o HUD Mica-Glass!

### Próximo Passo
Veja todos os recursos de seleção em **[Modos de Captura e HUD Mica-Glass](Modos-de-Captura-e-HUD)**.
