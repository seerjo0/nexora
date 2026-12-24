# Manual de Desenvolvimento de Temas — Nexora

Este manual explica como criar, empacotar e distribuir **temas ZIP** para o Nexora. Você pode usar esse guia para montar um repositório público de temas (ex.: `seu-usuario/nexora-temas`) e compartilhá-los com outros usuários.

> **Compatibilidade:** exige Nexora **6.0.7+** (recomendado **7.0.0+**). O arquivo `app.html` está disponível desde a 6.0.7; a partir da 6.1.0 o HTML é gerenciado somente pelo tema importado, sem editor na interface. Suporte a **Discord** adicionado na **6.1.8+**.
>
> **Personalização leve (6.2.0+) e temas com história (7.0.0+):** antes de criar um ZIP, saiba que **Configurações > Personalização** já oferece presets de cores (Aurora, Hyrule, Meia-noite, Papel, Oceano, Terminal Retrô, Nexora Neon e os clássicos), sliders de arredondamento/espacamento/intensidade, escolha de fonte do sistema e tinta discreta por perfil — aplicados na hora, só com variáveis CSS. Aplicar um tema ZIP assume o controle do visual e limpa o preset e os mods ativos.

---

## 1. Visão geral

Um tema do Nexora é simplesmente um arquivo **`.zip`** contendo até quatro tipos de recurso:

| Arquivo | Onde é usado | Obrigatório? |
|---|---|---|
| `app.css` (ou `*-app.css`) | Interface do próprio Nexora (janela principal, sidebar, configurações, etc.) | Não |
| `services.css` (ou `*-services.css`) | Injetado nas páginas web do WhatsApp, Telegram e Discord | Não |
| `services.js` (ou `*-services.js`) | Injetado nas páginas web do WhatsApp, Telegram e Discord | Não |
| `app.html` (ou `*-app.html`) | Substitui o HTML da interface principal do Nexora (6.0.7+) | Não |

O nome do arquivo pode ser exatamente `app.css` / `services.css` / `services.js` / `app.html`, **ou** qualquer nome terminado em `-app.css`, `-services.css`, `-services.js`, `-app.html` (ex.: `hyrule-app.css`, `dark-services.css`). Isso permite que vários temas coexistam em pastas diferentes dentro de um mesmo ZIP (veja a seção "Subpastas").

---

## 2. Estrutura do ZIP

Formato simples (arquivos na raiz):

```
meu-tema.zip
├── app.css
├── services.css
├── services.js
└── app.html      (opcional, a partir do 6.0.7)
```

Formato com subpasta (1 nível de profundidade):

```
meu-tema.zip
└── hyrule/
    ├── hyrule-app.css
    ├── hyrule-services.css
    ├── hyrule-services.js
    └── hyrule-app.html
```

**Regras importantes:**

- Apenas **1 nível de subpasta** é percorrido pelo instalador.
- Não coloque arquivos com nomes conflitantes (ex.: dois `*-app.css`) na mesma pasta, pois o primeiro encontrado vence.
- O ZIP não precisa conter todos os arquivos. Um tema pode ser apenas um `app.css` ou apenas um `services.js`.

---

## 3. Criando o CSS da interface (`app.css` / `*-app.css`)

Esse CSS é injetado no **próprio app Nexora** (janela principal, não nas páginas dos serviços). Você pode sobrescrever variáveis CSS, estilizar seletores do app e adicionar novos componentes.

### Variáveis CSS expostas pelo app

Você pode redefinir essas variáveis no `:root` do seu `app.css`:

```css
:root {
  /* Cores principais */
  --accent: #21c063;            /* cor de destaque (botões, ativos, links) */
  --accent-text: #ffffff;       /* texto sobre a cor de destaque */

  /* Superfícies */
  --bg: #f4f5f7;                /* fundo da aplicação */
  --surface: #ffffff;           /* fundo de cards/panels */
  --surface-2: #eceef1;         /* fundo secundário (nav das configurações) */

  /* Textos */
  --text: #111b21;              /* texto primário */
  --muted: #66717a;             /* texto secundário/diminuído */

  /* Bordas */
  --border: #d0d4d8;            /* cor de borda padrão */
  --radius: 10px;               /* raio de borda padrão */
  --pad: 8px;                   /* espaçamento base */

  /* Fonte */
  --font: "Segoe UI", system-ui, sans-serif;
  --font-size: 13px;
}
```

### Exemplo prático de `app.css`

```css
/* Tema "Hyrule" — exemplo */

/* 1. Cores */
:root {
  --accent: #f59e0b;
  --accent-text: #ffffff;
  --bg: #fdfbf7;
  --surface: #fffbeb;
  --surface-2: #fef3c7;
  --text: #451a03;
  --muted: #92400e;
  --border: #fcd34d;
  --radius: 16px;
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

## 4. Criando CSS/JS para os serviços (`services.*`)

Esses arquivos são injetados nas **páginas web do WhatsApp Web, Telegram Web e Discord** (dentro dos webviews de cada conta). Você pode usá-los para:

- Ocultar elementos (QR code, banners, sugestões)
- Mudar cores da interface do serviço
- Injetar botões ou funcionalidades extras
- Aplicar modo escuro forçado no serviço

### Exemplo de `services.css`

```css
/* Oculta o banner "Use o WhatsApp no seu computador" */
div[role="banner"], .landing-window { display: none !important; }

