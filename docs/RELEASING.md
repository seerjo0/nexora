# Publicação de releases

Este documento descreve como versionar, testar e publicar o **Nexora** no GitHub. O
repositório já inclui o workflow [`.github/workflows/release.yml`](../.github/workflows/release.yml),
que compila e publica automaticamente ao enviar uma tag `v*`.

## Pré-requisitos

- Permissão de **write** no repositório (para criar tags/releases).
- GitHub Actions habilitado.
- Build local funcionando ([BUILD.md](BUILD.md)).
- Git configurado com nome/e-mail.

## 1. Definir a versão

O projeto usa **SemVer** (`MAJOR.MINOR.PATCH`):

- **MAJOR**: mudanças incompatíveis (ex.: formato de dados sem migração).
- **MINOR**: recursos novos compatíveis (ex.: foto por conta na 5.0.0).
- **PATCH**: correções compatíveis (ex.: 5.0.0).

A versão precisa estar sincronizada em:

| Arquivo | Campo |
|---|---|
| `package.json` | `"version"` |
| `src-tauri/tauri.conf.json` | `"version"` |
| `src-tauri/Cargo.toml` | `[package] version` |
| `src-tauri/Cargo.lock` | entradas do pacote `nexora` (atualizado pelo Cargo) |
| `README.md` / `README.en.md` | nomes de exemplo dos instaladores |
| `docs/INSTALL.md` / `docs/TUTORIAL.md` | nomes de exemplo dos instaladores |

Exemplo (PowerShell), para `5.0.0`:

```powershell
$v = "5.0.0"
(Get-Content package.json -Raw) -replace '"version": "4\.0\.0"', "`"version`": `"$v`"" |
  Set-Content package.json -NoNewline
(Get-Content src-tauri/tauri.conf.json -Raw) -replace '"version": "4\.0\.0"', "`"version`": `"$v`"" |
  Set-Content src-tauri/tauri.conf.json -NoNewline
(Get-Content src-tauri/Cargo.toml -Raw) -replace '(?m)^version = "4\.0\.0"$', "version = `"$v`"" |
  Set-Content src-tauri/Cargo.toml -NoNewline
cd src-tauri; cargo check; cd ..
```

> [!TIP]
> `cargo check` atualiza o `Cargo.lock`. Confirme com
> `Select-String -Path src-tauri/Cargo.lock -Pattern 'name = "nexora"' -Context 0,2`.

## 2. Atualizar o changelog

Adicione uma seção em [CHANGELOG.md](../CHANGELOG.md):

```markdown
## [5.0.0] — 2026-12-10

### Corrigido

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

## 4. Testar antes da tag

Em uma instalação limpa (ou pasta temporária, com `APPDATA`/`LOCALAPPDATA` de teste):

```powershell
npm ci
npm run tauri build
```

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
- [ ] desinstalar/reinstalar mantendo dados;
- [ ] `panic.log` ausente.

Registre a versão e os testes no PR/commit.

## 5. Commit e tag

```powershell
git add -A
git commit -m "chore(release): v5.0.0"
git push origin main
git tag -a v5.0.0 -m "Nexora 5.0.0"
git push origin v5.0.0
```

Enviar a tag dispara o workflow **Release** (`.github/workflows/release.yml`).

## 6. O que o workflow faz

1. Checkout, Node 20, Rust stable e cache.
2. Confere se a tag `vX.Y.Z` bate com `tauri.conf.json`, `package.json` e `Cargo.toml`.
3. `npm ci`.
4. `tauri build --bundles nsis,msi` (release otimizado).
5. Cria/atualiza a release da tag como **rascunho** com NSIS + MSI.
6. Gera `Nexora_<versão>_x64-portable.zip` com o executável.
7. Gera `SHA256SUMS.txt` para todos os assets.
8. Anexa o ZIP e o `SHA256SUMS.txt` ao rascunho.
9. Substitui as notas pelo conteúdo de `docs/releases/v<tag>.md`, se existir.

Acompanhe em **Actions → Release**. Se falhar, o log mostra o passo e o comando exato.

## 7. Revisar e publicar

1. Abra **Releases → rascunho da versão**.
2. Confira:
   - tag correta (`v5.0.0`);
   - assets: `Nexora_5.0.0_x64-setup.exe`, MSIs, ZIP portátil, `SHA256SUMS.txt`;
   - notas e links.
3. Baixe o instalador do próprio rascunho e teste uma instalação limpa.
4. Clique em **Publish release**.

> [!IMPORTANT]
> Não publique uma release sem testar o asset baixado. O build do CI pode diferir do local
> (cache, versões de runner, WiX).

## 8. Pós-release

- Verifique os links do README (badge de versão, download).
- Confirme que a página **Releases** mostra a versão mais recente.
- Anuncie (se aplicável) com um resumo e o link.
- Abra issues para problemas conhecidos que ficaram de fora.

### Conferir hashes baixados

```powershell
Get-FileHash .\Nexora_5.0.0_x64-setup.exe -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

## Build manual (fallback)

Se o Actions estiver indisponível:

```powershell
npm ci
npm run tauri build
```

Crie a release manualmente em **Releases → Draft a new release**, envie a tag, anexe os
arquivos de `src-tauri\target\release\bundle\` e o ZIP portátil, e cole as notas.

## Hotfix

Para uma correção urgente:

1. crie uma branch a partir da tag afetada (`hotfix/5.0.0`);
2. aplique a correção mínima;
3. bump de **PATCH**;
4. repita os passos 2–7;
5. faça merge em `main` depois de publicado.

## Assinatura de código (opcional)

O workflow publica binários **sem assinatura**. Para assinar, configure um certificado
Authenticode e adicione um passo de `signtool` antes do upload (ou assine os assets e envie
manualmente). Nunca armazene o `.pfx`/senha no repositório — use **Secrets** e restrinja o
acesso.

## Checklist rápido

```text
[ ] versão sincronizada (package.json, tauri.conf.json, Cargo.toml/Cargo.lock)
[ ] CHANGELOG atualizado
[ ] docs/releases/vX.Y.Z.md criado
[ ] README/docs com nomes de instalador atualizados
[ ] npm ci + npm run tauri build OK
[ ] checklist manual executado
[ ] commit + tag vX.Y.Z enviados
[ ] workflow Release verde
[ ] rascunho revisado (assets + notas)
[ ] instalador baixado e testado
[ ] release publicada
[ ] links e badge conferidos
```
