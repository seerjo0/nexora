// Nexora 7.0.0 - frontend do shell (Rust + Tauri 2).
// Comunicação com o backend Rust via `window.__TAURI__` (withGlobalTauri).

// IMPORTANTE: não desestruturar no topo-level; se `__TAURI__` ainda não existir,
// resolvemos lazy dentro de wrappers e NUNCA quebramos o `wire()` dos botões.
const $ = (sel) => document.querySelector(sel);
const state = { accounts: [], settings: null, active: "", totalUnread: 0, avatarAccountId: "", update: null, splashVisible: true, searchQuery: "", searchResults: [], searchIndex: -1, quickReplies: [] };

const SERVICES = {
  whatsapp: { name: "WhatsApp", short: "WA", color: "#21c063" },
  telegram: { name: "Telegram", short: "TG", color: "#229ED9" },
  discord: { name: "Discord", short: "DC", color: "#5865F2" },
  instagram: { name: "Instagram", short: "IG", color: "#E1306C" },
};
const serviceOf = (acc) => SERVICES[acc && acc.service] || SERVICES.whatsapp;

// ------------------------------------------------------------------- mods 2.0
// CSS-first: regras visuais são CSS puro. Regras de texto compartilham UM único
// MutationObserver (em vez de um observer + querySelectorAll por mod), tornando
// o custo proporcional apenas ao que mudou no DOM e não ao tamanho da conversa.
const MODS_TEXT_ENGINE_JS = `(function(){
  if (window.__nexoraModsV2) return;
  window.__nexoraModsV2 = true;
  var rules = (window.__nexoraModsRules || []).map(function(r){
    try { return new RegExp(r.src, r.flags || 'i'); } catch (e) { return null; }
  }).filter(Boolean);
  if (!rules.length) return;
  function checkText(node) {
    if (!node || node.nodeType !== 3) return;
    var txt = (node.nodeValue || '').trim();
    if (!txt || txt.length > 80) return;
    var el = node.parentElement;
    if (!el || el.hasAttribute('data-nexora-mod-hidden')) return;
    for (var i = 0; i < rules.length; i++) {
      if (rules[i].test(txt)) {
        el.setAttribute('data-nexora-mod-hidden', '1');
        el.style.setProperty('display', 'none', 'important');
        return;
      }
    }
  }
  function walk(root) {
    if (!root || root.nodeType !== 1) return;
    var w = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, null);
    var t;
    while ((t = w.nextNode())) checkText(t);
  }
  function scan() { walk(document.body); }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', scan);
  else scan();
  new MutationObserver(function(list){
    for (var i = 0; i < list.length; i++) {
      var m = list[i];
      if (m.type === 'characterData') { checkText(m.target); continue; }
      for (var j = 0; j < m.addedNodes.length; j++) {
        var n = m.addedNodes[j];
        if (n.nodeType === 1) walk(n);
        else if (n.nodeType === 3) checkText(n);
      }
    }
  }).observe(document.body, { childList: true, subtree: true, characterData: true });
})();`;

const MODS = [
  {
    id: "priv-acesso",
    name: "Privacidade: ocultar 'online'",
    desc: "Esconde o status 'online' do contato no cabeçalho da conversa.",
    textRule: "^(online|online\\s+hoje)$",
  },
  {
    id: "priv-digitando",
    name: "Privacidade: ocultar 'digitando...'",
    desc: "Esconde o indicador de digitação do contato.",
    textRule: "(digitando|escrevendo|typing|recording|gravando)",
  },
  {
    id: "priv-leitura",
    name: "Privacidade: ocultar confirmações de leitura",
    desc: "Esconde os checks/confirmações de mensagem lida (apenas visual no Nexora).",
    css: `span[data-icon="msg-check"], div[data-icon="msg-check"], .x126k92a, .x1qjc9v5 { display:none !important; }`,
  },
  {
    id: "priv-visto",
    name: "Privacidade: ocultar 'visto por último'",
    desc: "Esconde a informação de 'visto por último' do perfil/contato.",
    textRule: "(visto por últ|última vez|last seen|online hoje)",
  },
  {
    id: "visual-encaminhado",
    name: "Visual: ocultar selo 'encaminhado'",
    desc: "Esconde a marca 'Encaminhada' nas mensagens.",
    css: `span[data-icon="msg-forwarded"], div[data-icon="msg-forwarded"] { display:none !important; }`,
  },
  {
    id: "visual-foco",
    name: "Visual: modo foco na conversa",
    desc: "Escurece as barras laterais para focar na conversa aberta.",
    css: `.main, .two { opacity: 0.55 !important; } .main .focused, .two .focused, .main .focused *, .two .focused * { opacity: 1 !important; filter: none !important; }`,
  },
  {
    id: "visual-bolhas-suaves",
    name: "Visual: bolhas mais arredondadas",
    desc: "Arredonda as bolhas de mensagem sem mexer no layout.",
    css: `.message-in, .message-out, .bubble { border-radius: 16px !important; }`,
  },
  {
    id: "visual-compacto",
    name: "Visual: mensagens mais compactas",
    desc: "Reduz o espaçamento vertical entre mensagens para ver mais conversa.",
    css: `.message-in, .message-out { margin-top: 2px !important; margin-bottom: 2px !important; }`,
  },
  {
    id: "visual-largura-conversa",
    name: "Visual: conversa mais larga",
    desc: "Amplia a largura máxima do painel de mensagens em telas grandes.",
    css: `[data-testid="conversation-panel-messages"] > div { max-width: 1100px !important; }`,
  },
];

// ------------------------------------------------------------------- temas
// CSS dos temas pré-definidos que afeta TANTO o app Nexora quanto as páginas
// do WhatsApp Web / Telegram Web (injetado via global_css nos webviews).
const THEME_CSS = {
  zelda: {
    app: `
      :root {
        --accent: #7cb342 !important;
        --accent-text: #ffffff !important;
        --bg: #f1f8e9 !important;
        --surface: #ffffff !important;
        --surface-2: #e8f5e9 !important;
        --text: #1b5e20 !important;
        --muted: #558b2f !important;
        --border: #a5d6a7 !important;
        --radius: 12px !important;
        color-scheme: light !important;
      }
      [data-theme="dark"] {
        --bg: #1b5e20 !important;
        --surface: #2e7d32 !important;
        --surface-2: #388e3c !important;
        --text: #e8f5e9 !important;
        --muted: #a5d6a7 !important;
        --border: #4caf50 !important;
        color-scheme: dark !important;
      }
    `,
    service: `
      /* WhatsApp Web - Zelda */
      [data-testid="cell-frame-header"], header, #side header {
        background: #7cb342 !important;
        color: #fff !important;
      }
      [data-testid="cell-frame-title"], [data-testid="cell-frame-subtitle"] {
        color: #fff !important;
      }
      .message-in, .message-out {
        background: #e8f5e9 !important;
        color: #1b5e20 !important;
      }
      .message-in .selectable-text, .message-out .selectable-text {
        color: #1b5e20 !important;
      }
      #side, [data-testid="sidebar"] {
        background: #f1f8e9 !important;
      }
      /* Telegram Web - Zelda */
      .tgmes_header, .tgmes_col_header {
        background: #7cb342 !important;
        color: #fff !important;
      }
      .bubble, .message {
        background: #e8f5e9 !important;
        color: #1b5e20 !important;
      }
      .tgmes_col_members, .tgmes_dialog {
        background: #f1f8e9 !important;
      }
    `,
  },
  cyberpunk: {
    app: `
      :root {
        --accent: #ff00ff !important;
        --accent-text: #000000 !important;
        --bg: #0b0b0f !important;
        --surface: #14141a !important;
        --surface-2: #1e1e28 !important;
        --text: #e0e0ff !important;
        --muted: #9a8cf0 !important;
        --border: #3a2a5a !important;
        --radius: 6px !important;
        color-scheme: dark !important;
      }
    `,
    service: `
      /* WhatsApp Web - Cyberpunk */
      [data-testid="cell-frame-header"], header, #side header {
        background: #0b0b0f !important;
        color: #e0e0ff !important;
        border-bottom: 1px solid #ff00ff !important;
      }
      .message-in, .message-out {
        background: #1e1e28 !important;
        color: #e0e0ff !important;
        border: 1px solid #3a2a5a !important;
      }
      #side, [data-testid="sidebar"] {
        background: #0b0b0f !important;
      }
      /* Telegram Web - Cyberpunk */
      .tgmes_header, .tgmes_col_header {
        background: #0b0b0f !important;
        color: #e0e0ff !important;
      }
      .bubble, .message {
        background: #1e1e28 !important;
        color: #e0e0ff !important;
      }
      .tgmes_col_members, .tgmes_dialog {
        background: #0b0b0f !important;
      }
    `,
  },
  princesas: {
    app: `
      :root {
        --accent: #f06292 !important;
        --accent-text: #ffffff !important;
        --bg: #fce4ec !important;
        --surface: #ffffff !important;
        --surface-2: #f8bbd0 !important;
        --text: #880e4f !important;
        --muted: #c2185b !important;
        --border: #f48fb1 !important;
        --radius: 14px !important;
        color-scheme: light !important;
      }
    `,
    service: `
      /* WhatsApp Web - Princesas */
      [data-testid="cell-frame-header"], header, #side header {
        background: #f06292 !important;
        color: #fff !important;
      }
      .message-in, .message-out {
        background: #f8bbd0 !important;
        color: #880e4f !important;
      }
      #side, [data-testid="sidebar"] {
        background: #fce4ec !important;
      }
      /* Telegram Web - Princesas */
      .tgmes_header, .tgmes_col_header {
        background: #f06292 !important;
        color: #fff !important;
      }
      .bubble, .message {
        background: #f8bbd0 !important;
        color: #880e4f !important;
      }
      .tgmes_col_members, .tgmes_dialog {
        background: #fce4ec !important;
      }
    `,
  },
  madeira: {
    app: `
      :root {
        --accent: #8d6e63 !important;
        --accent-text: #ffffff !important;
        --bg: #efebe9 !important;
        --surface: #ffffff !important;
        --surface-2: #d7ccc8 !important;
        --text: #3e2723 !important;
        --muted: #5d4037 !important;
        --border: #bcaaa4 !important;
        --radius: 10px !important;
        color-scheme: light !important;
      }
    `,
    service: `
      /* WhatsApp Web - Amadeirado */
      [data-testid="cell-frame-header"], header, #side header {
        background: #8d6e63 !important;
        color: #fff !important;
      }
      .message-in, .message-out {
        background: #d7ccc8 !important;
        color: #3e2723 !important;
      }
      #side, [data-testid="sidebar"] {
        background: #efebe9 !important;
      }
      /* Telegram Web - Amadeirado */
      .tgmes_header, .tgmes_col_header {
        background: #8d6e63 !important;
        color: #fff !important;
      }
      .bubble, .message {
        background: #d7ccc8 !important;
        color: #3e2723 !important;
      }
      .tgmes_col_members, .tgmes_dialog {
        background: #efebe9 !important;
      }
    `,
  },
  dark: {
    app: `
      :root {
        --accent: #bb86fc !important;
        --accent-text: #000000 !important;
        --bg: #121212 !important;
        --surface: #1e1e1e !important;
        --surface-2: #2a2a2a !important;
        --text: #e0e0e0 !important;
        --muted: #9e9e9e !important;
        --border: #333333 !important;
        --radius: 10px !important;
        color-scheme: dark !important;
      }
    `,
    service: `
      /* WhatsApp Web - Dark */
      [data-testid="cell-frame-header"], header, #side header {
        background: #121212 !important;
        color: #e0e0e0 !important;
      }
      .message-in, .message-out {
        background: #2a2a2a !important;
        color: #e0e0e0 !important;
      }
      #side, [data-testid="sidebar"] {
        background: #121212 !important;
      }
      /* Telegram Web - Dark */
      .tgmes_header, .tgmes_col_header {
        background: #121212 !important;
        color: #e0e0e0 !important;
      }
      .bubble, .message {
        background: #2a2a2a !important;
        color: #e0e0e0 !important;
      }
      .tgmes_col_members, .tgmes_dialog {
        background: #121212 !important;
      }
    `,
  },
  amoled: {
    app: `
      :root {
        --accent: #00ff41 !important;
        --accent-text: #000000 !important;
        --bg: #000000 !important;
        --surface: #000000 !important;
        --surface-2: #111111 !important;
        --text: #ffffff !important;
        --muted: #888888 !important;
        --border: #222222 !important;
        --radius: 8px !important;
        color-scheme: dark !important;
      }
    `,
    service: `
      /* WhatsApp Web - Amoled */
      [data-testid="cell-frame-header"], header, #side header {
        background: #000000 !important;
        color: #ffffff !important;
      }
      .message-in, .message-out {
        background: #111111 !important;
        color: #ffffff !important;
      }
      #side, [data-testid="sidebar"] {
        background: #000000 !important;
      }
      /* Telegram Web - Amoled */
      .tgmes_header, .tgmes_col_header {
        background: #000000 !important;
        color: #ffffff !important;
      }
      .bubble, .message {
        background: #111111 !important;
        color: #ffffff !important;
      }
      .tgmes_col_members, .tgmes_dialog {
        background: #000000 !important;
      }
    `,
  },
  'alto-contraste': {
    app: `
      :root {
        --accent: #ffeb3b !important;
        --accent-text: #000000 !important;
        --bg: #000000 !important;
        --surface: #000000 !important;
        --surface-2: #1a1a1a !important;
        --text: #ffffff !important;
        --muted: #ffffff !important;
        --border: #ffffff !important;
        --radius: 2px !important;
        color-scheme: dark !important;
      }
      * { border-color: #fff !important; }
      .btn { border: 2px solid #fff !important; background: #000 !important; color: #fff !important; }
      .btn.primary { background: #ffeb3b !important; color: #000 !important; border: 2px solid #ffeb3b !important; }
      .settings-tab.active { background: #ffeb3b !important; color: #000 !important; }
      .account.active { background: #ffeb3b !important; color: #000 !important; border-color: #fff !important; }
      .service-chip { background: #fff !important; color: #000 !important; }
      .badge { background: #fff !important; color: #000 !important; border: 1px solid #000 !important; }
    `,
    service: `
      /* WhatsApp Web - Alto Contraste */
      [data-testid="cell-frame-header"], header, #side header {
        background: #000 !important;
        color: #fff !important;
        border: 2px solid #fff !important;
      }
      .message-in, .message-out {
        background: #000 !important;
        color: #fff !important;
        border: 2px solid #fff !important;
      }
      #side, [data-testid="sidebar"] {
        background: #000 !important;
        border-right: 2px solid #fff !important;
      }
      /* Telegram Web - Alto Contraste */
      .tgmes_header, .tgmes_col_header {
        background: #000 !important;
        color: #fff !important;
        border: 2px solid #fff !important;
      }
      .bubble, .message {
        background: #000 !important;
        color: #fff !important;
        border: 2px solid #fff !important;
      }
      .tgmes_col_members, .tgmes_dialog {
        background: #000 !important;
        border-right: 2px solid #fff !important;
      }
    `,
  },
  ragnarok: {
    app: `
      :root {
        --accent: #42a5f5 !important;
        --accent-text: #ffffff !important;
        --bg: #e3f2fd !important;
        --surface: #ffffff !important;
        --surface-2: #bbdefb !important;
        --text: #0d47a1 !important;
        --muted: #1565c0 !important;
        --border: #90caf9 !important;
        --radius: 10px !important;
        color-scheme: light !important;
      }
    `,
    service: `
      /* WhatsApp Web - Ragnarok */
      [data-testid="cell-frame-header"], header, #side header {
        background: #42a5f5 !important;
        color: #fff !important;
      }
      .message-in, .message-out {
        background: #bbdefb !important;
        color: #0d47a1 !important;
      }
      #side, [data-testid="sidebar"] {
        background: #e3f2fd !important;
      }
      /* Telegram Web - Ragnarok */
      .tgmes_header, .tgmes_col_header {
        background: #42a5f5 !important;
        color: #fff !important;
      }
      .bubble, .message {
        background: #bbdefb !important;
        color: #0d47a1 !important;
      }
      .tgmes_col_members, .tgmes_dialog {
        background: #e3f2fd !important;
      }
    `,
  },
  // Presets leves 6.2.0: poucas regras, sem imagens nem animações
  aurora: {
    app: `:root { --accent: #22c55e !important; --accent-text: #062e1d !important; --bg: #07130f !important; --surface: #0d221b !important; --surface-2: #143327 !important; --text: #e6fff3 !important; --muted: #86c9a9 !important; --border: #1f4d3a !important; --radius: 16px !important; color-scheme: dark !important; }`,
    service: `[data-testid="cell-frame-header"], #side header, .tgmes_header, .tgmes_col_header { background: #0d221b !important; color: #e6fff3 !important; }
      .message-out, .bubble.out { background: #143327 !important; color: #e6fff3 !important; }`,
  },
  oceano: {
    app: `:root { --accent: #0ea5e9 !important; --accent-text: #ffffff !important; --bg: #eef7fc !important; --surface: #ffffff !important; --surface-2: #dff0fb !important; --text: #0c3b59 !important; --muted: #3d7ea6 !important; --border: #b6dbf2 !important; --radius: 14px !important; color-scheme: light !important; }`,
    service: `[data-testid="cell-frame-header"], #side header, .tgmes_header, .tgmes_col_header { background: #0ea5e9 !important; color: #fff !important; }
      .message-out, .bubble.out { background: #dff0fb !important; color: #0c3b59 !important; }`,
  },
  terminal: {
    app: `:root { --accent: #33ff66 !important; --accent-text: #001a08 !important; --bg: #050806 !important; --surface: #0b120d !important; --surface-2: #121d15 !important; --text: #c9ffd6 !important; --muted: #5fa876 !important; --border: #23422d !important; --radius: 2px !important; color-scheme: dark !important; }`,
    service: `[data-testid="cell-frame-header"], #side header, .tgmes_header, .tgmes_col_header { background: #0b120d !important; color: #33ff66 !important; }
      .message-out, .bubble.out { background: #121d15 !important; color: #c9ffd6 !important; }`,
  },
  "nexora-neon": {
    app: `:root { --accent: #a855f7 !important; --accent-text: #ffffff !important; --bg: #0a0714 !important; --surface: #140f24 !important; --surface-2: #1e1736 !important; --text: #f3ebff !important; --muted: #a58fd1 !important; --border: #3d2d63 !important; --radius: 14px !important; color-scheme: dark !important; }`,
    service: `[data-testid="cell-frame-header"], #side header, .tgmes_header, .tgmes_col_header { background: #140f24 !important; color: #f3ebff !important; }
      .message-out, .bubble.out { background: #2b1f4d !important; color: #f3ebff !important; }`,
  },
  aurora: {
    app: `:root { --accent: #0f766e !important; --accent-text: #ffffff !important; --bg: #f0f7f6 !important; --surface: #ffffff !important; --surface-2: #e3f2f1 !important; --text: #11443f !important; --muted: #557a74 !important; --border: #b9dcd9 !important; --radius: 12px !important; color-scheme: light !important; }`,
    service: `[data-testid="cell-frame-header"], #side header, .tgmes_header, .tgmes_col_header { background: #0f766e !important; color: #fff !important; }
      .message-out, .bubble.out { background: #e3f2f1 !important; color: #11443f !important; }
      #side, [data-testid="sidebar"] { background: #f0f7f6 !important; }`,
  },
  hyrule: {
    app: `:root { --accent: #fcd34d !important; --accent-text: #451a03 !important; --bg: #fbf9f2 !important; --surface: #ffffff !important; --surface-2: #f3e8c9 !important; --text: #7c3a12 !important; --muted: #b45309 !important; --border: #e5d49a !important; --radius: 10px !important; color-scheme: light !important; }`,
    service: `[data-testid="cell-frame-header"], #side header, .tgmes_header, .tgmes_col_header { background: #fcd34d !important; color: #451a03 !important; }
      .message-out, .bubble.out { background: #f3e8c9 !important; color: #7c3a12 !important; }
      #side, [data-testid="sidebar"] { background: #fbf9f2 !important; }`,
  },
  "meia-noite": {
    app: `:root { --accent: #22c55e !important; --accent-text: #000000 !important; --bg: #000000 !important; --surface: #000000 !important; --surface-2: #0a0a0a !important; --text: #ffffff !important; --muted: #666666 !important; --border: #1a1a1a !important; --radius: 8px !important; color-scheme: dark !important; }`,
    service: `[data-testid="cell-frame-header"], #side header, .tgmes_header, .tgmes_col_header { background: #000000 !important; color: #fff !important; }
      .message-out, .bubble.out { background: #0a0a0a !important; color: #fff !important; }
      #side, [data-testid="sidebar"] { background: #000000 !important; }`,
  },
  papel: {
    app: `:root { --accent: #d97706 !important; --accent-text: #ffffff !important; --bg: #fdf3e3 !important; --surface: #ffffff !important; --surface-2: #fde9c7 !important; --text: #7c3a12 !important; --muted: #9a3412 !important; --border: #fed7aa !important; --radius: 14px !important; color-scheme: light !important; }`,
    service: `[data-testid="cell-frame-header"], #side header, .tgmes_header, .tgmes_col_header { background: #d97706 !important; color: #fff !important; }
      .message-out, .bubble.out { background: #fde9c7 !important; color: #7c3a12 !important; }
      #side, [data-testid="sidebar"] { background: #fdf3e3 !important; }`,
  },
};

