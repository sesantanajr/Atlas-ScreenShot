<p align="center">
  <a href="Shortcuts-Settings-and-Updates">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Atajos-Actualizaciones-e-Intune-ADMX">🇪🇸 Español</a>
</p>

# Atalhos, Configurações e Atualizações

Todas as preferências do Atlas ScreenShot podem ser personalizadas pelo menu lateral esquerdo e entram em vigor instantaneamente, sem precisar reiniciar o aplicativo.

---

## Teclas de Atalho e Substituição do PrintScreen

Acesse **Teclas de Atalho** para personalizar os 9 atalhos globais. Clique em qualquer campo e pressione a combinação desejada (ou **`Backspace`** para limpar).

![Configuração de Teclas de Atalho](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/settings-hotkeys.png)

| Ação | Atalho Padrão |
| --- | --- |
| Atalho principal (modo padrão) | `PrintScreen` |
| Capturar área retangular | `Ctrl+Shift+S` |
| Capturar área circular | `Ctrl+Shift+C` |
| Capturar janela | `Alt+PrintScreen` |
| Capturar um monitor | `Ctrl+Alt+PrintScreen` |
| Capturar todas as telas | `Ctrl+PrintScreen` |
| Capturar com atraso (timer) | `Ctrl+Shift+D` |
| Abrir conta-gotas de cor (`#HEX` / `RGB`) | `Ctrl+Shift+P` |
| Abrir painel do Atlas ScreenShot | `Ctrl+Shift+A` |

> **Substituição do PrintScreen:** quando ativa, o Atlas ScreenShot sincroniza `PrintScreenKeyForSnippingEnabled` no Windows e intercepta a tecla antes da Ferramenta de Captura nativa. Ao desativar, sua configuração anterior do Windows é restaurada automaticamente.

---

## Captura, Temporizador e Salvamento Automático

Acesse **Captura e Tempo** para ajustar o fluxo padrão:

![Configurações de Captura](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/settings-capture.png)

- **Modo Padrão:** escolhe qual modo abre ao pressionar `PrintScreen`.
- **Atraso Padrão (`0s – 30s`):** ideal para abrir menus suspensos ou tooltips antes do congelamento. Também ajustável em 1 clique no painel (`0s / 3s / 5s / 10s`) ou direto no HUD (`0s / 3s / 5s`).
- **Copiar e Salvar Automaticamente:** copie toda captura finalizada para a área de transferência e/ou salve direto no disco.
- **Pasta Padrão:** suporta variáveis como `%USERPROFILE%\Pictures\Atlas ScreenShot` e `%OneDriveCommercial%\Pictures\Screenshots`.
- **Padrão do Nome:** tokens `{date}`, `{time}` e `{seq}` (padrão `Atlas_{date}_{time}_{seq}`).
- **Formato Padrão:** `PNG`, `WebP`, `JPEG` ou `BMP`.

---

## Aparência, Temas e Idiomas

- **3 Idiomas em Tempo Real:** alterne instantaneamente entre **English (`EN`)**, **Português (`PT`)** e **Español (`ES`)** no rodapé da barra lateral ou em **Aparência e Sistema**.
- **Temas:** **Escuro (Obsidian-Graphite)**, **Claro (Alabaster)** ou **Seguir o Windows** (com botão rápido Sol/Lua no rodapé).
- **Cor de Destaque:** 6 paletas prontas (padrão Indigo-Sapphire `#4F6BF6`) ou qualquer código `#RRGGBB`.
- **Inicialização:** ative/desative *Iniciar com o Windows*, *Iniciar minimizado na bandeja*, *Manter na bandeja ao fechar* e *Notificações*.

---

## Atualizações Automáticas (GitHub Releases + SHA-256)

Acesse **Atualizações** para verificar novas versões ou configurar a atualização automática:

![Atualizações Automáticas](https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/screenshots/updates-intune.png)

- **Verificação Criptográfica:** antes de instalar qualquer pacote, o aplicativo consulta `SHA256SUMS.txt` da release oficial no GitHub e valida o hash SHA-256.
- **Elevação UAC Segura (`v1.2.1+`):**
  - Em sessões de usuário padrão (MSI em `Program Files`), o app avisa discretamente quando há nova versão; ao clicar em **Atualizar agora**, solicita o UAC do Windows e executa a atualização com barra de progresso (e permanece aberto caso você cancele o UAC).
  - Em sessões elevadas (`SYSTEM` / Administrador / `--update --silent`) ou modo Portátil, a atualização acontece silenciosamente coordenando a manutenção com o Watchdog.
- **Modos disponíveis:** `AutoInstall`, `NotifyOnly`, `ManualOnly` ou `Disabled`.

### Próximo Passo
Vai implantar em máquinas corporativas? Leia **[Implantação Corporativa (Intune e 28 ADMX)](Implantacao-Corporativa-Intune-e-ADMX)**.
