// Nexora 6.0.1 - frontend do shell (Rust + Tauri 2).
// Comunicação com o backend Rust via `window.__TAURI__` (withGlobalTauri).

// IMPORTANTE: não desestruturar no topo-level; se `__TAURI__` ainda não existir,
// resolvemos lazy dentro de wrappers e NUNCA quebramos o `wire()` dos botões.
const $ = (sel) => document.querySelector(sel);
const state = { accounts: [], settings: null, active: "", totalUnread: 0, avatarAccountId: "", update: null };

const SERVICES = {
  whatsapp: { name: "WhatsApp", short: "WA", color: "#21c063" },
  telegram: { name: "Telegram", short: "TG", color: "#229ED9" },
};
const serviceOf = (acc) => SERVICES[acc && acc.service] || SERVICES.whatsapp;

// ------------------------------------------------------------------- mods
// Mods tipo WawPlus: injeções de CSS/JS nos webviews dos serviços.
// Cada mod contribui com CSS e/ou JS que é concatenado em `global_css` / `global_js`
// e injetado pelo backend Rust em cada janela de conta (lib.rs apply_account_customizations).
const MODS = [
  {
    id: "priv-acesso",
    name: "Privacidade: ocultar 'online'",
    desc: "Esconde o status 'online' do contato no cabeçalho da conversa.",
    type: "js",
    js: `(function(){
      const hide = () => document.querySelectorAll('span,div').forEach(el=>{
        const t=(el.textContent||'').trim();
        if(t==='online'||t==='Online') el.style.display='none';
      });
      hide(); new MutationObserver(hide).observe(document.body,{childList:true,subtree:true});
    })()`,
  },
  {
    id: "priv-digitando",
    name: "Privacidade: ocultar 'digitando...'",
    desc: "Esconde o indicador de digitação do contato.",
    type: "js",
    js: `(function(){
      const hide = () => document.querySelectorAll('span,div').forEach(el=>{
        const t=(el.textContent||'').trim();
        if(/digitando|escrevendo|typing|recording|gravando/i.test(t)) el.style.display='none';
      });
      hide(); new MutationObserver(hide).observe(document.body,{childList:true,subtree:true});
    })()`,
  },
  {
    id: "priv-leitura",
    name: "Privacidade: ocultar confirmações de leitura",
    desc: "Esconde os checks/confirmações de mensagem lida (apenas visual no Nexora).",
    type: "css",
    css: `span[data-icon="msg-check"], div[data-icon="msg-check"], .x126k92a, .x1qjc9v5 { display:none !important; }`,
  },
  {
    id: "priv-visto",
    name: "Privacidade: ocultar 'visto por último'",
    desc: "Esconde a informação de 'visto por último' do perfil/contato.",
    type: "js",
    js: `(function(){
      const hide = () => document.querySelectorAll('span,div').forEach(el=>{
        const t=(el.textContent||'').trim();
        if(/visto por últ|última vez|last seen|online hoje/i.test(t)) el.style.display='none';
      });
      hide(); new MutationObserver(hide).observe(document.body,{childList:true,subtree:true});
    })()`,
  },
  {
    id: "visual-encaminhado",
    name: "Visual: ocultar selo 'encaminhado'",
    desc: "Esconde a marca 'Encaminhada' nas mensagens.",
    type: "css",
    css: `span[data-icon="msg-forwarded"], div[data-icon="msg-forwarded"] { display:none !important; }`,
  },
  {
    id: "visual-foco",
    name: "Visual: modo foco na conversa",
    desc: "Escurece as barras laterais para focar na conversa aberta.",
    type: "css",
    css: `[data-theme-preset=""] .main, [data-theme-preset=""] .two { filter: none; } .main, .two { opacity: 0.55 !important; } .main .focused, .two .focused, .main .focused *, .two .focused * { opacity: 1 !important; filter: none !important; }`,
  },
];

function modsFromSettings(s) {
  try { return JSON.parse(s.active_mods || "[]"); } catch { return []; }
}

// Remove blocos de mod anteriores (marcados com /* mod: Nome */) de um texto de asset.
function stripModBlocks(text, modNames) {
  let out = text || "";
  for (const m of MODS) {
    const mark = `/* mod: ${m.name} */`;
    const idx = out.indexOf(mark);
    if (idx < 0) continue;
    // remove do mark até o próximo mark ou fim do bloco (duas quebras de linha)
    const nextMarks = MODS.map(mm => `/* mod: ${mm.name} */`).filter(x => x !== mark);
    let end = out.length;
    for (const nm of nextMarks) {
      const j = out.indexOf(nm, idx + mark.length);
      if (j >= 0 && j < end) end = j;
    }
    // também corta se houver duas quebras de linha após o bloco (fim do bloco de css/js do mod)
    const dbl = out.indexOf("\n\n", idx + mark.length);
    if (dbl >= 0 && dbl < end) end = dbl;
    out = out.slice(0, idx) + out.slice(end);
  }
  return out.replace(/\n{3,}/g, "\n\n").trim();
}

