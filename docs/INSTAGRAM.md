# Instagram no Nexora

A partir da **6.4.0**, o Nexora suporta **Instagram Direct** como quarto serviço, ao lado de
WhatsApp Web, Telegram Web e Discord, usando o mesmo padrão de webview com sessão persistente
isolada por conta.

## Como adicionar

1. Clique em **＋** (`Ctrl+N`) na barra lateral.
2. Em **Serviço**, escolha **Instagram**.
3. Dê um nome e uma cor (padrão `#E1306C`) e clique em **Criar conta**.
4. O Nexora abre `https://www.instagram.com/direct/inbox/`. Se não houver sessão, o próprio
   Instagram redireciona para o login e volta ao Direct depois de autenticar.

## Sessão, UA e navegação

- **Perfil exclusivo do serviço**: a conta Instagram usa um `data_directory` próprio
  (`profiles/nexora-instagram-<id>`) e um `profile_identifier` distinto do WebView2.
  Cookies e `localStorage` sobrevivem ao fechar e reabrir o Nexora. Não é modo incógnito.
- **User-Agent desktop fixo**: aplicado nativamente no WebView2
  (`Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36`).
  Não há rotação de UA nem limpeza de cookies de dispositivo, evitando challenges por
  "dispositivo novo".
- **Navegação interna liberada**: login, 2FA, `/accounts/onetap`, `challenge` e `checkpoint`
  permanecem dentro do webview (inclusive se abrirem em popup interno).
- **Links externos**: abrem no navegador padrão do sistema.
- **Webview oficial, sem bridge**: nenhum script/shim permanente do Nexora é injetado nas
  páginas do Instagram (inclusive login). Não há API privada nem scraping.
- **Foto do perfil (a partir da 6.5.0)**: em **Contas e perfis**, o botão
  **「Usar foto do Instagram」** lê a imagem do próprio perfil já exibida no Direct e a salva
  como avatar da conta (mesmo mecanismo do WhatsApp/Telegram/Discord). O script roda **só sob
  demanda**, depois do login, nunca em `/accounts/login`, `/accounts/onetap`, `challenge` ou
  `checkpoint`; se o Direct não estiver carregado, o app avisa e você pode enviar uma imagem
  do computador.
- **Sem recuperação de mensagens apagadas**: esta função é exclusiva do WhatsApp.

## Checklist de teste manual

1. **Primeiro login com 2FA**: adicione a conta, faça login, complete o código de duas etapas
   e confirme que chega ao Direct (`/direct/inbox/`). Se aparecer `/accounts/onetap` ou
   `challenge`/`checkpoint`, conclua tudo dentro do webview.
2. **Persistência**: feche o Nexora por completo e abra de novo; a conta deve continuar logada
   no Direct, sem pedir login nem 2FA novamente.
3. **Mensagens**: envie uma mensagem e receba uma resposta no Direct dentro do Nexora.
4. **Link externo**: clique num link de site externo numa conversa; ele deve abrir no
   navegador padrão, não dentro do Nexora.
5. **Isolamento**: confirme que as sessões de WhatsApp, Telegram, Discord e Instagram são
   independentes (sair de uma não afeta as outras).
6. **Foto do perfil**: com o Direct aberto, vá em **Contas e perfis** e clique em
   **「Usar foto do Instagram」**; a foto do seu perfil deve aparecer na lateral e na lista de
   contas. Também é possível enviar uma imagem do computador via **「Enviar imagem…」**.
