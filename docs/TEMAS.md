# Manual de Desenvolvimento de Temas ZIP — Nexora (v7.0+)

Este manual descreve exatamente o formato esperado pelo **gerenciador de temas do Nexora**
(**Configurações > Personalização > Gerenciador de temas**). Anexado abaixo está o contrato
que uma LLM deve seguir ao gerar temas para o Nexora.

O Nexora atende **quatro serviços**: WhatsApp Web, Telegram Web, Discord e Instagram Direct.

---

## 1. Contexto

- Nexora: **Rust + Tauri 2**, com **WebView2** no Windows e **WebKitGTK** no Linux.
  Não há Stylus, Tampermonkey nem `GM_*`.
- Cada conta abre em uma **webview própria à direita da barra lateral**:
  `web.whatsapp.com`, `web.telegram.org/a/`, `discord.com/channels/@me` e
  `www.instagram.com/direct/inbox/`.
- **Um tema ativo por vez.** Aplicar recarrega as contas automaticamente.
- O CSS e o JS de serviços são **globais**: o mesmo `services.css` e `services.js` entram
  nos quatro serviços. O Instagram **não recebe nenhum shim do Nexora**, mas o JS global do
  tema **é executado nele também**: por padrão, restrinja o JS a WhatsApp, Telegram e Discord.

---

## 2. Arquivos do tema

```
app.css        CSS da interface do Nexora (janela principal, sidebar, configurações, etc.)
services.css   CSS injetado em WhatsApp, Telegram, Discord e Instagram
services.js    JS injetado (global) nos quatro serviços
app.html       HTML que substitui o painel principal (personalização profunda)
```

Todos são opcionais. Os nomes podem ser exatos (`app.css`) ou terminar em sufixo
(`-app.css`, `-services.css`, `-services.js`, `-app.html`). O instalador lê a **raiz do ZIP**
e **1 nível de subpasta**. Não repita o mesmo tipo na mesma pasta: só o primeiro encontrado vale.

### Como separar os serviços

No CSS, use seletores próprios de cada serviço (ids e variáveis são diferentes entre eles, então
não há conflito). No JS, teste o host:

```js
const host = location.hostname;
const whats = host.includes('whatsapp');
const tele  = host.includes('telegram');
const disc  = host.includes('discord');
// Instagram: só CSS, a menos que o usuário peça JS lá
if (!(whats || tele || disc)) return;
```

---

## 3. app.css (interface do app)

Redefina as variáveis em `:root, [data-theme]`, com `!important`:

```
--accent --accent-text --bg --surface --surface-2
--text --muted --border --radius --pad --font --font-size
```

**Seletores úteis:** `.sidebar`, `.brand-name`, `.accounts`, `.account`,
`.account.active`, `.content`, `.content-header`, `.icon-btn`, `.btn.primary`,
`.settings-tab.active`, `.theme-item.active`, `.modal`.

**Mantenha a largura da barra lateral**, pois o Rust posiciona as webviews com base nela.
O app não sabe se o serviço está em modo dia ou noite: o `app.css` é estático.

### Exemplo de `app.css`

```css
/* Tema "Hyrule" — exemplo */

/* 1. Cores (sempre com !important para vencer presets/ZIPs) */
:root, [data-theme] {
  --accent: #f59e0b !important;
  --accent-text: #ffffff !important;
  --bg: #fdfbf7 !important;
  --surface: #fffbeb !important;
  --surface-2: #fef3c7 !important;
  --text: #451a03 !important;
  --muted: #92400e !important;
  --border: #fcd34d !important;
  --radius: 16px !important;
  --pad: 8px !important;
  --font: "Segoe UI", system-ui, sans-serif !important;
  --font-size: 13px !important;
}

/* 2. Botões primários */
.btn.primary {
  background: var(--accent);
  border-color: transparent;
  box-shadow: 0 4px 12px rgba(245, 158, 11, 0.35);
}

/* 3. Abas ativas nas configurações */
.settings-tab.active {
  background: var(--accent);
  color: var(--accent-text);
}

/* 4. Sidebar */
.sidebar {
  background: var(--surface-2);
  border-right-color: var(--border);
}

/* 5. Contas na lateral */
.account.active {
  background: rgba(245, 158, 11, 0.12);
  border-color: var(--accent);
}

/* 6. Itens de tema na lista */
.theme-item.active {
  border-color: var(--accent);
  box-shadow: 0 0 0 2px rgba(245, 158, 11, 0.25) inset;
}
```