// Variáveis CSS dos temas para aplicar diretamente no elemento raiz do app (efeito imediato).
const THEME_VARS = {
  zelda: {
    "--accent": "#7cb342", "--accent-text": "#ffffff", "--bg": "#f1f8e9", "--surface": "#ffffff",
    "--surface-2": "#e8f5e9", "--text": "#1b5e20", "--muted": "#558b2f", "--border": "#a5d6a7",
    "--radius": "12px", "color-scheme": "light",
  },
  cyberpunk: {
    "--accent": "#ff00ff", "--accent-text": "#000000", "--bg": "#0b0b0f", "--surface": "#14141a",
    "--surface-2": "#1e1e28", "--text": "#e0e0ff", "--muted": "#9a8cf0", "--border": "#3a2a5a",
    "--radius": "6px", "color-scheme": "dark",
  },
  princesas: {
    "--accent": "#f06292", "--accent-text": "#ffffff", "--bg": "#fce4ec", "--surface": "#ffffff",
    "--surface-2": "#f8bbd0", "--text": "#880e4f", "--muted": "#c2185b", "--border": "#f48fb1",
    "--radius": "14px", "color-scheme": "light",
  },
  madeira: {
    "--accent": "#8d6e63", "--accent-text": "#ffffff", "--bg": "#efebe9", "--surface": "#ffffff",
    "--surface-2": "#d7ccc8", "--text": "#3e2723", "--muted": "#5d4037", "--border": "#bcaaa4",
    "--radius": "10px", "color-scheme": "light",
  },
  dark: {
    "--accent": "#bb86fc", "--accent-text": "#000000", "--bg": "#121212", "--surface": "#1e1e1e",
    "--surface-2": "#2a2a2a", "--text": "#e0e0e0", "--muted": "#9e9e9e", "--border": "#333333",
    "--radius": "10px", "color-scheme": "dark",
  },
  amoled: {
    "--accent": "#00ff41", "--accent-text": "#000000", "--bg": "#000000", "--surface": "#000000",
    "--surface-2": "#111111", "--text": "#ffffff", "--muted": "#888888", "--border": "#222222",
    "--radius": "8px", "color-scheme": "dark",
  },
  "alto-contraste": {
    "--accent": "#ffeb3b", "--accent-text": "#000000", "--bg": "#000000", "--surface": "#000000",
    "--surface-2": "#1a1a1a", "--text": "#ffffff", "--muted": "#ffffff", "--border": "#ffffff",
    "--radius": "2px", "color-scheme": "dark",
  },
  ragnarok: {
    "--accent": "#42a5f5", "--accent-text": "#ffffff", "--bg": "#e3f2fd", "--surface": "#ffffff",
    "--surface-2": "#bbdefb", "--text": "#0d47a1", "--muted": "#1565c0", "--border": "#90caf9",
    "--radius": "10px", "color-scheme": "light",
  },
  aurora: {
    "--accent": "#0f766e", "--accent-text": "#ffffff", "--bg": "#f0f7f6", "--surface": "#ffffff",
    "--surface-2": "#e3f2f1", "--text": "#11443f", "--muted": "#557a74", "--border": "#b9dcd9",
    "--radius": "12px", "color-scheme": "light",
  },
  hyrule: {
    "--accent": "#fcd34d", "--accent-text": "#451a03", "--bg": "#fbf9f2", "--surface": "#ffffff",
    "--surface-2": "#f3e8c9", "--text": "#7c3a12", "--muted": "#b45309", "--border": "#e5d49a",
    "--radius": "10px", "color-scheme": "light",
  },
  "meia-noite": {
    "--accent": "#22c55e", "--accent-text": "#000000", "--bg": "#000000", "--surface": "#000000",
    "--surface-2": "#0a0a0a", "--text": "#ffffff", "--muted": "#666666", "--border": "#1a1a1a",
    "--radius": "8px", "color-scheme": "dark",
  },
  papel: {
    "--accent": "#d97706", "--accent-text": "#ffffff", "--bg": "#fdf3e3", "--surface": "#ffffff",
    "--surface-2": "#fde9c7", "--text": "#7c3a12", "--muted": "#9a3412", "--border": "#fed7aa",
    "--radius": "14px", "color-scheme": "light",
  },
  oceano: {
    "--accent": "#0ea5e9", "--accent-text": "#ffffff", "--bg": "#eef7fc", "--surface": "#ffffff",
    "--surface-2": "#dff0fb", "--text": "#0c3b59", "--muted": "#3d7ea6", "--border": "#b6dbf2",
    "--radius": "14px", "color-scheme": "light",
  },
  terminal: {
    "--accent": "#33ff66", "--accent-text": "#001a08", "--bg": "#050806", "--surface": "#0b120d",
    "--surface-2": "#121d15", "--text": "#c9ffd6", "--muted": "#5fa876", "--border": "#23422d",
    "--radius": "2px", "color-scheme": "dark",
  },
  "nexora-neon": {
    "--accent": "#a855f7", "--accent-text": "#ffffff", "--bg": "#0a0714", "--surface": "#140f24",
    "--surface-2": "#1e1736", "--text": "#f3ebff", "--muted": "#a58fd1", "--border": "#3d2d63",
    "--radius": "14px", "color-scheme": "dark",
  },
};

function getThemeCss(preset) {
  if (!preset || !THEME_CSS[preset]) return { app: '', service: '' };
  return THEME_CSS[preset];
}

function buildModsAssets(activeIds, themePreset) {
  const cssParts = [], textRules = [];
  // Presets de cores afetam apenas a casha do app (via THEME_VARS).
  // Para personalizar as páginas dos serviços (WhatsApp/Telegram/Discord)
  // o usuário deve instalar um tema ZIP (services.css/services.js).
  for (const m of MODS) {
    if (!activeIds.includes(m.id)) continue;
    if (m.css) cssParts.push(`/* mod: ${m.name} */\n${m.css}`);
    if (m.textRule) textRules.push({ src: m.textRule, flags: "i" });
  }
  // Um único bloco JS para todas as regras de texto (um observer só)
  const js = textRules.length
    ? `/* mods: motor leve único */\nwindow.__nexoraModsRules = ${JSON.stringify(textRules)};\n${MODS_TEXT_ENGINE_JS}`
    : "";
  return { css: cssParts.join("\n\n"), js };
}

