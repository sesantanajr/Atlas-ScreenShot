<p align="center">
  <a href="Shortcuts-Settings-and-Updates">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Atajos-Configuracion-y-Actualizaciones">🇪🇸 Español</a>
</p>

> [Início da Wiki](Inicio-PT) › **Capítulo 4: Atalhos, Configurações e Atualizações**

# 4. Atalhos, Configurações e Atualizações

Cada ajuste no Atlas ScreenShot entra em vigor imediatamente em tempo real — sem precisar reiniciar o aplicativo.

---

## Teclas de Atalho e Substituição do PrintScreen

Acesse **Teclas de Atalho** no menu lateral para personalizar todos os 9 atalhos globais. Clique em um campo e pressione a nova combinação (ou **`Backspace`** para limpar).

![Configuração de Teclas de Atalho](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/settings-hotkeys.png)

| Ação | Atalho Padrão |
| --- | --- |
| Captura principal (modo padrão) | `PrintScreen` |
| Capturar área retangular | `Ctrl+Shift+S` |
| Capturar área circular | `Ctrl+Shift+C` |
| Capturar janela | `Alt+PrintScreen` |
| Capturar um monitor | `Ctrl+Alt+PrintScreen` |
| Capturar todas as telas | `Ctrl+PrintScreen` |
| Capturar com atraso (timer) | `Ctrl+Shift+D` |
| Abrir conta-gotas de cor (`#HEX` / `RGB`) | `Ctrl+Shift+P` |
| Abrir painel do Atlas ScreenShot | `Ctrl+Shift+A` |

> [!NOTE]
> Ativar **Substituir o botão PrintScreen padrão do Windows** sincroniza `PrintScreenKeyForSnippingEnabled` e intercepta `VK_SNAPSHOT` antes da Ferramenta de Captura nativa. Ao desativar, sua configuração original do Windows é restaurada automaticamente.

---

## Captura, Temporizador e Salvamento Automático

![Configurações de Captura](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/settings-capture.png)

- **Modo Padrão e Atraso (`0s–30s`):** use 2s–10s para abrir menus suspensos ou tooltips antes do congelamento.
- **Copiar e Salvar Automaticamente:** copie automaticamente toda captura concluída e/ou grave direto na pasta padrão.
- **Pasta Inteligente:** suporta variáveis do Windows como `%USERPROFILE%\Pictures\Atlas ScreenShot` e `%OneDriveCommercial%\Pictures\Screenshots`.
- **Tokens do Nome:** `{date}`, `{time}`, `{seq}` (padrão: `Atlas_{date}_{time}_{seq}`).
- **Formato Padrão:** `PNG`, `WebP`, `JPEG` ou `BMP`.

---

## Aparência, Temas e Troca Instantânea de Idioma

- **3 Idiomas ao Vivo:** alterne a qualquer momento entre **English (`EN`)**, **Português (`PT`)** e **Español (`ES`)** no rodapé da barra lateral.
- **Temas:** **Escuro (Obsidian-Graphite)**, **Claro (Alabaster)** ou **Seguir o tema do Windows** (botão rápido Sol/Lua no rodapé).
- **Cor de Destaque:** 6 paletas harmônicas (padrão `#4F6BF6`) ou qualquer código `#RRGGBB`.

---

## Atualizações Automáticas Criptográficas (GitHub + SHA-256)

Acesse **Atualizações** para conferir sua versão instalada, buscar novidades ou definir a política de atualização automática:

![Tela de Atualizações Automáticas](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/updates-intune.png)

```mermaid
flowchart TD
  A["Consultar GitHub Releases<br/>(Redirect + Fallback API)"] --> B["Baixar Pacote e Validar<br/>SHA256SUMS.txt"]
  B --> C{"MSI Instalado e<br/>Usuário Padrão?"}
  C -- "Sim" --> D["Notifica • Clique em Atualizar Agora<br/>Elevação UAC (/passive) • Seguro se Cancelar"]
  C -- "Não (Elevado / SYSTEM / Portátil)" --> E["Pausa Manutenção do Watchdog<br/>Instalação Silenciosa (/qn ou Troca Atômica)"]
  D --> F["Reabre Silenciosamente na Bandeja"]
  E --> F
```

> [!TIP]
> **Zero Loops de Reinicialização (`v1.2.1+`):** Em sessões de usuário comum com MSI em `Program Files`, a checagem em segundo plano nunca fecha o app sem UAC — ela avisa discretamente e solicita elevação limpa somente quando você clica em **Atualizar agora**.

---

| Anterior | Início | Próximo |
| :--- | :---: | ---: |
| [← 3. Anotações, Studio, OCR e QR](Anotacoes-Editor-Studio-OCR-e-QR) | [Início da Wiki](Inicio-PT) | [5. Implantação Corporativa (Intune e ADMX) →](Implantacao-Corporativa-Intune-e-ADMX) |