---

## 4. WhatsApp Web

As classes geradas mudam; prefira **ids, atributos e variáveis**:

```
#app #side #pane-side #main #main header #main footer
.message-in .message-out  #pane-side [role="row"]
#main footer [contenteditable="true"]
[data-asset-chat-background-dark]
--background-default --panel-background --incoming-background
--outgoing-background --primary --secondary --teal
--WDS-surface-default --WDS-content-default --WDS-accent
```

---

## 5. Telegram Web A

```
#LeftColumn #MiddleColumn .MiddleHeader
.Message .Message.own .message-content
.middle-column-footer #editable-message-text
--color-background --color-background-secondary --color-background-own
--color-text --color-text-secondary --color-primary
--color-chat-hover --color-chat-active --color-borders
```

> Esses seletores vêm de conhecimento geral das páginas e **não são garantidos**. Se o usuário
> não enviar o HTML atual, diga o que ficou sem verificação.

---

## 6. Discord

O Discord é uma aplicação React cujas classes têm **sufixo gerado**
(ex.: `chatContent_a7d72e`, ou `chatContent-3KubbW` em versões antigas). **Nunca use a classe
completa**: use um trecho estável com `[class*="..."]`.

### Variáveis de cor

O Discord define as cores como variáveis nos elementos de tema (`html` e `body` com
`.theme-dark`, `.theme-light`, `.theme-darker`, `.theme-midnight` e, na interface nova,
`.visual-refresh`). Para sobrescrever, use `!important` em `html`, `body` e nesses elementos:

```css
html, html body, html [class*="theme-"], html [class*="visual-refresh"] {
  --background-primary: #0a0a12 !important;     /* área do chat */
  --background-secondary: #11111c !important;   /* lista de canais */
  --background-secondary-alt: #11111c !important;
  --background-tertiary: #0a0a12 !important;    /* lista de servidores */
  --background-floating: #11111c !important;    /* menus e popouts */
  --background-modifier-hover: #0a0a12 !important;
  --background-modifier-active: #0a0a12 !important;
  --background-modifier-selected: #0a0a12 !important;
  --background-accent: #0a0a12 !important;
  --channeltextarea-background: #0a0a12 !important;
  --input-background: #0a0a12 !important;
  --text-normal: #ffffff !important;
  --text-default: #ffffff !important;
  --text-strong: #ffffff !important;
  --text-muted: #888888 !important;
  --header-primary: #ffffff !important;
  --header-secondary: #aaaaaa !important;
  --channels-default: #0a0a12 !important;
  --interactive-normal: #ffffff !important;
  --interactive-hover: #ffffff !important;
  --interactive-active: #ffffff !important;
  --text-link: #00a2ff !important;
  --brand-500: #5865f2 !important;
  --brand-experiment: #5865f2 !important;
  --brand-experiment-560: #4752c4 !important;
  --brand-experiment-600: #3d45b8 !important;
  --scrollbar-thin-thumb: #555555 !important;
  --scrollbar-auto-thumb: #555555 !important;
  /* família nova (interface atualizada) */
  --background-base-lowest: #0a0a12 !important;
  --background-surface-high: #11111c !important;
  --chat-background-default: #0a0a12 !important;
  --border-subtle: #222222 !important;
  --border-normal: #333333 !important;
}
```

- A família antiga está confirmada em temas de 2026.
- A família "base/surface" pertence à interface nova e **não foi confirmada**: defina as duas
  e avise o usuário quando algo não pegar.
- Variáveis de cor aceitam **só cor**: gradientes e imagens vão em `background` nos seletores,
  não nas variáveis.

### Seletores estáveis

```
section[class*="title_"]           cabeçalho do canal
[class*="chatContent_"]            área do chat
[class*="channelTextArea_"]        caixa do campo de mensagem
[class*="sidebar_"] [class*="guilds_"]   lista de canais / de servidores
[role="textbox"][data-slate-editor="true"]   campo de texto (editor Slate)
```

### Regras do Discord

- O Discord **não tem botão de enviar no desktop**: o envio é a tecla Enter no editor Slate.
  Enter com a lista de sugestões aberta (emojis, menções) seleciona a sugestão e não envia:
  aceite esse erro ao contar envios.
- Os seletores acima vêm de conhecimento geral e **não foram testados no app**. Peça ao
  usuário o HTML ou a classe do elemento se algo não pegar e declare o que ficou sem
  verificação.
