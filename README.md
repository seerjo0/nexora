<div align="center">

<img src="docs/images/icon.png" alt="Ícone do Nexora" width="96" height="96">

<a href="https://github.com/seerjo0/Nexora">
  <img src="docs/images/banner.png" alt="Nexora — hub multichat nativo para Windows" width="100%">
</a>

<p>
  <img src="https://img.shields.io/github/v/release/seerjo0/Nexora?style=flat-square&color=229ED9&label=vers%C3%A3o" alt="Versão">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 10 e 11">
  <img src="https://img.shields.io/badge/Rust-1.92%2B-000000?style=flat-square&logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/Tauri-2-24C8DB?style=flat-square&logo=tauri&logoColor=white" alt="Tauri 2">
  <img src="https://img.shields.io/badge/licen%C3%A7a-GPL--3.0--or--later-blue?style=flat-square" alt="GPL-3.0-or-later">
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

**Hub multichat nativo para Windows.** Reúna contas de **WhatsApp Web** e **Telegram Web**
na mesma janela. Cada conta roda em um perfil WebView2 próprio — cookies, sessão, cache e
armazenamento isolados — com barra lateral colapsável, notificações nativas, bandeja do
sistema, links inteligentes e personalização visual.

Reescrito em **Rust + Tauri 2** (a versão anterior era Python + PyQt6 + QtWebEngine).

