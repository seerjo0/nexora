# Arquitetura

Documento técnico de como o **Nexora 5.2.1** funciona por dentro. Para compilar, veja
[BUILD.md](BUILD.md).

## Visão geral

```mermaid
flowchart LR
    UI["Frontend<br/>HTML/CSS/JS"] -->|invoke| CMD["Comandos Tauri<br/>(Rust)"]
    CMD --> STATE["AppState<br/>contas · settings · não-lidas"]
    STATE --> SVC["Service registry<br/>WhatsApp · Telegram"]
    STATE --> FILES["JSON<br/>%APPDATA%"]
    CMD --> WV["WebView2 filho<br/>wa-&lt;id&gt; / tg-&lt;id&gt;"]
    WV -->|título especial| TITLE["on_document_title_changed"]
    TITLE --> CMD
    CMD --> NOTIFY["Toast nativo<br/>notify-rust"]
    CMD --> TRAY["Bandeja<br/>Tauri tray"]
    CMD --> SHELL["ShellExecuteW<br/>navegador padrão"]
    CMD --> TG["Telegram Web<br/>#?tgaddr="]
    TRAY --> UI
    SHELL --> FOCUS["SetForegroundWindow<br/>janela do navegador"]
```

O app é um único processo Rust com:

- **uma janela principal** (`main`) com o HTML do Nexora (sidebar + área de conteúdo);
- **N webviews filhos** nativos (`wa-<id>` para WhatsApp, `tg-<id>` para Telegram), um por
  conta, embutidos na área de conteúdo;
- **um registro de serviços** (`Service`) que descreve URL, hosts permitidos, prefixo de
  janela, cor e capacidades de cada mensageiro;
- **um frontend leve** (HTML/CSS/JS sem framework) que conversa com o Rust via
  `invoke`/eventos do Tauri;
- integrações do Windows: bandeja, notificações, protocolos, instância única e
  `ShellExecuteW`.

O estado global fica em `AppState` (`Mutex` para contas, configurações, conta ativa,
visibilidade dos webviews, largura da sidebar, mapas anti-duplicidade e navegação pendente).

## Serviços

`Service` é a peça central da modularização. Cada variante fornece:

| Método | WhatsApp | Telegram |
|---|---|---|
| `url()` | `https://web.whatsapp.com/` | `https://web.telegram.org/a/` |
| `window_prefix()` | `wa` | `tg` |
| `allowed_hosts()` | WhatsApp + CDNs | Telegram, `t.me`, `telesco.pe` + CDNs |
| `internal_domains()` | usados pelo shim de links | usados pelo shim de links |
| `default_color()` | `#21c063` | `#229ED9` |
| `supports_avatar_capture()` | sim | não (envie uma imagem) |

Para adicionar um mensageiro, acrescente uma variante a `Service` e preencha esses métodos;
o restante do app (criação de webview, política de links, notificações, mute, zoom, layout)
já consulta o registro em vez de assumir WhatsApp. Contas antigas sem o campo `service` caem
em `whatsapp` por `#[serde(default)]`.

## Stack

| Camada | Tecnologia |
|---|---|
| Runtime | Rust 2021, Tauri 2 |
| WebView | WebView2 (Chromium/Edge) por conta |
| Frontend | HTML + CSS + JavaScript (ES modules) |
| Persistência | JSON atômico via `serde_json` + `fs::rename` |
| Notificações | `notify-rust` (Windows), fallback PowerShell |
| Bandeja | `tauri::tray` |
| Instância única | `tauri-plugin-single-instance` |
| Deep links | `tauri-plugin-deep-link` |
| Atualizações OTA | `tauri-plugin-updater` + `latest.json` do GitHub Releases |
| Autostart | `tauri-plugin-autostart` |
| Estado da janela | `tauri-plugin-window-state` (SIZE, POSITION, MAXIMIZED) |
| Links externos | `ShellExecuteW` + `AllowSetForegroundWindow` via `windows-sys` |
| Navegador padrão | Registro `UserChoiceLatest` → `HKCR\<ProgId>\shell\open\command` |

## Janela e webviews

O Nexora usa o recurso **unstable** `add_child` do Tauri 2 para embutir webviews nativos.