function buildModsAssets(activeIds) {
  const cssParts = [], jsParts = [];
  for (const m of MODS) {
    if (!activeIds.includes(m.id)) continue;
    if (m.css) cssParts.push(`/* mod: ${m.name} */\n${m.css}`);
    if (m.js) jsParts.push(`/* mod: ${m.name} */\n${m.js}`);
  }
  return { css: cssParts.join("\n\n"), js: jsParts.join("\n\n") };
}

function applyMods(activeIds) {
  const s = state.settings || {};
  const curCss = s.global_css || "";
  const curJs = s.global_js || "";
  const modNames = MODS.map(m => m.name);
  const baseCss = stripModBlocks(curCss, modNames);
  const baseJs = stripModBlocks(curJs, modNames);
  const add = buildModsAssets(activeIds);
  const nextCss = [baseCss, add.css].filter(Boolean).join("\n\n");
  const nextJs = [baseJs, add.js].filter(Boolean).join("\n\n");
  const p = Promise.all([
    setSetting("active_mods", JSON.stringify(activeIds)),
    setSetting("global_css", nextCss),
    setSetting("global_js", nextJs),
  ]);
  p.then(() => {
    const el = $("#mods-status");
    if (el) { el.hidden = false; el.textContent = "Mods aplicados. Eles valem nas próximas janelas de conta abertas."; setTimeout(()=>{el.hidden=true;}, 2500); }
  }).catch((e) => console.error("apply mods", e));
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
    const chip = document.createElement("span"); chip.className = "mod-chip"; chip.textContent = m.type.toUpperCase();
    item.append(cb, info, chip);
    list.append(item);
  }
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
  await listen("settings-changed", (e) => { state.settings = e.payload; applyAppearance(e.payload); });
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

  try { await syncSettingsForm(); } catch (e) { console.error("syncSettingsForm", e); }
  if (state.settings && state.settings.mute_all) { const m = $("#mute"); if (m) m.textContent = "🔇"; }
}

// `refreshAccounts` nunca rejeita silenciosamente
async function refreshAccounts() {
  try {
    state.accounts = await invoke("list_accounts");
  } catch (e) { console.error("list_accounts", e); state.accounts = state.accounts || []; }
  renderAccounts();
  renderAccountSettings();
}

// --------------------------------------------------------------- accounts
function renderAccounts() {
  const nav = $("#accounts");
  nav.innerHTML = "";
  for (const acc of state.accounts) {
    const btn = document.createElement("button");
    const svc = serviceOf(acc);
    btn.className = "account" + (acc.id === state.active ? " active" : "");
    btn.title = `${acc.name} · ${svc.name}`;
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
    if (acc.unread > 0) {
      const badge = document.createElement("span");
      badge.className = "badge";
      badge.textContent = acc.unread > 99 ? "99+" : acc.unread;
      btn.append(badge);
    }
    nav.append(btn);
  }
  const acc = currentAccount();
  $("#account-title").textContent = acc ? `${acc.name} · ${serviceOf(acc).name}` : "Nexora";
}
function currentAccount() { return state.accounts.find((a) => a.id === state.active) || state.accounts[0]; }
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
    serviceRow.append(serviceChip);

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
    if (acc.service === "whatsapp" || acc.service === "telegram") {
      const cap = document.createElement("button");
      cap.type = "button";
      cap.className = "btn profile-avatar";
      cap.textContent = acc.service === "whatsapp" ? "Usar foto do WhatsApp" : "Usar foto do Telegram";
      actions.append(cap);
    }
    if (acc.avatar) {
      const remove = document.createElement("button");
      remove.type = "button";
      remove.className = "btn profile-remove";
      remove.textContent = "Remover foto";
      actions.append(remove);
    }

    fields.append(serviceRow, nameLabel, colorLabel, actions);
    row.append(preview, fields);
    list.append(row);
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
  state.active = id; renderAccounts();
  await invoke("switch_account", { id });
}
function setUnread(total) {
  state.totalUnread = total;
  const pill = $("#unread-pill");
  pill.hidden = total <= 0; pill.textContent = total > 99 ? "99+" : total;
}

