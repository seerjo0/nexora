/* ============================================================
   Windows Live Messenger 2010 — services.js (refeito)

   - Sem barras fixas: injeta um "chip" de perfil DENTRO do header
     existente do WhatsApp, respeitando o layout original.
   - Nome e About (mood) sao lidos do proprio perfil do WhatsApp
     quando o usuario clica em "Sincronizar" (abre o modal, le e fecha).
   - Tudo persistido no localStorage do webview.
   - MutationObserver com debounce para nao travar a pagina.
   ============================================================ */
(function () {
  "use strict";

  var ID = "wlm2010";
  var KEY = "wlm2010.profile";
  var applying = false;
  var observer = null;
  var debounce = null;
  var watchingModal = false;

  /* ---------- storage ---------- */
  function load() {
    try {
      var raw = localStorage.getItem(KEY);
      return raw ? JSON.parse(raw) : {};
    } catch (e) { return {}; }
  }
  function save(data) {
    try { localStorage.setItem(KEY, JSON.stringify(data)); } catch (e) {}
  }

  /* ---------- helpers ---------- */
  function q(sel, root) {
    try { return (root || document).querySelector(sel); } catch (e) { return null; }
  }
  function qa(sel, root) {
    try { return Array.prototype.slice.call((root || document).querySelectorAll(sel)); }
    catch (e) { return []; }
  }
  function text(el) {
    return el ? (el.textContent || "").trim() : "";
  }

  /* ---------- 1. Achar o header do WhatsApp ---------- */
  function findHeader() {
    return q("header") ||
      q('[role="banner"]') ||
      q("#main header") ||
      q('[data-testid="conversation-info-header"]');
  }

  /* ---------- 2. Tentar pegar a foto do proprio perfil ---------- */
  function findMyAvatar() {
    var sels = [
      '#side header img',
      '[data-testid="default-user"] img',
      'img[alt*="Foto do perfil" i]',
      'img[alt*="Profile photo" i]',
      'header img'
    ];
    for (var i = 0; i < sels.length; i++) {
      var imgs = qa(sels[i]);
      for (var j = 0; j < imgs.length; j++) {
        var im = imgs[j];
        if ((im.naturalWidth || im.width || 0) >= 32) {
          return im.currentSrc || im.src || "";
        }
      }
    }
    return "";
  }

  /* ---------- 3. Tentar pegar nome e about do modal de perfil ---------- */
  function readFromModal() {
    var dialog = q('[role="dialog"]') ||
      q('[data-testid="profile-drawer"]') ||
      q('[class*="profile-drawer"]');
    if (!dialog) return null;

    var name = "";
    var about = "";

    // Nome: input do modal ou texto grande no topo
    var input = q('input[readonly], input[type="text"], textarea', dialog);
    if (input) name = (input.value || "").trim();
    if (!name) {
      var nameEl = q('[data-testid="profile-name"], [class*="profile-name"], h2, h1', dialog);
      name = text(nameEl);
    }

    // About: procurar rotulo "Sobre"/"About" e pegar o texto seguinte
    var nodes = qa('div,span,p', dialog);
    for (var i = 0; i < nodes.length; i++) {
      var t = text(nodes[i]).toLowerCase();
      var isLabel = t === "sobre" || t === "about" ||
        t.indexOf("sobre ") === 0 || t.indexOf("about ") === 0;
      if (isLabel) {
        var sib = nodes[i].nextElementSibling;
        if (sib) {
          var cand = text(sib);
          // ignora o proprio rotulo e textos de botao
          if (cand && cand.toLowerCase() !== t &&
              cand.toLowerCase() !== "editar" && cand.toLowerCase() !== "edit") {
            about = cand;
            break;
          }
        }
      }
    }

    // Fallback: qualquer texto que nao seja o nome nem rotulos conhecidos
    if (!about) {
      for (var k = 0; k < nodes.length; k++) {
        var c = text(nodes[k]);
        if (!c || c.length < 4 || c.length > 180) continue;
        var lc = c.toLowerCase();
        if (lc === "perfil" || lc === "profile" || lc === "sobre" ||
            lc === "about" || lc === name.toLowerCase() ||
            lc.indexOf("editar") === 0 || lc.indexOf("edit") === 0) continue;
        // provavelmente o about
        about = c;
        break;
      }
    }

    if (!name && !about) return null;
    return { name: name, about: about };
  }

  /* ---------- 4. Abrir o modal de perfil do WhatsApp ---------- */
  function openProfileModal() {
    var triggers = [
      '[data-testid="default-user"]',
      '#side header [role="button"]',
      'button[aria-label*="perfil" i]',
      'button[aria-label*="profile" i]',
      '[data-icon="profile"]'
    ];
    for (var i = 0; i < triggers.length; i++) {
      var el = q(triggers[i]);
      if (el) {
        try { el.click(); return true; } catch (e) {}
      }
    }
    return false;
  }

  function closeModal() {
    var btn = q('[role="dialog"] button[aria-label*="fechar" i], ' +
      '[role="dialog"] button[aria-label*="close" i], ' +
      '[role="dialog"] [data-testid="close"]');
    if (btn) { try { btn.click(); return; } catch (e) {} }
    // Esc
    try {
      document.dispatchEvent(new KeyboardEvent("keydown", {
        key: "Escape", code: "Escape", bubbles: true
      }));
    } catch (e) {}
  }

  /* ---------- 5. Sincronizar perfil (acao do usuario) ---------- */
  function syncProfile(onDone) {
    var before = q('[role="dialog"]');
    if (!openProfileModal()) {
      if (onDone) onDone(false, "Não achei o botão de perfil no WhatsApp.");
      return;
    }

    var tries = 0;
    var timer = setInterval(function () {
      tries++;
      var data = readFromModal();
      if (data) {
        clearInterval(timer);
        var p = load();
        if (data.name) p.name = data.name;
        if (data.about) p.about = data.about;
        var av = findMyAvatar();
        if (av) p.avatar = av;
        save(p);
        mountChip(true);
        closeModal();
        if (onDone) onDone(true, "Perfil sincronizado: " + (p.name || "?"));
        return;
      }
      if (tries > 24) { // ~2.4s
        clearInterval(timer);
        closeModal();
        if (onDone) onDone(false, "Não consegui ler o perfil. Abra Meu perfil e tente de novo.");
      }
    }, 100);
  }

  /* ---------- 6. Observar o modal quando o usuario abre manualmente ---------- */
  function watchModal() {
    if (watchingModal) return;
    watchingModal = true;
    try {
      var obs = new MutationObserver(function () {
        if (!q('[role="dialog"]')) return;
        var data = readFromModal();
        if (!data) return;
        var p = load();
        var changed = false;
        if (data.name && data.name !== p.name) { p.name = data.name; changed = true; }
        if (data.about && data.about !== p.about) { p.about = data.about; changed = true; }
        if (changed) {
          save(p);
          mountChip(true);
        }
      });
      obs.observe(document.body, { childList: true, subtree: true });
    } catch (e) {}
  }

  /* ---------- 7. Montar/atualizar o chip dentro do header ---------- */
  function mountChip(force) {
    var header = findHeader();
    if (!header) return;

    var chip = q("#" + ID + "-profile-chip");
    if (!chip) {
      chip = document.createElement("div");
      chip.id = ID + "-profile-chip";
      // insere no inicio do header, antes do nome da conversa
      try { header.insertBefore(chip, header.firstChild); }
      catch (e) { header.appendChild(chip); }
    }

    var p = load();
    var name = p.name || "Meu perfil";
    var about = p.about || "Clique em Sincronizar para ler seu perfil";
    var avatar = p.avatar || findMyAvatar();

    var avatarHtml = avatar
      ? '<img class="wlm-avatar" src="' + avatar + '" alt="">'
      : '<div class="wlm-avatar-placeholder">&#128578;</div>';

    chip.innerHTML =
      avatarHtml +
      '<div class="wlm-info">' +
        '<span class="wlm-name">' + escapeHtml(name) + '</span>' +
        '<span class="wlm-status" title="' + escapeHtml(about) + '">' +
          '<span class="wlm-dot"></span>' + escapeHtml(about) +
        '</span>' +
      '</div>' +
      '<button class="wlm-sync" type="button" title="Ler nome e status do seu perfil WhatsApp">Sincronizar</button>';

    q("#" + ID + "-profile-chip .wlm-sync").addEventListener("click", function (e) {
      e.stopPropagation();
      var btn = e.target;
      var old = btn.textContent;
      btn.textContent = "Lendo…";
      // syncProfile já chama mountChip(true) com nome/about reais quando obtém sucesso.
      syncProfile(function (ok, msg) {
        // Só sinaliza no botão; o status continua mostrando o about true do WhatsApp.
        btn.textContent = ok ? "✓" : "Tentar de novo";
        btn.title = msg;
        setTimeout(function () {
          try { btn.textContent = old; btn.title = "Ler nome e status do seu perfil WhatsApp"; }
          catch (err) {}
        }, 2200);
      });
    });
  }

  function escapeHtml(s) {
    return String(s || "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");
  }

  /* ---------- 8. Nudge (balanca o header, nao o app inteiro) ---------- */
  function injectNudge() {
    if (q("#" + ID + "-nudge-btn")) return;
    var header = findHeader();
    if (!header) return;
    var btn = document.createElement("button");
    btn.id = ID + "-nudge-btn";
    btn.type = "button";
    btn.textContent = "Nudge";
    btn.title = "Balançar a janela (clássico do MSN)";
    btn.style.cssText =
      "background:linear-gradient(180deg,#fff,#e8f0f8);border:1px solid #9dbbd6;" +
      "border-radius:4px;padding:4px 8px;cursor:pointer;color:#164e82;" +
      "font:11px 'Segoe UI',sans-serif;margin-left:8px;flex-shrink:0;";
    btn.addEventListener("click", function (e) {
      e.stopPropagation();
      document.body.classList.remove("wlm-nudging");
      void document.body.offsetWidth;
      document.body.classList.add("wlm-nudging");
      setTimeout(function () { document.body.classList.remove("wlm-nudging"); }, 600);
    });
    header.appendChild(btn);
  }

  /* ---------- aplicacao principal ---------- */
  function apply() {
    if (applying || !document.body) return;
    applying = true;
    try {
      mountChip(false);
      injectNudge();
      watchModal();
    } catch (e) {
      console.warn("[WLM2010] erro:", e);
    }
    applying = false;
  }

  function scheduleApply() {
    if (debounce) return;
    debounce = setTimeout(function () { debounce = null; apply(); }, 300);
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", apply);
  } else {
    apply();
  }

  try {
    observer = new MutationObserver(function (mutations) {
      var need = false;
      for (var i = 0; i < mutations.length; i++) {
        if (mutations[i].type === "childList") { need = true; break; }
      }
      if (!need) return;
      if (!q("#" + ID + "-profile-chip") || !q("#" + ID + "-nudge-btn")) {
        scheduleApply();
      }
    });
    observer.observe(document.body, { childList: true, subtree: true });
  } catch (e) {}
})();
