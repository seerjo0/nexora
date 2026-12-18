# Projeto de Implementação — Suporte ao Discord no Nexora

**Objetivo:** Adicionar o Discord como terceiro serviço suportado pelo Nexora, ao lado de WhatsApp Web e Telegram Web, mantendo a arquitetura de webviews isolados por conta, fallback de notificações nativas e suporte a mods/temas.

**Status:** Planejamento (não implementado)

---

## 1. Contexto e escopo

O Nexora é um hub multichat modular (Rust + Tauri 2) que atualmente suporta:

- **WhatsApp Web** (`web.whatsapp.com`)
- **Telegram Web** (`web.telegram.org`)

Cada serviço roda em um **webview isolado por conta** (WebView2 no Windows, WebKitGTK no Linux), com perfil próprio, cookies/storage/cache independentes. A injeção de CSS/JS global, notificações nativas e shims de avatar/link são feitos via `initialization_script` e canais `document.title`.

**Escopo desta etapa (MVP):**
- Abrir o Discord web (`discord.com`) em webview isolado por conta.
- Detecção de não-lidas a partir do título da janela.
- Notificação nativa simples (título + remetente + prévia).
- Suporte a injeção de CSS/JS global (mesmo mecanismo de temas/mods já existente).
- Conta na barra lateral com nome, cor e avatar.

**Fora do escopo desta etapa (fases futuras):**
- Captura de avatar do Discord via canvas (como já existe para WA/TG).
- Clique em link externo → abrir navegador padrão.
- Integração com API do Discord (bot token, webhook) — apenas leitura via web, sem usar APIs privadas.
- Sincronização de histórico/mensagens apagadas (reuso do módulo de recuperação se aplicável).

---

## 2. Arquitetura alvo

### 2.1 Novo `Service` para Discord

Adicionar `Service::Discord` ao enum em `src-tauri/src/lib.rs`, com:

| Campo | Valor |
|-------|-------|
| `url` | `https://discord.com/channels/@me` |
| `hosts` | `discord.com`, `canary.discord.com`, `ptb.discord.com` |
| `prefixo de janela` | `Discord` |
| `cor padrão` | `#5865F2` (Brand Blue do Discord) |
| `internal_domains()` | retorna `["discord.com", "canary.discord.com", "ptb.discord.com"]` |
| `is_allowed_url()` | permite apenas domínios do Discord na janela |

### 2.2 WebView isolado por conta

Mesmo padrão das contas existentes:

- `data_directory`: `%LOCALAPPDATA%\com.nexora.app\profiles\nexora-<id>\discord` (Windows) ou `~/.local/share/com.nexora.app/profiles/nexora-<id>/discord` (Linux).
- `profile_identifier`: 16 bytes derivados do `id` da conta (determinístico).
- `initialization_script`: `USER_AGENT_SHIM_JS` + shim de notificação do Discord + shim de recuperação (se ativado).

### 2.3 Detecção de não-lidas

O Discord web altera o título da aba quando há menções/mensagens não lidas, no formato:

```
(12) Discord
```

Ou similar. Reutilizar a lógica existente de `parse_unread(&title)` que já extrai números do início do título.

### 2.4 Notificações nativas

Criar `discord_shim_js(service)` similar ao `notify_shim_js(service)` existente, que:

- Intercepta a `Notification API` da página antes dos scripts do Discord.
- Extrai remetente (nome do servidor/canal) e conteúdo da mensagem.
- Envia ao Rust pelo canal `document.title` com marcador próprio, ex.: `\u2063DI\u2063` (Discord Incoming).

O Rust decodifica e chama `notify_from_page()` (já existente para WhatsApp/Telegram).

### 2.5 Barra lateral e conta

- A conta aparece na barra lateral com nome, cor (`#5865F2`) e avatar (iniciais + cor por padrão, ou avatar enviado pelo usuário).
- `Account.service` passa a aceitar `Discord`.

---

## 3. Arquivos afetados

### Backend (`src-tauri/src/lib.rs`)