function presetName(id) {
  const names = {
    zelda: "The Legend of Zelda",
    cyberpunk: "Cyberpunk 2077",
    princesas: "Princesas",
    madeira: "Amadeirado",
    dark: "Dark",
    amoled: "Amoled",
    "alto-contraste": "Alto Contraste",
    ragnarok: "Ragnarok Online",
    aurora: "Aurora",
    hyrule: "Hyrule",
    "meia-noite": "Meia-noite",
    papel: "Papel",
    oceano: "Oceano",
    terminal: "Terminal Retrô",
    "nexora-neon": "Nexora Neon",
  };
  return names[id] || id;
}

function modsFromSettings(s) {
  try { return JSON.parse(s.active_mods || "[]"); } catch { return []; }
}

// Remove blocos anteriores (mods e temas) de um texto de asset, para não acumular ao trocar de tema/mod.
function stripAssetBlocks(text, keepTheme) {
  let out = text || "";
  const allMarks = [];
  for (const m of MODS) {
    allMarks.push(`/* mod: ${m.name} */`);
  }
  allMarks.push("/* mods: motor leve único */");
  if (!keepTheme) {
    for (const id of Object.keys(THEME_CSS)) {
      allMarks.push(`/* tema: ${presetName(id)} */`);
    }
  }
  const marksFound = allMarks.filter((mark) => out.includes(mark));
  for (const mark of marksFound) {
    const idx = out.indexOf(mark);
    if (idx < 0) continue;
    let end = out.length;
    const nextMarks = allMarks.filter((x) => x !== mark);
    for (const nm of nextMarks) {
      const j = out.indexOf(nm, idx + mark.length);
      if (j >= 0 && j < end) end = j;
    }
    const dbl = out.indexOf("\n\n", idx + mark.length);
    if (dbl >= 0 && dbl < end) end = dbl;
    out = out.slice(0, idx) + out.slice(end);
  }
  return out.replace(/\n{3,}/g, "\n\n").trim();
}

function askRestart() {
  return confirm(
    "Os mods de texto serão aplicados após o reinício do aplicativo.\n\n" +
    "Reiniciar agora para aplicar imediatamente?"
  );
}

function showModsStatus(msg) {
  const el = $("#mods-status");
  if (!el) return;
  el.hidden = false;
  el.textContent = msg;
  setTimeout(() => { el.hidden = true; }, 3000);
}

function applyMods(activeIds, opts = {}) {
  const s = state.settings || {};
  const curCss = s.global_css || "";
  const curJs = s.global_js || "";
  const themePreset = s.theme_preset || "";
  // Remove blocos de tema antigo (keepTheme=true para manter o tema atual nos serviços)
  const baseCss = stripAssetBlocks(curCss, true);
  const baseJs = stripAssetBlocks(curJs, true);
  const add = buildModsAssets(activeIds, themePreset);
  const nextCss = [baseCss, add.css].filter(Boolean).join("\n\n");
  const nextJs = [baseJs, add.js].filter(Boolean).join("\n\n");
  // CSS do tema para o app (variáveis com !important) vai no custom_css_app
  const themeAppCss = getThemeCss(themePreset).app;
  const curAppCss = s.custom_css_app || "";
  const baseAppCss = stripAssetBlocks(curAppCss, false); // remove tema antigo do app também
  const nextAppCss = [baseAppCss, themeAppCss].filter(Boolean).join("\n\n");
  // Apenas regras de texto (JS) exigem reinício; CSS aplica ao vivo sem recarregar.
  const jsChanged = nextJs !== curJs;
  const agora = !opts.silent && jsChanged && askRestart();
  invoke("set_settings", {
    values: {
      active_mods: JSON.stringify(activeIds),
      global_css: nextCss,
      global_js: nextJs,
      custom_css_app: nextAppCss,
    },
  }).then(async (ns) => {
    state.settings = ns;
    applyAppearance(ns);
    try { await invoke("refresh_account_styles"); } catch (e) { console.warn("refresh_account_styles", e); }
    if (agora) {
      try { await invoke("restart_app"); } catch (e) { console.error("restart_app", e); }
    } else {
      showModsStatus(
        jsChanged && nextJs
          ? "Tema e mods salvos. Reinicie para ativar os mods de texto (CSS já aplicado)."
          : "Tema e mods CSS aplicados imediatamente."
      );
    }
  }).catch((e) => {
    console.error("apply mods", e);
    alert("Erro ao aplicar tema/mods: " + (e?.message || e));
  });
}

function renderMods() {
  const list = $("#mods-list");
  if (!list) return;
  const s = state.settings || {};
  const active = modsFromSettings(s);
  list.innerHTML = "";
  for (const m of MODS) {
    const on = active.includes(m.id);
    const item = document.createElement("div");
    item.className = "mod-item";
    const cb = document.createElement("input");
    cb.type = "checkbox"; cb.checked = on;
    cb.onchange = () => {
      const next = active.filter((id) => id !== m.id);
      if (cb.checked) next.push(m.id);
      applyMods(next);
    };
    const info = document.createElement("div"); info.className = "mod-info";
    const name = document.createElement("div"); name.className = "mod-name"; name.textContent = m.name;
    const desc = document.createElement("div"); desc.className = "mod-desc"; desc.textContent = m.desc;
    info.append(name, desc);
    const chip = document.createElement("span"); chip.className = "mod-chip"; chip.textContent = m.textRule ? "LEVE" : "CSS";
    item.append(cb, info, chip);
    list.append(item);
  }
}

// --------------------------------------------------------------- recuperação
async function loadRecoveryStats() {
  try {
    const st = await invoke("recovery_stats");
    const el = $("#recovery-stats");
    if (!el) return;
    el.hidden = false;
    el.innerHTML =
      '<strong>Estatísticas:</strong> ' +
      '<span class="chip">Preservadas: ' + st.preserved + '</span> ' +
      '<span class="chip">Exclusões detectadas: ' + st.deletions_detected + '</span> ' +
      '<span class="chip">Recuperadas: ' + st.recovered + '</span> ' +
      '<span class="chip">Não recuperáveis: ' + st.unrecoverable + '</span> ' +
      '<span class="chip">Contas: ' + st.accounts + '</span> ' +
      '<span class="chip">Armazenado: ~' + Math.round(st.bytes / 1024) + ' KB</span> ' +
      '<span class="chip" style="color:' + (st.enabled ? "#21c063" : "#e5484d") + '">' +
      (st.enabled ? "Ativado" : "Desativado") + "</span>";
  } catch (e) {
    console.error("recovery_stats", e);
  }
}

async function renderRecoveryHistory() {
  const list = $("#recovery-history-list");
  const filterEl = $("#recovery-filter");
  if (!list) return;
  const filter = filterEl ? filterEl.value.trim().toLowerCase() : "";
  try {
    const records = await invoke("recovery_list", {
      account_id: null,
      filter: filter || undefined,
      limit: 200,
    });
    list.innerHTML = "";
    if (!records.length) {
      list.innerHTML = '<p class="note">Nenhum registro de recuperação.</p>';
      return;
    }
    for (const r of records) {
      const item = document.createElement("div");
      item.className = "recovery-item";
      const chip = document.createElement("span");
      chip.className =
        "recovery-chip " +
        (r.state === "recovered"
          ? "recovered"
          : r.state === "unrecoverable"
            ? "unrecoverable"
            : "archived");
      chip.textContent =
        (r.state === "recovered"
          ? "Recuperada"
          : r.state === "unrecoverable"
            ? "Não recuperável"
            : "Arquivada") +
        " · " +
        (r.confidence || "low");
      const info = document.createElement("div");
      info.className = "recovery-info";
      const name = document.createElement("div");
      name.className = "recovery-name";
      name.textContent =
        (r.conversation_name || "Conversa") +
        (r.sender_name ? " — " + r.sender_name : "");
      const desc = document.createElement("div");
      desc.className = "recovery-desc";
      desc.textContent = r.text || "Sem conteúdo (não recuperável).";
      const meta = document.createElement("div");
      meta.className = "recovery-meta";
      meta.textContent =
        r.account_id.slice(-8) +
        " · " +
        new Date(r.captured_at || 0).toLocaleString() +
        " · " +
        (r.direction || "unknown");
      info.append(name, desc, meta);
      item.append(chip, info);
      list.append(item);
    }
  } catch (e) {
    list.innerHTML = '<p class="note" style="color:#e5484d">Erro ao carregar histórico.</p>';
    console.error("recovery_list", e);
  }
}

async function recoveryExport() {
  const btn = $("#recovery-export");
  try {
    btn.disabled = true;
    btn.textContent = "Exportando…";
    const dir = await invoke("plugin:dialog|save", {
      options: {
        defaultPath: "recuperacao-nexora.json",
        filters: [{ name: "JSON", extensions: ["json"] }],
      },
    });
    if (!dir) return;
    const count = await invoke("recovery_export", { path: dir });
    setRecoveryStatus("Histórico exportado: " + count + " registros.", false);
    await loadRecoveryStats();
  } catch (e) {
    setRecoveryStatus("Erro ao exportar: " + (e?.message || e), true);
  } finally {
    btn.disabled = false;
    btn.textContent = "Exportar histórico (JSON)";
  }
}

async function recoveryClear() {
  if (!confirm("Limpar todo o histórico de recuperação? Essa ação não pode ser desfeita.")) return;
  const btn = $("#recovery-clear");
  try {
    btn.disabled = true;
    btn.textContent = "Limpando…";
    const removed = await invoke("recovery_clear", { account_id: null, only_recovered: false });
    setRecoveryStatus("Removidos " + removed + " registros.", false);
    await loadRecoveryStats();
    await renderRecoveryHistory();
  } catch (e) {
    setRecoveryStatus("Erro ao limpar: " + (e?.message || e), true);
  } finally {
    btn.disabled = false;
    btn.textContent = "Limpar histórico";
  }
}

function setRecoveryStatus(msg, isError = false) {
  const el = $("#recovery-status");
  if (!el) return;
  el.hidden = false;
  el.textContent = msg;
  el.style.color = isError ? "#e5484d" : "";
  if (!isError) setTimeout(() => {
    el.hidden = true;
  }, 4000);
}

function tauri() {
  const t = window.__TAURI__;
  if (!t || !t.core || typeof t.core.invoke !== "function") {
    throw new Error("window.__TAURI__ não disponível (withGlobalTauri?)");
  }
  return t;
}
async function invoke(cmd, args) {
  return tauri().core.invoke(cmd, args);
}
async function listen(event, handler) {
  try {
    const t = tauri();
    if (t.event && typeof t.event.listen === "function") {
      return await t.event.listen(event, handler);
    }
    console.warn("tauri event.listen indisponível para", event);
  } catch (e) {
    // um evento falho NÃO pode impedir os botões de funcionar
    console.error("listen " + event, e);
  }
  return () => {};
}

// --------------------------------------------------------------- init
async function init() {
  // 1) LIGA OS BOTÕES PRIMEIRO (não depende de nenhum await do backend!)
  wire();

  // 2) estado inicial do backend — tudo isolado em try/catch
  try { state.settings = await invoke("get_settings"); } catch (e) { console.error("get_settings", e); state.settings = {}; }
  try { applyAppearance(state.settings); } catch (e) { console.error("applyAppearance", e); }
  try { applyCollapsed(!!(state.settings && state.settings.sidebar_collapsed)); } catch (e) { console.error("applyCollapsed", e); }

  try {
    const v = await invoke("app_version");
    if ($("#version")) $("#version").textContent = "v" + v;
    if ($("#update-current")) $("#update-current").textContent = "v" + v;
  } catch {}

  try { await refreshAccounts(); } catch (e) { console.error("refreshAccounts", e); }

  // 3) eventos do backend Rust (falhas aqui não derrubam os botões)
  await listen("accounts-changed", refreshAccounts);
  await listen("unread-changed", (e) => setUnread(e.payload));
  await listen("active-account", (e) => { state.active = e.payload; renderAccounts(); });
  await listen("mute-changed", (e) => { const m = $("#mute"); if (m) m.textContent = e.payload ? "🔇" : "🔊"; });
  await listen("open-settings", openSettings);
  // clique no toast do Windows: fecha diálogos para o webview da conversa aparecer
  await listen("notification-clicked", () => { closeSettings(); closeAccountModal(); });
  await listen("settings-changed", (e) => { state.settings = e.payload; applyAppearance(e.payload); updateFocusIndicator(); });
  await listen("recovery-updated", async () => { await loadRecoveryStats(); await renderRecoveryHistory(); });
  await listen("theme-changed", () => applyAppearance(state.settings));
  await listen("avatar-updated", () => setAvatarStatus("Foto do perfil atualizada.", false));
  await listen("avatar-capture-failed", () => {
    const acc = currentAccount();
    const svc = acc ? serviceOf(acc).name : "o serviço";
    setAvatarStatus("Não encontrei a foto do perfil do " + svc + ". Abra a conta, aguarde carregar e tente novamente. Você também pode enviar uma imagem do computador.", true);
    renderAccountSettings();
  });
  await listen("update-available", (e) => {
    state.update = e.payload;
    renderUpdateState();
    openUpdateModal();
  });
  await listen("update-progress", (e) => onUpdateProgress(e.payload));
  // v7.0.0: indicador visual breve ao ciclar perfil (Ctrl+Tab / Ctrl+Shift+Tab)
  await listen("profile-cycled", (e) => {
    const id = e.payload;
    document.querySelectorAll("#accounts .account").forEach((b) => b.classList.remove("cycling"));
    if (state.accounts.some((a) => a.id === id)) {
      const idx = state.accounts.findIndex((a) => a.id === id);
      const rows = document.querySelectorAll("#accounts .account-row");
      if (rows[idx]) {
        const b = rows[idx].querySelector(".account");
        if (b) {
          b.classList.add("cycling");
          setTimeout(() => b.classList.remove("cycling"), 700);
        }
      }
    }
  });

  try { await syncSettingsForm(); } catch (e) { console.error("syncSettingsForm", e); }
  try { await applyCustomHtmlFromSettings(); } catch (e) { console.error("applyCustomHtmlFromSettings", e); }
  if (state.settings && state.settings.mute_all) { const m = $("#mute"); if (m) m.textContent = "🔇"; }
  updateFocusIndicator();

  // v7.0.0: splash screen ~800ms, não bloqueia abertura de contas (carregam em paralelo)
  const splash = $("#splash");
  if (splash) {
    setTimeout(() => {
      splash.classList.add("hidden");
      state.splashVisible = false;
    }, 800);
  }
}

