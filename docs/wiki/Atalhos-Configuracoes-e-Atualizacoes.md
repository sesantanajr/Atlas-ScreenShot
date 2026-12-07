<p align="center">
  <a href="Shortcuts-Settings-and-Updates">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Atajos-Configuracion-y-Actualizaciones">🇪🇸 Español</a>
</p>

> [Início da Wiki](Inicio-PT) › **Capítulo 4: Atalhos, Configurações e Atualizações**

# 4. Atalhos, Configurações e Atualizações

Cada ajuste no Atlas ScreenShot entra em vigor imediatamente em tempo real — sem precisar reiniciar o aplicativo.

---

## Teclas de Atalho, Motor Híbrido PrintScreen e Perfis para Notebook

Acesse **Atalhos** na barra superior para personalizar todos os **12 atalhos globais**, testar seu teclado no **Testador de Teclas ao Vivo** ou aplicar um dos **3 perfis em 1 clique** (**Desktop `PrintScreen`**, **Notebook Moderno `Fn + PrintScreen`** com interceptação `Win+Shift+S`, ou **Teclado Compacto `Ctrl+Shift+S / F12`**). Clique em um campo e pressione a nova combinação ou **`Backspace`** para limpar.

![Configuração de Teclas de Atalho](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/settings-hotkeys.png)

| Ação | Atalho Padrão |
| --- | --- |
| Captura principal (modo padrão) | `PrintScreen` (`Fn+Print` / `Shift+Print`) |
| Extrair texto da tela (OCR Direto offline) | `Ctrl+Shift+O` |
| Capturar área retangular | `Ctrl+Shift+S` |
| Capturar área circular | `Ctrl+Shift+C` |
| Capturar laço livre (*Freeform*) | `Ctrl+Shift+L` |
| Repetir última área capturada | `Ctrl+Shift+R` |
| Capturar janela | `Alt+PrintScreen` |
| Capturar um monitor | `Ctrl+Alt+PrintScreen` |
| Capturar todas as telas | `Ctrl+PrintScreen` |
| Capturar com atraso (timer) | `Ctrl+Shift+D` |
| Abrir conta-gotas de cor (`#HEX` / `RGB`) | `Ctrl+Shift+P` |
| Abrir Hub do Atlas ScreenShot | `Ctrl+Shift+A` |

> [!NOTE]
> **Motor Híbrido Dedicado (`Win32 RegisterHotKey` + Thread STA `WH_KEYBOARD_LL`):** Em `v1.2.3`, o hook de baixo nível roda em uma **thread STA dedicada em segundo plano** (imune a bloqueios da UI e ao `LowLevelHooksTimeout` do Windows), captura `PrintScreen` inclusive sobre janelas de Administrador, intercepta firmwares de notebooks modernos onde `Fn+Print` emite `Win+Shift+S` (`VK_LWIN + VK_SHIFT + 0x53`), difunde `WM_SETTINGCHANGE` para liberar a Ferramenta de Captura do Windows 11 e recarrega políticas ADMX ao vivo a cada 5s.

---

## Captura, Temporizador e Salvamento Automático

![Configurações de Captura](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/settings-capture.png)

- **Modo Padrão e Atraso (`0s–30s`):** use 2s–10s para abrir menus suspensos ou tooltips antes do congelamento.
- **Copiar e Salvar Automaticamente:** copie automaticamente toda captura concluída e/ou grave direto na pasta padrão.
- **Pasta Inteligente:** suporta variáveis do Windows como `%USERPROFILE%\Pictures\Atlas ScreenShot` e `%OneDriveCommercial%\Pictures\Screenshots`.
- **Fluxo Pós-Captura (`v1.2.3`):** escolha se soltar o mouse abre a barra de anotações (*Anotar*), copia na hora (*Copiar*), salva e copia (*Salvar*) ou abre o *Studio* (segure `Ctrl` ao soltar para cópia imediata ou `Alt` para anotar).
- **Tokens do Nome:** `{company}`, `{user}`, `{machine}`, `{date}`, `{time}`, `{seq}` (padrão: `Atlas_{date}_{time}_{seq}`).
- **Formato Padrão e Qualidade WebP/JPEG (`50%–100%`):** exporte em `PNG`, `WebP`, `JPEG` ou `BMP` com controle deslizante ao vivo de qualidade `WebP/JPEG` (padrão `92%`, também governável por ADMX).
- **Estúdio de Personalização & Bandeja Sempre Visível:** organizado em duas sub-abas limpas (**Captura e Estilo** | **Identidade, Bandeja e HUD**), permitindo configurar cor padrão do traço, espessura `S/M/L`, fundo Beauty Frame por padrão, intensidade do desfoque/esmaecimento, densidade do HUD, ação do clique no ícone da bandeja e **Promoção Automática do Ícone na Bandeja (`AlwaysShowTrayIcon` / `IsPromoted = 1`)** para nunca sumir nos ícones ocultos do Windows 11 (inclusive se `explorer.exe` reiniciar).

---

## Aparência, Temas e Troca Instantânea de Idioma

- **3 Idiomas ao Vivo:** alterne a qualquer momento entre **English (`EN`)**, **Português (`PT`)** e **Español (`ES`)** diretamente na barra superior do Hub.
- **Temas:** **Escuro (Obsidian-Graphite)**, **Claro (Alabaster)** ou **Seguir o tema do Windows** (botão rápido Sol/Lua na barra superior).
- **Cor de Destaque:** 6 paletas harmônicas (padrão `#4F6BF6`) ou qualquer código `#RRGGBB`.

---

## Atualizações Automáticas Criptográficas (GitHub + SHA-256)

Acesse **Sistema** na barra superior para conferir sua versão instalada, buscar novidades ou definir a política de atualização automática:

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
> **HTTPS Estrito, Zero Scripts `%TEMP%` e Dupla Troca Atômica (`v1.2.3`):** O atualizador exige **HTTPS estrito**, valida **`SHA256SUMS.txt`** criptograficamente, atualiza simultaneamente `AtlasScreenShot.exe` + `AtlasGuardian.exe` sem usar scripts PowerShell temporários e, em sessões comuns com MSI em `Program Files`, nunca fecha o app sem confirmação UAC.

---

| Anterior | Início | Próximo |
| :--- | :---: | ---: |
| [← 3. Anotações, Studio, OCR e QR](Anotacoes-Editor-Studio-OCR-e-QR) | [Início da Wiki](Inicio-PT) | [5. Implantação Corporativa (Intune e ADMX) →](Implantacao-Corporativa-Intune-e-ADMX) |
