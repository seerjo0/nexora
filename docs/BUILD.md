# Compilação e desenvolvimento

Como compilar o **Nexora** a partir do código-fonte no **Windows** e no **Linux**. O projeto é
Rust + Tauri 2 com frontend HTML/CSS/JS puro (sem bundler).

## Pré-requisitos

| Ferramenta | Versão | Observação |
|---|---|---|
| Windows | 10/11 x64 | alvo oficial |
| Rust | 1.92+ (edição 2021) | toolchain **stable MSVC**, não GNU |
| Visual Studio 2022 Build Tools | workload **Desktop development with C++** | fornece `link.exe` e SDK do Windows |
| Node.js | 18+ (recomendado 20/22) | apenas para o CLI do Tauri e scripts |
| WebView2 Runtime | atual | desenvolvimento e execução |
| Git | qualquer | clonar o repositório |

Instalação via `winget` (uma vez):

```powershell
winget install Rustlang.Rustup
winget install Microsoft.VisualStudio.2022.BuildTools --override "--add Microsoft.VisualStudio.Workload.VCTools"
winget install OpenJS.NodeJS
winget install Microsoft.EdgeWebView2Runtime
```

Confirme:

```powershell
rustc --version
cargo --version
node --version
npm --version
```

> [!IMPORTANT]
> O Rust precisa usar o toolchain **MSVC** (`rustup default stable-msvc`). O toolchain GNU
> não linka com o WebView2/Windows SDK do jeito esperado.

### Linux

Alvo oficial dos pacotes `.deb`/`.rpm`: **x86_64**, compilado a partir do **Ubuntu 22.04**
(glibc 2.35+). No Ubuntu/Debian/Mint:

```bash
sudo apt update
sudo apt install -y libwebkit2gtk-4.1-dev build-essential curl wget file \
  libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev patchelf rpm
```

No Fedora:

```bash
sudo dnf install -y webkit2gtk4.1-devel gtk3-devel libappindicator-gtk3-devel \
  librsvg2-devel openssl-devel curl wget file patchelf rpm-build
```

O `rpm`/`rpm-build` é usado pelo empacotador; o `patchelf` é necessário para bundles
AppImage (não usados aqui, mas mantidos para builds completos).

No **Arch Linux e derivados**, para compilar do código-fonte:

```bash
sudo pacman -Syu --needed base-devel webkit2gtk-4.1 gtk3 libayatana-appindicator \
  librsvg libxdo openssl curl wget file patchelf rpm-tools nodejs npm
```

Para instalar o pacote pronto (`.pkg.tar.zst`) ou usar o `PKGBUILD` do AUR, veja
[`docs/ARCH.md`](ARCH.md).

## Clonar e instalar dependências

```powershell
git clone https://github.com/seerjo0/Nexora.git
cd Nexora
npm ci
```

`npm ci` instala `@tauri-apps/cli` e `@tauri-apps/api` conforme o `package-lock.json`.
As dependências Rust são baixadas no primeiro `cargo build`/`tauri dev`.

## Desenvolvimento

```powershell
npm run tauri dev
```

Isso compila o backend Rust em modo debug, inicia o frontend e abre a janela. O recarregamento
do frontend é manual (`Ctrl+R` na janela ou reinicie o comando). O backend Rust exige
recompilação ao mudar `src-tauri/src/*.rs`.

Logs de execução:

```text
%APPDATA%\com.nexora.app\logs\nexora.log
%APPDATA%\com.nexora.app\logs\panic.log
```

## Build de release

```powershell
npm run tauri build
```