// `refreshAccounts` nunca rejeita silenciosamente
async function refreshAccounts() {
  try {
    state.accounts = await invoke("list_accounts");
  } catch (e) { console.error("list_accounts", e); state.accounts = state.accounts || []; }
  if (!state.accounts.some((a) => a.id === state.active && a.enabled !== false)) {
    const first = state.accounts.find((a) => a.enabled !== false);
    state.active = first ? first.id : "";
  }
  renderAccounts();
  renderAccountSettings();
}

// --------------------------------------------------------------- accounts
function renderAccounts() {
  const nav = $("#accounts");
  nav.innerHTML = "";
  for (const [i, acc] of state.accounts.entries()) {
    const active = acc.enabled !== false;
    const svc = serviceOf(acc);
    const row = document.createElement("div");
    row.className = "account-row";

    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "account" + (acc.id === state.active && active ? " active" : "") + (active ? "" : " hibernated");
    btn.title = active
      ? `${acc.name} · ${svc.name}${i < 9 ? ` · Ctrl+${i + 1}` : ""}`
      : `${acc.name} · ${svc.name} · Hibernado (clique para reabilitar)`;
    btn.onclick = () => switchAccount(acc.id);

    const avatar = document.createElement(acc.avatar ? "img" : "span");
    avatar.className = "avatar";
    if (acc.avatar) {
      avatar.classList.add("avatar-img");
      avatar.src = acc.avatar;
      avatar.alt = "";
    } else {
      avatar.style.background = acc.color || svc.color;
      avatar.textContent = initials(acc.name);
    }

    const dot = document.createElement("span");
    dot.className = "service-dot";
    dot.style.background = svc.color;
    dot.title = svc.name;

    const name = document.createElement("span");
    name.className = "account-name";
    name.textContent = acc.name;

    btn.append(avatar, dot, name);
    if (acc.unread > 0 && active) {
      const badge = document.createElement("span");
      badge.className = "badge";
      badge.textContent = acc.unread > 99 ? "99+" : acc.unread;
      btn.append(badge);
    }

    // Hibernar: fecha o webview (libera RAM) sem apagar cookies/sessão do perfil.
    const toggle = document.createElement("button");
    toggle.type = "button";
    toggle.className = "account-toggle " + (active ? "is-disabled" : "is-enable");
    const label = active ? "Desabilitar" : "Habilitar";
    toggle.title = active
      ? `Desabilitar ${acc.name} — libera RAM mantendo a sessão salva`
      : `Habilitar ${acc.name} — reabre o perfil com a sessão salva`;
    toggle.setAttribute("aria-label", `${label} perfil ${acc.name}`);
    toggle.textContent = "⏻";
    toggle.onclick = (e) => { e.stopPropagation(); toggleAccountEnabled(acc.id, !active); };

    row.append(btn, toggle);
    nav.append(row);
  }
  const acc = currentAccount();
  $("#account-title").textContent = acc ? `${acc.name} · ${serviceOf(acc).name}` : "Nenhum perfil ativo";
  const hint = $("#content-hint");
  if (hint) {
    const frases = [
      "Todas as suas conversas. Um só lugar.",
      "Foque no que importa. O resto está aqui.",
      "Sua rotina de mensagens, sem distrações.",
      "Conversas organizadas, produtividade em dia.",
      "Um hub para cada história que você carrega.",
    ];
    const fraseDoDia = frases[Math.floor(Date.now() / 86400000) % frases.length];
    hint.innerHTML = acc
      ? '<p>As contas de <strong>WhatsApp Web</strong>, <strong>Telegram Web</strong>, <strong>Discord</strong> e <strong>Instagram</strong> abrem <strong>na mesma janela do Nexora</strong>, à direita da barra lateral.</p>' +
        '<p class="muted">Cada conta tem perfil WebView2 próprio (cookies, sessão e cache independentes). Use <strong>Desabilitar</strong> na barra lateral para hibernar um perfil e liberar RAM sem perder a sessão.</p>'
      : '<div class="empty-state">' +
        '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2L2 7l10 5 10-5-10-5zM2 17l10 5 10-5M2 12l10 5 10-5"/></svg>' +
        '<p><strong>Todos os perfis estão hibernados.</strong></p>' +
        '<p class="muted">' + fraseDoDia + '</p>' +
        '<p class="muted" style="margin-top:8px">Clique em <strong>Habilitar</strong> na barra lateral para reabrir um perfil — cookies e sessão continuam salvos.</p>' +
        '</div>';
  }
}
function currentAccount() {
  return state.accounts.find((a) => a.id === state.active && a.enabled !== false)
    || state.accounts.find((a) => a.enabled !== false)
    || null;
}
async function toggleAccountEnabled(id, enabled) {
  try {
    await invoke("set_account_enabled", { id, enabled });
    await refreshAccounts();
  } catch (e) {
    console.error("set_account_enabled", e);
    alert("Não foi possível " + (enabled ? "habilitar" : "desabilitar") + " o perfil: " + (e?.message || e));
  }
}
function initials(name) {
  const words = (name || "").split(/\s+/).filter(Boolean);
  if (!words.length) return "?";
  if (words.length === 1) return words[0].slice(0, 2).toUpperCase();
  return (words[0][0] + words[1][0]).toUpperCase();
}

// ------------------------------------------------------- contas & perfis (foto)
function avatarNode(acc, extraClass) {
  const el = document.createElement(acc.avatar ? "img" : "span");
  el.className = "avatar" + (extraClass ? " " + extraClass : "");
  if (acc.avatar) {
    el.classList.add("avatar-img");
    el.src = acc.avatar;
    el.alt = "";
  } else {
    el.style.background = acc.color || serviceOf(acc).color;
    el.textContent = initials(acc.name);
  }
  return el;
}

function setAvatarStatus(message, isError) {
  const el = $("#avatar-status");
  if (!el) return;
  el.hidden = !message;
  el.textContent = message || "";
  el.classList.toggle("error", !!isError);
}

function renderAccountSettings() {
  const list = $("#accounts-settings-list");
  if (!list) return;
  // não destrói o campo enquanto o usuário digita
  const focused = document.activeElement;
  if (focused && focused.closest && focused.closest("#accounts-settings-list") && focused.tagName === "INPUT") {
    return;
  }
  list.innerHTML = "";
  if (!state.accounts.length) {
    list.textContent = "Nenhuma conta cadastrada.";
    return;
  }
  for (const acc of state.accounts) {
    const row = document.createElement("div");
    const svc = serviceOf(acc);
    row.className = "account-profile";
    row.dataset.id = acc.id;

    const preview = document.createElement("div");
    preview.className = "profile-preview";
    preview.append(avatarNode(acc, "avatar-lg"));

    const fields = document.createElement("div");
    fields.className = "profile-fields";

    const serviceRow = document.createElement("div");
    serviceRow.className = "row service-row";
    const serviceChip = document.createElement("span");
    serviceChip.className = "service-chip";
    serviceChip.style.background = svc.color;
    serviceChip.textContent = svc.name;
    const statusChip = document.createElement("span");
    statusChip.className = "profile-status";
    const active = acc.enabled !== false;
    statusChip.style.color = active ? "#21c063" : "#e5484d";
    statusChip.textContent = active ? "Ativado" : "Hibernado";
    const order = document.createElement("span");
    order.className = "profile-order";
    const idx = state.accounts.findIndex((a) => a.id === acc.id);
    const up = document.createElement("button");
    up.type = "button";
    up.className = "btn profile-up";
    up.textContent = "↑";
    up.title = "Mover para cima (muda Ctrl+" + (idx + 1) + ")";
    up.disabled = idx <= 0;
    const down = document.createElement("button");
    down.type = "button";
    down.className = "btn profile-down";
    down.textContent = "↓";
    down.title = "Mover para baixo (muda Ctrl+" + (Math.min(9, idx + 2)) + ")";
    down.disabled = idx >= state.accounts.length - 1;
    order.append(up, down);
    serviceRow.append(serviceChip, statusChip, order);

    const nameLabel = document.createElement("label");
    nameLabel.className = "row";
    nameLabel.append(document.createTextNode("Nome "));
    const nameInput = document.createElement("input");
    nameInput.type = "text";
    nameInput.className = "profile-name";
    nameInput.value = acc.name;
    nameLabel.append(nameInput);

    const colorLabel = document.createElement("label");
    colorLabel.className = "row";
    colorLabel.append(document.createTextNode("Cor "));
    const colorInput = document.createElement("input");
    colorInput.type = "color";
    colorInput.className = "profile-color";
    colorInput.value = acc.color || svc.color;
    colorLabel.append(colorInput);

    const actions = document.createElement("div");
    actions.className = "row profile-actions";
    const upload = document.createElement("button");
    upload.type = "button";
    upload.className = "btn profile-upload";
    upload.textContent = "Enviar imagem…";
    actions.append(upload);
    if (acc.service === "whatsapp" || acc.service === "telegram" || acc.service === "discord" || acc.service === "instagram") {
      const cap = document.createElement("button");
      cap.type = "button";
      cap.className = "btn profile-avatar";
      cap.textContent = "Usar foto do " + serviceOf(acc).name;
      actions.append(cap);
    }
    if (acc.avatar) {
      const remove = document.createElement("button");
      remove.type = "button";
      remove.className = "btn profile-remove";
      remove.textContent = "Remover foto";
      actions.append(remove);
    }
    const toggle = document.createElement("button");
    toggle.type = "button";
    toggle.className = "btn profile-toggle";
    toggle.textContent = active ? "Desabilitar perfil" : "Habilitar perfil";
    toggle.title = active
      ? "Hiberna este perfil e libera RAM sem apagar a sessão"
      : "Reabre este perfil com a sessão salva";
    toggle.onclick = () => toggleAccountEnabled(acc.id, !active);
    actions.append(toggle);

    const delProfile = document.createElement("button");
    delProfile.type = "button";
    delProfile.className = "btn profile-delete";
    delProfile.textContent = "Excluir perfil";
    delProfile.style.background = "#e01b24";
    delProfile.style.color = "#fff";
    delProfile.style.borderColor = "#e01b24";
    actions.append(delProfile);

    fields.append(serviceRow, nameLabel, colorLabel, actions);
    row.append(preview, fields);
    list.append(row);
  }
}

// Reordena os perfis no backend; a sidebar e Ctrl+1..9 seguem a mesma ordem.
async function moveAccount(id, dir) {
  const ids = state.accounts.map((a) => a.id);
  const i = ids.indexOf(id);
  const j = i + dir;
  if (i < 0 || j < 0 || j >= ids.length) return;
  [ids[i], ids[j]] = [ids[j], ids[i]];
  try {
    state.accounts = await invoke("reorder_accounts", { ids });
    renderAccounts();
    renderAccountSettings();
  } catch (err) {
    setAvatarStatus("Erro ao reordenar contas: " + (err?.message || err), true);
  }
}

async function requestAvatarCapture(id, btn) {
  const acc = state.accounts.find((a) => a.id === id);
  const svc = acc ? serviceOf(acc).name : "";
  const original = btn ? btn.textContent : "";
  if (btn) { btn.disabled = true; btn.textContent = "Capturando…"; }
  setAvatarStatus("Lendo a foto do perfil do " + svc + "…", false);
  try {
    await invoke("capture_account_avatar", { id });
  } catch (e) {
    setAvatarStatus("Não foi possível capturar a foto: " + (e?.message || e), true);
    if (btn) { btn.disabled = false; btn.textContent = original; }
    return;
  }
  setTimeout(() => { if (btn) { btn.disabled = false; btn.textContent = original; } }, 3000);
}

async function clearAvatar(id) {
  try {
    await invoke("set_account_avatar", { id, avatar: "" });
    setAvatarStatus("Foto removida; a conta volta a mostrar as iniciais.", false);
    await refreshAccounts();
  } catch (e) {
    setAvatarStatus("Erro ao remover a foto: " + (e?.message || e), true);
  }
}

function imageFileToDataUrl(file) {
  return new Promise((resolve) => {
    const reader = new FileReader();
    reader.onload = () => {
      const img = new Image();
      img.onload = () => {
        try {
          const size = 256;
          const canvas = document.createElement("canvas");
          canvas.width = size;
          canvas.height = size;
          const ctx = canvas.getContext("2d");
          const s = Math.min(img.width, img.height);
          ctx.drawImage(img, (img.width - s) / 2, (img.height - s) / 2, s, s, 0, 0, size, size);
          resolve(canvas.toDataURL("image/jpeg", 0.86));
        } catch (e) {
          console.error("avatar canvas", e);
          resolve("");
        }
      };
      img.onerror = () => resolve("");
      img.src = reader.result;
    };
    reader.onerror = () => resolve("");
    reader.readAsDataURL(file);
  });
}
async function switchAccount(id) {
  const content = $("#content");
  if (content && !content.classList.contains("fading")) {
    content.classList.add("fading");
    setTimeout(() => content.classList.remove("fading"), 150);
  }
  state.active = id; renderAccounts();
  await invoke("switch_account", { id });
}
function setUnread(total) {
  state.totalUnread = total;
  const pill = $("#unread-pill");
  pill.hidden = total <= 0; pill.textContent = total > 99 ? "99+" : total;
}

