# Publicação de releases

Este documento descreve como versionar, testar e publicar o **Nexora** no GitHub. O
repositório inclui dois workflows:

- [`.github/workflows/release.yml`](../.github/workflows/release.yml) — Windows: compila e
  publica automaticamente ao enviar uma tag `v*`, incluindo o `latest.json` do OTA;
- [`.github/workflows/release-linux.yml`](../.github/workflows/release-linux.yml) — Linux:
  chamado automaticamente como job do workflow `Release` (ou manualmente para releases antigas);
  gera `.deb`/`.rpm` e anexa à release existente.

Desde a **5.1.0** o app tem **atualização OTA** via `tauri-plugin-updater`: a release precisa
ser assinada (minisign) e incluir o `latest.json`. Sem isso o app não consegue atualizar.
No **Linux** o OTA integrado ainda não existe: a atualização é reinstalar o `.deb`/`.rpm`.

## Pré-requisitos

- Permissão de **write** no repositório (para criar tags/releases).
- GitHub Actions habilitado.
- Build local funcionando ([BUILD.md](BUILD.md)).
- Git configurado com nome/e-mail.
- Segredos de assinatura configurados no repositório (veja
  [Assinatura das atualizações](#assinatura-das-atualizações-ota)).

## 1. Definir a versão

O projeto usa **SemVer** (`MAJOR.MINOR.PATCH`):

- **MAJOR**: mudanças incompatíveis (ex.: formato de dados sem migração).
- **MINOR**: recursos novos compatíveis (ex.: OTA na 5.1.0).
- **PATCH**: correções compatíveis (ex.: 5.1.1).

A versão precisa estar sincronizada em:

| Arquivo | Campo |
|---|---|
| `package.json` | `"version"` |
| `package-lock.json` | `"version"` (raiz e `packages[""]`) |
| `src-tauri/tauri.conf.json` | `"version"` |
| `src-tauri/Cargo.toml` | `[package] version` |
| `src-tauri/Cargo.lock` | entradas do pacote `nexora` (atualizado pelo Cargo) |
| `README.md` / `README.en.md` | nomes de exemplo dos instaladores |
| `docs/INSTALL.md` / `docs/TUTORIAL.md` | nomes de exemplo dos instaladores |

Exemplo (PowerShell), para `5.2.0`:

```powershell
$v = "5.2.0"
(Get-Content package.json -Raw) -replace '"version": "5\.0\.0"', "`"version`": `"$v`"" |
  Set-Content package.json -NoNewline
(Get-Content src-tauri/tauri.conf.json -Raw) -replace '"version": "5\.0\.0"', "`"version`": `"$v`"" |
  Set-Content src-tauri/tauri.conf.json -NoNewline
(Get-Content src-tauri/Cargo.toml -Raw) -replace '(?m)^version = "5\.0\.0"$', "version = `"$v`"" |
  Set-Content src-tauri/Cargo.toml -NoNewline
cd src-tauri; cargo check; cd ..
```

> [!TIP]
> `cargo check` atualiza o `Cargo.lock`. Confirme com
> `Select-String -Path src-tauri/Cargo.lock -Pattern 'name = "nexora"' -Context 0,2`.
> A versão em `Cargo.lock` só muda depois de rodar `cargo check`/`cargo build`.

## 2. Atualizar o changelog

Adicione uma seção em [CHANGELOG.md](../CHANGELOG.md):

```markdown
## [5.2.0] — 2026-12-05

### Adicionado

- ...
```

Mova o que estava em `[Não lançado]`, se aplicável, e adicione o link da tag no final.

## 3. Escrever as notas da release

Copie [docs/releases/TEMPLATE.md](releases/TEMPLATE.md) para
`docs/releases/v<versão>.md` e preencha:

- destaques;
- correções;
- instruções de instalação;
- requisitos e limitações;
- hashes (gerados automaticamente no asset `SHA256SUMS.txt`).

O workflow publica o conteúdo desse arquivo como notas da release. Se o arquivo não existir,
a release fica com um texto padrão.

> [!IMPORTANT]
> As notas aparecem dentro do app em **Configurações → Versão** (campo `notes` do
> `latest.json`). Escreva em Markdown simples e sem HTML pesado.

## 4. Testar antes da tag

Em uma instalação limpa (ou pasta temporária, com `APPDATA`/`LOCALAPPDATA` de teste):

```powershell
npm ci
npm run tauri build
```

> [!NOTE]
> Com `createUpdaterArtifacts = true`, o build precisa das variáveis
> `TAURI_SIGNING_PRIVATE_KEY` e `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` (veja
> [BUILD.md](BUILD.md#assinatura-da-atualização)). Sem elas o bundle falha.

Instale o NSIS gerado e rode o checklist de [BUILD.md](BUILD.md#testes-manuais-checklist).
No mínimo:

- [ ] abrir e logar duas contas (WhatsApp e Telegram);
- [ ] alternar contas e colapsar a sidebar;
- [ ] notificação de teste;
- [ ] fechar para a bandeja e restaurar pelo ícone;
- [ ] link externo no clique esquerdo (navegador em primeiro plano);
- [ ] upload de foto + captura do WhatsApp persistem após reiniciar;
- [ ] deep link `whatsapp://send?phone=...`;
- [ ] deep link `tg://resolve?domain=...` e link `https://t.me/...`;
- [ ] **Configurações → Versão** mostra a versão atual e responde à verificação;
- [ ] desinstalar/reinstalar mantendo dados;
- [ ] `panic.log` ausente.

Registre a versão e os testes no PR/commit.

## 5. Commit e tag

```powershell
git add -A
git commit -m "chore(release): v5.2.0"
git push origin main
git tag -a v5.2.0 -m "Nexora 5.2.0"
git push origin v5.2.0
```

Enviar a tag dispara o workflow **Release** (`.github/workflows/release.yml`).

## 6. O que o workflow do Windows faz

1. Checkout, Node 20, Rust stable e cache.
2. Confere se a tag `vX.Y.Z` bate com `tauri.conf.json`, `package.json` e `Cargo.toml`.
3. `npm ci`.
4. `tauri build --bundles nsis,msi` (release otimizado) **com assinatura** das atualizações.
5. Cria/publica a release da tag com NSIS + MSI + `.sig` + `latest.json`.
6. Gera `Nexora_<versão>_x64-portable.zip` com o executável.
7. Gera `SHA256SUMS.txt` para todos os assets.
8. Anexa o ZIP e o `SHA256SUMS.txt` à release e aplica as notas de `docs/releases/v<tag>.md`.
9. Chama o job `linux` (`release-linux.yml` via `workflow_call`), que compila `.deb`/`.rpm` e
   anexa à mesma release.

Acompanhe em **Actions → Release**. Se falhar, o log mostra o passo e o comando exato.

O workflow do Linux é chamado diretamente pelo `Release` porque o GitHub **não dispara workflows
a partir de eventos (`release: published`) gerados com `GITHUB_TOKEN`**; assim os pacotes Linux
saem automaticamente em toda tag. Ele não recompila o Windows, não cria versão nova e não altera
`latest.json` nem as notas. Veja [Anexar os pacotes Linux](#71-anexar-os-pacotes-linux-debrpm).

## 7. Revisar a release publicada

1. Abra **Releases → versão publicada**.
2. Confira:
   - título `Nexora vX.Y.Z` e tag correta;
   - assets Windows: `Nexora_X.Y.Z_x64-setup.exe`, MSIs, ZIP portátil, `SHA256SUMS.txt`;
   - **`latest.json`** e arquivos **`.sig`** (NSIS e MSI);
   - assets Linux: `.deb`, `.rpm`, `.sig` e `SHA256SUMS-linux.txt`;
   - notas e links.
3. Baixe o instalador da release e teste uma instalação limpa.

> [!IMPORTANT]
> O `latest.json` fica disponível em
> `https://github.com/seerjo0/nexora/releases/latest/download/latest.json` assim que a release
> é publicada (sem rascunho). Teste a atualização logo após publicar.

> [!IMPORTANT]
> Não publique uma release sem testar o asset baixado. O build do CI pode diferir do local
> (cache, versões de runner, WiX).

## 7.1. Anexar os pacotes Linux (.deb/.rpm)

O workflow [`.github/workflows/release-linux.yml`](../.github/workflows/release-linux.yml)
compila no **Ubuntu 22.04** (`glibc 2.35+`) e anexa os pacotes à release **existente**. Ele não
cria uma versão nova, não toca no `latest.json` e não sobrescreve as notas.

Formas de disparar:

- **Automático (padrão desde a correção):** o job `linux` do workflow `Release` chama
  `release-linux.yml` via `workflow_call` com a tag recém-publicada, compilando a própria tag.
- **Manual (releases antigas sem Linux):** abra **Actions → Release (Linux) → Run workflow**,
  informe a tag (ex.: `v6.6.0`) e aguarde. Os `.deb`/`.rpm`, assinaturas e
  `SHA256SUMS-linux.txt` são anexados à release existente, sem alterar `latest.json` nem as
  notas.
- **Publicação manual na UI:** o evento `release: published` continua funcionando quando a
  release é publicada por um usuário (token de usuário), não por `GITHUB_TOKEN`.

Para repetir, rode de novo com a mesma tag: os assets são substituídos (`--clobber`). Os
segredos `TAURI_SIGNING_PRIVATE_KEY` / `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` são os mesmos do
Windows. Se o workflow falhar, o pacote pode ser gerado localmente em uma máquina Linux com
`npm run tauri build -- --bundles deb,rpm` e anexado manualmente.

## 8. Pós-release

- Verifique os links do README (badge de versão, download).
- Confirme que a página **Releases** mostra a versão mais recente.
- Confirme que `latest.json` abre no navegador e aponta para a versão publicada.
- Em uma instalação da versão anterior, abra **Configurações → Versão** e teste o OTA.
- Anuncie (se aplicável) com um resumo e o link.
- Abra issues para problemas conhecidos que ficaram de fora.

### Conferir hashes baixados

```powershell
Get-FileHash .\Nexora_5.2.0_x64-setup.exe -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

## Assinatura das atualizações (OTA)

O `tauri-plugin-updater` só instala pacotes cuja assinatura minisign confere com a chave
pública em `src-tauri/tauri.conf.json` → `plugins.updater.pubkey`.

### Gerar a chave (uma vez)

```powershell
npx tauri signer generate -w "$env:USERPROFILE\.tauri\nexora-updater.key"
```

- **Privada**: `%USERPROFILE%\.tauri\nexora-updater.key` — nunca versione.
- **Pública**: `%USERPROFILE%\.tauri\nexora-updater.key.pub` — cole o conteúdo em
  `plugins.updater.pubkey` no `tauri.conf.json`.

> [!CAUTION]
> Faça backup da chave privada e da senha. Se perder, as instalações existentes **não**
> conseguirão validar atualizações futuras (seria preciso reinstalar manualmente e trocar a
> chave pública em uma nova versão).

### Configurar os segredos no GitHub

```powershell
gh secret set TAURI_SIGNING_PRIVATE_KEY -R seerjo0/nexora < "$env:USERPROFILE\.tauri\nexora-updater.key"
gh secret set TAURI_SIGNING_PRIVATE_KEY_PASSWORD -R seerjo0/nexora
```

O workflow injeta esses segredos apenas no passo do `tauri-action`. O build local usa as
mesmas variáveis de ambiente (veja [BUILD.md](BUILD.md#assinatura-da-atualização)).

### Como o app se atualiza

- Endpoint: `https://github.com/seerjo0/nexora/releases/latest/download/latest.json`.
- O `latest.json` é gerado pelo `tauri-action` (`includeUpdaterJson: true`) e prefere o NSIS
  (`updaterJsonPreferNsis: true`), que usa `installMode: passive`.
- O app verifica **uma vez por inicialização** e permite verificação manual em
  **Configurações → Versão**.
- Ao instalar, o plugin baixa, confere a assinatura e executa o NSIS; o app reinicia.

## Build manual (fallback)

Se o Actions estiver indisponível:

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = Get-Content "$env:USERPROFILE\.tauri\nexora-updater.key" -Raw
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = Get-Content "$env:USERPROFILE\.tauri\nexora-updater.pass" -Raw
npm ci
npm run tauri build
```

Crie a release manualmente em **Releases → Draft a new release**, envie a tag, anexe os
arquivos de `src-tauri\target\release\bundle\` (incluindo `*.sig` e o `latest.json` gerado),
o ZIP portátil, e cole as notas.

## Hotfix

Para uma correção urgente:

1. crie uma branch a partir da tag afetada (`hotfix/5.2.0`);
2. aplique a correção mínima;
3. bump de **PATCH**;
4. repita os passos 2–7;
5. faça merge em `main` depois de publicado.

## Assinatura de código Authenticode (recomendado)

Sem certificado Authenticode, o binário Tauri sem assinatura e sem reputação pode ser
classificado por engano pelo modelo de machine learning do Windows Defender como
`Trojan:Win32/Bearfoos.B!ml` (falso positivo documentado em
[tauri-apps/tauri#2486](https://github.com/tauri-apps/tauri/issues/2486)), além de disparar o
SmartScreen. A assinatura de código é a única forma de resolver isso **para todos os
usuários** de uma vez.

O workflow já está preparado: basta adicionar dois secrets no repositório e a próxima tag sai
assinada automaticamente — o `nexora.exe`, os instaladores NSIS/MSI e o ZIP portátil passam por
`signtool.exe` (SHA-256 + timestamp) via [`scripts/sign-windows.ps1`](../scripts/sign-windows.ps1),
configurado por `tauri.windows.conf.json` gerado no CI. Sem os secrets, o build continua igual
ao atual, sem quebrar nada.

```powershell
# 1. Converta o .pfx (OV ou EV) para base64 e configure os secrets:
$pfx = "C:\caminho\para\nexora-code-signing.pfx"
$password = Read-Host "Senha do PFX" -AsSecureString
$b64 = [Convert]::ToBase64String([IO.File]::ReadAllBytes($pfx))
# Faça `gh auth login` antes (com escopo de segredos)
$env:WINDOWS_CERT_PASSWORD = [Net.NetworkCredential]::new("", $password).Password
$b64 | gh secret set WINDOWS_CERT_PFX -R seerjo0/nexora
$env:WINDOWS_CERT_PASSWORD | gh secret set WINDOWS_CERT_PASSWORD -R seerjo0/nexora

# Opcional: servidor de timestamp do seu emissor (padrão: http://timestamp.digicert.com)
"http://timestamp.sectigo.com" | gh secret set WINDOWS_TIMESTAMP_URL -R seerjo0/nexora
```

> [!CAUTION]
> Nunca versione o `.pfx` nem a senha. Use **Secrets** do GitHub com acesso restrito.
> Certificado **EV** dá reputação imediata no SmartScreen; **OV** funciona também, mas a
> reputação leva alguns downloads para se consolidar.

### Assinatura via SignPath Foundation (gratuito para OSS)

Se não houver certificado pago, o projeto pode usar **gratuitamente** um certificado da
[SignPath Foundation](https://signpath.org/terms.html) via
[SignPath.io](https://about.signpath.io/product/open-source), desde que aprovado (projeto OSS
com licença OSI, mantido, já publicado, documentado, sem malware e com
[Code signing policy](CODE_SIGNING.md) pública). O certificado é emitido em nome da
SignPath Foundation e exige verificação de origem do binário e **aprovação manual de cada
release** por um aprovador do projeto.

1. Deixe `docs/CODE_SIGNING.md` e os links de **Code signing policy** no README e na página de
   download publicados (já estão no repositório) e habilite **MFA** no GitHub e no SignPath.
2. Inscreva o repositório em <https://signpath.org/apply> informando:
   - repositório: `https://github.com/seerjo0/nexora`;
   - licença: **GPL-3.0-or-later**;
   - download/release: `https://github.com/seerjo0/Nexora/releases/latest`;
   - política de assinatura: `https://github.com/seerjo0/Nexora/blob/main/docs/CODE_SIGNING.md`.
   > [!NOTE]
   > A avaliação da SignPath considera a origem do código. O README deixa explícito que o
   > Nexora é um fork com **reescrita independente em Rust/Tauri**, sem reuso de código Python
   > do upstream, o que facilita a análise de elegibilidade. A aprovação não é garantida.
3. Após aprovação, no painel <https://app.signpath.io>:
   - instale o **SignPath GitHub App** no repositório `seerjo0/nexora` (necessário para a
     verificação de origem dos builds pelo conector do GitHub);
   - adicione o **Trusted build system `GitHub.com`** e vincule-o ao projeto;
   - configure a **signing policy** com certificado da SignPath Foundation e **aprovação
     manual**;
   - crie a **artifact configuration** (ex.: `nexora-windows`) para assinar os 4 binários de
     uma vez dentro de um ZIP, **com as restrições de metadados exigidas pelos termos da
     SignPath Foundation** (`product-name = Nexora` e `product-version` igual à versão da
     release, enviada pelo workflow via parâmetro `version`):
     ```xml
     <artifact-configuration xmlns="http://signpath.io/artifact-configuration/v1">
       <parameters>
         <parameter name="version" required="true" />
       </parameters>
       <zip-file>
         <pe-file-set product-name="Nexora" product-version="${version}" file-version="${version}">
           <include path="*.exe" max-matches="unbounded" />
           <for-each><authenticode-sign /></for-each>
         </pe-file-set>
         <msi-file-set>
           <include path="*.msi" max-matches="unbounded" />
           <for-each><authenticode-sign /></for-each>
         </msi-file-set>
       </zip-file>
     </artifact-configuration>
     ```
   - gere um **API token** de usuário com permissão de *submitter*.
4. Configure no repositório:
   ```powershell
   "seu-token" | gh secret set SIGNPATH_API_TOKEN -R seerjo0/nexora
   "org-id" | gh variable set SIGNPATH_ORGANIZATION_ID -R seerjo0/nexora
   "nexora" | gh variable set SIGNPATH_PROJECT_SLUG -R seerjo0/nexora
   "release-signing" | gh variable set SIGNPATH_SIGNING_POLICY_SLUG -R seerjo0/nexora
   "nexora-windows" | gh variable set SIGNPATH_ARTIFACT_CONFIG_SLUG -R seerjo0/nexora
   ```
5. Para cada release publicada, execute o workflow manual
   [`.github/workflows/sign-release.yml`](../.github/workflows/sign-release.yml) em
   **Actions → Sign Windows release (SignPath) → Run workflow**, informando a tag (ex.: `v6.6.0`),
   e **aprove a solicitação no painel do SignPath** (confirmando que os binários correspondem
   ao build da tag). Ele recompila os binários a partir da tag no próprio workflow (para a
   verificação de origem do *Trusted build system*), envia o pacote ao SignPath, verifica
   `signtool /pa`, reassina o `latest.json` (minisign), recalcula `SHA256SUMS.txt` e substitui
   os assets da release.

> [!IMPORTANT]
> O [FAQ de desenvolvedores da Microsoft](https://learn.microsoft.com/en-us/defender-xdr/developer-faq)
> esclarece que **não existe um programa de "lista de confiança" automática** para
> desenvolvedores: a forma consistente de o Defender reconhecer um app é **assinar os binários
> com um certificado de autoridade pública confiável**. Enviar cada instalador ao portal de
> falso positivo (ver [FAQ.md](FAQ.md#por-que-o-windows-defender-acusou-trojanwin32bearfoosbml))
> ajuda a remover a detecção daquele hash específico para todos os usuários, mas uma versão nova
> (hash novo) precisa ser avaliada novamente até haver assinatura.

## Checklist rápido

```text
[ ] versão sincronizada (package.json, package-lock.json, tauri.conf.json, Cargo.toml/Cargo.lock)
[ ] CHANGELOG atualizado
[ ] docs/releases/vX.Y.Z.md criado
[ ] README/docs com nomes de instalador atualizados
[ ] segredos TAURI_SIGNING_PRIVATE_KEY / _PASSWORD configurados
[ ] npm ci + npm run tauri build OK (com assinatura)
[ ] checklist manual executado (inclui aba Versão)
[ ] commit + tag vX.Y.Z enviados
[ ] workflow Release verde
[ ] job linux (packages .deb/.rpm) verde no workflow Release
[ ] rascunho revisado (assets + latest.json + .sig + notas)
[ ] pacotes Linux (.deb/.rpm) e SHA256SUMS-linux.txt anexados
[ ] instalador baixado e testado
[ ] release publicada
[ ] latest.json abre e o OTA funciona em uma instalação anterior
[ ] links e badge conferidos
```