- A sidebar é HTML; a área à direita é ocupada pelo webview da conta ativa.
- Os webviews são posicionados em **pixels físicos**, considerando o DPI:
  `x = largura_sidebar * escala`, `y = 0`, `w = largura_janela - sidebar`, `h = altura`.
- Ao trocar de conta, todos os webviews são reposicionados e apenas o ativo fica visível.
- Ao abrir configurações/nova conta, `set_webviews_visible(false)` esconde **todos** os
  webviews — senão o webview nativo ficaria por cima do diálogo HTML.
- `Ctrl+B` altera a largura lógica da sidebar (200 px ↔ 56 px) e dispara novo layout.

> [!WARNING]
> `Window::add_child` faz `send_user_message(...)` + `rx.recv()` e **bloqueia esperando a
> main thread**. Por isso a criação dos webviews acontece em uma `std::thread` fora do
> `setup`; chamar `add_child` na main thread trava o app.

## Isolamento por conta

Cada conta recebe:

- **`data_directory`**: `%LOCALAPPDATA%\com.nexora.app\profiles\nexora-<id>`;
- **`profile_identifier`**: 16 bytes hexadecimais derivados do UUID da conta.

Isso separa cookies, IndexedDB, cache, service workers e storage. Duas contas podem estar
logadas em números diferentes sem interferência. O `profile_identifier` evita que o WebView2
compartilhe o mesmo perfil nomeado quando os webviews vivem na mesma janela/ambiente.

O HTML principal e os webviews usam permissões definidas em
`src-tauri/capabilities/default.json` (apenas `main`, `wa-*`, `tg-*` e `settings`).

## Persistência

Arquivos em `%APPDATA%\com.nexora.app\`:

- `accounts.json` — `{ version, accounts[] }`:
  - `id`, `name`, `color`, `enabled`, `notifications`, `unread`, `zoom`, `custom_css`,
    `custom_js`, `avatar`;
- `nexora-settings.json` — tema, accent, fonte, densidade, notificações, downloads, CSS/JS
  global, autostart, bandeja, DevTools etc.

A escrita é atômica: grava `<arquivo>.tmp` e faz `rename` por cima. Se o JSON estiver
corrompido, o app inicia com os valores padrão em vez de falhar. `#[serde(default)]` garante
compatibilidade com arquivos de versões anteriores.

## Canal de título (JS → Rust)

O IPC remoto do Tauri é bloqueado nos webviews dos serviços e o CSP da página impede chamadas
para `localhost`. Para levar dados da página ao Rust, o Nexora usa um canal simples:

1. o shim define `document.title` com um **prefixo invisível** + payload em base64;
2. o Tauri dispara `on_document_title_changed`;
3. o Rust decodifica, trata e **restaura o título original** (250 ms).

Marcadores:

| Marcador | Uso | Payload |
|---|---|---|
| `\u2063WN\u2063` | notificação rica | JSON `{ "t": contato, "b": mensagem }` |
| `\u2063WL\u2063` | clique em link | URL em UTF-8 |
| `\u2063WA\u2063` | foto do perfil | data URL WebP/JPEG |

> [!IMPORTANT]
> O título do WebView2 é truncado em **4096 caracteres**. A captura de avatar usa WebP
> compacto (≤ 2.900 caracteres) e o Rust valida a imagem completa (EOI/RIFF/IEND) antes de
> salvar, rejeitando payloads truncados.

## Notificações

O shim (gerado por serviço a partir de `NOTIFY_SHIM_TEMPLATE`) intercepta a `Notification`
API da página e envia contato + mensagem pelo canal `WN`. O Rust:

1. verifica `notifications_enabled`, `mute_all` e `account.notifications`;
2. aplica a privacidade: corpo `Contato: mensagem`, só mensagem, ou `Nova mensagem…`;
3. limita o corpo a 240 caracteres;
4. deduplica por conta em uma janela de 1,2 s (evento do shim + título da página);
5. mostra o toast com **título = nome da conta** via `notify-rust` e `app_id`
   `com.nexora.app`; se falhar, tenta o fallback do PowerShell.