// --------------------------------------------------------------- appearance
function applyAppearance(s) {
  if (!s) return;
  const root = document.documentElement;
  root.dataset.theme = s.theme || "auto";
  root.dataset.compact = String(!!s.compact);
  // Tema pré-definido: quando ativo, o CSS controla as cores (incluindo --accent).
  // Sem preset, usamos a cor de destaque personalizada.
  const preset = s.theme_preset || "";
  root.dataset.themePreset = preset;
  if (!preset) {
    root.style.setProperty("--accent", s.accent_color || "#21c063");
  }
  root.style.setProperty("--font-size", (s.font_size || 9) * 1.45 + "px");
  root.style.setProperty("--font", (s.font_family ? `"${s.font_family}", ` : "") + `"Segoe UI", system-ui, sans-serif`);
  // CSS extra da nossa UI (ex-QSS), aplicado por último:
  document.getElementById("user-css").textContent = s.custom_css_app || "";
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
function openSettings() { $("#settings").hidden = false; setWebviewsVisible(false); syncSettingsForm(); renderAccountSettings(); renderUpdateState(); }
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
  const presetSelect = $("#set-theme-preset");
  if (presetSelect) presetSelect.value = s.theme_preset || "";
  const accent = s.accent_color || "#21c063";
  $("#set-accent").value = accent; $("#set-accent-hex").value = accent;
  set("#set-compact", s.compact);
  renderMods();
  set("#set-sidebar-collapsed", s.sidebar_collapsed);
  applyCollapsed(!!s.sidebar_collapsed);
  text("#set-font-family", s.font_family);
  $("#set-font-size").value = s.font_size || 9;
  text("#set-custom-css-app", s.custom_css_app);
  text("#set-global-css", s.global_css);
  text("#set-global-js", s.global_js);
  set("#set-devtools", s.devtools);
  set("#set-links-whatsapp", s.links_whatsapp !== false);
  set("#set-links-telegram", s.links_telegram !== false);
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
      if (color) color.value = serviceSelect.value === "telegram" ? "#229ED9" : "#21c063";
    };
  }
  $("#open-settings").onclick = openSettings;
  $("#close-settings").onclick = closeSettings;
  $("#mute").onclick = toggleMute;
  $("#reload").onclick = () => invoke("reload_account", { id: currentAccount()?.id });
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
  document.querySelectorAll('input[name="theme"]').forEach((r) => r.onchange = () => { if (r.checked) setSetting("theme", r.value); });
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
    accList.addEventListener("click", (e) => {
      const row = e.target.closest(".account-profile");
      if (!row) return;
      const id = row.dataset.id;
      if (e.target.closest(".profile-upload")) {
        state.avatarAccountId = id;
        const input = $("#avatar-file");
        if (input) { input.value = ""; input.click(); }
      } else if (e.target.closest(".profile-avatar")) {
        requestAvatarCapture(id, e.target.closest("button"));
      } else if (e.target.closest(".profile-remove")) {
        clearAvatar(id);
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
      const items = (e.clipboardData || e.originalEvent.clipboardData).items;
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
  const accent = (hex) => { setSetting("accent_color", hex); $("#set-accent").value = hex; $("#set-accent-hex").value = hex; };
  $("#set-accent").oninput = (e) => accent(e.target.value);
  $("#set-accent-hex").onchange = (e) => accent(e.target.value);
  $("#reset-accent").onclick = () => accent("#21c063");
  const themePreset = $("#set-theme-preset");
  if (themePreset) {
    themePreset.onchange = (e) => setSetting("theme_preset", e.target.value);
  }
  bindCheck("#set-compact", (v) => setSetting("compact", v));
  bindCheck("#set-sidebar-collapsed", (v) => { applyCollapsed(v); setSetting("sidebar_collapsed", v); invoke("set_sidebar_collapsed", { collapsed: v }).catch(()=>{}); });
  $("#set-font-family").onchange = (e) => setSetting("font_family", e.target.value);
  $("#set-font-size").onchange = (e) => setSetting("font_size", parseInt(e.target.value || "9", 10));
  $("#apply-custom").onclick = () => {
    setSetting("custom_css_app", $("#set-custom-css-app").value);
    setSetting("global_css", $("#set-global-css").value);
    setSetting("global_js", $("#set-global-js").value);
  };

  // avançado
  bindCheck("#set-devtools", (v) => setSetting("devtools", v));
  bindCheck("#set-links-whatsapp", (v) => setSetting("links_whatsapp", v));
  bindCheck("#set-links-telegram", (v) => setSetting("links_telegram", v));
  $("#open-config").onclick = () => invoke("open_data_folder", { which: "config" });
  $("#open-local").onclick = () => invoke("open_data_folder", { which: "local" });
  $("#open-profiles").onclick = () => invoke("open_data_folder", { which: "profiles" });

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
    if (e.key === "r" || e.key === "R") { e.preventDefault(); invoke("reload_account", { id: currentAccount()?.id }); }
    if (e.key === ",") { e.preventDefault(); openSettings(); }
    if (e.key === "b" || e.key === "B") { e.preventDefault(); toggleSidebar(); }
    const num = parseInt(e.key, 10);
    if (num >= 1 && num <= 9 && state.accounts[num - 1]) { e.preventDefault(); switchAccount(state.accounts[num - 1].id); }
  }
  if (e.ctrlKey && (e.key === "PgUp" || e.key === "PgDn")) {
    e.preventDefault();
    const i = state.accounts.findIndex((a) => a.id === currentAccount()?.id);
    const n = state.accounts.length;
    if (n) { const j = e.key === "PgUp" ? (i - 1 + n) % n : (i + 1) % n; switchAccount(state.accounts[j].id); }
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
