<p align="center">
  <a href="Home">🇺🇸 English</a> · <strong>🇧🇷 Português (Brasil)</strong> · <a href="Inicio-ES">🇪🇸 Español</a>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/wiki-hero-pt-BR.svg" alt="Wiki Oficial do Atlas ScreenShot" width="100%">
</p>

<p align="center">
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-x64.msi"><img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-msi-pt-BR.svg" alt="Baixar Atlas ScreenShot 1.2.3 MSI" width="320"></a>
  &nbsp;
  <a href="https://github.com/sesantanajr/Atlas-ScreenShot/releases/download/v1.2.3/Atlas-ScreenShot-1.2.3-admx-policies.zip"><img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/download-admx-pt-BR.svg" alt="Baixar 50 Políticas ADMX/ADML 1.2.3" width="312"></a>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/sesantanajr/Atlas-ScreenShot/main/docs/assets/metrics-pt-BR.svg" alt="Principais Indicadores do Atlas ScreenShot" width="100%">
</p>

> [!TIP]
> **Primeira vez usando o Atlas ScreenShot?** Comece pelo **[Capítulo 1 — Instalação e Primeiros Passos](Instalacao-e-Primeiros-Passos)** ou pressione **`PrintScreen`** logo após instalar para testar o novo **HUD Mica-Glass** e a **Lupa Óptica Circular (`132×132`)**.

---

## Manual Completo de Uso e Administração

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>1. <a href="Instalacao-e-Primeiros-Passos">Instalação e Primeiros Passos</a></h3>
      Assistente gráfico MSI, edição portátil autossuficiente, comandos silenciosos, inicialização com o Windows e uso inteligente da bandeja do sistema.
    </td>
    <td width="50%" valign="top">
      <h3>2. <a href="Modos-de-Captura-e-HUD">Modos de Captura e HUD Mica-Glass</a></h3>
      Substituição do <code>PrintScreen</code>, os 6 modos de captura, Lupa Óptica Circular, atraso ao vivo <code>0s/3s/5s</code>, guias de alinhamento, arraste com Barra de Espaço e precisão multi-monitor.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>3. <a href="Anotacoes-Editor-Studio-OCR-e-QR">Anotações, Editor Studio, OCR e QR Code</a></h3>
      Esmaecer/Foco, Desfoque Gaussiano SkiaSharp e Mosaico, Régua (<code>px</code>), passos <code>1·2·3</code> com início configurável, OCR WinRT offline, leitor QR, Fixar na Tela, <code>Ctrl+V</code> Colar e Editar e 6 fundos Studio.
    </td>
    <td width="50%" valign="top">
      <h3>4. <a href="Atalhos-Configuracoes-e-Atualizacoes">Atalhos, Configurações e Atualizações</a></h3>
      Motor híbrido <code>Win32 RegisterHotKey + Thread STA Hook</code> (Desktop, Notebook <code>Fn+Print</code> / <code>Win+Shift+S</code> e janelas Admin), 12 atalhos globais, Estúdio de Personalização, bandeja sempre visível e atualizações HTTPS SHA-256.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>5. <a href="Implantacao-Corporativa-Intune-e-ADMX">Implantação Corporativa (Intune e 50 ADMX)</a></h3>
      Implantação Intune LOB MSI e Win32, <b>50 políticas ADMX/ADML ao vivo</b>, perfis <code>Pol_ProtectionProfile</code> com host desacoplado <code>AtlasGuardian.exe</code>, Modo Kiosk (<code>EnforcedLockedUi</code>) e DLP (<code>DisableSaveToDisk</code>).
    </td>
    <td width="50%" valign="top">
      <h3>6. <a href="Solucao-de-Problemas-e-FAQ">Solução de Problemas e FAQ</a></h3>
      Conflitos de <code>PrintScreen</code> (Ferramenta de Captura / OneDrive), elevação UAC em atualizações, DPI misto, pacotes de OCR e logs de diagnóstico.
    </td>
  </tr>
</table>

---

## Fluxo Completo de Captura

```mermaid
flowchart LR
  A["Pressione PrintScreen<br/>(ou Bandeja / Atalho)"] --> B["HUD Mica-Glass<br/>6 Modos • Timer ao Vivo • Lupa 132px"]
  B --> C["Selecione a Área<br/>Espaço Move • Shift 1:1"]
  C --> D["Barra Flutuante Studio<br/>Blur • Esmaecer • Régua • 1·2·3 • OCR • QR"]
  D --> E["Entregue<br/>Enter Copia • Ctrl+S Salva • Pin • Studio"]
```

---

## Outros Idiomas

- **🇺🇸 English:** [Wiki Home (English)](Home) — complete 6-chapter English manual.
- **🇪🇸 Español:** [Inicio (Español)](Inicio-ES) — manual completo de 6 capítulos en español.
