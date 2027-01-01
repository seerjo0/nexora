<div align="center">

<img src="docs/images/icon.png" alt="Ícone do Nexora" width="96" height="96">

<a href="https://github.com/seerjo0/Nexora">
  <img src="docs/images/banner.png" alt="Nexora — hub multichat nativo para Windows e Linux" width="100%">
</a>

<p>
  <img src="https://img.shields.io/github/v/release/seerjo0/Nexora?style=flat-square&color=229ED9&label=vers%C3%A3o" alt="Versão">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 10 e 11">
  <img src="https://img.shields.io/badge/Linux-x64-FCC624?style=flat-square&logo=linux&logoColor=black" alt="Linux x64">
  <img src="https://img.shields.io/badge/Rust-1.92%2B-000000?style=flat-square&logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/Tauri-2-24C8DB?style=flat-square&logo=tauri&logoColor=white" alt="Tauri 2">
  <img src="https://img.shields.io/badge/licen%C3%A7a-GPL--3.0--or--later-blue?style=flat-square" alt="GPL-3.0-or-later">
</p>

<p>
  <a href="https://livepix.gg/seerjo0"><img src="https://img.shields.io/badge/Doar-LivePix-00C853?style=flat-square&logo=pix&logoColor=white" alt="Doar via LivePix"></a>
  <a href="https://ko-fi.com/seerjo0"><img src="https://img.shields.io/badge/Doar-Ko--fi-FF5E5B?style=flat-square&logo=kofi&logoColor=white" alt="Doar via Ko-fi"></a>
</p>

<p>
  <b>Português</b> ·
  <a href="README.en.md">English</a> ·
  <a href="https://github.com/seerjo0/Nexora/releases/latest">Download</a> ·
  <a href="docs/TUTORIAL.md">Tutorial</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

</div>

# Nexora

### All your conversations. One place.

**Hub multichat nativo para Windows e Linux.** Reúna contas de **WhatsApp Web**, **Telegram Web**,
**Discord** e **Instagram Direct** na mesma janela. Cada conta roda em um perfil isolado —
WebView2 no Windows, WebKitGTK no Linux — com cookies, sessão, cache e armazenamento
separados, além de barra lateral colapsável, notificações nativas, bandeja do sistema,
links inteligentes e personalização visual.

Reescrito em **Rust + Tauri 2** (a versão anterior era Python + PyQt6 + QtWebEngine).