// ========================================================================
// v7.0.0 — Busca global Ctrl+K (apenas dados da casca: contas, nomes, não lidos)
// ========================================================================
function toggleGlobalSearch() {
  const el = $("#global-search");
  const input = $("#global-search-input");
  if (!el) return;
  const open = !el.hidden;
  if (open) { el.hidden = true; return; }
  el.hidden = false;
  state.searchQuery = "";
  state.searchResults = state.accounts.map((acc, idx) => ({
    id: acc.id, name: acc.name, service: serviceOf(acc), unread: acc.unread || 0,
    active: acc.id === state.active, index: idx,
  }));
  state.searchIndex = -1;
  input.value = "";
  renderGlobalSearch();
  input.focus();
}
function renderGlobalSearch() {
  const results = $("#global-search-results");
  if (!results) return;
  const q = state.searchQuery.trim().toLowerCase();
  const filtered = state.searchResults.filter((r) =>
    !q || r.name.toLowerCase().includes(q) || r.service.name.toLowerCase().includes(q)
  );
  results.innerHTML = "";
  if (!filtered.length) {
    results.innerHTML = '<div class="search-empty">Nenhuma conta encontrada.</div>';
    return;
  }
  filtered.forEach((r, i) => {
    const item = document.createElement("div");
    item.className = "search-item" + (i === state.searchIndex ? " selected" : "") + (r.active ? " active" : "");
    item.dataset.id = r.id;
    const avatar = document.createElement("span");
    avatar.className = "avatar";
    avatar.style.background = r.color || r.service.color;
    avatar.textContent = initials(r.name);
    const meta = document.createElement("div"); meta.className = "meta";
    const name = document.createElement("div"); name.className = "name"; name.textContent = r.name;
    const sub = document.createElement("div"); sub.className = "sub";
    sub.textContent = r.service.name + (r.active ? " · ativa" : "") + (r.unread > 0 ? ` · ${r.unread} não lida${r.unread > 1 ? "s" : ""}` : "");
    meta.append(name, sub);
    if (r.unread > 0) {
      const badge = document.createElement("span");
      badge.className = "badge"; badge.textContent = r.unread > 99 ? "99+" : r.unread;
      item.append(avatar, meta, badge);
    } else {
      item.append(avatar, meta);
    }
    item.onclick = () => { selectGlobalSearch(r.id); };
    results.append(item);
  });
}
function selectGlobalSearch(id) {
  const el = $("#global-search");
  if (el) el.hidden = true;
  switchAccount(id);
}
function navigateGlobalSearch(dir) {
  const results = $("#global-search-results");
  if (!results) return;
  const items = results.querySelectorAll(".search-item");
  if (!items.length) return;
  state.searchIndex = (state.searchIndex + dir + items.length) % items.length;
  items.forEach((it, i) => it.classList.toggle("selected", i === state.searchIndex));
  items[state.searchIndex]?.scrollIntoView({ block: "nearest" });
}
function applyGlobalSearchFilter() {
  const input = $("#global-search-input");
  if (!input) return;
  state.searchQuery = input.value;
  state.searchIndex = -1;
  renderGlobalSearch();
}

// ========================================================================
// v7.0.0 — Respostas rápidas
// ========================================================================
async function renderQuickReplies() {
  const list = $("#quick-replies-list");
  if (!list) return;
  try {
    state.quickReplies = await invoke("list_quick_replies");
  } catch (e) { console.error("list_quick_replies", e); state.quickReplies = []; }
  list.innerHTML = "";
  for (const qr of state.quickReplies) {
    const item = document.createElement("div");
    item.className = "quick-reply-item";
    const nome = document.createElement("div"); nome.className = "nome"; nome.textContent = qr.nome;
    const texto = document.createElement("div"); texto.className = "texto"; texto.textContent = qr.texto;
    const btnDel = document.createElement("button");
    btnDel.type = "button"; btnDel.className = "btn btn-danger";
    btnDel.textContent = "Excluir";
    btnDel.onclick = async () => {
      try { await invoke("remove_quick_reply", { id: qr.id }); await renderQuickReplies(); }
      catch (err) { console.error("remove_quick_reply", err); }
    };
    item.append(nome, texto, btnDel);
    list.append(item);
  }
}
async function addQuickReply() {
  const nomeEl = $("#qr-nome"); const textoEl = $("#qr-texto");
  if (!nomeEl || !textoEl) return;
  const nome = nomeEl.value.trim(); const texto = textoEl.value.trim();
  if (!nome || !texto) return;
  try {
    await invoke("add_quick_reply", { id: "", nome, texto });
    nomeEl.value = ""; textoEl.value = "";
    await renderQuickReplies();
  } catch (e) { console.error("add_quick_reply", e); alert("Não foi possível adicionar a resposta rápida: " + (e?.message || e)); }
}
async function insertQuickReply(id) {
  const qr = state.quickReplies.find((q) => q.id === id);
  if (!qr) return;
  const acc = currentAccount();
  if (!acc) return;
  // Insere o texto no campo de mensagem do webview ativo (usuário revisa e envia manualmente)
  const js = `(function(){var t=document.querySelector('[contenteditable="true"],[role="textbox"],textarea');if(t){t.focus();document.execCommand('insertText',false,${JSON.stringify(qr.texto)});t.dispatchEvent(new Event('input',{bubbles:true}));return true;}return false;})();`;
  const win = $("#content").querySelector("webview") || null;
  try {
    const label = "wa-" + acc.id; // tenta label do WhatsApp; fallback genérico abaixo
    const tauri = window.__TAURI__;
    if (tauri && tauri.core) {
      // tenta obter o webview da conta ativa via invoke não existe; usa eval na janela principal não funciona para webview filho.
      // Como fallback, tenta emitir para todos os webviews via JS não é possível do frontend.
      // Em vez disso, abrimos a conta e deixamos o usuário colar manualmente via notificação visual.
      console.warn("inserir resposta rápida: use Ctrl+V após abrir a conta, ou o texto será copiado para a área de transferência");
    }
  } catch (e) { console.error("insert_quick_reply", e); }
  // Copia para a área de transferência como fallback imediato
  try { await navigator.clipboard.writeText(qr.texto); } catch {}
  alert("Texto da resposta rápida copiado para a área de transferência. Cole na conversa e revise antes de enviar.");
}

// ========================================================================
// v7.0.0 — Modo foco (integração com silenciar e bandeja)
// ========================================================================
function isFocusModeActive() {
  const s = state.settings || {};
  if (!s.focus_mode) return false;
  const now = new Date();
  const hm = (h, m) => h * 60 + m;
  const cur = hm(now.getHours(), now.getMinutes());
  let start = 0, end = 0;
  try {
    const [sh, sm] = (s.focus_start || "00:00").split(":").map(Number);
    const [eh, em] = (s.focus_end || "00:00").split(":").map(Number);
    start = hm(sh, sm); end = hm(eh, em);
  } catch {}
  if (start === 0 && end === 0) return false; // sem janela definida
  if (start < end) return cur >= start && cur < end;
  // janela que cruza a meia-noite
  return cur >= start || cur < end;
}
function isFocusException(accountId) {
  const s = state.settings || {};
  try {
    const exc = JSON.parse(s.focus_exceptions || "[]");
    return exc.includes(accountId);
  } catch { return false; }
}
function updateFocusIndicator() {
  const s = state.settings || {};
  const active = isFocusModeActive();
  const badge = $("#mute"); // reusa o botão de silenciar como indicador visual
  if (badge) {
    if (active) {
      if (!badge.classList.contains("focus-badge")) {
        badge.classList.add("focus-badge");
        badge.title = "Modo foco ativo — notificações suspensas";
      }
    } else {
      badge.classList.remove("focus-badge");
      badge.title = "Silenciar tudo (Ctrl+M)";
    }
  }
}

// ========================================================================
// Sons de notificação por serviço (v7.0.0)
// ========================================================================
function playServiceSound(serviceId) {
  const s = state.settings || {};
  if (s.mute_all || isFocusModeActive()) return;
  const enabled = {
    whatsapp: s.sound_whatsapp, telegram: s.sound_telegram,
    discord: s.sound_discord, instagram: s.sound_instagram,
  }[serviceId];
  if (!enabled) return;
  try {
    const ctx = new (window.AudioContext || window.webkitAudioContext)();
    const t = ctx.currentTime;
    // tons leves distintos por serviço (oscilador, sem arquivo de áudio)
    const freq = { whatsapp: 880, telegram: 660, discord: 520, instagram: 440 }[serviceId] || 660;
    const osc = ctx.createOscillator();
    const gain = ctx.createGain();
    osc.type = "sine"; osc.frequency.setValueAtTime(freq, t);
    gain.gain.setValueAtTime(0.1, t); gain.gain.exponentialRampToValueAtTime(0.001, t + 0.25);
    osc.connect(gain); gain.connect(ctx.destination);
    osc.start(t); osc.stop(t + 0.25);
  } catch (e) { console.error("playServiceSound", e); }
}

// --------------------------------------------------------------- appearance
const UI_FONTS = {
  "": `"Segoe UI", system-ui, sans-serif`,
  segoe: `"Segoe UI", system-ui, sans-serif`,
  system: `system-ui, -apple-system, sans-serif`,
  mono: `Consolas, "Cascadia Mono", monospace`,
  serif: `Georgia, "Times New Roman", serif`,
};

