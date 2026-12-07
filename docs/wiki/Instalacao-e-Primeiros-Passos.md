<p align="center">
  <a href="Getting-Started-and-Installation">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Instalacion-y-Primeros-Pasos">🇪🇸 Español</a>
</p>

> [Início da Wiki](Inicio-PT) › **Capítulo 1: Instalação e Primeiros Passos**

# 1. Instalação e Primeiros Passos

O Atlas ScreenShot **`v1.2.3`** é distribuído como uma suíte **100% independente para Windows x64** — reunindo `.NET 8.0`, `AtlasGuardian.exe` (host de resiliência), `SkiaSharp`, `ZXing.Net` e OCR WinRT nativo em memória. Não exige downloads extras, não executa `powershell.exe` e dispensa qualquer conta na nuvem.

---

## Requisitos do Sistema

| Requisito | Suportado |
| --- | --- |
| Sistema Operacional | Windows 10 (1809+) ou Windows 11 (64 bits / x64) |
| Runtime Externo | **Nenhum** (`.NET 8.0 x64` autossuficiente já embutido) |
| Acesso à Internet | Opcional (usado apenas para consultar atualizações no GitHub Releases) |
| OCR Offline | Motor nativo do Windows 10/11 (`Windows.Media.Ocr`) |

---

## Opção 1 — Instalador MSI Interativo (Recomendado)

<p>
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-x64.msi"><img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-msi-pt-BR.svg" alt="Baixar MSI 1.2.3" width="290"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-admx-policies.zip"><img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-admx-pt-BR.svg" alt="Baixar ADMX 1.2.3" width="284"></a>
</p>

1. Baixe **`Atlas-ScreenShot-1.2.3-x64.msi`** (~64 MB) em [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest).
2. Execute o `.msi` para abrir o assistente de configuração.
3. Escolha os recursos opcionais:
   - **Atlas ScreenShot + Modelos ADMX** *(principal)*
   - **Iniciar automaticamente com o Windows** *(inicia discretamente na bandeja ao entrar no Windows)*
   - **Atalho na Área de Trabalho** *(opcional)*
4. Acompanhe a barra de progresso até 100%, deixe **`[x] Abrir e executar o Atlas ScreenShot agora`** marcado e clique em **Finalizar**.

![Assistente de Instalação](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/installer-wizard.png)

> [!TIP]
> **Atualizando de uma versão anterior (ex.: `1.2.2` → `1.2.3`)?** Execute o novo `.msi` diretamente (ou `msiexec /i Atlas-ScreenShot-1.2.3-x64.msi /passive`). Ele substitui a instalação atual de forma limpa preservando atalhos, tema e pasta de salvamento.

---

## Opção 2 — Edição Portátil (Pacote Autossuficiente)

1. Baixe **`Atlas-ScreenShot-1.2.3-portable-x64.zip`** em [GitHub Releases](https://github.com/sesantanajr/Atlas-ScreenShot/releases/latest).
2. Extraia `AtlasScreenShot.exe` (e `AtlasGuardian.exe`) em qualquer diretório e execute diretamente — sem precisar de elevação UAC.
3. Autoinstalação opcional por usuário em `%LOCALAPPDATA%\Programs\Atlas ScreenShot`:
   ```powershell
   # Assistente gráfico local
   AtlasScreenShot.exe --install

   # Instalação silenciosa por usuário
   AtlasScreenShot.exe --install --silent
   ```

---

## Bandeja do Sistema e Sua Primeira Captura

Em execução, o Atlas ScreenShot permanece leve e **sempre visível na Bandeja do Sistema** (promovendo automaticamente `IsPromoted = 1` no Windows 11 para nunca sumir em *Ícones ocultos*):
- **Clique simples esquerdo** no ícone → ação configurável (*Capturar*, *Abrir Hub*, *OCR Direto* ou *Repetir Última Área*).
- **Duplo clique** no ícone → abre o **Painel do Atlas ScreenShot** (debounce de 220 ms evita disparar captura ao dar duplo clique).
- **Clique direito** → menu rápido com os 6 modos, atraso (`2s`, `3s`, `5s`, `10s`), Conta-gotas, Configurações e Atualizações.
- **Pressione `PrintScreen`** em qualquer lugar do Windows → congela a tela em 1:1 e abre o HUD Mica-Glass.

> [!NOTE]
> Ao fechar a janela principal, o aplicativo continua ativo na bandeja do sistema por padrão para que o `PrintScreen` responda instantaneamente a qualquer momento.

---

| Anterior | Início | Próximo |
| :--- | :---: | ---: |
| — | [Início da Wiki](Inicio-PT) | [2. Modos de Captura e HUD →](Modos-de-Captura-e-HUD) |