> [!IMPORTANT]
> **Fork não oficial do [ZapZap](https://github.com/rafatosta/zapzap)** — projeto original de
> [Rafael Tosta](https://github.com/rafatosta), licenciado sob **GPL-3.0**.
> O Nexora não é afiliado, endossado ou mantido pelo ZapZap, pela Meta, pelo WhatsApp, pelo
> Telegram, pelo Discord ou pelo Instagram. “WhatsApp”, “Meta”, “Telegram”, “Discord” e
> “Instagram” são marcas de seus respectivos donos.

> [!NOTE]
> O Nexora exibe as versões web dos serviços dentro do WebView2 (Windows) ou do WebKitGTK
> (Linux). Não é um cliente oficial e não tem acesso às chaves de criptografia — a criptografia
> ponta a ponta é feita pelos próprios serviços. O uso de clientes não oficiais pode contrariar
> os Termos de Serviço; use por sua conta e risco.

---

## Por que um fork?

O ZapZap é uma referência em clientes multi-contas para Linux. O Nexora nasceu como um port
para Windows e virou uma reescrita completa em Rust + Tauri 2, pensada nas particularidades
de cada plataforma: WebView2 no Windows, WebKitGTK no Linux, bandeja, notificações nativas,
instância única, protocolos e instaladores NSIS/MSI (.exe/.msi) ou .deb/.rpm. A versão 5.0.0
deu o próximo passo: **um único app para mais de um mensageiro**.

| | **ZapZap** (upstream) | **Nexora** (este fork) |
|---|---|---|
| Linguagem / UI | Python + PyQt6 + QtWebEngine | **Rust + Tauri 2 + WebView2/WebKitGTK** |
| Plataforma-alvo | Linux-first | **Windows 10/11 x64 e Linux x86_64** |
| Serviços | WhatsApp | **WhatsApp + Telegram + Discord + Instagram** |
| Contas | Multi-conta | **Até 16 contas na mesma janela**, isolamento por perfil |
| Notificações | Qt | **Nativas** (AUMID no Windows; zbus no Linux), título = nome da conta |
| Bandeja | Qt | **Bandeja nativa** com contador, menu e fechar-para-bandeja |
| Instalador | Distro / AppImage | **NSIS + MSI/WiX** e **.deb + .rpm**, com atualização por cima |
| Tema | Qt | Claro/escuro/auto, accent, fonte, densidade e CSS/JS customizado |
| Licença | GPL-3.0 | **GPL-3.0-or-later** (mesma licença) |

O código upstream foi estudado (versão 7.5.2) para manter a paridade de funcionalidades.
Não há reuso de código Python: a implementação é independente e o fork é distribuído sob a
mesma licença GPL-3.0.

## Novidades na 7.0.0

**Identidade “Aurora”** — assinatura verde-azulado profundo com gradiente sutil apenas em
detalhes (logo, conta ativa, badges, destaques); fonte display leve só para títulos/logo;
splash de ~800 ms com fade + escala que não atrasa a abertura das contas.

**Microinterações** — fade/slide ~150 ms ao trocar de conta, hover com intenção (elevação 1 px),
pulso discreto no badge ao chegar mensagem e estado vazio com SVG inline leve + frase do dia.

**Temas com história** — Aurora (assinatura), Hyrule (verde/dourado), Meia-noite (preto OLED)
e Papel (tons quentes), aplicados instantaneamente via variáveis CSS e compatíveis com temas
ZIP e personalização atuais.

**Busca global `Ctrl+K`** — paleta que busca contas por nome e serviço em todos os perfis e
salta direto para a conta escolhida, usando apenas dados da casca (sem scraping de conteúdo de
mensagens).

**`Ctrl+Tab` / `Ctrl+Shift+Tab`** — próximo/anterior perfil na ordem salva da barra lateral,
com wrap-around, funcionando mesmo com foco dentro da webview e indicador visual breve.

**Modo foco** — não perturbe por horário configurável, com exceções por conta, integrado ao
silenciar geral (`Ctrl+M`) e à bandeja.

**Respostas rápidas** — templates gerenciáveis nas Configurações, inseridos na conversa ativa
sem automação de envio (usuário revisa e envia manualmente).

**Sons de notificação distintos por serviço**, desativáveis; backup automático agendado de
configurações, fotos de perfis e temas (nunca sessões/cookies); e **build portátil oficial em
ZIP** nos assets de release.

## Recursos

### Vários serviços, uma janela
- **WhatsApp Web, Telegram Web, Discord e Instagram Direct** lado a lado, com seletor de
  serviço ao criar a conta.
- **Até 16 contas** simultâneas, **na mesma janela** do Nexora.
- **Isolamento real por conta**: cada conta usa um `data_directory` + `profile_identifier`
  exclusivos do webview (WebView2 no Windows, WebKitGTK no Linux), com cookies, IndexedDB,
  cache e storage separados.
- **Arquitetura modular por serviço** no Rust: URL, hosts permitidos, prefixo de janela,
  cor e capacidades vêm de um registro de serviços — fácil de estender.
- Conta “Pessoal” (WhatsApp) criada no primeiro acesso; criação de contas com serviço, nome e
  cor, renomeação e troca de cor em **Contas e perfis**.
- Alternância por clique, `Ctrl+1..9` (atalho global, funciona dentro da conversa) ou `Ctrl+PgUp/PgDn`; não-lidas por conta e total.

### Interface
- Barra lateral **colapsável** (56 px) com `Ctrl+B`; o webview ocupa o espaço liberado.
- **Indicador de serviço** (WhatsApp/Telegram/Discord/Instagram) na lista de contas e em Contas e perfis.
- Tema **claro, escuro ou automático** (segue o sistema), cor de destaque, família/tamanho
  de fonte e **densidade compacta**.
- **Foto personalizada por conta**: envie uma imagem do computador (recorte quadrado
  automático) ou importe a **foto do perfil conectado** (WhatsApp, Telegram, Discord e
  Instagram, sob demanda após o login). Sem foto, usa cor + iniciais.
- CSS extra da interface (aplicado por último) e **CSS/JS customizado nos serviços**.

### Links e navegação
- **Links de conversa abrem na conta certa dentro do app**:
  - `whatsapp://…`, `wa.me/…` e `api.whatsapp.com/send` → WhatsApp Web;
  - `tg://…`, `https://t.me/…` e `https://telegram.me/…` → Telegram Web;
  - quando não há conta do serviço, o link vai para o navegador padrão.
- **Deep links do Telegram** são convertidos para `https://web.telegram.org/a/#?tgaddr=…`,
  preservando usuário, post, convite e parâmetros suportados.
- **Clique esquerdo em links externos abre no navegador padrão** e traz a janela do
  navegador para o primeiro plano, mesmo minimizada.
- Links internos de cada serviço continuam dentro do app; os controles ficam em
  **Configurações → Avançado → Links e protocolos**.
- **Arrastar-e-soltar arquivos** direto na conversa (HTML5 nativo).
- Downloads com pasta configurável (seletor nativo de pastas), “Salvar como…” e abrir pasta
  ao concluir.


### Personalização e temas
- **Personalização simples** em **Configurações > Personalização**: cor de destaque, tamanho da fonte, densidade compacta, barra lateral recolhida por padrão e **personalidade leve** (preset de cores, fonte do sistema, sliders de arredondamento/espacamento/intensidade da cor e tinta discreta por perfil) — tudo em CSS puro, aplicado na hora, sem imagens, fontes baixadas nem efeitos de vidro.
- **Base da personalização: temas ZIP.** Instale, aplique, **renomeie** e exclua temas na lista de temas instalados.
- **Ordem dos perfis** em **Configurações > Contas e perfis** (botões `↑`/`↓`): a sidebar e os atalhos `Ctrl+1..9` seguem a mesma ordem salva.
- Formato do ZIP (raiz ou 1 subpasta): `app.css` (ou `*-app.css`) para a UI do Nexora, `services.css` (ou `*-services.css`) e `services.js` (ou `*-services.js`) para WhatsApp/Telegram Web e `app.html` (ou `*-app.html`) para a interface do app.
- O HTML profundo é gerenciado **somente pelo tema importado** — não há mais campo de edição de HTML na interface.
- Ao aplicar um tema, o Nexora salva a personalização e **recarrega automaticamente** as páginas dos perfis.
- **Limpar personalização** / **Restaurar visual padrão** remove CSS/JS/HTML do tema e volta ao visual original.
- **Backup** em **Configurações > Backup**: exporta/importa configurações, fotos de perfis e temas. Contas logadas, cookies e sessões nunca entram no backup.
- **Mods 2.0** em **Configurações > Mods**: regras visuais são CSS puro e todas as regras de texto compartilham **um único** `MutationObserver` leve; mudanças apenas de CSS aplicam sem reiniciar.

### Sistema
- **Notificações nativas** (Windows e Linux): título = nome da conta; corpo =
  `Contato: mensagem` (o contato e o conteúdo podem ser ocultados nas configurações). Clicar
  no toast abre a conta e a conversa de origem.
- **Bandeja do sistema** com contador de não-lidas no tooltip e menu (abrir, configurações,
  silenciar e sair); fechar a janela pode apenas minimizar para a bandeja.
- **Instância única** com repasse de argumentos e deep links.
- **Protocolos registrados** no usuário: `nexora://`, `whatsapp://` e `tg://`.
- **Iniciar com o sistema** e **iniciar minimizado** (opcional).
- Estado da janela (tamanho, posição e maximização) persistido entre execuções.
- **Atualizações OTA no Windows** pelos releases do GitHub: verificação automática ao iniciar,
  **aviso em destaque com “Baixar agora” ou “Depois”**, verificação manual e download/instalação
  assinada em **Configurações → Versão**. No Linux, atualize reinstalando o `.deb`/`.rpm` mais
  recente — os dados são preservados.

## Instalação

### Requisitos

**Windows**
- **Windows 10 ou 11 (x64)**
- **WebView2 Runtime** — já vem no Windows 11; no Windows 10 o instalador inclui o
  bootstrapper e baixa/instala se necessário.
- Sem Python, Java ou runtime adicional.

**Linux**
- **x86_64 com glibc 2.35+** (Ubuntu 22.04+, Debian 12+, Fedora 36+, Linux Mint 21+ e
  derivados).
- **WebKitGTK 4.1**, **GTK 3**, **AppIndicator** e **GStreamer plugins Good**
  (`gst-plugins-good` no Arch/Fedora, `gstreamer1.0-plugins-good` no Debian/Ubuntu) —
  o `.deb`/`.rpm` declara e instala as dependências pelo gerenciador de pacotes. Sem
  `gst-plugins-good` (elemento `autoaudiosink`), o WebKitGTK aborta o processo da
  webview ao reproduzir áudio/vídeo; o Nexora detecta a falta do plugin e desativa a
  mídia para não congelar a sessão, mas instale o pacote para ter som/vídeo completos.
  O **AppImage** usa os plugins GStreamer do sistema, portanto também exige o pacote.
- Sem Python, Java ou runtime adicional.

### Windows (instalador recomendado)

1. Abra a página de **[Releases](https://github.com/seerjo0/Nexora/releases/latest)**.
2. Baixe **`Nexora_7.0.0_x64-setup.exe`** (NSIS, instalação por usuário).
3. Execute o instalador. Enquanto não houver certificado configurado, o binário **não é
   assinado digitalmente** e o SmartScreen pode exibir “O Windows protegeu o computador”. Clique
   em **Mais informações → Executar assim mesmo**. Veja a
   **[Code signing policy](docs/CODE_SIGNING.md)** para assinatura, privacidade e verificação.
4. Abra o Nexora pelo atalho do Menu Iniciar.

Também são publicados instaladores **MSI** (`Nexora_7.0.0_x64_pt-BR.msi` e `en-US`) e uma
versão **portátil** em ZIP (nos assets da release).

> [!TIP]
> Instalação silenciosa (implantação em massa):
> `Nexora_7.0.0_x64-setup.exe /S /D=C:\Pasta\Nexora`

### Linux (.deb e .rpm)

Baixe o pacote da arquitetura **x86_64** na página de
**[Releases](https://github.com/seerjo0/Nexora/releases/latest)**.

**Debian, Ubuntu, Linux Mint e derivados:**

```bash
sudo apt install ./Nexora_7.0.0_amd64.deb
```

**Fedora, RHEL, openSUSE e derivados:**

```bash
sudo dnf install ./Nexora-7.0.0-1.x86_64.rpm
# openSUSE: sudo zypper install ./Nexora-7.0.0-1.x86_64.rpm
```

Abra o **Nexora** pelo menu de aplicativos ou execute `nexora` no terminal. Se a janela ficar
em branco em sistemas com driver NVIDIA/proprietário ou WebKitGTK antigo, rode:

```bash
WEBKIT_DISABLE_DMABUF_RENDERER=1 nexora
```

> [!TIP]
> No GNOME, a bandeja precisa da extensão *AppIndicator and KStatusNotifierItem Support*.
> KDE, XFCE e Cinnamon exibem o ícone nativamente.

> [!NOTE]
> No Linux, a atualização é feita reinstalando o `.deb`/`.rpm` mais recente por cima — contas,
> configurações e perfis são preservados. O OTA integrado está disponível no Windows.

### Primeiro acesso

1. O Nexora cria a conta **Pessoal** e abre o WhatsApp Web.
2. No celular, abra **WhatsApp → Dispositivos conectados → Conectar dispositivo** e leia o
   QR code exibido.
3. Para uma conta de Telegram, clique em **＋** (`Ctrl+N`), escolha **Telegram** e faça login
   na janela que abrir.
4. Pronto. Use a barra lateral para alternar entre as contas.

> [!IMPORTANT]
> O Nexora 5.1.0 usa um identificador novo (`com.nexora.app`) e **começa vazio**: não há
> migração automática dos dados do WappHub 4.x (`com.wapphub.app`). Faça login novamente ou
> copie manualmente as pastas indicadas em [Onde ficam os dados](#onde-ficam-os-dados).

O passo a passo completo, com notificações, bandeja, fotos, links e solução de problemas,
está no **[tutorial](docs/TUTORIAL.md)**.

## Atualizações

O Nexora tem **atualização OTA** baseada nos releases oficiais do GitHub:

- ao iniciar, o app verifica **uma vez** se há uma versão nova, mostra um ponto no ícone de
  configurações e abre um aviso com as notas, **Baixar agora** e **Depois** (o “Depois” só vale
  para a execução atual);
- em **Configurações → Versão** você vê a versão atual, pode **verificar manualmente**, ler as
  notas e **baixar e instalar** com barra de progresso;
- as atualizações são **assinadas digitalmente** e o app recusa pacotes sem assinatura válida;
- o download vem de `github.com/seerjo0/nexora/releases/latest/download/latest.json`.

> [!NOTE]
> Quem está no Nexora 5.0.0 precisa instalar o 5.1.0 manualmente **uma vez** (o 5.0.0 não
> tinha atualizador). A partir do 5.1.0, as próximas versões chegam pelo próprio app.

## Atalhos

| Atalho | Ação |
|---|---|
| `Ctrl+1` … `Ctrl+9` | Ir para a conta 1–9, mesmo com o foco na conversa (10–16 por clique ou `Ctrl+PgUp`/`Ctrl+PgDn`) |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Próximo / anterior perfil na ordem da barra lateral, com wrap-around (7.0.0) |
| `Ctrl+PgUp` / `Ctrl+PgDn` | Conta anterior / próxima |
| `Ctrl+K` | Busca global de contas e conversas (7.0.0) |
| `Ctrl+N` | Nova conta |
| `Ctrl+,` | Configurações |
| `Ctrl+B` | Recolher/expandir a barra lateral |
| `Ctrl+R` | Recarregar a conta ativa |
| `Ctrl+M` | Silenciar/desmutar todas as contas |
| `Ctrl+Shift+I` | DevTools (se habilitado em Avançado) |
| `Ctrl+Q` | Sair |
| `Esc` | Fechar diálogos |

## Onde ficam os dados

| Conteúdo | Windows | Linux |
|---|---|---|
| Contas (serviço, nome, cor, foto, não-lidas) | `%APPDATA%\com.nexora.app\accounts.json` | `~/.local/share/com.nexora.app/accounts.json` |
| Configurações | `%APPDATA%\com.nexora.app\nexora-settings.json` | `~/.local/share/com.nexora.app/nexora-settings.json` |
| Logs | `%APPDATA%\com.nexora.app\logs\nexora.log` | `~/.local/share/com.nexora.app/logs/nexora.log` |
| Perfis isolados por conta | `%LOCALAPPDATA%\com.nexora.app\profiles\` | `~/.local/share/com.nexora.app/profiles/` |

O Nexora **não envia telemetria**. As mensagens trafegam diretamente entre o WebView2 e os
servidores de cada serviço. Faça backup de `accounts.json` e da pasta `profiles` se quiser
preservar as sessões; para remover tudo, desinstale e apague essas duas pastas.

## Desenvolvimento

**Windows:** **Rust (MSVC)**, **Node.js 18+**, **Visual Studio 2022 Build Tools** com
“Desenvolvimento para desktop com C++” e **WebView2**.

**Linux:** **Rust**, **Node.js 18+**, `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`,
`libayatana-appindicator3-dev`, `librsvg2-dev`, `gst-plugins-good` e `build-essential`.

```powershell
git clone https://github.com/seerjo0/Nexora.git
cd Nexora
npm ci
npm run tauri dev      # desenvolvimento
npm run tauri build    # instaladores
```

No Linux, para gerar apenas os pacotes solicitados:

```bash
npm run tauri build -- --bundles deb,rpm
```

Os artefatos saem em `src-tauri/target/release/bundle/` (NSIS + MSI no Windows; `.deb` + `.rpm`
no Linux) e o executável em `src-tauri/target/release/nexora` (`nexora.exe` no Windows).

Instruções detalhadas, solução de erros de compilação e como regenerar o ícone:
**[docs/BUILD.md](docs/BUILD.md)**.

## Documentação

| Documento | Conteúdo |
|---|---|
| [Tutorial](docs/TUTORIAL.md) | Uso completo: contas, serviços, notificações, fotos, bandeja, links, atalhos e problemas |
| [Instalação](docs/INSTALL.md) | Instaladores Windows, pacotes Linux, portátil, atualização e desinstalação |
| [Compilação](docs/BUILD.md) | Build do zero, testes e erros comuns |
| [Arquitetura](docs/ARCHITECTURE.md) | Como o app funciona por dentro (serviços, webviews, shims, notificações) |
| [FAQ](docs/FAQ.md) | Perguntas frequentes |
| [Changelog](CHANGELOG.md) | Histórico de versões |
| [Publicação de releases](docs/RELEASING.md) | Versionamento, tag, GitHub Actions e checklist |
| [Code signing policy](docs/CODE_SIGNING.md) | Assinatura Authenticode, SignPath, privacidade e verificação |
| [Temas](docs/TEMAS.md) | Manual de desenvolvimento de temas ZIP (app.css, services.css, services.js, app.html) |
| [Backup](docs/BACKUP.md) | Exportar/importar configurações, fotos e temas (sem sessões) |
| [Contribuição](CONTRIBUTING.md) | Como contribuir, padrões e testes |
| [Segurança](SECURITY.md) | Como relatar vulnerabilidades |
| [Atribuição](NOTICE.md) | Créditos, licença e marcas |

## Limitações conhecidas

- **Windows 10/11 x64 e Linux x86_64.** Não há build oficial para macOS nem para ARM.
- No Linux, a bandeja depende do AppIndicator do ambiente; o OTA integrado é exclusivo do
  Windows (no Linux, reinstale o `.deb`/`.rpm`).
- Clientes **não oficiais** de WhatsApp e Telegram; mudanças nas versões web podem quebrar
  recursos.
- O app precisa estar aberto (inclusive na bandeja) para receber e notificar mensagens.
- Limite de **16 contas** (somando todos os serviços).
- O instalador **não é assinado**; o SmartScreen exibirá aviso até que haja assinatura de código.
- A captura de foto do perfil (WhatsApp, Telegram, Discord e Instagram) depende do layout
  atual de cada página web; se não encontrar a imagem, envie uma do computador.
- O Telegram Web pode exigir login/verificação adicional e depende de disponibilidade do
  serviço na sua região/rede.
- O Nexora não importa automaticamente os dados do WappHub 4.x.

## Contribuindo

Contribuições são bem-vindas — código, traduções, documentação e relatos de bugs. Leia
**[CONTRIBUTING.md](CONTRIBUTING.md)** e abra uma issue usando os templates do repositório.
Para vulnerabilidades, siga **[SECURITY.md](SECURITY.md)** (não abra issue pública).

## Apoie o projeto

O Nexora é gratuito, sem telemetria e mantido por uma pessoa só. Qualquer valor, por menor que seja, ajuda a manter o desenvolvimento ativo e cuidar de cada detalhe.

<p align="center">
  <a href="https://livepix.gg/seerjo0"><img src="https://img.shields.io/badge/Doar-LivePix-00C853?style=flat-square&logo=pix&logoColor=white" alt="Doar via LivePix" height="32"></a>
  <a href="https://ko-fi.com/seerjo0"><img src="https://img.shields.io/badge/Doar-Ko--fi-FF5E5B?style=flat-square&logo=kofi&logoColor=white" alt="Doar via Ko-fi" height="32"></a>
</p>

## Licença e créditos

- **Nexora** © 2026 contribuidores do Nexora — **GPL-3.0-or-later**.
- Fork do **[ZapZap](https://github.com/rafatosta/zapzap)** © Rafael Tosta — GPL-3.0.
- Ícone próprio do Nexora; bibliotecas de terceiros sob suas respectivas licenças
  (Tauri, WebView2, `notify-rust`, entre outras).
- “WhatsApp” e “Meta” são marcas da Meta Platforms, Inc.; “Telegram” é marca do Telegram
  FZ-LLC. Este projeto não é afiliado a nenhuma delas.

O texto completo está em [LICENSE](LICENSE) e os créditos em [NOTICE.md](NOTICE.md).

---

<div align="center">
  <sub>All your conversations. One place.</sub>
</div>