function hexToRgba(hex, alpha) {
  const h = String(hex || "").trim().replace(/^#/, "");
  if (!/^[0-9a-fA-F]{6}$/.test(h)) return `rgba(33,192,99,${alpha})`;
  const r = parseInt(h.slice(0, 2), 16);
  const g = parseInt(h.slice(2, 4), 16);
  const b = parseInt(h.slice(4, 6), 16);
  return `rgba(${r},${g},${b},${alpha})`;
}

function applyAppearance(s) {
  if (!s) return;
  const root = document.documentElement;
  root.dataset.theme = s.theme || "auto";
  root.dataset.compact = String(!!s.compact);
  const preset = s.theme_preset || "";
  root.dataset.themePreset = preset;
  // Limpa variáveis de preset antes de reaplicar (trocar de preset não deixa resíduo)
  ["--bg","--surface","--surface-2","--text","--muted","--border","--accent-text","--accent"].forEach(k=>root.style.removeProperty(k));
  if (preset && THEME_VARS[preset]) {
    Object.entries(THEME_VARS[preset]).forEach(([k, v]) => root.style.setProperty(k, v));
  } else {
    root.style.setProperty("--accent", s.accent_color || "#21c063");
  }
  // Sliders de personalidade 6.2.0: aplicam por cima do preset, sem assets extras.
  const radius = Math.min(24, Math.max(0, Number(s.ui_radius ?? 10)));
  const density = Math.min(14, Math.max(3, Number(s.ui_density ?? 8)));
  // `important` garante que os sliders vençam variáveis `!important` de presets/ZIPs.
  root.style.setProperty("--radius", `${radius}px`, "important");
  root.style.setProperty("--pad", `${s.compact ? Math.max(3, density - 3) : density}px`, "important");
  root.style.setProperty("--font", UI_FONTS[s.ui_font_preset] || UI_FONTS[""], "important");
  const accent = root.style.getPropertyValue("--accent").trim() || s.accent_color || "#21c063";
  const glow = (Math.min(100, Math.max(0, Number(s.ui_glow ?? 30))) / 100 * 0.35).toFixed(2);
  root.style.setProperty("--accent-soft", hexToRgba(accent, glow), "important");
  root.style.setProperty("--font-size", (s.font_size || 9) * 1.45 + "px");
  // CSS extra da nossa UI / tema ZIP, aplicado por último:
  document.getElementById("user-css").textContent = s.custom_css_app || "";
}

let __defaultMainHtml = null;
async function applyCustomHtmlFromSettings() {
  const main = document.querySelector("main.content");
  if (!main) return;
  if (__defaultMainHtml === null) __defaultMainHtml = main.innerHTML;
  try {
    const html = await invoke("get_custom_html");
    if (html && html.trim()) {
      if (main.innerHTML !== html) main.innerHTML = html;
    } else {
      if (main.innerHTML !== __defaultMainHtml) main.innerHTML = __defaultMainHtml;
      // re-render dynamic bits after restoring default
      try { renderAccounts(); } catch {}
      try { setUnread(state.totalUnread || 0); } catch {}
      const acc = currentAccount();
      const title = $("#account-title");
      if (title) title.textContent = acc ? `${acc.name} — ${serviceOf(acc).name}` : "Nexora";
    }
    // rebind handlers for elements inside main (innerHTML replacement drops listeners)
    const reloadBtn = $("#reload");
    if (reloadBtn) reloadBtn.onclick = reloadActive;
  } catch (e) {
    console.warn("applyCustomHtmlFromSettings", e);
  }
}
// --------------------------------------------------------------- settings
// Quando um diálogo HTML abre, ESCONDE os webviews nativos das contas — senão o
// WhatsApp (webview nativo) fica por CIMA do diálogo e "não aparece nada".
async function setWebviewsVisible(visible) {
  try { await invoke("set_webviews_visible", { visible }); } catch (e) { console.error("set_webviews_visible", e); }
}
function anyModalOpen() {
  const s = $("#settings"); const a = $("#account-modal"); const u = $("#update-modal");
  return (s && !s.hidden) || (a && !a.hidden) || (u && !u.hidden);
}
async function openSettings() {
  $("#settings").hidden = false;
  setWebviewsVisible(false);
  syncSettingsForm();
  renderAccountSettings();
  renderUpdateState();
  listThemes();
  try { await loadRecoveryStats(); } catch (e) { console.error("loadRecoveryStats", e); }
  try { await renderRecoveryHistory(); } catch (e) { console.error("renderRecoveryHistory", e); }
}
function closeSettings() { $("#settings").hidden = true; if (!anyModalOpen()) setWebviewsVisible(true); }

async function syncSettingsForm() {
  const s = state.settings || {};
  const set = (sel, val) => { const el = $(sel); if (el) el.checked = !!val; };
  const text = (sel, val) => { const el = $(sel); if (el) el.value = val ?? ""; };

  let autostart = s.autostart;
  try { autostart = await invoke("is_autostart"); } catch {}
  set("#set-autostart", autostart);
  set("#set-start-minimized", s.start_minimized);
  set("#set-close-to-tray", s.close_to_tray);
  set("#set-tray", s.tray_enabled);
  set("#set-mute", s.mute_all);
  document.querySelector(`input[name="theme"][value="${s.theme || "auto"}"]`)?.setAttribute("checked", "checked");
  set("#set-force-wa-dark", s.force_wa_dark);
  set("#set-notif", s.notifications_enabled);
  set("#set-notif-title", s.notifications_show_title);
  set("#set-notif-message", s.notifications_show_message);
  text("#set-downloads-path", s.downloads_path);
  set("#set-downloads-ask", s.downloads_ask);
  set("#set-downloads-open", s.downloads_open_folder);
  const accent = s.accent_color || "#21c063";
  $("#set-accent").value = accent; $("#set-accent-hex").value = accent;
  set("#set-compact", s.compact);
  text("#set-theme-preset", s.theme_preset || "");
  text("#set-ui-font-preset", s.ui_font_preset || "");
  set("#set-per-profile-tint", s.per_profile_tint !== false);
  const radius = Math.min(24, Math.max(0, Number(s.ui_radius ?? 10)));
  const density = Math.min(14, Math.max(3, Number(s.ui_density ?? 8)));
  const glow = Math.min(100, Math.max(0, Number(s.ui_glow ?? 30)));
  text("#set-ui-radius", radius); text("#val-ui-radius", `${radius}px`);
  text("#set-ui-density", density); text("#val-ui-density", `${density}px`);
  text("#set-ui-glow", glow); text("#val-ui-glow", `${glow}%`);
  renderMods();
  set("#set-sidebar-collapsed", s.sidebar_collapsed);
  applyCollapsed(!!s.sidebar_collapsed);
  $("#set-font-size").value = s.font_size || 9;
  text("#set-custom-css-app", s.custom_css_app);
  text("#set-global-css", s.global_css);
  text("#set-global-js", s.global_js);
  set("#set-devtools", s.devtools);
  set("#set-links-whatsapp", s.links_whatsapp !== false);
  set("#set-links-telegram", s.links_telegram !== false);
  set("#set-links-discord", s.links_discord !== false);

  // recuperação de mensagens apagadas
  set("#set-recovery-enabled", s.deleted_recovery_enabled);
  set("#set-recovery-capture", s.deleted_recovery_capture_text);
  set("#set-recovery-inline", s.deleted_recovery_show_inline);
  text("#set-recovery-retention", s.deleted_recovery_retention_days);
  text("#set-recovery-max-mb", s.deleted_recovery_max_mb);

  // v7.0.0: modo foco
  set("#set-focus-mode", s.focus_mode);
  $("#set-focus-start").value = s.focus_start || "";
  $("#set-focus-end").value = s.focus_end || "";
  set("#set-focus-tray", s.focus_exceptions && s.focus_exceptions !== "[]");

  // v7.0.0: sons por serviço
  set("#set-sound-whatsapp", s.sound_whatsapp !== false);
  set("#set-sound-telegram", s.sound_telegram !== false);
  set("#set-sound-discord", s.sound_discord !== false);
  set("#set-sound-instagram", s.sound_instagram !== false);
}

async function setSetting(key, value) {
  state.settings = await invoke("set_setting", { key, value });
  applyAppearance(state.settings);
}

// --------------------------------------------------------------- atualizações
function setUpdateStatus(text, isError) {
  const el = $("#update-status");
  if (!el) return;
  el.textContent = text;
  el.style.color = isError ? "#e5484d" : "";
}

function renderUpdateState() {
  const info = state.update;
  const dot = $("#update-dot");
  const box = $("#update-available");
  if (info && info.available) {
    if (dot) dot.hidden = false;
    if (box) box.hidden = false;
    if ($("#update-version")) $("#update-version").textContent = "v" + info.version;
    if ($("#update-date")) {
      $("#update-date").textContent = info.date ? "Publicada em " + info.date : "";
    }
    if ($("#update-notes")) {
      $("#update-notes").textContent = info.notes || "Consulte a página de releases para as notas desta versão.";
    }
    setUpdateStatus("Uma nova versão está disponível.", false);
  } else {
    if (dot) dot.hidden = true;
    if (box) box.hidden = true;
  }
}

function openUpdateModal() {
  const info = state.update;
  const modal = $("#update-modal");
  if (!modal || !info || !info.available) return;

  if ($("#update-modal-version")) $("#update-modal-version").textContent = "v" + info.version;
  if ($("#update-modal-date")) {
    $("#update-modal-date").textContent = info.date ? "Publicada em " + info.date : "";
  }
  if ($("#update-modal-notes")) {
    $("#update-modal-notes").textContent = info.notes || "Consulte a página de releases para as notas desta versão.";
  }
  if ($("#update-modal-status")) {
    $("#update-modal-status").textContent = "Baixe agora para instalar e reiniciar o Nexora. Se preferir, clique em “Depois”.";
  }
  if ($("#update-modal-progress")) {
    $("#update-modal-progress").hidden = true;
    $("#update-modal-progress").value = 0;
  }
  if ($("#update-modal-download")) {
    $("#update-modal-download").disabled = false;
    $("#update-modal-download").textContent = "Baixar agora";
  }

  modal.hidden = false;
  setWebviewsVisible(false);
}

function closeUpdateModal() {
  const modal = $("#update-modal");
  if (modal) modal.hidden = true;
  if (!anyModalOpen()) setWebviewsVisible(true);
}

async function checkForUpdates() {
  const btn = $("#check-update");
  if (btn) btn.disabled = true;
  setUpdateStatus("Verificando atualizações…");
  try {
    const info = await invoke("check_update");
    state.update = info;
    if (info.available) {
      renderUpdateState();
    } else {
      if ($("#update-dot")) $("#update-dot").hidden = true;
      if ($("#update-available")) $("#update-available").hidden = true;
      setUpdateStatus("Você está na versão mais recente (v" + info.current + ").");
    }
  } catch (e) {
    setUpdateStatus("Não foi possível verificar: " + (e?.message || e), true);
  } finally {
    if (btn) btn.disabled = false;
  }
}

async function installUpdate() {
  const settingsBtn = $("#install-update");
  const modalBtn = $("#update-modal-download");
  const bars = [$("#update-progress"), $("#update-modal-progress")].filter(Boolean);
  if (settingsBtn) { settingsBtn.disabled = true; settingsBtn.textContent = "Baixando…"; }
  if (modalBtn) { modalBtn.disabled = true; modalBtn.textContent = "Baixando…"; }
  bars.forEach((p) => { p.hidden = false; p.value = 0; });
  const message = "Baixando e instalando a atualização. O Nexora vai reiniciar.";
  setUpdateStatus(message);
  if ($("#update-modal-status")) $("#update-modal-status").textContent = message;
  try {
    await invoke("install_update");
  } catch (e) {
    const fail = "Falha ao instalar: " + (e?.message || e);
    setUpdateStatus(fail, true);
    if ($("#update-modal-status")) $("#update-modal-status").textContent = fail;
    if (settingsBtn) { settingsBtn.disabled = false; settingsBtn.textContent = "Baixar e instalar"; }
    if (modalBtn) { modalBtn.disabled = false; modalBtn.textContent = "Baixar agora"; }
    bars.forEach((p) => { p.hidden = true; });
  }
}

function onUpdateProgress(p) {
  const bars = [$("#update-progress"), $("#update-modal-progress")].filter(Boolean);
  if (!bars.length) return;
  const total = p && p.total ? p.total : 0;
  if (total > 0) {
    const pct = Math.min(100, Math.round((p.downloaded / total) * 100));
    bars.forEach((prog) => { prog.hidden = false; prog.max = 100; prog.value = pct; });
    setUpdateStatus("Baixando atualização… " + pct + "%");
    if ($("#update-modal-status")) $("#update-modal-status").textContent = "Baixando atualização… " + pct + "%";
  } else {
    bars.forEach((prog) => { prog.hidden = false; prog.removeAttribute("value"); });
    setUpdateStatus("Baixando atualização…");
    if ($("#update-modal-status")) $("#update-modal-status").textContent = "Baixando atualização…";
  }
}

// --------------------------------------------------------------- wiring
function wire() {
  // abas de configurações
  document.querySelectorAll(".settings-tab").forEach((tab) => {
    tab.onclick = () => {
      document.querySelectorAll(".settings-tab").forEach((t) => t.classList.remove("active"));
      document.querySelectorAll(".settings-panel").forEach((p) => p.classList.remove("active"));
      tab.classList.add("active");
      document.querySelector(`.settings-panel[data-panel="${tab.dataset.tab}"]`)?.classList.add("active");
    };
  });

  $("#add-account").onclick = openAccountModal;
  $("#cancel-account").onclick = () => closeAccountModal();
  $("#save-account").onclick = createAccount;
  const serviceSelect = $("#account-service");
  if (serviceSelect) {
    serviceSelect.onchange = () => {
      const color = $("#account-color");
      if (color) {
        color.value =
          serviceSelect.value === "telegram"
            ? "#229ED9"
            : serviceSelect.value === "discord"
              ? "#5865F2"
              : serviceSelect.value === "instagram"
                ? "#E1306C"
                : "#21c063";
      }
    };
  }
  $("#open-settings").onclick = openSettings;
  $("#close-settings").onclick = closeSettings;
  $("#mute").onclick = toggleMute;
  $("#reload").onclick = () => { const acc = currentAccount(); if (acc) invoke("reload_account", { id: acc.id }); };
  $("#collapse").onclick = toggleSidebar;

  // fechar modais clicando no fundo / Esc (restaura os webviews)
  document.querySelectorAll(".modal").forEach((m) => m.addEventListener("click", (e) => {
    if (e.target !== m) return;
    if (m.id === "settings") closeSettings();
    else if (m.id === "update-modal") closeUpdateModal();
    else closeAccountModal();
  }));
  window.addEventListener("keydown", onKey);

  // geral
  bindCheck("#set-autostart", (v) => invoke("set_autostart", { enable: v }));
  bindCheck("#set-start-minimized", (v) => setSetting("start_minimized", v));
  bindCheck("#set-close-to-tray", (v) => setSetting("close_to_tray", v));
  bindCheck("#set-tray", (v) => setSetting("tray_enabled", v));
  bindCheck("#set-mute", (v) => invoke("set_mute", { muted: v }));
  document.querySelectorAll('input[name="theme"]').forEach((r) => r.onchange = async () => {
    if (r.checked) {
      await setSetting("theme", r.value);
      if (askRestart()) {
        try { await invoke("restart_app"); } catch (e) { console.error("restart_app", e); }
      }
    }
  });
  bindCheck("#set-force-wa-dark", (v) => setSetting("force_wa_dark", v));

  // notificações
  bindCheck("#set-notif", (v) => setSetting("notifications_enabled", v));
  bindCheck("#set-notif-title", (v) => setSetting("notifications_show_title", v));
  bindCheck("#set-notif-message", (v) => setSetting("notifications_show_message", v));
  const testNotif = $("#set-notif-test");
  if (testNotif) {
    testNotif.onclick = async () => {
      try {
        await invoke("notify", { title: "Nexora", body: "Teste de notificação do Windows ✅" });
      } catch (e) { console.error("notify", e); }
    };
  }

  // contas & perfis
  const accList = $("#accounts-settings-list");
  if (accList) {
    accList.addEventListener("click", async (e) => {
      const row = e.target.closest(".account-profile");
      if (!row) return;
      const id = row.dataset.id;
      if (e.target.closest(".profile-up") || e.target.closest(".profile-down")) {
        const dir = e.target.closest(".profile-up") ? -1 : 1;
        await moveAccount(id, dir);
        return;
      }
      if (e.target.closest(".profile-upload")) {
        state.avatarAccountId = id;
        const input = $("#avatar-file");
        if (input) { input.value = ""; input.click(); }
      } else if (e.target.closest(".profile-avatar")) {
        requestAvatarCapture(id, e.target.closest("button"));
      } else if (e.target.closest(".profile-remove")) {
        clearAvatar(id);
            } else if (e.target.closest(".profile-delete")) {
        const btn = e.target.closest(".profile-delete");
        if (confirm("Excluir esta conta remove-a completamente da lateral e de Contas e perfis, apagando cookies, sessão e dados salvos. A ação não pode ser desfeita. Deseja continuar?")) {
          if (btn) { btn.disabled = true; btn.textContent = "Excluindo…"; }
          try {
            // remove a conta completamente (lista + dados do perfil)
            await invoke("remove_account", { id });
            // se a conta excluída estava ativa, seleciona a primeira disponível
            if (state.active === id && state.accounts.length) {
              const remaining = state.accounts.find((a) => a.id !== id);
              if (remaining) { await switchAccount(remaining.id); }
            }
            await refreshAccounts();
            setAvatarStatus("Conta excluída completamente.", false);
          } catch (err) {
            setAvatarStatus("Erro ao excluir conta: " + (err?.message || err), true);
          } finally {
            if (btn) { btn.disabled = false; btn.textContent = "Excluir perfil"; }
          }
        }
      }
    });
    accList.addEventListener("change", (e) => {
      const row = e.target.closest(".account-profile");
      if (!row) return;
      const id = row.dataset.id;
      if (e.target.classList.contains("profile-color")) {
        invoke("set_account_color", { id, color: e.target.value }).catch((err) => console.error("set_account_color", err));
      } else if (e.target.classList.contains("profile-name")) {
        const name = e.target.value.trim();
        if (name) invoke("rename_account", { id, name }).catch((err) => console.error("rename_account", err));
      }
    });
  }
  const avatarFile = $("#avatar-file");
  if (avatarFile) {
    avatarFile.onchange = async (e) => {
      const file = e.target.files && e.target.files[0];
      const id = state.avatarAccountId;
      e.target.value = "";
      if (!file || !id) return;
      const dataUrl = await imageFileToDataUrl(file);
      if (!dataUrl) { setAvatarStatus("Não foi possível ler essa imagem.", true); return; }
      try {
        await invoke("set_account_avatar", { id, avatar: dataUrl });
        setAvatarStatus("Foto do perfil atualizada.", false);
        await refreshAccounts();
      } catch (err) {
        setAvatarStatus("Erro ao salvar a foto: " + (err?.message || err), true);
      }
    };
  }

  // downloads
  $("#set-downloads-path").onchange = (e) => setSetting("downloads_path", e.target.value.trim());
  const pickDownloads = $("#pick-downloads-path");
  if (pickDownloads) {
    pickDownloads.onclick = async () => {
      const current = $("#set-downloads-path").value.trim();
      try {
        const dir = await invoke("plugin:dialog|open", {
          options: {
            directory: true,
            multiple: false,
            title: "Selecionar pasta de downloads",
            defaultPath: current || undefined,
          },
        });
        if (typeof dir === "string" && dir) {
          $("#set-downloads-path").value = dir;
          await setSetting("downloads_path", dir);
        }
      } catch (e) {
        console.error("selecionar pasta de downloads", e);
        alert("Não foi possível abrir o seletor de pastas: " + (e?.message || e));
      }
    };
  }
  bindCheck("#set-downloads-ask", (v) => setSetting("downloads_ask", v));
  bindCheck("#set-downloads-open", (v) => setSetting("downloads_open_folder", v));

  // recuperação de mensagens apagadas
  bindCheck("#set-recovery-enabled", (v) => setSetting("deleted_recovery_enabled", v));
  bindCheck("#set-recovery-capture", (v) => setSetting("deleted_recovery_capture_text", v));
  bindCheck("#set-recovery-inline", (v) => setSetting("deleted_recovery_show_inline", v));
  $("#set-recovery-retention").onchange = (e) => setSetting("deleted_recovery_retention_days", parseInt(e.target.value, 10) || 30);
  $("#set-recovery-max-mb").onchange = (e) => setSetting("deleted_recovery_max_mb", parseInt(e.target.value, 10) || 10);
  const recoveryFilter = $("#recovery-filter");
  if (recoveryFilter) {
    recoveryFilter.oninput = () => { renderRecoveryHistory(); };
  }
  const recoveryExportBtn = $("#recovery-export");
  if (recoveryExportBtn) {
    recoveryExportBtn.onclick = recoveryExport;
  }
  const recoveryClearBtn = $("#recovery-clear");
  if (recoveryClearBtn) {
    recoveryClearBtn.onclick = recoveryClear;
  }
  // botão "Aplicar mods" reaplica a seleção atual (mantido para clareza)
  const applyModsBtn = $("#apply-mods");
  if (applyModsBtn) {
    applyModsBtn.onclick = () => {
      const active = modsFromSettings(state.settings || {});
      applyMods(active);
    };
  }

  // colar / arrastar imagem de fora para dentro (Ctrl+V ou drop de arquivo)
  const dropZone = $("#drop-zone");
  function showDropZone(show) {
    if (!dropZone) return;
    dropZone.hidden = !show;
  }
  function usePastedImage(dataUrl) {
    if (!dataUrl) return;
    const acc = currentAccount();
    if (!acc) {
      setAvatarStatus("Imagem colada, mas não há conta ativa para aplicar a foto.", true);
      return;
    }
    invoke("set_account_avatar", { id: acc.id, avatar: dataUrl })
      .then(() => {
        setAvatarStatus("Foto do perfil da conta aplicada a partir da imagem colada/arrastada.", false);
        refreshAccounts();
      })
      .catch((err) => {
        setAvatarStatus("Erro ao aplicar a imagem colada: " + (err?.message || err), true);
      });
  }
  // paste (Ctrl+V) — captura imagem do clipboard
  document.addEventListener("paste", (e) => {
    try {
      const dt = e.clipboardData || e.originalEvent.clipboardData;
      const items = dt ? dt.items : [];
      for (let i = 0; i < items.length; i++) {
        if (items[i].type && items[i].type.startsWith("image/")) {
          e.preventDefault();
          const file = items[i].getAsFile();
          if (!file) continue;
          const reader = new FileReader();
          reader.onload = () => usePastedImage(reader.result);
          reader.readAsDataURL(file);
          return;
        }
      }
      // No Linux, WebKitGTK < 2.54.1 omite imagens do clipboardData. Se não
      // houver texto (colagem de imagem do navegador/screenshot), pede a imagem
      // ao clipboard GTK nativo. Nos demais sistemas o comando retorna null.
      const types = dt && dt.types ? Array.from(dt.types) : [];
      if (!types.includes("text/plain") && !e.defaultPrevented) {
        invoke("read_clipboard_image")
          .then((data) => { if (data) usePastedImage(data); })
          .catch(() => {});
      }
    } catch (err) { console.error("paste image", err); }
  }, false);
  // drag-over / drop no corpo da janela
  ["dragenter", "dragover"].forEach((ev) => {
    document.addEventListener(ev, (e) => {
      e.preventDefault();
      try {
        const dt = e.dataTransfer;
        if (dt && dt.types && dt.types.some((t) => t === "Files")) {
          showDropZone(true);
        }
      } catch (_) {}
    }, false);
  });
  document.addEventListener("dragleave", (e) => {
    e.preventDefault();
    showDropZone(false);
  }, false);
  document.addEventListener("drop", (e) => {
    e.preventDefault();
    showDropZone(false);
    try {
      const files = e.dataTransfer.files;
      for (let i = 0; i < files.length; i++) {
        const f = files[i];
        if (f.type && f.type.startsWith("image/")) {
          const reader = new FileReader();
          reader.onload = () => usePastedImage(reader.result);
          reader.readAsDataURL(f);
          return; // processa a primeira imagem
        }
      }
    } catch (err) { console.error("drop image", err); }
  }, false);

  // personalização
  const accent = async (hex) => {
    $("#set-accent").value = hex; $("#set-accent-hex").value = hex;
    if (state.settings && state.settings.theme_preset) {
      // escolher uma cor manual desativa o preset, que controla --accent
      state.settings = await invoke("set_settings", { values: { accent_color: hex, theme_preset: "" } });
      const ps = $("#set-theme-preset"); if (ps) ps.value = "";
      applyAppearance(state.settings);
      applyMods(modsFromSettings(state.settings), { silent: true });
    } else {
      await setSetting("accent_color", hex);
    }
  };
  $("#set-accent").oninput = (e) => accent(e.target.value);
  $("#set-accent-hex").onchange = (e) => accent(e.target.value);
  $("#reset-accent").onclick = () => accent("#21c063");
  bindCheck("#set-compact", (v) => setSetting("compact", v));
  bindCheck("#set-sidebar-collapsed", (v) => { applyCollapsed(v); setSetting("sidebar_collapsed", v); invoke("set_sidebar_collapsed", { collapsed: v }).catch(()=>{}); });
  $("#set-font-size").onchange = (e) => setSetting("font_size", parseInt(e.target.value || "9", 10));

  // personalidade leve (6.2.0): sliders + presets + tinta por perfil
  const bindSlider = (sel, out, key, suffix) => {
    const el = $(sel);
    if (!el) return;
    el.oninput = (e) => {
      const v = parseInt(e.target.value, 10);
      const o = $(out); if (o) o.textContent = `${v}${suffix}`;
      setSetting(key, v);
    };
  };
  bindSlider("#set-ui-radius", "#val-ui-radius", "ui_radius", "px");
  bindSlider("#set-ui-density", "#val-ui-density", "ui_density", "px");
  bindSlider("#set-ui-glow", "#val-ui-glow", "ui_glow", "%");
  const fontPreset = $("#set-ui-font-preset");
  if (fontPreset) fontPreset.onchange = (e) => setSetting("ui_font_preset", e.target.value);
  bindCheck("#set-per-profile-tint", (v) => setSetting("per_profile_tint", v));
  const presetSel = $("#set-theme-preset");
  if (presetSel) {
    presetSel.onchange = async (e) => {
      try {
        const preset = e.target.value;
        state.settings = await invoke("set_setting", { key: "theme_preset", value: preset });
        applyAppearance(state.settings);
        applyMods(modsFromSettings(state.settings), { silent: true });
        showModsStatus(
          preset ? `Preset "${presetName(preset)}" aplicado ao app e aos serviços.` : "Preset removido; cor de destaque restaurada."
        );
      } catch (err) { console.error("theme_preset", err); }
    };
  }

  // ------- gerenciador de temas (ZIP) -------
  const themeStatus = $("#theme-status");
  function setThemeStatus(msg, isError = false, ms = 2500) {
    if (!themeStatus) return;
    themeStatus.hidden = false;
    themeStatus.textContent = msg;
    themeStatus.style.color = isError ? "#e5484d" : "";
    setTimeout(() => { themeStatus.hidden = true; }, ms);
  }

  async function applyTheme(name) {
    try {
      await invoke("apply_theme_zip", { name });
      await invoke("reload_all_accounts");
      state.settings = await invoke("get_settings");
      applyAppearance(state.settings);
      syncSettingsForm();
      await applyCustomHtmlFromSettings();
      setThemeStatus("Tema aplicado: " + name);
      await listThemes();
    } catch (err) {
      setThemeStatus("Erro ao aplicar tema: " + (err?.message || err), true);
    }
  }

  async function renameTheme(name) {
    const newName = prompt("Novo nome do tema:", name);
    if (!newName || newName === name) return;
    try {
      await invoke("rename_theme", { oldName: name, newName: newName.trim() });
      state.settings = await invoke("get_settings");
      applyAppearance(state.settings);
      setThemeStatus("Tema renomeado para: " + newName.trim());
      await listThemes();
    } catch (err) {
      setThemeStatus("Erro ao renomear tema: " + (err?.message || err), true);
    }
  }

  async function removeTheme(name, isActive) {
    if (!confirm('Excluir o tema "' + name + '"? Isso não poderá ser desfeito.')) return;
    try {
      await invoke("remove_theme", { name });
      if (isActive) {
        await invoke("clear_custom_css");
        state.settings = await invoke("get_settings");
        applyAppearance(state.settings);
        await applyCustomHtmlFromSettings();
        await invoke("reload_all_accounts");
      }
      setThemeStatus("Tema excluído: " + name);
      await listThemes();
    } catch (err) {
      setThemeStatus("Erro ao excluir tema: " + (err?.message || err), true);
    }
  }

  async function listThemes() {
    try {
      const names = await invoke("list_themes");
      const list = $("#themes-list");
      if (!list) return;
      list.innerHTML = "";
      // atualiza as configurações locais para active_theme ficar atualizado
      try { state.settings = await invoke("get_settings"); } catch {}
      const s = state.settings || {};
      const active = s.active_theme || "";
      if (!names || names.length === 0) {
        const empty = document.createElement("div");
        empty.className = "theme-empty";
        empty.textContent = "Nenhum tema instalado. Envie um ZIP para adicionar.";
        list.append(empty);
        return;
      }
      for (const name of names) {
        const isActive = name === active;
        const item = document.createElement("div");
        item.className = "theme-item" + (isActive ? " active" : "");
        const radio = document.createElement("input");
        radio.type = "radio";
        radio.name = "theme-zip";
        radio.value = name;
        radio.checked = isActive;
        radio.onchange = () => { if (radio.checked) applyTheme(name); };
        const info = document.createElement("div"); info.className = "theme-info";
        const nameEl = document.createElement("div"); nameEl.className = "theme-name"; nameEl.textContent = name;
        const desc = document.createElement("div"); desc.className = "theme-desc";
        desc.textContent = isActive ? "Aplicado atualmente" : "Tema instalado";
        info.append(nameEl, desc);
        const actions = document.createElement("div"); actions.className = "theme-actions";
        const btnApply = document.createElement("button");
        btnApply.type = "button"; btnApply.className = "btn";
        btnApply.textContent = isActive ? "Aplicado" : "Aplicar";
        btnApply.disabled = isActive;
        btnApply.onclick = () => applyTheme(name);
        const btnRename = document.createElement("button");
        btnRename.type = "button"; btnRename.className = "btn";
        btnRename.textContent = "Renomear";
        btnRename.onclick = () => renameTheme(name);
        const btnRemove = document.createElement("button");
        btnRemove.type = "button"; btnRemove.className = "btn btn-danger";
        btnRemove.textContent = "Excluir";
        btnRemove.onclick = () => removeTheme(name, isActive);
        actions.append(btnApply, btnRename, btnRemove);
        item.append(radio, info, actions);
        list.append(item);
      }
    } catch (e) {
      console.error("list_themes", e);
      const list = $("#themes-list");
      if (list) { list.innerHTML = '<div class="theme-empty error">Erro ao listar temas: ' + (e?.message || e) + '</div>'; }
    }
  }

  const zipInput = $("#set-theme-zip");
  const installBtn = $("#install-theme-zip");
  if (zipInput && installBtn) {
    installBtn.onclick = async () => {
      const file = zipInput.files && zipInput.files[0];
      if (!file) { setThemeStatus("Selecione um arquivo ZIP."); return; }
      const name = prompt("Nome do tema (ex.: hyrule):", file.name.replace(/\.zip$/i, ""));
      if (!name) return;
      installBtn.disabled = true;
      installBtn.textContent = "Instalando…";
      const reader = new FileReader();
      reader.onload = async (e) => {
        try {
          const base64 = e.target.result.split(",")[1]; // remove data:URL prefix se houver
          await invoke("install_theme", { name, zipBase64: base64 });
          zipInput.value = "";
          installBtn.disabled = false;
          installBtn.textContent = "Instalar tema";
          setThemeStatus("Tema instalado: " + name);
          await listThemes();
        } catch (err) {
          installBtn.disabled = false;
          installBtn.textContent = "Instalar tema";
          setThemeStatus("Erro ao instalar: " + (err?.message || err), true);
        }
      };
      reader.onerror = () => {
        installBtn.disabled = false;
        installBtn.textContent = "Instalar tema";
        setThemeStatus("Erro ao ler o arquivo ZIP.", true);
      };
      reader.readAsDataURL(file);
    };
  }

  const clearCssBtn = $("#clear-custom-css");
  if (clearCssBtn) {
    clearCssBtn.onclick = async () => {
      if (!confirm("Isso removerá todo o CSS/JS/HTML personalizado e voltará ao visual padrão do app. Deseja continuar?")) return;
      try {
        await invoke("clear_custom_css");
        await invoke("reload_all_accounts");
        state.settings = await invoke("get_settings");
        applyAppearance(state.settings);
        syncSettingsForm();
        await applyCustomHtmlFromSettings();
        setThemeStatus("Personalização limpa. Visual padrão restaurado.");
        await listThemes();
      } catch (err) {
        setThemeStatus("Erro ao limpar personalização: " + (err?.message || err), true);
      }
    };
  }

  const resetVisualBtn = $("#reset-app-visual");
  if (resetVisualBtn) {
    resetVisualBtn.onclick = async () => {
      try {
        await invoke("clear_custom_css");
        state.settings = await invoke("get_settings");
        applyAppearance(state.settings);
        syncSettingsForm();
        await applyCustomHtmlFromSettings();
        setThemeStatus("Visual padrão restaurado.");
        await listThemes();
      } catch (err) {
        setThemeStatus("Erro ao restaurar visual: " + (err?.message || err), true);
      }
    };
  }

  // ------- backup / restauração -------
  const backupStatus = $("#backup-status");
  function setBackupStatus(msg, isError = false) {
    if (!backupStatus) return;
    backupStatus.hidden = false;
    backupStatus.textContent = msg;
    backupStatus.style.color = isError ? "#e5484d" : "";
  }
  const backupStamp = () => new Date().toISOString().replace(/[:T]/g, "-").slice(0, 19);
  const backupFilters = [{ name: "Backup Nexora", extensions: ["zip"] }];

  const exportBtn = $("#export-backup");
  if (exportBtn) {
    exportBtn.onclick = async () => {
      exportBtn.disabled = true;
      exportBtn.textContent = "Exportando…";
      try {
        const path = await invoke("plugin:dialog|save", {
          options: {
            title: "Salvar backup do Nexora",
            defaultPath: `nexora-backup-${backupStamp()}.zip`,
            filters: backupFilters,
          },
        });
        if (typeof path !== "string" || !path) {
          setBackupStatus("Exportação cancelada.");
          return;
        }
        const info = await invoke("export_backup", { path });
        const parts = [];
        parts.push("configurações");
        parts.push(`${info.accounts} conta(s)`);
        parts.push(`${info.avatars} foto(s) de perfil`);
        parts.push(`${info.themes} tema(s)`);
        setBackupStatus("Backup criado: " + info.path + " — " + parts.join(", ") + ".");
      } catch (err) {
        setBackupStatus("Erro ao exportar backup: " + (err?.message || err), true);
      } finally {
        exportBtn.disabled = false;
        exportBtn.textContent = "Exportar configuração";
      }
    };
  }

  const importBtn = $("#import-backup");
  if (importBtn) {
    importBtn.onclick = async () => {
      importBtn.disabled = true;
      importBtn.textContent = "Importando…";
      try {
        const path = await invoke("plugin:dialog|open", {
          options: {
            title: "Selecionar backup do Nexora",
            multiple: false,
            filters: backupFilters,
          },
        });
        if (typeof path !== "string" || !path) {
          setBackupStatus("Importação cancelada.");
          return;
        }
        if (!confirm("Importar este backup? Suas configurações atuais, fotos e temas serão substituídos. As contas voltarão sem sessão e precisarão de login novamente.")) return;
        const info = await invoke("import_backup", { path });
        state.settings = await invoke("get_settings");
        applyAppearance(state.settings);
        await applyCustomHtmlFromSettings();
        await invoke("reload_all_accounts");
        await refreshAccounts();
        await listThemes();
        setBackupStatus(`Backup restaurado: ${info.accounts} conta(s), ${info.avatars} foto(s), ${info.themes} tema(s). Faça login novamente em cada conta.`);
      } catch (err) {
        setBackupStatus("Erro ao importar backup: " + (err?.message || err), true);
      } finally {
        importBtn.disabled = false;
        importBtn.textContent = "Importar backup";
      }
    };
  }

  // listar temas ao abrir as configurações
  listThemes();

  // avançado
  bindCheck("#set-devtools", (v) => setSetting("devtools", v));
  bindCheck("#set-links-whatsapp", (v) => setSetting("links_whatsapp", v));
  bindCheck("#set-links-telegram", (v) => setSetting("links_telegram", v));
  bindCheck("#set-links-discord", (v) => setSetting("links_discord", v));
  $("#open-config").onclick = () => invoke("open_data_folder", { which: "config" });
  $("#open-local").onclick = () => invoke("open_data_folder", { which: "local" });
  $("#open-profiles").onclick = () => invoke("open_data_folder", { which: "profiles" });

  // v7.0.0: busca global Ctrl+K
  const gsInput = $("#global-search-input");
  const gsBackdrop = $("#global-search-backdrop");
  if (gsInput) gsInput.oninput = applyGlobalSearchFilter;
  if (gsInput) gsInput.onkeydown = (e) => {
    if (e.key === "Escape") { $("#global-search").hidden = true; }
    else if (e.key === "ArrowDown") { e.preventDefault(); navigateGlobalSearch(1); }
    else if (e.key === "ArrowUp") { e.preventDefault(); navigateGlobalSearch(-1); }
    else if (e.key === "Enter") {
      e.preventDefault();
      const items = $("#global-search-results").querySelectorAll(".search-item");
      if (items[state.searchIndex]) items[state.searchIndex].onclick();
    }
  };
  if (gsBackdrop) gsBackdrop.onclick = () => { $("#global-search").hidden = true; };

  // v7.0.0: respostas rápidas
  const qrAdd = $("#qr-add");
  if (qrAdd) qrAdd.onclick = addQuickReply;

  // v7.0.0: modo foco
  bindCheck("#set-focus-mode", (v) => setSetting("focus_mode", v));
  $("#set-focus-start").onchange = (e) => setSetting("focus_start", e.target.value);
  $("#set-focus-end").onchange = (e) => setSetting("focus_end", e.target.value);
  bindCheck("#set-focus-tray", (v) => setSetting("focus_exceptions", v)); // placeholder, reais em exceções

  // v7.0.0: sons por serviço
  bindCheck("#set-sound-whatsapp", (v) => setSetting("sound_whatsapp", v));
  bindCheck("#set-sound-telegram", (v) => setSetting("sound_telegram", v));
  bindCheck("#set-sound-discord", (v) => setSetting("sound_discord", v));
  bindCheck("#set-sound-instagram", (v) => setSetting("sound_instagram", v));
  const tWA = $("#sound-test-whatsapp"); if (tWA) tWA.onclick = () => playServiceSound("whatsapp");
  const tTG = $("#sound-test-telegram"); if (tTG) tTG.onclick = () => playServiceSound("telegram");
  const tDC = $("#sound-test-discord"); if (tDC) tDC.onclick = () => playServiceSound("discord");
  const tIG = $("#sound-test-instagram"); if (tIG) tIG.onclick = () => playServiceSound("instagram");

  // versão / atualizações
  if ($("#check-update")) $("#check-update").onclick = checkForUpdates;
  if ($("#install-update")) $("#install-update").onclick = installUpdate;
  if ($("#update-modal-later")) $("#update-modal-later").onclick = closeUpdateModal;
  if ($("#update-modal-download")) $("#update-modal-download").onclick = installUpdate;
  if ($("#open-release")) $("#open-release").onclick = () =>
    invoke("open_external_url", { target: "https://github.com/seerjo0/nexora/releases/latest" })
      .catch((e) => console.error("open_release", e));
}

function bindCheck(sel, fn) { const el = $(sel); if (el) el.onchange = (e) => fn(e.target.checked); }

function onKey(e) {
  if (e.key === "Escape") { closeSettings(); closeAccountModal(); closeUpdateModal(); }
  if (e.ctrlKey && e.shiftKey && (e.key === "I" || e.key === "i" || e.code === "KeyI")) {
    e.preventDefault();
    if (state.settings && state.settings.devtools) {
      invoke("open_devtools").catch((err) => console.warn("open_devtools", err));
    }
    return;
  }
  if (e.ctrlKey && (e.key === 'q' || e.key === 'Q')) { e.preventDefault(); (window.__TAURI__.process && window.__TAURI__.process.exit) ? window.__TAURI__.process.exit(0) : invoke('plugin:process|exit', { code: 0 }); }
  if (e.ctrlKey && !e.shiftKey) {
    if (e.key === "n" || e.key === "N") { e.preventDefault(); openAccountModal(); }
    if (e.key === "m" || e.key === "M") { e.preventDefault(); toggleMute(); }
    if (e.key === "r" || e.key === "R") { e.preventDefault(); const acc = currentAccount(); if (acc) invoke("reload_account", { id: acc.id }); }
    if (e.key === ",") { e.preventDefault(); openSettings(); }
    if (e.key === "b" || e.key === "B") { e.preventDefault(); toggleSidebar(); }
    // Ctrl+1..9 é registrado como atalho global no Rust (lib.rs): funciona também
    // quando o foco está dentro do webview da conversa, não apenas nesta UI.
  }
  // v7.0.0: Ctrl+K — busca global de contas/conversas (apenas dados da casca)
  if (e.ctrlKey && (e.key === "k" || e.key === "K")) {
    e.preventDefault();
    toggleGlobalSearch();
  }
  // v7.0.0: Ctrl+Tab / Ctrl+Shift+Tab são registrados como atalhos globais no
  // Rust (lib.rs) e funcionam com foco dentro do webview; aqui só evitamos o
  // comportamento padrão do navegador de trocar abas.
  if (e.ctrlKey && e.key === "Tab") { e.preventDefault(); }
  if (e.ctrlKey && (e.key === "PgUp" || e.key === "PgDn")) {
    e.preventDefault();
    const enabled = state.accounts.filter((a) => a.enabled !== false);
    const i = enabled.findIndex((a) => a.id === currentAccount()?.id);
    const n = enabled.length;
    if (n) { const j = e.key === "PgUp" ? (i - 1 + n) % n : (i + 1) % n; switchAccount(enabled[j].id); }
  }
}

async function toggleMute() {
  const muted = !(state.settings && state.settings.mute_all);
  try { await invoke("set_mute", { muted }); } catch (e) { console.error("set_mute", e); }
  state.settings = state.settings || {};
  state.settings.mute_all = muted;
  const m = $("#mute"); if (m) m.textContent = muted ? "🔇" : "🔊";
}

// --------------------------------------------------------------- barra lateral (colapsar)
function applyCollapsed(collapsed) {
  const sb = $("#sidebar"); if (!sb) return;
  sb.classList.toggle("collapsed", collapsed);
  const btn = $("#collapse");
  if (btn) {
    btn.textContent = collapsed ? "⟩" : "⟨";
    btn.title = collapsed ? "Expandir barra lateral (Ctrl+B)" : "Recolher barra lateral (Ctrl+B)";
  }
}
async function toggleSidebar() {
  const sb = $("#sidebar"); if (!sb) return;
  const collapsed = !sb.classList.contains("collapsed");
  applyCollapsed(collapsed);
  try { await invoke("set_sidebar_collapsed", { collapsed }); } catch (e) { console.error("set_sidebar_collapsed", e); }
  state.settings = state.settings || {};
  state.settings.sidebar_collapsed = collapsed;
}

// --------------------------------------------------------------- nova conta
function openAccountModal() {
  $("#account-name").value = "";
  const svc = $("#account-service");
  if (svc) svc.value = "whatsapp";
  const color = $("#account-color");
  if (color) color.value = "#21c063";
  $("#account-modal").hidden = false;
  setWebviewsVisible(false);
  $("#account-name").focus();
}
function closeAccountModal() { $("#account-modal").hidden = true; if (!anyModalOpen()) setWebviewsVisible(true); }
async function createAccount() {
  try {
    const name = $("#account-name").value.trim();
    const color = $("#account-color").value;
    const service = $("#account-service") ? $("#account-service").value : "whatsapp";
    const acc = await invoke("add_account", { name, color, service });
    closeAccountModal();
    await refreshAccounts();
    // a conta é adicionada mesmo se abrir o webview falhar; não bloqueia a lista
    try { await switchAccount(acc.id); } catch (e) { console.error("switch_account", e); }
  } catch (e) {
    console.error("add_account", e);
    closeAccountModal();
    alert("Não foi possível adicionar a conta: " + (e?.message || e));
  }
}

init();