- O tema deve ser **só visual**. Não envie mensagens, não chame a API do Discord e não
  automatize a conta (self-bots violam os termos do serviço).

---

## 7. Instagram

O Instagram é uma **webview oficial, sem shim do Nexora**. Todas as classes são embaralhadas
(ex.: `x1abc23`): **não use seletores de classe**. O que funciona é sobrescrever as variáveis
de cor `--ig-*`, que usam **trios RGB** (sem `rgb()`), e o fundo do `html` e do `body`.

```css
[id^="mount_"] {                      /* raiz do app do Instagram */
  --ig-primary-background: 10, 10, 18 !important;
  --ig-secondary-background: 10, 10, 18 !important;
  --ig-elevated-background: 10, 10, 18 !important;
  --ig-highlight-background: 10, 10, 18 !important;
  --ig-banner-background: 10, 10, 18 !important;
  --ig-primary-text: 255, 255, 255 !important;
  --ig-secondary-text: 200, 200, 200 !important;
  --ig-tertiary-text: 150, 150, 150 !important;
  --ig-separator: 50, 50, 50 !important;
  --ig-elevated-separator: 60, 60, 60 !important;
  --ig-stroke: 40, 40, 40 !important;
  --ig-link: 0, 149, 246 !important;
  --ig-primary-button: 0, 149, 246 !important;
  --ig-secondary-button: 100, 100, 100 !important;
  --ig-badge: 255, 0, 0 !important;
}
html:has([id^="mount_"]),
html:has([id^="mount_"]) body {
  background: rgb(10, 10, 18) !important; }
```

- Declare as variáveis em trio (ex.: `--meu-fundo-rgb: 10, 10, 18`) para usar em ambos os
  formatos: `var(--meu-fundo-rgb)` nos `--ig-*` e `rgb(var(--meu-fundo-rgb))` em `background`.
- Escopo tudo com `[id^="mount_"]` ou `html:has([id^="mount_"])` para não afetar os outros
  serviços, já que o `services.css` é global.
- Os nomes `--ig-*` vêm de estilos de comunidade e **não foram testados no Nexora**: avise o
  usuário. Só CSS: nunca envie mensagens nem automatize a conta.

---

## 8. Splash screen e identidade Aurora (Nexora 7)

A janela principal tem um **splash de ~800 ms** na abertura e variáveis da identidade Aurora.
Tudo é estilizável pelo `app.css`:

```
#splash            fundo do splash (usa var(--surface))
.splash-logo       caixa 64x64 com a letra "N" e fundo var(--aurora-gradient)
.splash-text       texto "Nexora"
.brand-logo        <img src="icon.png"> do cabeçalho da barra lateral
--aurora --aurora-soft --aurora-gradient --aurora-accent-text
                   (busca global, destaques e splash; defina também no app.css)
```

- Trocar o "N" por uma imagem: `font-size: 0` no `.splash-logo`,
  `background: url(data:...) center/contain no-repeat`, `border-radius: 0` e
  `box-shadow: none`, todos com `!important`.
- Trocar o logo da barra lateral: `.brand-logo { content: url(data:...); }` (é um `img`).
- O `app.css` só entra depois que o app carrega, então o splash pode piscar no visual padrão
  por uma fração de segundo.

---

## 9. Contrato do services.js

Roda dentro da página do serviço, **sem acesso à API do Tauri**. Deve ser uma IIFE idempotente
(pode rodar de novo a cada recarga):

```js
(() => {
  if (window.__meuTema || !/whatsapp|telegram|discord/.test(location.hostname)) return;
  window.__meuTema = true;
  // ...
})();
```

### Regras rígidas

- **Não altere `document.title` nem `window.Notification`.** O Nexora usa o título da página
  como canal interno de notificações (Discord, WhatsApp e Telegram) e substitui
  `Notification` por um shim antes do seu script.
- **Proibido:** `fetch`, XHR, WebSocket, scripts ou imagens remotas, ler mensagens ou
  contatos, cookies, `innerHTML` e `eval`. Use `localStorage` só com uma chave própria do
  tema.
- Animações com `pointer-events: none`, até 30 fps, respeitando `prefers-reduced-motion`.
  Som desligado por padrão.
- Faixa fixa no topo sem cobrir a página: reserve espaço com `margin-top` e altura
  `calc(100% - faixa)` no `body`. Aplique `position: relative` no `body` só em WhatsApp e
  Telegram, pois o Discord posiciona o próprio layout.
