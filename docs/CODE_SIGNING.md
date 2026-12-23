# Política de assinatura de código (Code signing policy)

O Nexora é distribuído com **assinatura de código Authenticode** sempre que um certificado de
confiança pública está configurado no pipeline de release. O objetivo é que o Windows reconheça
o editor do binário, evitando o aviso do SmartScreen e falsos positivos do modelo de machine
learning do Microsoft Defender (`Trojan:Win32/Bearfoos.B!ml`) **para todos os usuários**, sem
exigir exclusões manuais.

> **Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by
> [SignPath Foundation](https://signpath.org)** (quando a inscrição OSS for aprovada).
> Alternativamente, o projeto pode usar certificado OV/EV próprio configurado nos secrets do
> repositório — veja [docs/RELEASING.md](RELEASING.md#assinatura-de-código-authenticode-recomendado).

## 📄 Política de assinatura

- **O que é assinado:** `nexora.exe`, `Nexora_<versão>_x64-setup.exe` (NSIS),
  `Nexora_<versão>_x64_pt-BR.msi`, `Nexora_<versão>_x64_en-US.msi` e o `nexora.exe` do ZIP
  portátil, gerados exclusivamente a partir do código-fonte deste repositório nos workflows
  oficiais do GitHub Actions (`windows-latest`).
- **Metadados obrigatórios:** nome do produto `Nexora` e versão do produto igual à tag da
  release em todos os binários assinados.
- **Aprovação:** cada release assinada exige aprovação manual de um aprovador antes da
  assinatura; a chave privada permanece em HSM (SignPath) ou em Secrets do GitHub.
- **Verificação:** os downloads oficiais trazem `SHA256SUMS.txt`; no Windows,
  `signtool verify /pa <arquivo>` confirma a assinatura e o timestamp.

## 👥 Papéis e responsabilidades

| Papel | Quem | Responsabilidade |
|---|---|---|
| **Autores (committers)** | Proprietário e colaboradores com acesso de escrita em `seerjo0/nexora` | Desenvolver e mesclar código, revisar PRs de terceiros |
| **Revisores (reviewers)** | Mantenedores acima | Revisar toda alteração de quem não é committer, com atenção especial a build scripts e workflows |
| **Aprovadores (approvers)** | Proprietário do repositório (`seerjo0`) | Aprovar cada solicitação de assinatura antes da publicação |

Todos os membros com acesso de assinatura ou de escrita ao repositório usam **MFA** no GitHub
e no SignPath.

## 🔒 Privacidade

> **Este programa não transfere nenhuma informação para outros sistemas a menos que
> especificamente solicitado pelo usuário ou pela pessoa que instala ou opera o programa.**

O Nexora **não coleta telemetria** e não envia mensagens, credenciais, cookies nem arquivos de
perfil para servidores do projeto. As únicas comunicações de rede são:

1. **Serviços escolhidos pelo usuário:** o app exibe as versões web de WhatsApp, Telegram,
   Discord e Instagram dentro do WebView2/WebKitGTK; o tráfego ocorre diretamente entre o
   webview e esses serviços, sob as políticas de privacidade de cada um
   ([Meta](https://www.facebook.com/privacy/policy/),
   [Telegram](https://telegram.org/privacy), [Discord](https://discord.com/privacy)).
2. **Atualizações OTA (Windows):** verificação automática ao iniciar em
   `github.com/seerjo0/nexora/releases/latest/download/latest.json` e download do pacote
   assinado apenas quando o usuário clica em **Baixar agora** (também pode ser feito manualmente
   em **Configurações → Versão**).
3. **Runtime WebView2 (Windows 10):** o bootstrapper incluído no instalador pode baixar o
   componente da [Microsoft](https://privacy.microsoft.com/pt-br/privacystatement) se ele ainda
   não estiver instalado.
4. **Links externos:** abertos no navegador padrão do usuário, somente quando há clique ou
   solicitação explícita.

Componentes de terceiros incorporados ao build (Tauri, Rust/crates, WebView2) seguem suas
respectivas licenças e políticas; nenhum deles realiza coleta própria em nome do Nexora.

## 🖥️ Alterações no sistema, instalação e desinstalação

A instalação é **por usuário** (sem elevação para o NSIS) e pode criar:

- atalhos no Menu Iniciar e, se o usuário optar, na barra de tarefas;
- chave de desinstalação em `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Nexora`;
- entradas de protocolo `nexora://`, `whatsapp://` e `tg://` em `HKCU`;
- **somente se habilitado pelo usuário** em Configurações, entrada de inicialização automática;
- dados locais em `%LOCALAPPDATA%\Nexora`, `%APPDATA%\com.nexora.app` e
  `%LOCALAPPDATA%\com.nexora.app\profiles`.

**Desinstalação:** *Configurações → Aplicativos → Nexora → Desinstalar* (ou o desinstalador
NSIS/MSI). Para apagar conversas/sessões e configurações, remova também as pastas
`%APPDATA%\com.nexora.app` e `%LOCALAPPDATA%\com.nexora.app` conforme
[docs/INSTALL.md](INSTALL.md#desinstalação).

## Como habilitar a assinatura

Veja o passo a passo completo em [docs/RELEASING.md](RELEASING.md#assinatura-de-código-authenticode-recomendado):
para **certificado próprio**, configure `WINDOWS_CERT_PFX`/`WINDOWS_CERT_PASSWORD` e a próxima
tag já sai assinada; para **SignPath Foundation (gratuito para OSS)**, inscreva o repositório,
configure os secrets/vars e rode o workflow manual `Sign Windows release (SignPath)` sobre a
release publicada.