/* Força cores escuras no WhatsApp Web (experimental) */
[data-testid="cell-frame-container"] { background: #1a1a1a !important; }
span[data-testid="default-user-avatar"] { background: #4f4f4f !important; }

/* Discord: oculta a barra de convite "Nitro" */
[class*="banner"] { display: none !important; }

/* Discord: ajusta a cor da barra lateral */
[class*="sidebar"] { background: #23272a !important; }
```

### Exemplo de `services.js`

```javascript
// Exemplo: injeta um aviso no canto da página do serviço
(function(){
  const el = document.createElement('div');
  el.textContent = 'Tema Nexora ativo';
  el.style.position = 'fixed';
  el.style.top = '8px';
  el.style.right = '8px';
  el.style.zIndex = '999999';
  el.style.background = '#21c063';
  el.style.color = '#000';
  el.style.padding = '6px 10px';
  el.style.borderRadius = '6px';
  el.style.fontSize = '12px';
  document.body.appendChild(el);
})();
```

> **Atenção:** WhatsApp, Telegram e Discord usam **classes dinâmicas** (CSS modules, ex.: `x1i10hfl`, classes tipo `abc123xyz`). Seletores podem quebrar quando os serviços atualizam. Para o Discord, prefira seletores por atributo (`img[src*="/avatars/"]`) ou por texto visível. Teste e mantenha seus temas com versões revisadas.

### Dicas específicas para o Discord

O Discord usa classes CSS geradas dinamicamente (CSS modules). Para estilizar elementos do Discord de forma mais estável:

```css
/* Imagens de avatar do Discord (cdn.discordapp.com) */
img[src*="/avatars/"] {
  border-radius: 50% !important;
  border: 2px solid var(--accent) !important;
}

/* Canais e servidores - prefira atributos de aria ou data */
[aria-label*="canal" i],
[aria-label*="channel" i] {
  color: var(--text) !important;
}
```

---

## 5. Criando o HTML da interface (`app.html` / `*-app.html`)

**Disponível a partir do Nexora 6.0.7.**

O `app.html` permite **substituir completamente o HTML da interface principal** do app (o bloco `<main class="content">`). Isso é a "personalização profunda".

### Como funciona

Quando um tema com `app.html` é aplicado:

1. O backend grava o conteúdo em `custom_html_app`.
2. O frontend substitui `<main class="content">` pelo HTML do tema.
3. O botão recarregar (`#reload`) é reatribuído automaticamente.

### Exemplo de `app.html`

```html
<!-- Exemplo de painel principal personalizado -->
<div class="custom-main">
  <header class="custom-header">
    <h1>🦁 Nexora — Tema Hyrule</h1>
    <div class="custom-actions">
      <button id="reload">🔄 Recarregar</button>
    </div>
  </header>

  <div class="custom-body">
    <aside class="custom-sidebar">
      <h3>Minhas contas</h3>
      <div id="custom-accounts-list">Carregando contas…</div>
    </aside>

    <main class="custom-chat">
      <h2>Selecione uma conta</h2>
      <p>O conteúdo da conversa aparecerá aqui.</p>
    </main>
  </div>
</div>

<style>
  .custom-main { display: flex; flex-direction: column; height: 100vh; font-family: system-ui; }
  .custom-header { display: flex; justify-content: space-between; align-items: center; padding: 16px; background: var(--surface); border-bottom: 1px solid var(--border); }
  .custom-header h1 { margin: 0; font-size: 18px; color: var(--text); }
  .custom-body { display: flex; flex: 1; overflow: hidden; }
  .custom-sidebar { width: 260px; border-right: 1px solid var(--border); padding: 16px; background: var(--surface-2); overflow-y: auto; }
  .custom-chat { flex: 1; padding: 24px; background: var(--bg); overflow-y: auto; color: var(--text); }
  .custom-actions button { background: var(--accent); color: var(--accent-text); border: none; padding: 6px 12px; border-radius: 6px; cursor: pointer; }
</style>

<script>
  // Exemplo de interação simples no HTML customizado
  document.getElementById('reload')?.addEventListener('click', () => {
    window.location.reload();
  });
</script>
```

### Cuidados com `app.html`

- Se você remover elementos que o app depende (ex.: `#accounts`, `#reload`, `#account-title`), partes da UI podem parar de funcionar.
- O app tenta reatribuir o handler de `#reload`, mas listeners de outros elementos são perdidos ao substituir `innerHTML`. Use `addEventListener` diretamente no seu HTML ou chame funções globais do app.
- Para voltar ao padrão, use **Limpar personalização** ou **Restaurar visual padrão** na aba Personalização (o HTML do tema também é removido).

---

## 6. Como empacotar o tema

1. Crie uma pasta com os arquivos do tema.
2. Compacte para `.zip` (não use `.rar`, `.7z`, etc.).
3. Teste localmente antes de distribuir.

### Teste rápido no Windows PowerShell

```powershell
# Cria um ZIP de exemplo
Compress-Archive -Path "caminho\da\pasta\do\tema\*" -DestinationPath "meu-tema.zip"
```

### Teste rápido no Linux

```bash
zip -r meu-tema.zip caminho/da/pasta/do/tema/
```

---

## 7. Como instalar e aplicar um tema no Nexora

1. Abra o Nexora e vá em **Configurações > Personalização**.
2. Em **Gerenciador de temas (ZIP)**, clique em **Selecionar arquivo** e escolha o `.zip`.
3. Clique em **Instalar tema** e informe um nome curto (ex.: `hyrule`).
4. O tema aparece na lista. Clique em **Aplicar** (ou selecione o rádio).
5. O app aplica CSS/JS/HTML e **recarrega automaticamente** as páginas das contas.
6. Se o tema tiver `app.html`, a interface do app é substituída automaticamente — não existe campo de edição de HTML na UI.
7. Use **Renomear** para mudar o nome de um tema instalado ou **Excluir** para removê-lo.

Para voltar ao padrão:

- **Limpar CSS/tema personalizado**: remove todo CSS/JS/HTML customizado e restaura o visual original.
- **Restaurar visual padrão**: mesmo efeito, sem a confirmação extra.

---

## 8. Boas práticas e armadilhas

| Boa prática | Por quê |
|---|---|
| Use nomes com prefixo do tema (`hyrule-app.css`) | Evita conflitos se vários temas estiverem instalados |
| Teste em um perfil secundário antes de distribuir | CSS/JS podem quebrar o layout do serviço |
| Não dependa de classes dinâmicas (`x1i10hfl`, classes tipo `abc123`) | Mudam a cada atualização do WhatsApp/Telegram/Discord |
| Mantenha `app.html` simples e responsivo | Substitui toda a UI principal |
| Forneça um `README` no seu repositório de temas | Ajuda outros usuários a instalar e adaptar |
| Para Discord, prefira seletores por atributo (`img[src*="/avatars/"]`) | Classes CSS do Discord são geradas dinamicamente (CSS modules) |

**Armadilhas comuns:**

- Colocar dois arquivos `*-app.css` na mesma pasta → só o primeiro é lido.
- Esquecer que `services.js` roda no contexto da página do serviço, não do app → não pode acessar APIs do Tauri diretamente.
- Substituir `#accounts` ou `#reload` no `app.html` sem recriar a funcionalidade → sidebar e recarregar param de funcionar.
- Esperar que seletores do WhatsApp funcionem no Discord → o Discord usa estrutura de DOM completamente diferente.

---

## 9. Publicando seu repositório de temas

Você pode criar um repositório público (ex.: `github.com/seu-usuario/nexora-temas`) contendo:

```
nexora-temas/
├── hyrule/
│   ├── hyrule.zip
│   └── preview.png
├── escuridao/
│   ├── escuridao.zip
│   └── preview.png
├── catalogo.md        (lista de temas, versões, capturas)
└── README.md
```

No `README` do seu repositório, informe:

1. Versão mínima do Nexora exigida (ex.: **6.0.7+** para temas com `app.html`).
2. Como instalar (Configurações > Personalização > Instalar tema).
3. Capturas de tela de cada tema.
4. Licença dos temas (recomendado manter compatível com GPL-3.0-or-later do Nexora, ou declarar claramente).

---

## 10. Exemplo completo de tema (estrutura para copiar)

```
meu-tema/
├── meu-tema-app.css       (interface do app)
├── meu-tema-services.css  (WhatsApp/Telegram/Discord)
├── meu-tema-services.js   (WhatsApp/Telegram/Discord)
├── meu-tema-app.html      (opcional: UI profunda, 6.0.7+)
└── preview.png            (opcional: para seu repositório de temas)
```

Compacte tudo em `meu-tema.zip` e distribua.

---

## Perguntas frequentes

**O tema funciona em Windows e Linux?**  
Sim. O ZIP é multiplataforma. A única diferença é que no Linux o webview é WebKitGTK (não Chromium), então alguns seletores avançados de CSS/JS podem se comportar diferentemente nas páginas do serviço (WhatsApp, Telegram e Discord).

**Posso usar o mesmo tema para WhatsApp, Telegram e Discord?**  
Sim. Os arquivos `services.css` e `services.js` são injetados em todos os três serviços. Porém, lembre-se de que cada serviço tem sua própria estrutura de DOM — seletores que funcionam no WhatsApp provavelmente não funcionarão no Discord, e vice-versa. Teste separadamente para cada serviço.

**Posso atualizar um tema já instalado?**  
Sim. Reinstale o ZIP com o mesmo nome; ele sobrescreve a pasta do tema. Depois clique em **Aplicar** novamente.

**Posso ter vários temas instalados ao mesmo tempo?**  
Sim. Só um fica **ativo** por vez. Os outros permanecem instalados na lista para trocar rapidamente.

**O `app.html` apaga as contas configuradas?**  
Não. Contas, sessões e perfis continuam intactos. Apenas a aparência da janela principal muda.

---

*Este manual faz parte da documentação do Nexora 6.1.13+. Para dúvidas, abra uma issue no repositório do Nexora ou no seu repositório de temas.*
