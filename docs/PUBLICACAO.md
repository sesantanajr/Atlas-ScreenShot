# Publicar uma versão

Uma versão publicada é instalada sozinha, em silêncio, em todos os computadores com o Atlas. Por isso a publicação é
automática, testada e nunca alterada depois: corrigir é publicar outro número.

## Antes da primeira versão 2

Dois preparativos, feitos uma única vez. Sem eles a publicação funciona, com os riscos indicados.

### 1. Assinatura do programa (Authenticode)

Um programa nativo, novo, sem assinatura, que lê a tela e o teclado, é o perfil que os antivírus e o SmartScreen mais
questionam. Assine antes de levar a 2.0 a muitos computadores. Três caminhos, com o que valia em dezembro de 2026:

| Opção | Quem pode usar | Custo | O que muda na esteira |
|---|---|---|---|
| [Azure Artifact Signing](https://learn.microsoft.com/azure/artifact-signing/quickstart#prerequisites) | Empresas dos EUA, Canadá, União Europeia, Reino Unido e alguns outros países; pessoas, só nos EUA e no Canadá. **O Brasil não está na lista** | Cerca de US$ 10 por mês | Nada: basta criar os segredos abaixo |
| [SignPath Foundation](https://signpath.org/terms) | Projetos de código aberto que ela aceitar. O editor que aparece no Windows é "SignPath Foundation" | Grátis | O passo de assinatura, e cada versão espera a sua aprovação |
| Certificado OV de uma autoridade, como DigiCert ou Sectigo | Qualquer país | US$ 150 a 300 por ano | O conteúdo de `packaging/sign.ps1`. Peça a chave guardada em nuvem: a esteira não lê um token USB |

Nenhuma delas tira o aviso do SmartScreen no primeiro dia. A confiança vem com o tempo, desde que o editor seja sempre o
mesmo.

Para o Azure, a esteira já assina o executável e o MSI quando estes segredos existem no repositório (**Settings › Secrets
and variables › Actions**), com os mesmos nomes da 1.x:

| Segredo | Conteúdo |
|---|---|
| `AZURE_SIGNING_ENDPOINT`, `AZURE_SIGNING_ACCOUNT`, `AZURE_SIGNING_PROFILE` | Conta do Azure Artifact Signing |
| `AZURE_TENANT_ID`, `AZURE_CLIENT_ID`, `AZURE_CLIENT_SECRET` | Identidade com permissão para assinar |

### 2. Assinatura das atualizações

O SHA-256 garante que o arquivo chegou inteiro, mas a lista de somas vem do mesmo lugar que o arquivo. Se alguém tomar a
conta do GitHub, publica os dois. Com uma chave própria, a versão instalada recusa o que não foi assinado por você.

1. Crie a chave, fora do repositório:

   ```powershell
   cargo xtask keygen "$HOME\atlas-update.key"
   ```

   O comando grava a chave privada nesse arquivo e acrescenta a pública em `crates/core/update-keys.txt`.
2. Guarde uma cópia do arquivo em lugar seguro (cofre de senhas, por exemplo). **Sem ela,
   os computadores que já a exigem só se atualizam com o MSI, à mão ou pelo Intune.**
3. Cole o conteúdo do arquivo no segredo `ATLAS_SIGNING_KEY` do repositório.
4. Faça o commit de `crates/core/update-keys.txt`.

A partir da primeira versão com a chave pública, as seguintes precisam estar assinadas. A esteira se recusa a publicar
sem isso. As versões 1.x ignoram a assinatura e continuam conferindo o SHA-256.

**Trocar a chave:** crie outra (a lista aceita duas), publique uma versão ainda assinada pela antiga, espere os
computadores se atualizarem, troque o segredo e só então apague a linha antiga.

## A cada versão

1. Mude `version` em `Cargo.toml` e rode `cargo check`, que atualiza o `Cargo.lock`.
2. Escreva a seção `## [X.Y.Z] - AAAA-MM-DD` em `CHANGELOG.md`. Ela vira o texto da página da versão.
3. Se mudou uma dependência: `cargo xtask notices`.
4. Envie para a `main` e espere a esteira ficar verde. Ela instala, atualiza a partir das versões antigas e desinstala de
   verdade, em máquinas descartáveis.
5. Marque a versão e envie a marca:

   ```powershell
   git tag -a v2.0.1 -m "Atlas ScreenShot 2.0.1"
   ```

   ```powershell
   git push origin refs/tags/v2.0.1
   ```

A esteira repete tudo, confere se a marca é igual ao `Cargo.toml`, assina e publica. Só publica se todos os testes
passarem. A marca não pode ter sufixo: `v2.1.0-beta` é ignorada por todos os computadores, de propósito.

> [!TIP]
> Para testar uma versão em poucos computadores antes de todos, sirva a pasta `dist` em um endereço HTTPS seu e aponte a
> política `CustomUpdateUrl` desses computadores para ele. [`tests/install/server.mjs`](../tests/install/server.mjs)
> mostra o mínimo que o endereço precisa responder.

## Montar os arquivos no próprio computador

```powershell
pwsh packaging/build.ps1
```

Cria em `dist` os mesmos arquivos da publicação, sem assinatura. Precisa do Rust e do WiX 5 (veja
[CONTRIBUTING.md](../CONTRIBUTING.md)). Para conferir o resultado sem instalar nada:

```powershell
pwsh packaging/msi/check.ps1 -Msi dist/Atlas-ScreenShot-2.0.1-x64.msi -Version 2.0.1
```

```powershell
pwsh tests/legacy/run.ps1 -Release dist
```

O primeiro confere o instalador por dentro. O segundo faz os atualizadores originais das versões 1.x aceitarem a pasta.

## Se uma versão sair com defeito

- **Publique outra**, com número maior. Quem já tem a defeituosa recebe a correção sozinho. Se ela quebra ao abrir, a
  correção chega na quarta vez seguida que alguém tenta abrir o programa.
- **Para interromper a distribuição** enquanto corrige, apague a página da versão no GitHub ou marque-a como
  *pre-release*: a anterior volta a ser a mais recente e ninguém novo recebe a defeituosa. Nada volta atrás sozinho em
  quem já instalou.
- Na cópia portátil, uma versão que não abre é desfeita sozinha: a anterior volta. No MSI, o Windows desfaz a instalação
  que falha, mas não a que termina bem com um programa que não abre. Se o arquivo nem chega a executar, só outro MSI
  resolve. É por isso que a esteira instala e abre cada versão antes de publicar.
