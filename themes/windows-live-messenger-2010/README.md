# Windows Live Messenger 2010 — tema para Nexora

Tema inspirado no **Windows Live Messenger 14.0** (lançado em 2010): aquele visual prateado/azul claro, tipografia Segoe UI, bolinhas verdes de status e a janela de conversa característica.

## Como instalar

1. No Nexora, abra **Configurações → Personalização**.
2. Clique em **Importar tema** e selecione `windows-live-messenger-2010.zip`.
3. Depois clique no tema na lista e em **Aplicar**.
4. Reinicie o Nexora quando perguntado.

## O que o tema muda

### Na interface do Nexora (`app.css`)
- Sidebar em gradiente prateado/azul, igual à lista de contatos do Messenger
- Brand com gradiente azul (simulando a barra do Windows Live Messenger)
- Contas com bolinha de status e destaque azul no item ativo
- Botões, modal de configurações e barras de rolagem no estilo Windows 7
- Funciona nos temas claro e escuro do Nexora

### No WhatsApp Web (`services.css` + `services.js`)
- Barra de título fixa "Windows Live Messenger" com indicador Online
- Painel do usuário no topo com foto, nome, status e **mensagem pessoal editável** (clique para mudar)
- Botão **Nudge** que faz a janela balançar ( igual ao efeito clássico do MSN)
- Lista de conversas com bolinhas verdes de status e separadores entre contatos
- Balões de mensagem em azul claro/branco
- Campo de digitação e botões no estilo Windows Live

> **Nota:** o `document.title` do WhatsApp **não é alterado** de propósito — o Nexora lê esse título para contar mensagens não-lidas. Trocar o título quebraria a contagem. O nome "Windows Live Messenger" aparece na barra injetada no topo da página.

## Limitações

- O WhatsApp usa classes dinâmicas (CSS modules). O tema prefere `[data-testid]`, `[aria-label]` e `[role]`, mas ainda pode precisar de ajustes após atualizações do WhatsApp Web.
- A transformação é visual (DOM em tempo real). Não altera o HTML servido pelo WhatsApp nem adiciona funcionalidades de protocolo MSN.
- A foto no painel do usuário é obtida do DOM do WhatsApp quando disponível; senão mostra um placeholder.

## Arquivos

- `app.css` — estilo da interface do Nexora
- `services.css` — estilo injetado no WhatsApp/Telegram/Discord
- `services.js` — injeção profunda (barra de título, painel, nudge)
- `README.md` — este arquivo

---

*Tema não oficial. Sem vínculo com Microsoft, WhatsApp, Meta ou Nexora. Uso pessoal.*
