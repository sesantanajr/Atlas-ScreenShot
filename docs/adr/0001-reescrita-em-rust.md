# ADR 0001 — Reescrever o Atlas ScreenShot em Rust nativo (Win32 + Direct2D)

- **Status:** aceito
- **Data:** 2026-12-22
- **Versão alvo:** 2.0.0

## Contexto

A linha 1.x é C#/WPF sobre .NET 8 *self-contained*. Medições e fatos levantados na 1.2.6/1.2.7:

| Fato | Valor |
|---|---|
| Memória privada parada na bandeja (1.2.6 instalada, sem janela aberta) | 395 MB |
| Tamanho do MSI baixado a cada atualização (1.2.7) | 62,2 MB |
| Tamanho do ZIP portátil (1.2.7) | 139,2 MB |
| Fim do suporte do .NET 8, que vai embutido no pacote | 10/11/2026 |
| Arquivos instalados (1.2.6) | 478, 197 MB |
| Processos .NET iniciados só para vigiar o app (tarefa AtlasGuardian a cada minuto) | 1.440 por dia |

Um utilitário de captura fica residente o dia todo e precisa abrir a seleção no instante em que a tecla é
pressionada. Consumo parado, latência e tamanho de atualização são requisitos do produto, não detalhes.

## Opções consideradas

1. **Continuar em WPF, migrando para .NET 10.** Menor esforço. WPF não suporta *trimming* nem Native AOT: o pacote
   continua na casa dos 60 MB, a memória parada quase não muda e o runtime embutido volta a vencer em 11/2028.
2. **C# com Avalonia + Native AOT.** Reaproveita parte da lógica e reduz o pacote (~25–40 MB), mas a interface e a
   captura seriam reescritas do mesmo jeito, com renderizador próprio (Skia) embarcado.
3. **Tauri/WebView2.** Interface rápida de desenhar, porém cada janela custa um processo Chromium (100+ MB) e depende
   do WebView2 instalado, o que falha em LTSC, VDI e servidores.
4. **Rust com biblioteca de interface pronta (egui, Slint, GPUI, iced).** Texto e aparência fogem do padrão do
   Windows, licença ou dependência de OpenGL/Vulkan atrapalham em VDI/RDP.
5. **Rust nativo sobre Win32, Direct2D e DirectWrite, com um kit de interface próprio e pequeno.** *(escolhida)*

## Decisão

Opção 5. O executável único usa só componentes que já existem no Windows 10/11 (Direct2D, DirectWrite, DirectComposition,
WIC, WinHTTP, CNG e Windows.Media.Ocr). Não há runtime para embutir nem para corrigir.

## Consequências

**Ganhos**

- Um executável de 3,5 MB sem dependências. O MSI caiu de 62,2 MB para 2,3 MB e o ZIP portátil, de 139,2 MB para 1,7 MB.
- Memória privada parada na bandeja: de 395 MB para 2,5 MB, no mesmo computador. Sem pausa de coletor de lixo.
- Renderização por GPU com recuo automático para software (WARP) em RDP/VDI.
- Segurança de memória garantida pelo compilador fora dos blocos `unsafe`, que ficam concentrados nas chamadas ao Windows.

**Custos assumidos**

- Quem mantém o projeto precisa conhecer Rust.
- O kit de interface (`crates/ui`) é código nosso: acessibilidade, texto e foco são responsabilidade do projeto.
- Executáveis nativos **sem assinatura** que capturam tela e teclado são mais visados por heurísticas de antivírus.
  Assinar os binários antes de publicar deixa de ser opcional na prática.

**Compromisso de compatibilidade**

A 2.0 é instalada pelas próprias versões 1.x. Por isso são contrato, e têm teste automatizado: os nomes dos arquivos da
release, o formato do `SHA256SUMS.txt`, o `UpgradeCode` do MSI, o nome do executável, as opções de linha de comando,
o `settings.json`, as políticas ADMX e as propriedades públicas do MSI. Ver [MIGRACAO-1X-PARA-2X.md](../MIGRACAO-1X-PARA-2X.md).