A permissão de `Notification` do WebView2 é negada de propósito, para o serviço não mostrar
notificações próprias além do toast do Nexora. Quando a página não fornece o payload rico, o
título do documento (`(N) WhatsApp`, por exemplo) é usado como fallback: atualiza o contador
e, se o número aumentou, mostra `1 nova mensagem` / `N novas mensagens`.

## Links externos

O clique esquerdo em links era consumido pelo JavaScript da página e não chegava ao
`on_new_window`/`on_navigation` do Tauri. A solução combina três camadas:

```mermaid
sequenceDiagram
    participant U as Usuário
    participant P as Serviço Web (JS)
    participant S as Shim (captura)
    participant R as Rust
    participant B as Navegador padrão
    participant C as Conta do serviço
    U->>P: clique esquerdo no link
    P-->>S: evento click (fase de captura)
    S->>S: preventDefault + stopPropagation
    S->>R: título WL + base64(url)
    R->>R: classifica (service_link)
    alt link de conversa WhatsApp/Telegram
        R->>C: abre a conta certa + deep link
    else link comum
        R->>B: ShellExecuteW(url)
        R->>B: SetForegroundWindow
    end
```

1. **Shim de captura**: listener `click` em `window` (fase de captura, `button === 0`)
   verifica se o alvo está dentro de `a[href]` http(s) **externo** ao serviço. Se sim, cancela
   o evento e envia a URL. `mousedown`/`mouseup` cobrem builds que abrem no meio do gesto,
   exigindo o mesmo link e deslocamento < 8 px (não abre ao arrastar/selecionar texto). O
   `click` sintético seguinte é suprimido.
2. **Hosts internos**: `Service::is_allowed_url` libera os domínios do serviço e seus CDNs;
   esses links continuam dentro do webview. `on_new_window`/`on_navigation` também bloqueiam
   navegação externa e a encaminham para o destino correto.
3. **Roteamento por serviço**: `service_link` reconhece `whatsapp://`, `wa.me`,
   `api.whatsapp.com/send`, `tg://`, `t.me` e `telegram.me`. `open_chat_in_service` escolhe a
   conta ativa se ela for do serviço, senão a primeira daquele serviço, e aplica o deep link
   (com `pending_nav` se o webview ainda estiver carregando). Sem conta do serviço, o link vai
   para o navegador.
4. **Abertura e foco**: o Rust resolve o navegador padrão em
   `HKCU\...\UrlAssociations\https\UserChoiceLatest\ProgId` e depois
   `HKCR\<ProgId>\shell\open\command`, chama `ShellExecuteW`, `AllowSetForegroundWindow` e
   `SetForegroundWindow`. Janelas de Picture-in-Picture e janelas pequenas são ignoradas.

O dedupe por URL (`last_link_ms`, 1,5 s) evita abrir duas vezes quando o mesmo clique chega
pelo shim **e** por `on_new_window`/`on_navigation`.

## Foto de perfil

```mermaid
sequenceDiagram
    participant UI as Configurações
    participant R as Rust
    participant W as WebView da conta
    participant F as accounts.json
    UI->>R: capture_account_avatar(id)
    R->>W: eval(WA_AVATAR_CAPTURE_JS)
    W->>W: localiza img do perfil + canvas 128px
    W->>R: título WA + data URL WebP
    R->>R: valida imagem completa
    R->>F: salva avatar
    R-->>UI: avatar-updated
```

- **Upload**: o frontend lê o arquivo, recorta o centro em quadrado, redimensiona para
  256×256 JPEG e chama `set_account_avatar`; o Rust valida e persiste. Funciona para qualquer
  serviço.
- **WhatsApp**: `WA_AVATAR_CAPTURE_JS` procura `#side header img`, variantes de `alt`
  (“Perfil”/“Profile”), `[data-testid="default-user"]` e, por último, `header img`.
  Desenha no canvas, recorta o quadrado e tenta WebP em tamanhos/qualidades decrescentes até
  caber no orçamento do título.
- **Telegram**: a captura automática não está disponível
  (`Service::supports_avatar_capture() == false`); o usuário envia uma imagem do computador.
- A UI escuta `accounts-changed` e `avatar-updated`, e em caso de falha
  `avatar-capture-failed` exibe uma mensagem orientando a abrir/aguardar o WhatsApp.

## Bandeja, instância única e deep links