- Detectar envio: no WhatsApp e no Telegram, Enter em `[contenteditable]` ou clique no botão
  de enviar; no Discord, Enter no editor `[data-slate-editor="true"]`. Conte o evento, nunca
  leia o texto.

---

## 10. app.html (personalização profunda)

O conteúdo de `app.html` substitui o `innerHTML` de `main.content` da janela principal. A
partir da 6.1.0 o HTML é gerenciado somente pelo tema importado (não há editor na interface).
O original é restaurado em **Limpar personalização**.

```html
<main class="content" id="content">
  <header class="content-header">
    <div class="account-title" id="account-title">Nexora</div>
    <div class="content-actions">
      <button id="reload" class="icon-btn">⟳</button>
      <span class="unread-pill" id="unread-pill" hidden>0</span>
    </div>
  </header>
  <section class="hint" id="content-hint"></section>
</main>
```

- Mantenha os ids `#reload`, `#account-title` e `#unread-pill`. A barra lateral fica **fora**
  do `app.html`.
- As webviews das contas são nativas e ficam por cima: o `app.html` aparece principalmente sem
  conta aberta. Confirme no app.
- `<script>` inserido via `innerHTML` **não executa**: use CSS (`hover`, `:checked`,
  `details`) ou o `services.js`. Atributos como `onclick` executam, e a janela principal tem
  acesso ao Tauri (sem CSP): trate o `app.html` como código confiável e evite `onerror`,
  `onload` e `invoke`.
- Use as variáveis do app (`var(--surface)`, `var(--text)`, `var(--accent)`). Sem imagens ou
  fontes remotas.
- **`#content-hint`:** o app reescreve o `innerHTML` desse elemento (texto do painel, frase
  do dia e o aviso de perfis hibernados). Inclua
  `<section class="hint" id="content-hint"></section>` vazio dentro do layout e decore ao
  redor, sem texto fixo.
- Ao aplicar, o `app.html` só é gravado se tiver conteúdo: um tema sem `app.html` mantém o
  HTML do anterior.

---

## 11. Imagens no tema

- Embuta como **data URI em base64** (`webp`, com alpha para fundo transparente). Prefira
  tamanhos pequenos: splash e painel ~200 px, logo da barra lateral ~48 px, marca d'água ~320
  px com opacidade baixa (5 a 8%) já aplicada no arquivo.
- Locais comuns: splash (`.splash-logo`), logo da barra lateral (`.brand-logo`), imagem no
  `app.html`, marca d'água no fundo das conversas (`background` em camadas:
  `url(...) center / tamanho no-repeat, gradiente`) e ícone pequeno em faixas do
  `services.js`.
- Evite imagens grandes: cada data URI vai dentro do CSS injetado em todas as contas.

---

## 12. Empacotar, instalar e atualizar

- Compacte em `.zip` (não rar ou 7z): `zip -r meu-tema.zip .` dentro da pasta do tema.
- Instalar: **Selecionar arquivo**, **Instalar tema**, nome curto sem `/` nem `\`, depois
  **Aplicar**.
- Atualizar: reinstale com o mesmo nome (sobrescreve a pasta) e clique em **Aplicar** de novo.

---

## 13. Visual e conteúdo

- Contraste de texto de pelo menos **4,5:1**, inclusive nas mensagens e nos botões com a cor
  de destaque.
- Fontes locais com fallback; imagens pequenas como data URI.
- Imagens e símbolos de franquias podem ser usados quando o usuário envia o arquivo: embuta-o
  no tema. Não redesenhe nem invente logotipos ou personagens de memória: se a imagem não foi
  enviada, peça o arquivo ou crie arte original.

---

## 14. Roteiro de teste (entrega esperada)

Todos os arquivos completos, a árvore do ZIP, o comando para compactar e um roteiro de teste:

1. Nos **quatro serviços** (WhatsApp, Telegram, Discord e Instagram), claro e escuro.
2. Barra lateral recolhida (`Ctrl+B`).
3. Trocar de tema.
4. Atualizar tema (reinstalar com o mesmo nome e clicar em Aplicar).
5. Limpar para voltar ao padrão (**Limpar personalização**).

Liste o que não pôde ser verificado, principalmente:
- Seletores do Discord (classes geradas dinamicamente).
- Variáveis do Instagram (`--ig-*`, não testadas no Nexora).

---

*Este manual faz parte da documentação do Nexora 7.0+. Para dúvidas, abra uma issue no
repositório do Nexora ou no seu repositório de temas.*