> [!IMPORTANT]
> **Fork não oficial do [ZapZap](https://github.com/rafatosta/zapzap)** — projeto original de
> [Rafael Tosta](https://github.com/rafatosta), licenciado sob **GPL-3.0**.
> O Nexora não é afiliado, endossado ou mantido pelo ZapZap, pela Meta, pelo WhatsApp ou pelo
> Telegram. “WhatsApp”, “Meta” e “Telegram” são marcas de seus respectivos donos.

> [!NOTE]
> O Nexora exibe as versões web dos serviços dentro do WebView2. Não é um cliente oficial e
> não tem acesso às chaves de criptografia — a criptografia ponta a ponta é feita pelos
> próprios serviços. O uso de clientes não oficiais pode contrariar os Termos de Serviço;
> use por sua conta e risco.

---

## Por que um fork?

O ZapZap é uma referência em clientes multi-contas para Linux. O Nexora nasceu como um port
para Windows e virou uma reescrita completa em Rust + Tauri 2, pensada nas particularidades
da plataforma: WebView2, bandeja, notificações nativas, instância única, protocolos e
instalador NSIS/MSI. A versão 5.0.0 dá o próximo passo: **um único app para mais de um
mensageiro**.

| | **ZapZap** (upstream) | **Nexora** (este fork) |
|---|---|---|
| Linguagem / UI | Python + PyQt6 + QtWebEngine | **Rust + Tauri 2 + WebView2** |
| Plataforma-alvo | Linux-first | **Windows 10/11 x64** |
| Serviços | WhatsApp | **WhatsApp + Telegram** |
| Contas | Multi-conta | **Até 8 contas na mesma janela**, isolamento por perfil WebView2 |
| Notificações | Qt | **Nativas do Windows** (AUMID, título = nome da conta) |
| Bandeja | Qt | **Bandeja nativa** com contador, menu e fechar-para-bandeja |
| Instalador | Distro / AppImage | **NSIS + MSI/WiX**, atalhos e atualização por cima |
| Tema | Qt | Claro/escuro/auto, accent, fonte, densidade e CSS/JS customizado |
| Licença | GPL-3.0 | **GPL-3.0-or-later** (mesma licença) |

O código upstream foi estudado (versão 7.5.2) para manter a paridade de funcionalidades.
Não há reuso de código Python: a implementação Windows é independente e o fork é distribuído
sob a mesma licença GPL-3.0.

## Recursos

### Vários serviços, uma janela
- **WhatsApp Web e Telegram Web** lado a lado, com seletor de serviço ao criar a conta.
- **Até 8 contas** simultâneas, **na mesma janela** do Nexora.
- **Isolamento real por conta**: cada conta usa um `data_directory` + `profile_identifier`
  exclusivos do WebView2 (cookies, IndexedDB, cache e storage separados).
- **Arquitetura modular por serviço** no Rust: URL, hosts permitidos, prefixo de janela,
  cor e capacidades vêm de um registro de serviços — fácil de estender.
- Conta “Pessoal” (WhatsApp) criada no primeiro acesso; criação de contas com serviço, nome e
  cor, renomeação e troca de cor em **Contas e perfis**.
- Alternância por clique, `Ctrl+1..8` ou `Ctrl+PgUp/PgDn`; não-lidas por conta e total.

### Interface
- Barra lateral **colapsável** (56 px) com `Ctrl+B`; o webview ocupa o espaço liberado.
- **Indicador de serviço** (WhatsApp/Telegram) na lista de contas e em Contas e perfis.
- Tema **claro, escuro ou automático** (segue o Windows), cor de destaque, família/tamanho
  de fonte e **densidade compacta**.
- **Foto personalizada por conta**: envie uma imagem do computador (recorte quadrado
  automático) ou, nas contas de WhatsApp, importe a **foto do perfil conectado**. Sem foto,
  usa cor + iniciais.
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
- Downloads com pasta configurável, “Salvar como…” e abrir pasta ao concluir.

### Sistema
- **Notificações nativas do Windows**: título = nome da conta; corpo = `Contato: mensagem`
  (o contato e o conteúdo podem ser ocultados nas configurações).
- **Bandeja do sistema** com contador de não-lidas no tooltip e menu (abrir, configurações,
  silenciar e sair); fechar a janela pode apenas minimizar para a bandeja.
- **Instância única** com repasse de argumentos e deep links.
- **Protocolos registrados** no usuário do Windows: `nexora://`, `whatsapp://` e `tg://`.
- **Iniciar com o Windows** e **iniciar minimizado** (opcional).
- Estado da janela (tamanho, posição e maximização) persistido entre execuções.
- **Atualizações OTA** pelos releases do GitHub: verificação automática ao iniciar, verificação
  manual e download/instalação assinada em **Configurações → Versão**.

## Instalação

### Requisitos
- **Windows 10 ou 11 (x64)**
- **WebView2 Runtime** — já vem no Windows 11; no Windows 10 o instalador inclui o
  bootstrapper e baixa/instala se necessário.
- Sem Python, Java ou runtime adicional.

### Instalador (recomendado)

1. Abra a página de **[Releases](https://github.com/seerjo0/Nexora/releases/latest)**.
2. Baixe **`Nexora_5.1.0_x64-setup.exe`** (NSIS, instalação por usuário).
3. Execute o instalador. Como o binário **não é assinado digitalmente**, o SmartScreen pode
   exibir “O Windows protegeu o computador”. Clique em **Mais informações → Executar assim
   mesmo**.
4. Abra o Nexora pelo atalho do Menu Iniciar.

Também são publicados instaladores **MSI** (`Nexora_5.1.0_x64_pt-BR.msi` e `en-US`) e uma
versão **portátil** em ZIP (quando disponível nos assets da release).

> [!TIP]
> Instalação silenciosa (implantação em massa):
> `Nexora_5.1.0_x64-setup.exe /S /D=C:\Pasta\Nexora`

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

- ao iniciar, o app verifica **uma vez** se há uma versão nova e mostra um ponto no ícone de
  configurações quando ela existe;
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
| `Ctrl+1` … `Ctrl+8` | Ir para a conta 1–8 |
| `Ctrl+PgUp` / `Ctrl+PgDn` | Conta anterior / próxima |
| `Ctrl+N` | Nova conta |
| `Ctrl+,` | Configurações |
| `Ctrl+B` | Recolher/expandir a barra lateral |
| `Ctrl+R` | Recarregar a conta ativa |
| `Ctrl+M` | Silenciar/desmutar todas as contas |
| `Ctrl+Shift+I` | DevTools (se habilitado em Avançado) |
| `Ctrl+Q` | Sair |
| `Esc` | Fechar diálogos |

## Onde ficam os dados

| Conteúdo | Caminho |
|---|---|
| Contas (serviço, nome, cor, foto, não-lidas) | `%APPDATA%\com.nexora.app\accounts.json` |
| Configurações | `%APPDATA%\com.nexora.app\nexora-settings.json` |
| Logs | `%APPDATA%\com.nexora.app\logs\nexora.log` |
| Perfis WebView2 isolados | `%LOCALAPPDATA%\com.nexora.app\profiles\` |

O Nexora **não envia telemetria**. As mensagens trafegam diretamente entre o WebView2 e os
servidores de cada serviço. Faça backup de `accounts.json` e da pasta `profiles` se quiser
preservar as sessões; para remover tudo, desinstale e apague essas duas pastas.

## Desenvolvimento

Pré-requisitos: **Rust (MSVC)**, **Node.js 18+**, **Visual Studio 2022 Build Tools** com
“Desenvolvimento para desktop com C++” e **WebView2**.

```powershell
git clone https://github.com/seerjo0/Nexora.git
cd Nexora
npm ci
npm run tauri dev      # desenvolvimento
npm run tauri build    # instaladores
```

Os artefatos saem em `src-tauri\target\release\bundle\` (NSIS + MSI) e o executável em
`src-tauri\target\release\nexora.exe`.

Instruções detalhadas, solução de erros de compilação e como regenerar o ícone:
**[docs/BUILD.md](docs/BUILD.md)**.

## Documentação

| Documento | Conteúdo |
|---|---|
| [Tutorial](docs/TUTORIAL.md) | Uso completo: contas, serviços, notificações, fotos, bandeja, links, atalhos e problemas |
| [Instalação](docs/INSTALL.md) | Instalador, portátil, SmartScreen, atualização e desinstalação |
| [Compilação](docs/BUILD.md) | Build do zero, testes e erros comuns |
| [Arquitetura](docs/ARCHITECTURE.md) | Como o app funciona por dentro (serviços, WebView2, shims, notificações) |
| [FAQ](docs/FAQ.md) | Perguntas frequentes |
| [Changelog](CHANGELOG.md) | Histórico de versões |
| [Publicação de releases](docs/RELEASING.md) | Versionamento, tag, GitHub Actions e checklist |
| [Contribuição](CONTRIBUTING.md) | Como contribuir, padrões e testes |
| [Segurança](SECURITY.md) | Como relatar vulnerabilidades |
| [Atribuição](NOTICE.md) | Créditos, licença e marcas |

## Limitações conhecidas

- **Somente Windows 10/11 x64.** Não há build oficial para Linux/macOS.
- Clientes **não oficiais** de WhatsApp e Telegram; mudanças nas versões web podem quebrar
  recursos.
- O app precisa estar aberto (inclusive na bandeja) para receber e notificar mensagens.
- Limite de **8 contas** (somando todos os serviços).
- O instalador **não é assinado**; o SmartScreen exibirá aviso até que haja assinatura de código.
- A captura automática de foto está disponível apenas para WhatsApp e depende do layout
  atual da página; no Telegram, envie uma imagem do computador.
- O Telegram Web pode exigir login/verificação adicional e depende de disponibilidade do
  serviço na sua região/rede.
- O Nexora não importa automaticamente os dados do WappHub 4.x.

## Contribuindo

Contribuições são bem-vindas — código, traduções, documentação e relatos de bugs. Leia
**[CONTRIBUTING.md](CONTRIBUTING.md)** e abra uma issue usando os templates do repositório.
Para vulnerabilidades, siga **[SECURITY.md](SECURITY.md)** (não abra issue pública).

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
