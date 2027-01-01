# Changelog

Todas as mudanças relevantes do **Nexora** são documentadas aqui.
O formato segue [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e o projeto usa
[Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [Não lançado]

### [7.0.8] — 01/01/2027

#### Corrigido

- **Workflow de release Linux:** o passo "Atualiza latest.json com plataformas Linux" falhava porque `GH_TOKEN` não estava exportado para as chamadas da API do GitHub que descobrem os URLs dos assets .deb/.rpm/.AppImage. Adicionado `GH_TOKEN` ao `env` desse passo.

### [7.0.7] — 01/01/2027

#### Adicionado

- **Linux — auto-update (OTA) de .deb/.rpm:** o `latest.json` publicado nas
  releases agora inclui entradas `linux-x86_64-deb`, `linux-x86_64-rpm`,
  `linux-x86_64-arch` e `linux-x86_64-appimage`. No Linux, o comando
  `install_update` lê o `latest.json`, detecta o gerenciador de pacotes
  (dpkg/rpm/pacman), baixa o pacote correspondente com `curl`, instala com
  `pkexec` e reinicia o app automaticamente. Não é mais necessário abrir o
  navegador e baixar manualmente.

#### Corrigido

- **Linux — dependência `gst-plugins-good` declarada nos pacotes:** já estava em
  `packaging/arch/PKGBUILD` e no `bundle.linux.deb.depends`/`bundle.linux.rpm.depends`;
  agora também no workflow de CI para build dos pacotes.

### [7.0.6] — 01/01/2027

#### Corrigido

- **WhatsApp — foto do perfil não era capturada ("Não encontrei a foto do perfil"):** o
  payload base64 da imagem capturada via `document.title` estava sendo truncado pelo
  WebKitGTK/Linux, deixando a imagem binária incompleta (falta o EOI do JPEG ou IEND
  do PNG) e a validação rejeitava o data URL. A captura agora gera uma imagem menor
  (80 px, qualidade reduzida) e limita o payload a ~2400 caracteres, garantindo que
  caiba no título da página. Adicionado log detalhado de diagnóstico quando a validação
  falhar.

### [7.0.5] — 01/01/2027

#### Corrigido

- **Linux — sessão do perfil congela no splash/carregamento e só volta ao reiniciar:**
  `coredumpctl` e a stack symbolicada identificaram `SIGABRT` recorrente em
  `WebKitWebProcess` dentro de `WebCore::MediaPlayerPrivateGStreamer::createAudioSink()`,
  disparado por `HTMLMediaElement::loadResource()` quando um `<audio>`/`<video>` do
  WhatsApp/Telegram inicia mídia sem o plugin GStreamer `autoaudiosink`
  (`gst-plugins-good`) instalado. O `WebKitWebProcess` da conta abortava e deixava a
  webview presa no último quadro. Agora o Nexora detecta `autoaudiosink` no startup,
  registra aviso acionável em `nexora.log` e, quando o plugin falta, injeta um guard
  que bloqueia o carregamento de mídia em vez de derrubar o processo; com o plugin
  presente, áudio e vídeo seguem normais.
- **Dependências de empacotamento Linux:** `gst-plugins-good` declarado em
  `packaging/arch/PKGBUILD`, no PKGBUILD gerado pelo CI para `.pkg.tar.zst` e em
  `bundle.linux.deb.depends`/`bundle.linux.rpm.depends` (`gstreamer1.0-plugins-good`)
  para `.deb`/`.rpm`. O AppImage passa a exigir `gst-plugins-good` no sistema (documentado
  no README e em `docs/ARCH.md`).

### [7.0.4] — 31/12/2026

#### Corrigido

- **Barra lateral e casca vazias na v7.0.3:** a criação de `src-tauri/permissions/clipboard.toml`
  ativou o manifesto `__app-acl__` do Tauri 2, que passa a exigir permissão explícita para
  **todos** os comandos registrados via `generate_handler!` — inclusive chamadas locais da casca.
  Como a capability padrão só listava permissões de plugins, `list_accounts`, `get_settings` e
  demais comandos eram rejeitados pelo ACL e a interface não carregava. Adicionada a permissão
  `allow-app-commands` em `src-tauri/permissions/app.toml`, concedida apenas à capability local
  `default` (sem `remote`), mantendo o acesso remoto restrito aos dois comandos do clipboard.

### [7.0.3] — 31/12/2026

#### Corrigido

- **Linux — colar imagem de fora na conversa (`Ctrl+V`), correção definitiva:** na v7.0.2 o comando
  `read_clipboard_image` era bloqueado pelo ACL do Tauri 2 porque a chamada vinha de uma origem
  remota (`https://web.whatsapp.com`, `https://web.telegram.org`, `https://discord.com`) sem
  capability `remote` explícita. Adicionada a permissão de aplicativo
  `src-tauri/permissions/clipboard.toml` (`allow-clipboard-paste`) e a capability
  `linux-clipboard-paste` (somente Linux, restrita à casca e às origens oficiais de WhatsApp,
  Telegram e Discord). O fallback agora também lê arquivos de imagem copiados no gerenciador
  (`text/uri-list`) e `<img src="data:image/...">` em HTML, registra diagnósticos em `nexora.log`
  e tenta `insertImage` se o serviço não consumir o `paste` sintético.

#### Adicionado

- **Arch Linux e derivados:** a CI passa a publicar pacote nativo `nexora-<versão>-1-x86_64.pkg.tar.zst`
  (gerado com `makepkg` em `archlinux:base-devel`), além de `packaging/arch/PKGBUILD` e
  `docs/ARCH.md` com instruções de instalação (`pacman -U`) e empacotamento/AUR.

### [7.0.2] — 29/12/2026

#### Corrigido

- **Linux — colar imagem de fora para dentro da conversa (`Ctrl+V`):** o WebKitGTK anterior à
  versão 2.54.1 omite imagens do `clipboardData` no evento `paste` (screenshots chegam sem
  tipos e “Copiar imagem” de navegador chega só com `text/html`). O Nexora agora lê a imagem
  diretamente do clipboard GTK e entrega ao campo de mensagem do WhatsApp, Telegram e Discord
  como um `paste` com `File`, sem afetar a colagem de texto e sem injetar shim no Instagram.
  O mesmo fallback permite colar uma imagem na janela principal para foto de perfil no Linux.
- `Cargo.lock`: sincronizada a versão `7.0.1` do pacote (antes permanecia em `7.0.0`).

### v7.0.0 — “Personalidade, beleza e produtividade, sem perder performance”

#### Identidade “Aurora” (assinatura)
- Nova assinatura de marca verde-azulado profundo (`#0f766e`) com gradiente sutil apenas em detalhes: logo, conta ativa, badges e destaques da interface.
- Fonte display leve (stack local do sistema) reservada a títulos e logo; o restante continua na fonte do sistema.
- Splash screen de ~800 ms com logo em fade + escala, sem atrasar a abertura das contas (carregam em paralelo).

#### Microinterações
- Fade/slide de ~150 ms ao trocar de conta/perfil.
- Hover com intenção: elevação de 1 px e rótulos suaves.
- Pulso discreto no badge de não lidas ao chegar uma nova mensagem.
- Estado vazio bonito com SVG inline leve e frase do dia.

#### Temas com história
Quatro novos temas, aplicados instantaneamente via variáveis CSS e compatíveis com temas ZIP e personalização atuais:
- **Aurora** (assinatura verde-azulado),
- **Hyrule** (verde/dourado),
- **Meia-noite** (preto OLED),
- **Papel** (tons quentes).

#### Busca global `Ctrl+K`
- Paleta que busca contas por nome e serviço em todos os perfis e salta direto para a conta escolhida, usando apenas dados da casca (contas, nomes, não lidas) — sem scraping de conteúdo de mensagens.

#### `Ctrl+Tab` / `Ctrl+Shift+Tab`
- Próximo/anterior perfil na ordem salva da barra lateral, com wrap-around.
- Funciona com foco dentro da webview (atalhos registrados no sistema operacional).
- Indicador visual breve (`outline` + flash) no perfil selecionado.

#### Modo foco
- Não perturbe por horário configurável, com exceções por conta/contato.
- Integração com silenciar geral (`Ctrl+M`) e bandeja do sistema.
- Indicador visual de foco na barra lateral/bandeja.

#### Respostas rápidas
- Templates gerenciáveis nas Configurações, inseridos na conversa ativa via paleta/atalho.
- Sem automação de envio: o usuário revisa e envia manualmente.

#### Extras
- Sons de notificação distintos por serviço (arquivos leves via oscilador, desativáveis).
- Indicador “digitando...” na sidebar só quando há sinal confiável na casca.
- Backup automático agendado de configurações, fotos de perfis e temas (nunca sessões/cookies), reaproveitando o backup atual.
- Exportar conversa em PDF: documentada como limitação (não viável de forma limpa sem violar termos), em vez de gambiarra.
- Build portátil oficial em ZIP no pipeline de release (junto aos instaladores NSIS/MSI).

#### Entrega
- Versão `7.0.0` em `Cargo.toml`, `tauri.conf.json`, `package.json`, `README.md`, `README.en.md`.
- Tutoriais, atalhos e temas atualizados na documentação.

## [6.6.3] — 2026-12-24

Notas de lançamento: [docs/releases/v6.6.3.md](docs/releases/v6.6.3.md).

### Corrigido

- **Barra lateral recolhida**: a bolha de não lidas (incluindo `99+`) foi reduzida e ancorada no
  canto superior do avatar, eliminando a barra de rolagem horizontal na parte inferior da lista
  de contas. `.accounts` agora bloqueia `overflow-x`, usa scrollbar vertical fina e os elementos
  da barra respeitam a largura disponível.

## [6.6.2] — 2026-12-24

Notas de lançamento: [docs/releases/v6.6.2.md](docs/releases/v6.6.2.md).

### Alterado

- **Cabeçalho da barra lateral**: logo do Nexora, nome/versão e botão de recolher ficam
  alinhados horizontalmente, sem empilhar nem quando a barra está recolhida (`Ctrl+B`).
  O cabeçalho ganhou divisória inferior, logo com sombra suave e botão de recolher estilizado
  com realce na cor de destaque ao passar o mouse.

### Corrigido

- **Pacotes Linux no GitHub**: o workflow `Release` agora chama `release-linux.yml` diretamente
  (`workflow_call`), em vez de depender de `release: published` (que o GitHub não dispara quando
  a release é publicada com `GITHUB_TOKEN`). `.deb`, `.rpm`, `.sig` e `SHA256SUMS-linux.txt`
  voltam a ser anexados automaticamente em toda release; releases v6.3.0–v6.6.1 foram preenchidas.

## [6.6.1] — 2026-12-24

Notas de lançamento: [docs/releases/v6.6.1.md](docs/releases/v6.6.1.md).

### Alterado

- **Botão de hibernação na barra lateral**: agora é apenas o ícone ⏻, posicionado **ao lado do avatar
  do perfil** (na mesma linha, sem empilhar), com o tooltip completo de *Desabilitar* / *Habilitar*.
  Na barra recolhida (`Ctrl+B`), o ícone fica no canto do avatar.

## [6.6.0] — 2026-12-24

Notas de lançamento: [docs/releases/v6.6.0.md](docs/releases/v6.6.0.md).

### Adicionado

- **Hibernação de perfil na barra lateral**: cada conta agora tem um botão **Desabilitar** / **Habilitar**
  (também disponível em **Configurações > Contas e perfis**, junto ao selo *Ativado* / *Hibernado*).
  - **Desabilitar** fecha o webview do perfil, liberando a RAM e a CPU usadas pelo serviço (ex.: Discord
    parado), **sem apagar cookies, localStorage nem a sessão**: o `data_directory` e o
    `profile_identifier` do WebView2 permanecem intactos.
  - **Habilitar** recria o webview com o mesmo perfil e retoma a sessão, sem precisar fazer login
    novamente. Clicar no perfil hibernado ou usar `Ctrl+1..9` / `Ctrl+PgUp/PgDn` também reabilita.
  - Se o perfil ativo for desabilitado, o Nexora seleciona automaticamente outro perfil ativo (ou
    exibe um estado vazio quando todos estão hibernados); o contador de não lidas e o ícone da bandeja
    são atualizados. Perfis hibernados não abrem links de conversa nem disparam notificações.
  - Na barra lateral recolhida (`Ctrl+B`), o botão aparece como ícone ⏻ com o rótulo completo no tooltip.

## [6.5.1] — 2026-12-23

Notas de lançamento: [docs/releases/v6.5.1.md](docs/releases/v6.5.1.md).

### Corrigido

- **Captura de foto do Instagram**: agora puxa a foto do **próprio perfil**, não a de um contato do Direct.
  - No Instagram Direct, o app navega primeiro para `https://www.instagram.com/accounts/edit/` (onde a foto do usuário logado está claramente identificada) e só então injeta o script de captura.
  - O script de captura foi reescrito: removeu seletores genéricos (`[class*="avatar"]`, `cdninstagram.com`, `fbcdn.net`) que no Direct correspondiam às fotos dos contatos da conversa. Agora prioriza o header/nav global do Instagram e penaliza imagens dentro da área da conversa (`main`, `section`, `article`).
  - Continua valendo a regra de segurança: nenhum script/bridge permanente é injetado no Instagram; o código roda apenas sob demanda, depois do login, e é bloqueado em `/accounts/login`, `/accounts/onetap`, `challenge` e `checkpoint`. Sem API privada nem scraping.

## [6.5.0] — 2026-12-23

Notas de lançamento: [docs/releases/v6.5.0.md](docs/releases/v6.5.0.md).

### Adicionado

- **「Usar foto do Instagram」** em **Contas e perfis**: captura sob demanda a foto do próprio
  perfil exibida no Direct, persistindo-a como avatar da conta (mesmo padrão de
  WhatsApp/Telegram/Discord).
- O script de captura só é avaliado após o login, nunca em `/accounts/login`,
  `/accounts/onetap`, `challenge` ou `checkpoint`; nenhum bridge permanente, API privada ou
  scraping. Se não encontrar a imagem, o app avisa e permite enviar uma do computador.

## [6.4.0] — 2026-12-23

Notas de lançamento: [docs/releases/v6.4.0.md](docs/releases/v6.4.0.md). Manual e checklist:
[docs/INSTAGRAM.md](docs/INSTAGRAM.md).

### Adicionado

- **Instagram Direct como novo serviço**: mesma arquitetura de webview com sessão persistente
  isolada por conta, iniciando em `https://www.instagram.com/direct/inbox/`. Ícone/cor
  (`#E1306C`) na lista de serviços e no seletor de nova conta.
- **Perfil exclusivo do Instagram** (`data_directory` + `profile_identifier` próprios), com
  User-Agent desktop fixo e estável aplicado nativamente no WebView2, sem rotação de UA nem
  limpeza de cookies de dispositivo.
- **Navegação interna liberada** (`login`, `2FA`, `/accounts/onetap`, `challenge`,
  `checkpoint`); links externos abrem no navegador padrão. Nenhum bridge/script injetado nas
  páginas do Instagram, sem API privada nem scraping.

### Corrigido

- **Recuperação de mensagens apagadas (WhatsApp)**: o painel da mensagem recuperada agora é
  renderizado no balão ao receber a resposta (antes ficava travado em「Buscando…」), e o
  botão alterna corretamente entre「Recuperar mensagem」e「Ocultar mensagem」.
- O lookup aceita uma captura com ID/chave exata mesmo que ainda esteja como `archived`,
  sem fallback por conversa — nunca devolve o texto de outra mensagem.
- A setinha de recuperação não aparece mais na lista de conversas, apenas na conversa aberta.

## [6.3.4] — 2026-12-22

Notas de lançamento: [docs/releases/v6.3.4.md](docs/releases/v6.3.4.md).

### Corrigido

- **Botão só na conversa aberta**: a setinha「Recuperar mensagem」aparece apenas dentro da conversa do WhatsApp Web, nunca na lista de conversas. Antes ela era mostrada em qualquer linha com "mensagem apagada", incluindo o preview da lista.
- **Texto correto ao recuperar**: o clique envia o `originalMessageId` (ID real do WhatsApp) e o backend busca primeiro por ele, evitando devolver "tail-in" ou outra mensagem antiga da conversa.
- **"Ocultar mensagem" funciona**: o painel é buscado no balão da mensagem, alternando corretamente entre "Recuperar mensagem" e "Ocultar mensagem".

## [6.3.3] — 2026-12-22

Notas de lançamento: [docs/releases/v6.3.3.md](docs/releases/v6.3.3.md).

### Corrigido

- **Recuperação de mensagens apagadas**: o botão「Recuperar mensagem」apenas aparece quando há uma cópia local preservada (não exibe botão falso). A consulta usa a chave exata da captura (`dom_key`), sem fallback de mesma conversa, então devolve o texto correto da mensagem certa (não puxa "tail-in" ou outra mensagem antiga).
- **"Ocultar mensagem"**: o botão agora alterna corretamente entre "Recuperar mensagem" e "Ocultar mensagem", e o painel esconde/mostra ao clicar. O painel é procurado tanto na linha quanto no balão da mensagem apagada.


Notas de lançamento: [docs/releases/v6.3.2.md](docs/releases/v6.3.2.md).

### Corrigido

- **Recuperação de mensagens apagadas**: o botão「Recuperar mensagem」só aparece quando há uma cópia local preservada (não exibe botão falso sem conteúdo). A consulta ao histórico usa a chave exata da captura (`id:` ou `key:`), então devolve o texto correto da mesma mensagem (não puxa outra mensagem antiga da conversa).
- **Botão único**: apenas um botão「Recuperar mensagem」por mensagem apagada, adicionado abaixo do balão e centralizado; não duplica quando o WhatsApp recria o nó da mensagem.


Notas de lançamento: [docs/releases/v6.3.1.md](docs/releases/v6.3.1.md).

### Corrigido

- **Recuperação de mensagens curtas**: mensagens de 1-2 caracteres (ex.: "o") agora são capturadas e podem ser recuperadas (antes o shim ignorava textos com menos de 3 caracteres).
- **Texto correto ao recuperar**: o shim procura a chave de captura original no ancestral do DOM antes de gerar uma chave nova, evitando que o lookup devolva uma mensagem antiga da mesma conversa (ex.: "tail-in" em vez de "o").
- **Botão não duplicado**: o botão「Recuperar mensagem」não é recriado quando o WhatsApp recria o nó da mensagem apagada.
- **Botão centralizado**: a setinha fica centralizada horizontalmente abaixo do balão de mensagem apagada.


Notas de lançamento: [docs/releases/v6.3.0.md](docs/releases/v6.3.0.md).

### Adicionado

- **Recuperação com setinha「Recuperar mensagem」** no WhatsApp Web: ao lado de cada aviso de mensagem apagada aparece uma setinha; ao clicar, o texto preservado localmente abre no mesmo balão, embaixo, separado por uma divisória「Mensagem Apagada」(com remetente/horário quando disponíveis) e pode ser ocultado. Consulta sob demanda ao histórico local (`handle_recovery_lookup`) via canal `document.title`, sem dependências novas.

## [6.2.0] — 2026-12-22

Notas de lançamento: [docs/releases/v6.2.0.md](docs/releases/v6.2.0.md).

### Adicionado

- **Personalidade leve** em **Configurações > Personalização**: presets de cores (Aurora, Oceano, Terminal Retrô, Nexora Neon e clássicos), sliders de arredondamento/espacamento/intensidade da cor, fonte da interface e tinta discreta por perfil — apenas variáveis CSS, aplicadas na hora, sem imagens, fontes baixadas ou dependências novas.
- **Identidade por perfil**: a cor da conta tinta o cabeçalho do serviço (2 px) e é atualizada sem recarregar o webview; interruptor `per_profile_tint`.
- **Ordem dos perfis** em **Configurações > Contas e perfis** (`↑`/`↓`), persistida via `reorder_accounts` e usada também por `Ctrl+1` … `Ctrl+9`.
- **Mods 2.0**: CSS-first + um único `MutationObserver` compartilhado para regras de texto (em vez de um por mod), novos mods visuais e reaplicação de CSS ao vivo via `refresh_account_styles`.

### Corrigido

- **Guarda de foco dos atalhos globais**: trocado `get_webview_window("main")` por `get_window("main")`; o atalho continuava funcionando dentro da conversa mesmo depois de abrir webviews filhos.
- **Cor de destaque sob preset**: escolher cor manual agora desativa o preset que sobrescrevia `--accent`.
- **`clear_custom_css` e `apply_theme_zip`**: passaram a atualizar `AppState.settings`, emitir `settings-changed`, reaplicar estilos e limpar preset/mods para não competirem com temas ZIP.

## [6.1.2] … [6.1.17] (lançamentos incrementais)

### Adicionado

- **Recuperação de mensagens apagadas** (módulo novo): preserva cópias locais de mensagens de texto enquanto estão visíveis na página do serviço, detecta exclusões e permite restaurar/visualizar o conteúdo. Configurações em **Configurações > Recuperação**: ativar/desativar, captura de texto, anotação inline, retenção (dias) e limite de armazenamento (MB). Histórico com busca, exportação (JSON) e limpeza. Armazenado somente localmente, nunca enviado a servidores. Só texto nesta versão.
- **Persistência de `active_mods` e `theme_preset`**: o Rust agora grava e lê esses campos em `set_setting`/`apply_setting`, então a seleção de mods e o tema pré-definido sobrevivem a reinícios.
- **Botão "Aplicar mods"**: agora reaplica a seleção atual de mods ao clicar.
- **Planejamento de implementação do Discord**: documento `docs/DISCORD_IMPLEMENTACAO.md` com arquitetura, fases, arquivos afetados, riscos e checklist de validação para adicionar o Discord como terceiro serviço.

### Corrigido

- **Atalhos `Ctrl+1` … `Ctrl+9`**: passaram a ser registrados como atalhos globais no Rust. Antes, o handler do frontend só funcionava quando o foco estava na interface do Nexora; dentro do webview da conversa (WhatsApp/Telegram/Discord) o teclado ia para a página e nada acontecia. O atalho agora funciona com a janela do Nexora em primeiro plano, e a barra lateral mostra `Ctrl+N` no tooltip das nove primeiras contas.
- **Mod "Recuperação: mensagens apagadas"**: substitui o coletor genérico de texto (que nunca chamava `save()` nem detectava exclusões) por um shim de inicialização por conta + backend local com deduplicação, retenção e limpeza automática.
- **Configurações de recuperação**: campos `deleted_recovery_*` agora são aceitos por `set_setting`/`apply_setting` e aplicados aos webviews abertos sem recarregar.

## [6.1.1] — 2026-12-18

Notas de lançamento: [docs/releases/v6.1.1.md](docs/releases/v6.1.1.md).

### Corrigido

- **Instalação de temas ZIP**: o frontend agora envia `zipBase64` (camelCase) ao comando `install_theme`. Antes, o Tauri rejeitava a chamada com `missing required key zipBase64`, impedindo a instalação de temas.

## [6.1.0] — 2026-12-18

Notas de lançamento: [docs/releases/v6.1.0.md](docs/releases/v6.1.0.md).

### Adicionado

- **Backup e restauração** em **Configurações > Backup**: exporta/importa um `.zip` com configurações, nomes/cores/fotos dos perfis e todos os temas instalados. Contas logadas, cookies, sessões e conversas nunca entram no backup.
- **Renomear temas** na lista de temas instalados, além de aplicar e excluir.
- **Aba Backup** no menu de configurações e manual em [docs/BACKUP.md](docs/BACKUP.md).

### Alterado

- **Personalização reorganizada**: ajustes rápidos (cor de destaque, densidade compacta, barra lateral recolhida e tamanho da fonte) separados do gerenciador de temas ZIP.
- Personalização profunda passa a ser gerenciada **exclusivamente pelo `app.html` do tema importado**. Removidos o editor de HTML e o campo de família da fonte da interface.
- A aplicação de um tema sem `app.html` e a limpeza de personalização agora restauram o HTML padrão do app.

### Corrigido

- Acentuação de textos da interface e mensagens do backend (mojibake).

## [6.0.7] — 2026-03-13

Notas de lançamento: [docs/releases/v6.0.7.md](docs/releases/v6.0.7.md).

### Adicionado

- **Exclusão completa de conta**: o botão "Excluir perfil" agora remove a conta da lateral e de Contas e perfis (dados + perfil), não apenas limpa a sessão.
- **HTML do tema (personalização profunda)**: editor de HTML incorporado ao Gerenciador de temas; temas ZIP podem trazer `app.html` para substituir a UI do app.
- **Transições suaves**: painéis, grupos, botões e itens de tema com animação.
- **Menus das configurações centralizados**: abas da navegação centralizadas na barra lateral.

### Corrigido

- Lista de temas e aplicação de tema ZIP recarregam o HTML do tema ao aplicar/remover.
- Limpar CSS/restaurar visual também remove o HTML do tema.


Notas de lançamento: [docs/releases/v6.0.6.md](docs/releases/v6.0.6.md).

### Adicionado

- **Botão "Limpar CSS/tema personalizado"** e **"Restaurar visual padrão"** em **Configurações > Personalização** para voltar ao visual original do app.
- **Editor avançado de HTML** da interface do app (Personalização), com aplicar/remover e persistência nas configurações.
- **Manual de temas** no README/tutorial (formato do ZIP, instalação, aplicação, reset).

### Corrigido

- **Instalação de tema ZIP**: erros no fluxo de leitura/instalação agora são exibidos corretamente (tratamento de `FileReader`/erros async) e o botão não fica travado em "Instalando?".
- **Compatibilidade de temas ZIP**: o instalador/aplicador aceita `app.css`/`services.css`/`services.js` e também nomes alternativos como `*-app.css`, `*-services.css`, `*-services.js` (inclusive dentro de uma subpasta do ZIP).
- **Lista de temas**: estado vazio/erro, atualização do tema ativo após aplicar/limpar e recarregamento automático das páginas dos perfis ao aplicar/limpar.
- **Exclusão de perfil**: fechamento do webview, espera para liberar arquivos, retries de remoção, limpeza extra de caminhos WebKitGTK no Linux e mensagem de erro real na UI quando a remoção não conclui.
- **Aparência das configurações**: layout visual refinado (navegação, painéis, cards/grupos, estados de tema).

### Observações

- A exclusão de perfil depende de o sistema liberar os arquivos do webview; se algum arquivo permanecer travado, a UI agora mostra o erro retornado pelo backend.

## [5.2.1] — 2026-12-07

Notas de lançamento: [docs/releases/v5.2.1.md](docs/releases/v5.2.1.md).

### Adicionado

- **Aviso de atualização ao iniciar**: quando a verificação automática encontra uma versão
  nova, o Nexora abre um modal com as notas e as ações **Baixar agora** e **Depois**. O
  “Depois” vale apenas para a execução atual; o ponto no ícone de configurações continua
  visível até a atualização ser instalada.
- **Seletor nativo de pasta de downloads**: o botão **Selecionar caminho** em
  **Configurações → Downloads** abre o seletor de pastas do sistema (Windows e Linux), grava o
  caminho escolhido e passa a usá-lo nos próximos downloads.
- **Limite de contas ampliado para 16**, com uma paleta de 16 cores distintas e atalhos
  `Ctrl+1` … `Ctrl+9` (as contas 10–16 ficam no clique ou em `Ctrl+PgUp`/`Ctrl+PgDn`).

### Alterado

- **Ícone do aplicativo**: cantos mais arredondados, sem o brilho externo que fazia o ícone
  parecer quadrado, e monograma **N** ampliado no centro. Todos os formatos do bundle
  (ICO, ICNS, PNG, Store/Square, iOS e Android) foram regenerados a partir da nova fonte.

## [5.2.0] — 2026-12-05

Notas de lançamento: [docs/releases/v5.2.0.md](docs/releases/v5.2.0.md).

### Adicionado

- **Clique na notificação abre a conversa**: ao clicar no toast do Windows, o Nexora
  traz a janela para frente, alterna para a conta que recebeu a mensagem e abre a conversa
  correspondente. Se a página não expuser o manipulador de clique, a conversa é aberta pelo
  JID ou localizada pela busca do contato.
- **Pacotes Linux (.deb e .rpm)**: build multiplataforma em Rust + Tauri 2 com WebKitGTK 4.1,
  isolamento de perfil por conta, notificações nativas via D-Bus com clique abrindo a conversa,
  bandeja AppIndicator, autostart e abertura de pastas com `xdg-open`. O Windows continua com
  WebView2 e OTA integrado; no Linux a atualização é feita reinstalando o pacote.

### Corrigido

- O shim de notificações mantém as instâncias e reproduz `onclick`/`addEventListener('click')`
  registrados pela página.

## [5.1.0] — 2026-12-04

Notas de lançamento: [docs/releases/v5.1.0.md](docs/releases/v5.1.0.md).

### Adicionado

- **Atualizações OTA via GitHub Releases** com `tauri-plugin-updater`: o app verifica uma vez
  ao iniciar e avisa quando há versão nova; a nova aba **Configurações → Versão** permite
  verificar manualmente, ver as notas, baixar/instalar com barra de progresso e reiniciar.
- **Assinatura digital das atualizações**: os artefatos são assinados com a chave do projeto e
  o `latest.json` é publicado automaticamente pelo workflow de release.
- **Nova identidade visual**: ícone, ícone do app e banner do README redesenhados misturando
  o verde do WhatsApp (#25D366) e o azul do Telegram (#229ED9), com o slogan
  *“All your conversations. One place.”*.

### Alterado

- README PT/EN, tutorial, FAQ, arquitetura, build, instalação, segurança e guia de release
  documentam o fluxo de atualização e a nova identidade.
- Workflow de release injeta as chaves de assinatura (`TAURI_SIGNING_PRIVATE_KEY` e
  `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`) e publica `latest.json` + assinaturas.

## [5.0.0] — 2026-12-04

Notas de lançamento: [docs/releases/v5.0.0.md](docs/releases/v5.0.0.md).

### Adicionado

- **Nexora**: nova identidade do produto (antes WappHub), com o slogan
  *“All your conversations. One place.”* e novo identificador `com.nexora.app`.
- **Suporte a Telegram**: contas de **Telegram Web** convivem com contas de **WhatsApp Web**
  na mesma janela, com seletor de serviço ao criar a conta e indicador de serviço na barra
  lateral e em **Contas e perfis**.
- **Registro de serviços no Rust (`Service`)**: URL, hosts permitidos, prefixo de janela,
  cor padrão e capacidades (ex.: captura de avatar) deixam de ser específicos do WhatsApp.
  Contas antigas sem o campo `service` são lidas como WhatsApp.
- **Webviews de conta com prefixo por serviço** (`wa-<id>` / `tg-<id>`), incluindo
  `capabilities` e layout.
- **Links inteligentes por serviço**:
  - `whatsapp://…`, `wa.me/…` e `api.whatsapp.com/send` abrem na conta de WhatsApp;
  - `tg://…`, `https://t.me/…` e `https://telegram.me/…` abrem na conta de Telegram;
  - deep links do Telegram são convertidos para `https://web.telegram.org/a/#?tgaddr=…`;
  - sem conta do serviço, o link vai para o navegador padrão.
- **Protocolos** `nexora://`, `whatsapp://` e `tg://` registrados no usuário do Windows.
- Novas opções em **Configurações → Avançado → Links e protocolos**:
  `links_whatsapp` e `links_telegram`.
- **Navegação pendente**: deep links recebidos antes do webview terminar de carregar são
  aplicados quando a página fica pronta.
- Shim de notificações/links parametrizado por serviço (lista de domínios internos).
- Novos rótulos e textos de interface para multichat; comandos `add_account` (com `service`)
  e `capture_account_avatar`.

### Alterado

- **Renomeação completa** de WappHub para **Nexora** em código, UI, documentação, workflows,
  templates, instaladores e metadados (identificador `com.nexora.app`, executável `nexora.exe`).
- README PT/EN, tutorial, arquitetura, instalação, build, FAQ, changelog e atribuição
  reescritos para o modelo multichat.
- Captura automática de foto continua disponível **apenas no WhatsApp**; contas de Telegram
  usam upload de imagem.
- Textos de interface e logs deixam de assumir WhatsApp como único serviço.

### Observações

- **Sem migração automática** dos dados do WappHub 4.x (`com.wapphub.app`). A instalação do
  Nexora 5.0.0 começa vazia; faça login novamente ou copie manualmente as pastas de dados.
- Limite de **8 contas** somando todos os serviços.

## [4.0.0] — 2026-12-03

Notas de lançamento: [docs/releases/v4.0.0.md](docs/releases/v4.0.0.md).

### Adicionado

- **Clique esquerdo em links de conversa** abre o link no navegador padrão. Um shim injetado
  antes do WhatsApp Web captura o evento na fase de captura (com fallback por
  `mousedown`/`mouseup`), cancela o comportamento da página e entrega a URL ao Rust.
- **Navegador em primeiro plano**: após abrir o link, o Nexora resolve o navegador padrão
  (`UserChoiceLatest` → `ProgId` → comando), restaura a janela se estiver minimizada e chama
  `AllowSetForegroundWindow` + `SetForegroundWindow`.
- **Foto personalizada por conta** em **Configurações → Contas e perfis**:
  - upload de imagem com recorte quadrado automático (256×256 JPEG);
  - importação da **foto do perfil do WhatsApp** conectado;
  - remoção da foto (volta para cor + iniciais);
  - prévia e atualização imediata da barra lateral.
- **`Account.avatar`** persistido em `accounts.json` (`#[serde(default)]`, compatível com
  arquivos antigos).
- Novos comandos `set_account_avatar` e `capture_whatsapp_avatar`.
- Logs de diagnóstico para links (`on_new_window`, `on_navigation`, `clique em link (shim)`,
  `open_external`, `foco no navegador`) e avatar.
- Documentação para publicação no GitHub: README PT/EN, tutorial, instalação, build,
  arquitetura, FAQ, changelog, política de segurança, contribuição, atribuição, templates de
  issue/PR e workflows de CI/release.

### Corrigido

- **Links não abriam no clique esquerdo** (apenas pelo menu de contexto → “Abrir link em nova
  janela”). O clique era consumido pelo JavaScript do WhatsApp Web e não chegava ao Tauri.
- **Abertura duplicada de links** quando o mesmo clique chegava pelo shim e por
  `on_new_window`/`on_navigation`: dedupe por URL em 1,5 s.
- **JPEG truncado na captura de avatar**: o título do WebView2 é limitado a 4096 caracteres.
  A captura agora usa WebP adaptativo (≤ 2.900 caracteres) e o Rust valida a imagem completa
  (JPEG EOI, WebP RIFF ou PNG IEND) antes de salvar.
- **Navegador abrindo atrás/minimizado**: foco reafirmado enquanto o Nexora está em primeiro
  plano, ignorando janelas de Picture-in-Picture e janelas pequenas.
- **“Mostrar ícone na bandeja”** agora realmente oculta/exibe o ícone; iniciar minimizado é
  ignorado quando a bandeja está desligada (evita app aberto sem janela nem ícone).
- **“Habilitar DevTools (Ctrl+Shift+I)”** agora abre/fecha o inspetor da conta ativa de
  verdade (o recurso `devtools` do Tauri passou a ser compilado no release).
- **Downloads** agora respeitam as preferências: pasta configurada, diálogo **Salvar como…**
  a cada arquivo e abertura da pasta no Explorador ao concluir (antes as opções só eram salvas).
- Rótulos de pastas de dados na interface e na documentação (`%APPDATA%\com.nexora.app`).

## [3.0.0] — 2026-12-02

### Adicionado

- **Arrastar-e-soltar arquivos** direto no WhatsApp, usando o HTML5 nativo do WebView2
  (`disable_drag_drop_handler` desativa o handler OLE do Tauri, que bloqueava o drop).
- **Barra lateral responsiva**: botão ⟨/⟩ e `Ctrl+B` recolhem para 56 px; os botões do rodapé
  (＋ / ⚙ / 🔊) se empilham e continuam visíveis; o WhatsApp ocupa o espaço liberado.
- **Notificação com perfil + contato + prévia**: título = nome da conta; corpo =
  `Contato: mensagem` (com opções de privacidade).
- **Ícone 100% novo** em executável, instalador, desinstalador, janela, taskbar, bandeja e UI,
  com `installerIcon`/`uninstallerIcon` e hooks NSIS chamando `SHChangeNotify` para limpar o
  cache de ícones do Windows.

### Corrigido

- Causa-raiz da bandeja/instância única/notificações (tray criada em runtime; apenas
  `tauri-plugin-single-instance`; acesso à janela principal via `app.get_window("main")`).
- Links externos e popups passaram a ser encaminhados ao navegador padrão.
- Acesso pela bandeja após fechar a janela.
- Ícone antigo no instalador/executável após atualização.

## [2.0.0] — 2026-12-02

### Adicionado

- Renomeação de **ZapZazp** para **Nexora**, com nova identidade visual e ícone.
- **Reescrita completa em Rust + Tauri 2** (a versão 1.x era Python + PyQt6 + QtWebEngine).
- **Multi-contas na mesma janela**: cada conta vira um webview filho embutido, à direita da
  sidebar.
- **Isolamento real por conta** com `data_directory` + `profile_identifier` do WebView2.
- Tema claro/escuro/auto, accent color, fonte, densidade compacta, CSS extra da UI e CSS/JS
  customizado no WhatsApp Web.
- Downloads configuráveis, DevTools opcional, autostart e estado da janela.
- Instância única com repasse de argumentos e deep links `whatsapp://`/`nexora://`.
- Instaladores NSIS + MSI/WiX, atalhos e bootstrapper do WebView2.
- Conta “Pessoal” semeada no primeiro acesso, limite de 8 contas e persistência JSON atômica.

### Corrigido

- App travando ao iniciar por `add_child` chamado na main thread (criação movida para uma
  thread separada).
- Webviews em tamanho 1×1 em telas HiDPI (coordenadas físicas).
- Botões de configurações/som/adicionar conta e layout dos webviews.
- Sobreposição do webview nativo sobre os diálogos HTML (webviews ocultos ao abrir modais).

## [1.0.0] — 2026-11-28

### Adicionado

- Primeiro port do **ZapZap 7.5.2** para Windows (Python + PyQt6 + QtWebEngine), sob o nome
  **ZapZazp**.
- Núcleo de contas, motor de navegador, notificações, bandeja, interface e empacotamento.
- Instalador Windows e correções de execução no Windows real.

---

[5.2.1]: https://github.com/seerjo0/Nexora/releases/tag/v5.2.1
[5.2.0]: https://github.com/seerjo0/Nexora/releases/tag/v5.2.0
[5.1.0]: https://github.com/seerjo0/Nexora/releases/tag/v5.1.0
[5.0.0]: https://github.com/seerjo0/Nexora/releases/tag/v5.0.0
[4.0.0]: https://github.com/seerjo0/Nexora/releases/tag/v4.0.0
[3.0.0]: https://github.com/seerjo0/Nexora/releases/tag/v3.0.0
[2.0.0]: https://github.com/seerjo0/Nexora/releases/tag/v2.0.0
[1.0.0]: https://github.com/seerjo0/Nexora/releases/tag/v1.0.0