- A bandeja é criada **em runtime** (`build_tray`), não pelo `tauri.conf.json`. Isso evita
  uma segunda inicialização do plugin de bandeja. A preferência **Mostrar ícone na bandeja**
  só alterna a visibilidade (`apply_tray_visibility`), sem recriar o ícone.
- Fechar a janela só esconde para a bandeja quando `close_to_tray && tray_enabled`; caso
  contrário, encerra. Iniciar minimizado também exige `tray_enabled` (evita app sem janela e
  sem ícone). O menu tem abrir, configurações, silenciar e sair.
- `tauri-plugin-single-instance` é o único mecanismo de instância única. Ao abrir o app de
  novo, a janela existente é restaurada e os argumentos são repassados.
- Protocolos `nexora://`, `whatsapp://` e `tg://` são registrados no HKCU pelo plugin. O
  parser do WhatsApp aceita `send?phone=`, `chat?phone=`, `whatsapp://<número>`,
  `nexora://<número>`, `wa.me/<número>` e `api.whatsapp.com/send?phone=`. O parser do
  Telegram converte `https://t.me/...` em `tg://resolve`, `tg://join`, `tg://privatepost`,
  `tg://addstickers` etc. e abre via `https://web.telegram.org/a/#?tgaddr=...`.
- `open_chat_in_service` escolhe a conta do serviço e usa `pending_nav` quando o webview ainda
  está carregando; links de serviços sem conta vão para o navegador. As preferências
  `links_whatsapp` e `links_telegram` permitem desligar esse roteamento.
- O autostart usa HKCU Run com `--hideStart`; o estado da janela persiste apenas tamanho,
  posição e maximização.

## Atualizações OTA

```mermaid
sequenceDiagram
    participant S as Startup / aba Versão
    participant R as Rust (tauri-plugin-updater)
    participant G as GitHub Releases
    participant U as UI
    S->>R: check_update()
    R->>G: GET /releases/latest/download/latest.json
    G-->>R: versão + notas + URL assinada
    R->>R: compara com package_info().version
    R-->>U: UpdateInfo { current, available, version, notes, date }
    U->>R: install_update()
    R->>G: baixa o instalador
    R->>U: update-progress { downloaded, total }
    R->>R: verifica assinatura minisign
    R->>R: executa NSIS e reinicia
```

- **Verificação automática**: uma vez por inicialização, 12 s após o setup, em uma thread
  separada (`schedule_update_check`); o resultado é emitido como `update-available`.
- **Verificação manual**: comando `check_update`, chamado por **Configurações → Versão**.
- **Instalação**: `install_update` baixa o artefato, valida a assinatura e executa o instalador
  NSIS (`installMode: passive`); o app reinicia ao concluir.
- **Assinatura**: `bundle.createUpdaterArtifacts = true` e a chave pública em
  `plugins.updater.pubkey`; a privada fica nos segredos do repositório e nunca é versionada.
- **Endpoint**: `https://github.com/seerjo0/nexora/releases/latest/download/latest.json`,
  gerado pelo workflow de release com `tauri-action`.

## Segurança e privacidade

- Sem telemetria; nenhum servidor próprio.
- Dados locais em `%APPDATA%`/`%LOCALAPPDATA%` (JSON em texto claro e perfis WebView2).
- CSP do Tauri desativado (`csp: null`) porque os serviços web exigem; o isolamento vem do
  WebView2 por perfil.
- CSS/JS customizado roda no contexto da página e deve vir apenas de fontes confiáveis.
- O instalador não tem certificado Authenticode comercial (SmartScreen pode avisar), mas as
  **atualizações OTA são assinadas** com minisign e verificadas antes da instalação; confira
  também o SHA-256 publicado na release.

## Limitações de projeto

- Recursos dependem do DOM de cada serviço (notificações, avatar, links). Mudanças no
  WhatsApp ou no Telegram podem exigir ajustes nos seletores.
- A captura automática de avatar existe apenas para WhatsApp; no Telegram o caminho é upload.
- WebView2 = vários processos do Chromium; memória cresce com o número de contas configuradas.
- O canal de título é limitado a 4096 caracteres; qualquer payload precisa caber nesse
  orçamento após base64.
- Somente Windows: bandeja, notificações, `ShellExecuteW` e registro são específicos.