> [!IMPORTANT]
> O bundle está com `createUpdaterArtifacts = true`. Para gerar a release **com assinatura
> OTA**, defina antes:
>
> ```powershell
> $env:TAURI_SIGNING_PRIVATE_KEY = Get-Content "$env:USERPROFILE\.tauri\nexora-updater.key" -Raw
> $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = Get-Content "$env:USERPROFILE\.tauri\nexora-updater.pass" -Raw
> ```
>
> Sem essas variáveis o build falha ao tentar assinar os artefatos de atualização. A chave
> privada **não** é versionada; veja [RELEASING.md](RELEASING.md#assinatura-das-atualizações-ota).

Saídas:

| Artefato | Caminho |
|---|---|
| Executável | `src-tauri\target\release\nexora.exe` |
| Instalador NSIS | `src-tauri\target\release\bundle\nsis\Nexora_<versão>_x64-setup.exe` |
| MSI pt-BR | `src-tauri\target\release\bundle\msi\Nexora_<versão>_x64_pt-BR.msi` |
| MSI en-US | `src-tauri\target\release\bundle\msi\Nexora_<versão>_x64_en-US.msi` |
| Assinatura do NSIS | `...\bundle\nsis\Nexora_<versão>_x64-setup.exe.sig` |
| Assinatura do MSI | `...\bundle\msi\Nexora_<versão>_x64_*.msi.sig` |
| Manifesto OTA (CI) | `latest.json` (gerado e anexado pelo `tauri-action`) |

O perfil de release usa `opt-level = 3`, `lto = "thin"`, `codegen-units = 1`,
`panic = "abort"` e `strip = true` (veja `src-tauri/Cargo.toml`). O primeiro build demora
vários minutos; os seguintes são incrementais.

Para gerar apenas um tipo de bundle:

```powershell
npm run tauri build -- --bundles nsis
npm run tauri build -- --bundles msi
```

## Estrutura do projeto

```text
.
├── package.json            # scripts npm + CLI do Tauri
├── src/                    # frontend (HTML/CSS/JS, sem framework)
│   ├── index.html
│   ├── styles.css
│   ├── main.js
│   └── icon.png
├── src-tauri/
│   ├── Cargo.toml
│   ├── tauri.conf.json     # janela, bundle, versão, protocolos
│   ├── capabilities/       # permissões do Tauri 2
│   ├── installer-hooks.nsi # hooks do instalador (cache de ícones)
│   ├── icons/              # ícones do app/instalador
│   └── src/
│       ├── main.rs         # entrada Windows
│       └── lib.rs          # backend: serviços, contas, WebView2, tray, notificações, links
├── docs/                   # documentação
└── .github/                # workflows + templates de issue/PR
```

O backend é praticamente todo em `src-tauri/src/lib.rs`: registro de serviços (`Service`),
estado das contas, persistência JSON, criação/posicionamento dos webviews, bandeja,
notificações, deep links, injeção de CSS/JS e os shims de link/avatar.

## Versão

A versão aparece em quatro lugares e precisa ficar sincronizada:

1. `package.json` → `version`
2. `src-tauri/tauri.conf.json` → `version`
3. `src-tauri/Cargo.toml` → `[package] version`
4. `src-tauri/Cargo.lock` (atualizado por `cargo check`/`cargo build`)

Atualize também `CHANGELOG.md`, `docs/releases/v<versão>.md` e o texto do README quando
necessário. O processo completo está em [RELEASING.md](RELEASING.md).

## Ícone

A identidade visual fica em `docs/assets/nexora-icon.png` (fonte 1024×1024) e
`docs/images/banner.png` (banner do README). O ícone é convertido para todos os formatos:

```powershell
# fonte: docs\assets\nexora-icon.png (ou tools\make_icon.py para o fallback antigo)
Copy-Item docs\assets\nexora-icon.png src-tauri\icons\icon-source.png -Force
npx tauri icon src-tauri\icons\icon-source.png
Copy-Item src-tauri\icons\icon.ico src-tauri\icons\Nexora.ico -Force
```

O `tauri-build` embute `icons/icon.ico` no `.exe` (recurso `WINDOWS_APP_ICON_RESOURCE_ID`).
Se trocar o ícone e o Explorer continuar mostrando o antigo:

1. faça **bump de versão** em `tauri.conf.json` (força o `build.rs` a rodar de novo);
2. rode o instalador novo — ele chama `SHChangeNotify` para limpar o cache de ícones.

O banner é gerado deterministicamente por GDI+ (ver `docs/assets/`), sem dependência de
serviços externos.

## Testes manuais (checklist)

Antes de abrir uma release, valide em uma instalação limpa (ou pasta temporária):

- [ ] App abre, cria a conta “Pessoal” e mostra o QR code.
- [ ] Login em duas contas; alternância por clique e `Ctrl+1..9`; criar até 16 contas e confirmar que a 17ª é recusada.
- [ ] Criar uma conta de **Telegram** e alternar entre serviços.
- [ ] Barra lateral colapsa/expande (`Ctrl+B`) e os webviews se reposicionam.
- [ ] Notificação de teste aparece com o nome da conta.
- [ ] Fechar no **X** vai para a bandeja; clique esquerdo restaura.
- [ ] Menu da bandeja: abrir, configurações, silenciar, sair.
- [ ] Clique esquerdo em link externo abre o navegador padrão em primeiro plano.
- [ ] Arrastar um arquivo para uma conversa abre o preview de envio.
- [ ] Foto por upload persiste após reiniciar; “Usar foto do WhatsApp” funciona em conta WA.
- [ ] Deep link `whatsapp://send?phone=...` abre a conversa na conta de WhatsApp.
- [ ] Deep link `tg://resolve?domain=...` e `https://t.me/...` abrem no Telegram Web.
- [ ] **Configurações → Versão** mostra a versão correta e a verificação não quebra.
- [ ] Atualização OTA: instalar uma versão anterior, publicar uma nova e conferir o aviso, o
      download com progresso e o reinício já atualizado.
- [ ] Desinstalar e reinstalar preserva contas/configurações.
- [ ] Sem `panic.log`; log sem erros repetitivos.

## Diagnóstico opcional (mantenedores)

Estas variáveis de ambiente disparam rotinas de teste internas ao iniciar. **Não** use no uso
normal:

| Variável | Efeito |
|---|---|
| `NEXORA_TEST_NOTIFY=1` | mostra um toast de teste ~3 s após abrir |
| `NEXORA_TEST_LINK=1` | abre uma URL de teste via `ShellExecuteW` ~0,8 s após o foco |
| `NEXORA_TEST_CLICK=1` | injeta um `<a>` e um clique sintético na conta ativa para validar o shim |
| `NEXORA_TEST_AVATAR=1` | solicita a captura da foto do perfil após alguns segundos |
| `NEXORA_NO_UPDATE_CHECK=1` | desativa a verificação automática de atualização ao iniciar |

Exemplo (PowerShell, executável de release):

```powershell
$env:NEXORA_TEST_CLICK = "1"
$env:NEXORA_TEST_AVATAR = "1"
.\src-tauri\target\release\nexora.exe
```

Depois confira `nexora.log`.

## Erros comuns

### `link.exe not found` / `LINK : fatal error LNK1181`

O ambiente MSVC não está no PATH. Abra o **Developer PowerShell for VS 2022** ou rode:

```bat
call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat"
```

e execute `cargo`/`npm` na mesma sessão.

### `error: linker 'link.exe' not found`

Instale o workload **Desktop development with C++** nas Build Tools e confirme o toolchain
MSVC (`rustup toolchain list`).

### `failed to find tool "cl.exe"` / `windows.h not found`

Falta o Windows SDK ou o workload C++. Reinstale as Build Tools com o workload completo.

### Erro de WebView2 ao rodar o `.exe` portátil

Instale o **WebView2 Runtime** (`winget install Microsoft.EdgeWebView2Runtime`). O Tauri 2
embute o loader no executável; não é necessário copiar DLLs ao lado do `.exe`.

### `cargo` não é reconhecido

Adicione `%USERPROFILE%\.cargo\bin` ao PATH e reabra o terminal.

### Build trava em “Compiling …”

O primeiro build compila centenas de crates e pode levar 5–10 minutos. Acompanhe o uso de
CPU/disco; não cancele no meio.

### Antivírus bloqueia `target\release\nexora.exe`

Falsos positivos são comuns com binários novos e não assinados. Adicione a pasta do projeto
(ou o executável) à exclusão do antivírus durante o desenvolvimento.

### Erro de path muito longo no Windows

Mantenha o projeto em um caminho curto (ex.: `C:\dev\Nexora`) ou habilite **LongPathsEnabled**
no Windows.

### `npm run tauri dev` abre mas o serviço fica em branco

Confirme o WebView2 e a rede. Teste `Ctrl+R` e veja o log. Em último caso, limpe o perfil de
teste em `%LOCALAPPDATA%\com.nexora.app\profiles` (isso desloga as contas).

## Assinatura de código (opcional)

O projeto publica binários **não assinados**. Para assinar, configure um certificado
Authenticode e assine `nexora.exe` e os instaladores depois do build. Com um certificado
em `.pfx`:

```powershell
signtool sign /fd SHA256 /f certificado.pfx /p SENHA `
  src-tauri\target\release\nexora.exe
```

Assinar remove o aviso do SmartScreen depois que o certificado ganhar reputação. Nunca
commite o `.pfx` nem a senha.
