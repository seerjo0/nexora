/* ============================================================
   Windows Live Messenger 2010 — injeção profunda via services.js
   Roda dentro do webview do WhatsApp (equivalente ao DevTools).
   Injeta: barra de título WLM, painel do usuário com status,
   bolinhas de status e efeito nudge.

   IMPORTANTE: usa MutationObserver com DEBOUNCE e guardas para
   nunca criar loop de mutações (o que travaria o webview).
   ============================================================ */
(function () {
  "use strict";

  var ID = "wlm2010";
  var applying = false;
  var observer = null;
  var debounceTimer = null;

  /* ---------- Helpers ---------- */
  function byId(id) {
    return document.getElementById(id);
  }

  function makeEl(tag, style, html) {
    var node = document.createElement(tag);
    if (style) node.style.cssText = style;
    if (html != null) node.innerHTML = html;
    return node;
  }

  /* ---------- 1. Barra de título "Windows Live Messenger" ---------- */
  function injectTitleBar() {
    if (byId(ID + "-titlebar")) return;

    var bar = makeEl(
      "div",
      "position:fixed;top:0;left:0;right:0;height:30px;z-index:2147483000;" +
        "background:linear-gradient(180deg,#4a9fe0 0%,#2772b8 100%);" +
        "color:#fff;font:600 13px 'Segoe UI',Tahoma,sans-serif;" +
        "display:flex;align-items:center;justify-content:space-between;" +
        "padding:0 12px;box-shadow:inset 0 1px 0 rgba(255,255,255,.35)," +
        "0 2px 6px rgba(0,0,0,.25);border-bottom:1px solid #1d5a94;" +
        "user-select:none;",
      "<span style='display:flex;align-items:center;gap:8px;'>" +
        "<span style='width:16px;height:16px;border-radius:50%;" +
        "background:linear-gradient(135deg,#fff,#bfe0fa);" +
        "box-shadow:0 0 0 1px rgba(0,0,0,.15);display:inline-block;'></span>" +
        "<span>Windows Live Messenger</span>" +
        "</span>" +
        "<span style='display:flex;align-items:center;gap:6px;font-size:11px;'>" +
        "<span style='width:8px;height:8px;border-radius:50%;background:#3ac05b;" +
        "border:1px solid rgba(0,0,0,.2);box-shadow:0 0 0 1px rgba(255,255,255,.6);'></span>" +
        "<span>Online</span>" +
        "</span>"
    );
    bar.id = ID + "-titlebar";
    document.body.appendChild(bar);
  }

  /* ---------- 2. Painel do usuário (foto + nome + status + mensagem) ---------- */
  function injectUserPanel() {
    if (byId(ID + "-userpanel")) return;

    var panel = makeEl(
      "div",
      "position:fixed;top:30px;left:0;width:100%;z-index:2147482999;" +
        "background:linear-gradient(180deg,#f7fbff 0%,#e2eef9 100%);" +
        "border-bottom:1px solid #a9c3da;padding:8px 12px;" +
        "display:flex;align-items:center;gap:10px;" +
        "font:12px 'Segoe UI',Tahoma,sans-serif;color:#164e82;" +
        "box-shadow:0 2px 4px rgba(22,78,130,.12);user-select:none;"
    );
    panel.id = ID + "-userpanel";

    var myAvatar = "";
    try {
      var candidates = document.querySelectorAll(
        'img[src*="/profile/"], img[src*="avatar"]'
      );
      if (candidates.length) myAvatar = candidates[0].src || "";
    } catch (e) {}

    var avatarHtml = myAvatar
      ? "<img src='" + myAvatar + "' style='width:42px;height:42px;border-radius:4px;" +
        "border:1px solid #8fb2d2;object-fit:cover;'>"
      : "<div style='width:42px;height:42px;border-radius:4px;border:1px solid #8fb2d2;" +
        "background:linear-gradient(135deg,#c9e4fa,#a9d2f2);display:flex;" +
        "align-items:center;justify-content:center;font-size:18px;'>&#128578;</div>";

    panel.innerHTML =
      avatarHtml +
      "<div style='flex:1;min-width:0;'>" +
        "<div style='font-weight:600;font-size:13px;white-space:nowrap;" +
        "overflow:hidden;text-overflow:ellipsis;'>Eu <span style='font-weight:400;" +
        "color:#3ac05b;'>&#9679; Online</span></div>" +
        "<div id='" + ID + "-status-msg' style='color:#6b7f94;font-size:11px;" +
        "white-space:nowrap;overflow:hidden;text-overflow:ellipsis;" +
        "cursor:pointer;' title='Clique para mudar sua mensagem pessoal'>" +
        "Clique para escrever uma mensagem pessoal&#8230;</div>" +
      "</div>" +
      "<button id='" + ID + "-nudge' title='Enviar um nudge (balan&ccedil;ar a janela)' " +
      "style='background:linear-gradient(180deg,#fff,#e8f0f8);border:1px solid #9dbbd6;" +
      "border-radius:4px;padding:4px 8px;cursor:pointer;color:#164e82;font:11px Segoe UI;'" +
      ">Nudge</button>";

    document.body.appendChild(panel);

    // Mensagem pessoal editável (persistida no localStorage do webview)
    var statusMsg = byId(ID + "-status-msg");
    statusMsg.addEventListener("click", function () {
      var novo = window.prompt("Mensagem pessoal:", statusMsg.textContent);
      if (novo != null && novo.trim()) {
        statusMsg.textContent = novo.trim();
        try { localStorage.setItem(ID + "-status", novo.trim()); } catch (e) {}
      }
    });
    try {
      var saved = localStorage.getItem(ID + "-status");
      if (saved) statusMsg.textContent = saved;
    } catch (e) {}

    // Botão nudge — balança o app (clássico do MSN)
    byId(ID + "-nudge").addEventListener("click", function () {
      document.body.classList.remove("wlm-nudging");
      void document.body.offsetWidth;
      document.body.classList.add("wlm-nudging");
      setTimeout(function () {
        document.body.classList.remove("wlm-nudging");
      }, 600);
    });
  }

  /* ---------- 3. Bolinhas de status nos contatos ---------- */
  function injectContactDots() {
    var rows = document.querySelectorAll('[data-testid="cell-frame-container"]');
    for (var i = 0; i < rows.length; i++) {
      if (rows[i].getAttribute("data-wlm-dot")) continue;
      rows[i].setAttribute("data-wlm-dot", "1");
      // O CSS ::before em services.css desenha a bolinha verde.
    }
  }

  /* ---------- 4. Empurra o conteúdo para baixo dos nossos painéis ---------- */
  function adjustLayout() {
    var app = document.getElementById("app");
    if (app && !app.getAttribute("data-wlm-shift")) {
      app.setAttribute("data-wlm-shift", "1");
      app.style.paddingTop = "88px";
    }
  }

  /* ---------- 5. CSS extra (animação do nudge) ---------- */
  function injectExtraCss() {
    if (byId(ID + "-extra-css")) return;
    var style = makeEl("style");
    style.id = ID + "-extra-css";
    style.textContent =
      "@keyframes wlm-nudge{" +
      "0%,100%{transform:translateX(0)}" +
      "15%{transform:translateX(-7px) rotate(-.4deg)}" +
      "30%{transform:translateX(7px) rotate(.4deg)}" +
      "45%{transform:translateX(-5px)}" +
      "60%{transform:translateX(5px)}" +
      "75%{transform:translateX(-3px)}}" +
      ".wlm-nudging #app{animation:wlm-nudge .5s ease-in-out}" +
      "[data-wlm-shift]{box-sizing:border-box}";
    document.head.appendChild(style);
  }

  /* ---------- Aplicação principal ---------- */
  function apply() {
    if (applying || !document.body) return;
    applying = true;
    try {
      injectExtraCss();
      injectTitleBar();
      injectUserPanel();
      injectContactDots();
      adjustLayout();
    } catch (e) {
      console.warn("[WLM2010] erro ao aplicar tema:", e);
    }
    applying = false;
  }

  /* ---------- Observer com DEBOUNCE (evita loop) ---------- */
  function scheduleApply() {
    if (debounceTimer) return;
    debounceTimer = setTimeout(function () {
      debounceTimer = null;
      apply();
    }, 300);
  }

  function startObserver() {
    if (observer) return;
    try {
      observer = new MutationObserver(function (mutations) {
        // só reage se a barra/painel tiverem sumido ou houver novas linhas
        var need = false;
        for (var i = 0; i < mutations.length; i++) {
          var m = mutations[i];
          if (m.type === "childList") {
            need = true;
            break;
          }
        }
        if (!need) return;
        if (!byId(ID + "-titlebar") || !byId(ID + "-userpanel")) {
          scheduleApply();
        } else {
          // só marca novas linhas, sem tocar nas já marcadas
          var rows = document.querySelectorAll(
            '[data-testid="cell-frame-container"]:not([data-wlm-dot])'
          );
          if (rows.length) scheduleApply();
        }
      });
      observer.observe(document.body, { childList: true, subtree: true });
    } catch (e) {}
  }

  /* ---------- Inicialização ---------- */
  function init() {
    apply();
    startObserver();
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", init);
  } else {
    init();
  }
})();