1. `enum Service` — adicionar variante `Discord`.
2. `Service::url()`, `Service::internal_domains()`, `Service::is_allowed_url()`, `Service::service_link()` — tratar Discord.
3. `Account` — nenhum campo novo necessário (usa `service`, `id`, `name`, `color`, `avatar`, `zoom`, `custom_js`, `enabled`).
4. `create_or_focus_account_window()` — já é genérico por `service`; não precisa de mudança específica, exceto garantir que `discord_shim_js` seja injetado.
5. `on_document_title_changed()` — adicionar `parse_discord_title()` para não-lidas + canal de notificação do Discord.
6. `notify_shim_js()` / novo `discord_shim_js()` — injetar no webview do Discord.
7. `invoke_handler` — nenhum comando novo obrigatório (reusa `set_setting`, `list_accounts`, etc.).

### Frontend (`src/`)

1. `src/main.js`:
   - `SERVICES` — adicionar `discord: { name: "Discord", short: "DC", color: "#5865F2" }`.
   - `serviceOf()` — já funciona por `acc.service`.
   - `createAccount()` / modal de conta — a opção "Discord" aparece no seletor de serviço automaticamente.
   - `syncSettingsForm()` — não precisa de mudança específica.

2. `src/index.html` — nenhuma mudança obrigatória (o seletor de serviço já é genérico).

3. `src/styles.css` — nenhuma mudança obrigatória (usa `--accent` e variáveis existentes).

### Documentação

- `docs/DISCORD.md` — manual do usuário (contas Discord).
- `CHANGELOG.md` — entrada em "[Não lançado]".
- `registros.md` — progresso fora do repo.

---

## 4. Fases de implementação

### Fase 1 — Suporte básico (webview isolado + não-lidas)

| Tarefa | Arquivo | Descrição |
|--------|---------|-----------|
| 1.1 | `lib.rs` | Adicionar `Service::Discord` ao enum e implementar `url()`, `internal_domains()`, `is_allowed_url()`. |
| 1.2 | `lib.rs` | Adicionar cor padrão `#5865F2` e prefixo de janela "Discord". |
| 1.3 | `main.js` | Adicionar Discord ao objeto `SERVICES`. |
| 1.4 | `lib.rs` | Reutilizar `parse_unread` para detectar não-lidas no título do Discord. |
| 1.5 | `lib.rs` | Validar: abrir conta Discord em webview isolado, título detecta não-lidas. |

**Critério de aceitação Fase 1:** É possível adicionar uma conta do Discord, fazer login pelo webview e ver o contador de não-lidas subir na barra lateral quando há mensagens/menções.

### Fase 2 — Notificações nativas

| Tarefa | Arquivo | Descrição |
|--------|---------|-----------|
| 2.1 | `lib.rs` | Criar `discord_shim_js(service)` que intercepta `Notification API` da página. |
| 2.2 | `lib.rs` | Adicionar marcador `\u2063DI\u2063` e `parse_discord_title()` no `on_document_title_changed`. |
| 2.3 | `lib.rs` | Injetar `discord_shim_js` no webview do Discord via `initialization_script`. |
| 2.4 | `main.js` | A opção "Mostrar conteúdo da mensagem" e "Incluir nome do contato" já funcionam genericamente. |

**Critério de aceitação Fase 2:** Ao receber uma mensagem no Discord web, aparece um toast nativo do Windows/Linux com o servidor/canal e prévia da mensagem.

### Fase 3 — Temas e mods

| Tarefa | Arquivo | Descrição |
|--------|---------|-----------|
| 3.1 | `main.js` | O mecanismo de `global_css` / `global_js` já é genérico por serviço; mods CSS/JS funcionam no Discord. |
| 3.2 | `styles.css` | Opcional: adicionar estilos específicos de Discord se necessário. |

**Critério de aceitação Fase 3:** Um mod CSS instalado no Nexora é injetado no webview do Discord.

### Fase 4 — Recuperação de mensagens apagadas (opcional)

Reusar o módulo `Deleted Message Recovery` já implementado:

- O shim de recuperação (`recovery_shim_js`) já é injetado em todos os webviews.
- Seletores DOM do Discord precisarão ser mapeados (`.message`, `[data-list-item-id]`, etc.) — trabalho de engenharia reversa dos seletores do Discord.

**Critério de aceitação Fase 4:** Mensagens apagadas no Discord são preservadas localmente e detectadas (mesmo limitação de seletores instáveis do WhatsApp/Telegram).

### Fase 5 — Testes, docs e release

| Tarefa | Descrição |
|--------|-----------|
| 5.1 | Teste manual com conta real do Discord (login, não-lidas, notificação). |
| 5.2 | `docs/DISCORD.md` — manual do usuário. |
| 5.3 | `CHANGELOG.md` — entrada em "[Não lançado]". |
| 5.4 | `cargo fmt --check`, `cargo check --quiet`, `node --check src/main.js`. |
| 5.5 | Bump de versão, tag e release no GitHub. |

---

## 5. Riscos conhecidos

| Risco | Impacto | Mitigação |
|-------|---------|-----------|
| Seletores DOM do Discord mudam frequentemente | Falha na detecção de não-lidas ou notificações via shim | A detecção por título (`(N) Discord`) é mais estável que seletores DOM; fallback seguro. |
| Discord pode bloquear automação/webview | Conta pode ser sinalizada | O Nexora apenas abre o web oficial; não usa tokens, bots ou APIs privadas. O usuário faz login manualmente. |
| ToS do Discord contra clientes terceiros | Risco de banimento da conta | O Nexora não é um cliente alternativo; é um wrapper do Discord web oficial. Mesmo assim, usar por conta e risco. |
| Mídia (imagens, áudio) não capturada nesta etapa | Funcionalidade limitada | Fica para fase futura; texto e não-lidas funcionam no MVP. |
| Vários webviews Discord consomem RAM | Desempenho | Cada conta tem perfil isolado; é o mesmo custo das contas WhatsApp/Telegram existentes. |

---

## 6. Privacidade e segurança

- **Nenhum token ou senha é armazenado pelo Nexora.** O login é feito diretamente no webview do Discord (cookies do próprio perfil isolado).
- **Nenhuma mensagem é enviada a servidores externos.** Tudo fica local no computador do usuário.
- **Não usar APIs privadas do Discord.** Toda a leitura é feita pelo DOM/web oficial.
- **Cookies/sessões nunca entram no backup** (mesma política das contas WhatsApp/Telegram).

---

## 7. Checklist de validação (manual)

- [ ] `cargo fmt --check` aprovado
- [ ] `cargo check --quiet` aprovado
- [ ] `node --check src/main.js` aprovado
- [ ] Adicionar conta do Discord pelo modal de contas
- [ ] Fazer login no Discord web dentro do webview
- [ ] Ver se o contador de não-lidas sobe ao receber mensagem/menção
- [ ] Ver se toast nativo aparece (Windows/Linux)
- [ ] Ver se o ícone da bandeja mostra badge de não-lidas
- [ ] Ver se a conta aparece na barra lateral com cor `#5865F2`
- [ ] Reiniciar o Nexora e confirmar que a conta Discord persiste (sem sessão — preciso logar novamente)

---

## 8. Estimativa de esforço

| Fase | Esforço estimado |
|------|------------------|
| Fase 1 (webview + não-lidas) | 1–2 dias |
| Fase 2 (notificações nativas) | 1–2 dias |
| Fase 3 (temas/mods) | 0,5 dia (reuso do existente) |
| Fase 4 (recuperação) | 2–3 dias (mapeamento de seletores) |
| Fase 5 (testes/docs/release) | 1 dia |
| **Total MVP (Fases 1–3)** | **~3–5 dias** |

---

## 9. Próximos passos

1. Aprovar este plano com o usuário.
2. Criar branch `feature/discord` (ou trabalhar direto em `main`, conforme política do repo).
3. Implementar Fase 1 e validar com conta real.
4. Implementar Fase 2 e validar notificações.
5. Commit, tag, release.
