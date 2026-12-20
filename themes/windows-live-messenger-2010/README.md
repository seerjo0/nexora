# Windows Live Messenger 2010 — tema para Nexora

Tema inspirado no **Windows Live Messenger 14.0** (2010): visual azul/prateado, Segoe UI, bolinhas verdes de status e janela de conversa clássica.

## Como instalar

1. No Nexora: **Configurações → Personalização → Importar tema**.
2. Selecione `windows-live-messenger-2010.zip`.
3. Clique no tema na lista e em **Aplicar**.
4. Reinicie quando perguntado.

## Como usar o perfil (nome e mood)

No topo da conversa do WhatsApp aparece um **chip de perfil** com:

- **Foto** do seu perfil do WhatsApp
- **Nome real** do seu perfil do WhatsApp
- **Status / "Sobre" (mood)** configurado no seu perfil do WhatsApp
- Botão **Sincronizar**

### Para buscar nome e mood do WhatsApp

1. Clique em **Sincronizar** no chip.
2. O tema abre rapidamente o modal **Meu perfil** do WhatsApp, lê o nome e o texto "Sobre"/"About" e fecha o modal.
3. O chip passa a mostrar seus dados reais.

Você também pode abrir **Meu perfil** manualmente — o tema detecta e atualiza o chip automaticamente.

Os dados ficam salvos no `localStorage` do webview da conta, então persistem entre recarregamentos.

## O que muda

### Interface do Nexora (`app.css`)
- Sidebar em gradiente prateado/azul estilo lista de contatos
- Brand azul com gradiente, botões Windows Live, scrollbar Windows 7
- Funciona nos temas claro e escuro

### WhatsApp Web (`services.css` + `services.js`)
- Lista de conversas com bolinhas verdes e separadores
- Balões de mensagem azul claro/branco e campo de digitação estilo Windows Live
- **Chip de perfil dentro do header** — sem adicionar barras fixas, sem empurrar o layout
- Botão **Nudge** que balança o header (efeito clássico do MSN)
- Nome e mood lidos do próprio perfil do WhatsApp

## Correções em relação à versão anterior

- Removidas as barras `position: fixed` e o `padding-top: 88px` que **quebravam o layout** do WhatsApp
- O perfil agora usa o **nome real** e o **mood/About reais** do WhatsApp (antes era "Eu" e um campo editável manual)
- `MutationObserver` com **debounce** e guardas — não entra em loop nem trava o webview

## Limitações

- O nome e o About dependem do modal **Meu perfil** do WhatsApp. Se o WhatsApp mudar os seletores, clique em Sincronizar novamente após atualizar o tema.
- A transformação é visual (DOM em tempo real). Não muda o HTML servido pelo WhatsApp nem adiciona recursos de protocolo MSN.
- O `document.title` do WhatsApp **não é alterado** para não quebrar a contagem de não-lidas do Nexora.

## Arquivos

- `app.css` — estilo da interface do Nexora
- `services.css` — estilo injetado no WhatsApp/Telegram/Discord
- `services.js` — chip de perfil, captura de nome/mood e nudge
- `preview.html` — página de teste com modal de perfil simulado
- `README.md` — este arquivo

---

*Tema não oficial. Sem vínculo com Microsoft, WhatsApp, Meta ou Nexora.*
