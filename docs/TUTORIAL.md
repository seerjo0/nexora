# Tutorial do Nexora

Guia completo de uso do **Nexora 7.0.0** no Windows e no Linux. Se você só quer instalar e
começar, veja o [README](../README.md) ou o [guia de instalação](INSTALL.md).

> [!NOTE]
> O Nexora usa as versões web do **WhatsApp**, **Telegram**, **Discord** e **Instagram**
> dentro do WebView2 (Windows) ou do WebKitGTK (Linux). Não é um cliente oficial: a
> criptografia ponta a ponta é feita pelos próprios serviços, e o app apenas exibe a
> interface web em um perfil isolado por conta.

## Índice

1. [Instalação](#1-instalação)
2. [Primeiro acesso](#2-primeiro-acesso)
3. [Contas](#3-contas)
4. [Barra lateral e atalhos](#4-barra-lateral-e-atalhos)
5. [Notificações](#5-notificações)
6. [Foto de perfil por conta](#6-foto-de-perfil-por-conta)
7. [Links](#7-links)
8. [Arquivos e downloads](#8-arquivos-e-downloads)
9. [Bandeja do sistema](#9-bandeja-do-sistema)
10. [Aparência e personalização](#10-aparência-e-personalização)
11. [Deep links](#11-deep-links)
12. [Busca global Ctrl+K](#12-busca-global-ctrlk)
13. [Modo foco](#13-modo-foco)
14. [Respostas rápidas](#14-respostas-rápidas)
15. [Sons de notificação](#15-sons-de-notificação)
16. [Dados, backup e migração](#16-dados-backup-e-migração)
17. [Atualização e desinstalação](#17-atualização-e-desinstalação)
18. [Solução de problemas](#18-solução-de-problemas)

---

## 1. Instalação

**Windows**

1. Baixe o instalador mais recente em
   **[Releases](https://github.com/seerjo0/Nexora/releases/latest)**:
   `Nexora_7.0.0_x64-setup.exe`.
2. Execute o arquivo. Como o Nexora **não é assinado digitalmente**, o Windows pode exibir
   o aviso do SmartScreen. Clique em **Mais informações → Executar assim mesmo**.
3. Conclua o assistente. A instalação é **por usuário** (não pede administrador) e cria
   atalhos no Menu Iniciar.
4. Abra o Nexora.

> [!TIP]
> O instalador já inclui o bootstrapper do **WebView2**. No Windows 11 ele normalmente já
> está presente; no Windows 10 o instalador baixa e instala se necessário.

**Linux**

1. Baixe o pacote da sua distro em
   **[Releases](https://github.com/seerjo0/Nexora/releases/latest)**:
   `Nexora_6.1.1_amd64.deb` (Debian/Ubuntu/Mint) ou `Nexora-6.1.1-1.x86_64.rpm`
   (Fedora/RHEL/openSUSE).
2. Instale:

   ```bash
   sudo apt install ./Nexora_6.1.1_amd64.deb
   # ou: sudo dnf install ./Nexora-6.1.1-1.x86_64.rpm
   ```

3. Abra **Nexora** pelo menu de aplicativos ou execute `nexora`.

> [!TIP]
> No GNOME, instale a extensão *AppIndicator and KStatusNotifierItem Support* para ver o ícone
> na bandeja. Se a janela ficar em branco, rode `WEBKIT_DISABLE_DMABUF_RENDERER=1 nexora`.

Para instalação silenciosa, MSI, versão portátil, pacotes Linux e desinstalação, consulte
[INSTALL.md](INSTALL.md).

## 2. Primeiro acesso

Na primeira execução o Nexora cria automaticamente a conta **Pessoal** e carrega o
WhatsApp Web.

1. No celular, abra o **WhatsApp**.
2. Toque em **Dispositivos conectados → Conectar dispositivo**.
3. Aponte a câmera para o QR code exibido na janela do Nexora.
4. Aguarde a sincronização das conversas.

A sessão fica salva no perfil WebView2 daquela conta. Nas próximas vezes o Nexora abre
direto no WhatsApp, sem QR code.

> [!TIP]
> Para usar o **Telegram**, crie uma conta em **＋ → Serviço: Telegram** e faça login com
> número de telefone ou QR code na tela do Telegram Web. As duas contas convivem na mesma
> janela e na mesma barra lateral.

> [!IMPORTANT]
> Cada conta tem um perfil **totalmente separado**, inclusive entre serviços. O QR code de
> uma conta não vale para outra: repita o processo em cada conta que adicionar.

## 3. Contas

### Adicionar uma conta

- Clique no botão **＋** no rodapé da barra lateral, ou pressione **`Ctrl+N`**.
- Escolha o **serviço**: **WhatsApp** ou **Telegram**.
- Informe um **nome** (ex.: “Trabalho”, “Corporativo”) e uma **cor**.
- Clique em **Criar conta** e conclua o login do serviço escolhido (QR code no WhatsApp,
  número/QR code no Telegram).

O limite é de **16 contas**, somando todos os serviços. A barra lateral mostra um pequeno
indicador com a cor do serviço de cada conta (verde para WhatsApp, azul para Telegram).

### Alternar entre contas

- Clique no avatar/nome da conta na barra lateral.
- Ou use **`Ctrl+1`** … **`Ctrl+9`** (as contas 10–16 ficam no clique ou em `Ctrl+PgUp`/`Ctrl+PgDn`). O atalho é global: funciona mesmo quando o foco está dentro da conversa.
- Ou **`Ctrl+PgUp`** / **`Ctrl+PgDn`** para anterior/próxima.

A conta ativa fica destacada com a cor de destaque. Cada conta mantém sua própria sessão,
rolagem e estado do serviço.

### Editar nome, cor e foto

Abra **Configurações** (`Ctrl+,`) → aba **Contas e perfis**. Para cada conta você pode:

- alterar o **nome** (aplicado ao salvar o campo);
- alterar a **cor** usada nas iniciais e no destaque;
- **enviar uma imagem**;
- **usar a foto do WhatsApp** (apenas contas de WhatsApp);
- **remover a foto**.

O serviço de cada conta aparece em um selo ao lado do nome. As mudanças aparecem
imediatamente na barra lateral.

### Contas no Windows

O Nexora mantém **uma instância só**. Se você abrir o atalho novamente, a janela existente
é restaurada em vez de criar outra. Isso também vale para deep links e para o autostart.

## 4. Barra lateral e atalhos

A barra lateral pode ser **recolhida** para 56 px:

- clique no botão **⟨** no topo; ou
- pressione **`Ctrl+B`**.

Recolhida, ela continua mostrando os avatares e os botões do rodapé (＋, ⚙, 🔊). O webview
do serviço ocupa o espaço liberado. A preferência é salva.

### Todos os atalhos

| Atalho | Ação |
|---|---|
| `Ctrl+1` … `Ctrl+9` | Ir para a conta 1–9 (mesmo com o foco na conversa) |
| `Ctrl+PgUp` / `Ctrl+PgDn` | Conta anterior / próxima |
| `Ctrl+N` | Nova conta |
| `Ctrl+,` | Abrir configurações |
| `Ctrl+B` | Recolher/expandir a barra lateral |
| `Ctrl+R` | Recarregar o serviço da conta ativa |
| `Ctrl+M` | Silenciar/desmutar todas as contas |
| `Ctrl+Shift+I` | DevTools (se habilitado em **Avançado**) |
| `Ctrl+Q` | Sair do Nexora |
| `Esc` | Fechar configurações / diálogo de nova conta |

## 5. Notificações

O Nexora usa as **notificações nativas do sistema** (Windows e Linux). O formato é:

- **Título:** nome da conta (ex.: `Pessoal`, `Corporativo`).
- **Corpo:** `Contato: mensagem`.

Exemplo de dois toasts:

```text
Pessoal
Fulano da Silva: Estou bem sim, e você?

Corporativo
Chefe: Conseguiu fazer aquela demanda?
```

Se o serviço não fornecer o contato ou a mensagem, o app usa um resumo como
`1 nova mensagem` / `3 novas mensagens`.

### Configurar

Em **Configurações → Notificações**:

- **Exibir notificações** — liga/desliga tudo.
- **Incluir o nome do contato/grupo na mensagem** — mostra `Contato:` no corpo.
- **Mostrar o conteúdo da mensagem** — se desligado, o corpo vira `Nova mensagem…`.
- **Testar notificação** — dispara um toast de teste.

O botão **🔊 / 🔇** no rodapé da barra lateral (ou `Ctrl+M`) silencia **todas** as contas.

> [!TIP]
> Se os toasts não aparecem, verifique **Assistente de Foco** (Não perturbe) e
> **Configurações → Sistema → Notificações → Nexora**. No Linux, confirme se o servidor de
> notificações do desktop está ativo. O app precisa estar em execução (inclusive minimizado
> na bandeja) para notificar.

## 6. Foto de perfil por conta

A partir da 4.0, cada conta pode ter uma foto em vez das iniciais.

1. Abra **Configurações** (`Ctrl+,`) → **Contas e perfis**.
2. Encontre a conta desejada.
3. Escolha uma das opções:
   - **Enviar imagem…** — selecione um arquivo do computador. A imagem é recortada no
     centro em um quadrado e redimensionada para 256×256 antes de salvar.
   - **Usar foto do WhatsApp** — disponível apenas em contas de WhatsApp: o Nexora lê a foto
     do **próprio perfil** daquela conta no WhatsApp Web.
4. A prévia e a barra lateral são atualizadas.

**Para a captura do WhatsApp funcionar:**

- a conta precisa estar **aberta e carregada** naquele momento;
- o WhatsApp Web precisa ter terminado de carregar a barra lateral (a foto do seu perfil);
- aguarde alguns segundos e clique em **Usar foto do WhatsApp** novamente.

Se a captura falhar, o Nexora mostra uma mensagem e mantém a foto anterior. O upload
manual sempre funciona como alternativa — e é o único caminho nas contas de **Telegram**.

**Remover:** clique em **Remover foto**. A conta volta a mostrar cor + iniciais.

> [!NOTE]
> A foto fica salva como data URL em `accounts.json` (imagem compacta). Isso não envia nada
> para servidores externos.

## 7. Links

### Clique esquerdo (4.0)

Clique normalmente em um link dentro de uma conversa. O Nexora:

1. intercepta o clique antes do JavaScript do serviço;
2. decide o destino:
   - links internos do serviço continuam **dentro** do app;
   - links de conversa de mensageiros abrem na **conta certa do Nexora**;
   - demais URLs abrem no **navegador padrão do Windows**;
3. ao abrir no navegador, localiza a janela, restaura se estiver minimizada e a traz para o
   primeiro plano.

Links do próprio WhatsApp (`wa.me`, `*.whatsapp.com`, `*.whatsapp.net`) e do Telegram
(`t.me`, `telegram.me`, `web.telegram.org`) continuam abrindo **dentro** do app, para não
tirar você da conversa.

### Links de conversa entre serviços

Quando o link é de uma conversa, o Nexora escolhe a conta do serviço correspondente:

| Link recebido | Destino |
|---|---|
| `whatsapp://…`, `wa.me/…`, `api.whatsapp.com/send?phone=…` | conta de **WhatsApp** |
| `tg://…`, `https://t.me/…`, `https://telegram.me/…` | conta de **Telegram** |

A conta ativa é usada quando ela é do serviço certo; caso contrário, a primeira conta
daquele serviço. Sem nenhuma conta do serviço, o link vai para o navegador padrão.

Os deep links do Telegram são convertidos para
`https://web.telegram.org/a/#?tgaddr=…`, preservando usuário, post, convite e parâmetros
suportados (ex.: `?single`, `?comment`, `?start`).

### Menu de contexto

O botão direito → **Abrir link em nova janela** continua funcionando como alternativa. Ele
usa o mesmo caminho de abertura no navegador.

### Se um link não abrir

1. Confirme que existe um **navegador padrão** definido no Windows
   (**Configurações → Aplicativos → Aplicativos padrão**).
2. Teste o mesmo link pelo menu de contexto (botão direito).
3. Veja o log em `%APPDATA%\com.nexora.app\logs\nexora.log` e procure por:
   - `clique em link (shim): …`
   - `link aberto no navegador (ShellExecuteW): …`
   - `foco no navegador (...) ok=true`
4. Se o link abre mas o navegador fica atrás, clique no navegador; alguns navegadores
   ignoram pedidos de primeiro plano feitos por outro processo.

Ao relatar um problema, informe a URL de exemplo (se não for privada), a versão do Nexora
e as linhas relevantes do log.

## 8. Arquivos e downloads

### Arrastar e soltar

Arraste arquivos do Explorador diretamente para a conversa aberta. O Nexora desabilita o
manipulador de drag-and-drop do Tauri e deixa o **HTML5 nativo** do serviço cuidar do envio
— inclusive para múltiplos arquivos.

### Colar imagem de fora (`Ctrl+V`)

Copie uma imagem de um navegador, de outro aplicativo ou faça um print e cole dentro da
conversa com `Ctrl+V`: a imagem é entregue ao campo de mensagem do WhatsApp, Telegram ou
Discord. No **Linux**, o WebKitGTK (versões anteriores à 2.54.1) não expõe imagens do
clipboard no evento `paste` da página; o Nexora lê a imagem diretamente do clipboard GTK
e a entrega ao serviço, sem alterar a colagem de texto (inclusive imagens copiadas do
gerenciador de arquivos ou `<img>` em HTML). Colar uma imagem na janela principal também define
a foto de perfil da conta ativa. Em caso de dúvida, os diagnósticos ficam em
`~/.config/com.nexora.app/logs/nexora.log` (linhas `linux_paste:` / `clipboard_image:`).
No Arch Linux e derivados, instale o pacote nativo `.pkg.tar.zst` com `pacman -U`; veja
[`docs/ARCH.md`](ARCH.md).

### Downloads

Em **Configurações → Downloads**:

- **Pasta de downloads** — vazio usa a pasta padrão do Windows (`Downloads`).
- **Perguntar onde salvar (Salvar como…)** — abre o diálogo do Windows a cada download.
- **Abrir a pasta no Explorador após baixar** — útil para mídias recebidas.

## 9. Bandeja do sistema

O Nexora fica na bandeja ao lado do relógio.

- **Clique esquerdo** no ícone: abre/restaura a janela.
- **Clique direito**: menu com **Abrir Nexora**, **Configurações**, **Silenciar tudo** e
  **Sair**.
- O **tooltip** mostra o total de mensagens não lidas.

Em **Configurações → Geral**:

- **Mostrar ícone na bandeja do sistema** — liga/desliga a bandeja.
- **Ao fechar a janela, minimizar para a bandeja** — o **X** esconde a janela em vez de
  encerrar o app (padrão ligado).
- **Iniciar minimizado na bandeja** — abre direto na bandeja.
- **Iniciar o Nexora junto com o Windows** — autostart no logon.

> [!IMPORTANT]
> Com “fechar para a bandeja” ligado, use **Sair** no menu da bandeja ou **`Ctrl+Q`** para
> encerrar de verdade. Se a bandeja estiver desligada, o **X** encerra o app.

O título da janela mostra `(N) Nexora` quando há não lidas, e cada conta tem seu próprio
contador na barra lateral.

## 10. Aparência e personalização

### Aparência

Em **Configurações → Aparência**:

- **Tema da interface:** Automático (segue o Windows), Claro ou Escuro.
- **Forçar tema escuro nos webviews** (experimental): injeta o tema escuro nos serviços que
  oferecem essa opção.

### Personalização

Em **Configurações → Personalização**:

- **Cor de destaque (accent)** — usada em botões, destaques e foco. Aceita seletor ou HEX.
- **Densidade compacta** — reduz espaçamentos da interface.
- **Barra lateral recolhida por padrão**.
- **Fonte da interface** — família e tamanho (8–24 pt).
- **CSS extra da interface** — aplicado por último no Nexora (equivale ao antigo QSS).
- **CSS/JS nos serviços (global)** — injetado em todas as contas; útil para esconder
  elementos, ajustar fontes ou automatizações simples.
- **Aplicar** — grava e reaplica imediatamente.

> [!WARNING]
> CSS/JS customizado roda dentro da página do serviço, que contém suas mensagens. Use
> apenas código em que você confia, e evite colar scripts de terceiros sem revisar.

### Avançado

Em **Configurações → Avançado**:

- **Habilitar DevTools** — permite `Ctrl+Shift+I` para abrir/fechar o inspetor da conta
  ativa (o do serviço correspondente).
- **Links e protocolos**:
  - **Abrir links `whatsapp://` e `wa.me` em contas do WhatsApp**;
  - **Abrir links `tg://` e `t.me` em contas do Telegram**;
  - desative uma opção para entregar esses links ao navegador padrão.
- **Abrir dados (%APPDATA%)**, **Abrir dados locais (%LOCALAPPDATA%)** e
  **Abrir perfis WebView2** — atalhos para as pastas de dados e de sessões.

### Versão

Em **Configurações → Versão**:

- mostra a **versão atual** do Nexora;
- **Verificar atualizações** consulta os releases oficiais do GitHub manualmente;
- quando há versão nova, exibe as **notas**, um botão **Baixar e instalar** e a **barra de
  progresso**; ao concluir, o app reinicia atualizado;
- **Página de releases** abre `github.com/seerjo0/nexora/releases/latest`;
- a verificação automática roda **uma vez por inicialização** e acende um ponto verde/azul no
  ícone de configurações quando há atualização.

As atualizações são **assinadas digitalmente**; pacotes sem assinatura válida são recusados.
O tema e o idioma dos serviços não mudam durante a atualização.

## 10.1 Temas por ZIP (manual rápido)

Em **Configurações > Personalização > Gerenciador de temas (ZIP)**:

1. Clique em **Selecionar arquivo** e escolha um `.zip`.
2. Clique em **Instalar tema** e informe um nome.
3. Na lista de temas, clique em **Aplicar** (ou selecione o tema). O Nexora aplica o CSS/JS e recarrega as páginas dos perfis automaticamente.
4. Para voltar ao padrão, use **Limpar CSS/tema personalizado** (ou **Restaurar visual padrão**).

**Formato do ZIP** (arquivos na raiz ou dentro de 1 subpasta):

- `app.css` (ou `*-app.css`) — CSS da interface do Nexora.
- `services.css` (ou `*-services.css`) — CSS injetado nas páginas do WhatsApp/Telegram.
- `services.js` (ou `*-services.js`) — JS injetado nas páginas do WhatsApp/Telegram.

Também há um **Editor avançado de HTML** para personalizar a interface do app. Use com cautela e mantenha backup do HTML/CSS antes de alterações grandes.

## 11. Deep links

O Nexora registra os protocolos **`nexora://`**, **`whatsapp://`** e **`tg://`** na primeira
execução. Links de conversa abrem na conta do serviço correspondente, conforme a seção
[Links](#7-links).

Exemplos de WhatsApp (cole na caixa **Executar**, `Win+R`):

```text
whatsapp://send?phone=5511999999999
whatsapp://chat?phone=5511999999999
whatsapp://5511999999999
nexora://5511999999999
```

Exemplos de Telegram:

```text
tg://resolve?domain=telegram
tg://resolve?domain=canal&post=123
tg://join?invite=AbCdEf123456
https://t.me/telegram
https://t.me/canal/123?single
https://t.me/+AbCdEf123456
```

Também são reconhecidos links no formato `wa.me/<número>`,
`api.whatsapp.com/send?phone=<número>`, `t.me/<usuário>` e `telegram.me/<usuário>` quando
passados como argumento.

O número do WhatsApp deve estar em formato internacional, só dígitos (DDI + DDD + número).
Para o Telegram, o usuário não leva `@` nos exemplos acima; o app monta o `tg://resolve`
correspondente.

> [!TIP]
> Se um desses links deve abrir no navegador em vez do app, desligue a opção
> correspondente em **Configurações → Avançado → Links e protocolos**.

## 12. Dados, backup e migração

| Conteúdo | Caminho |
|---|---|
| Contas (serviço, nome, cor, foto, não-lidas) | `%APPDATA%\com.nexora.app\accounts.json` |
| Configurações | `%APPDATA%\com.nexora.app\nexora-settings.json` |
| Logs | `%APPDATA%\com.nexora.app\logs\` |
| Perfis WebView2 (sessões) | `%LOCALAPPDATA%\com.nexora.app\profiles\` |

### Backup

1. Feche o Nexora (**Sair** na bandeja).
2. Copie `accounts.json` e `nexora-settings.json` de `%APPDATA%\com.nexora.app\`.
3. Copie a pasta `%LOCALAPPDATA%\com.nexora.app\profiles\`.

### Restaurar em outro PC

1. Instale o Nexora no novo PC e abra uma vez para criar as pastas.
2. Feche o app.
3. Copie os arquivos e a pasta `profiles` para os mesmos caminhos.
4. Abra o Nexora. As contas e sessões devem reaparecer.

> [!TIP]
> Para um backup só das **configurações e perfis visuais** (sem sessões), basta
> `accounts.json` + `nexora-settings.json`. Nesse caso será necessário fazer login novamente
> (QR code no WhatsApp, número/QR code no Telegram).

### Apagar tudo

Feche o app e apague:

```text
%APPDATA%\com.nexora.app
%LOCALAPPDATA%\com.nexora.app
```

## 13. Atualização e desinstalação

### Atualizar pelo app (OTA)

A partir do 5.1.0, o Nexora se atualiza pelos releases oficiais do GitHub:

1. Ao iniciar, o app verifica **uma vez** se há versão nova. O ponto verde/azul no ícone de
   configurações indica que há atualização.
2. Abra **Configurações → Versão**.
3. Clique em **Verificar atualizações** (a verificação automática já terá rodado).
4. Leia as notas e clique em **Baixar e instalar**. A barra mostra o progresso; ao concluir,
   o Nexora reinicia atualizado.

As atualizações são **assinadas digitalmente** e o app recusa pacotes sem assinatura válida.
Se a verificação falhar, confira a conexão/proxy ou use o método manual abaixo.

> [!NOTE]
> Quem está no **5.0.0** precisa instalar o 5.1.0 manualmente **uma vez**: o 5.0.0 não tinha
> atualizador. Depois disso, o próprio app cuida das versões seguintes.

### Atualizar manualmente (instalador)

1. Baixe o instalador mais recente nas **Releases**.
2. Feche o Nexora (Sair na bandeja).
3. Execute o novo instalador e instale por cima.

Contas, fotos, configurações e sessões são preservadas. Se você usa a versão portátil,
substitua o `nexora.exe` com o app fechado.

### Desinstalar

- **Configurações → Aplicativos → Aplicativos instalados → Nexora → Desinstalar**; ou
- **Configurações → Sistema → Aplicativos instalados**.

A desinstalação remove o programa e os atalhos, mas **mantém os dados** em `%APPDATA%` e
`%LOCALAPPDATA%` para uma futura reinstalação. Para remover tudo, apague as duas pastas
indicadas acima.

## 14. Solução de problemas

### O Windows bloqueou o instalador

Esperado: o binário não é assinado. Clique em **Mais informações → Executar assim mesmo**.
Se preferir, compile você mesmo a partir do código ([BUILD.md](BUILD.md)).

### A janela abre em branco / o serviço não carrega

- Verifique a conexão com a internet.
- Confirme que o **WebView2 Runtime** está instalado
  (`winget install Microsoft.EdgeWebView2Runtime`).
- Teste com `Ctrl+R` para recarregar.
- Veja o log em `%APPDATA%\com.nexora.app\logs\nexora.log`.
- Se usa proxy/VPN, o WebView2 herda as configurações do Windows; teste desativando.
- No Telegram, o acesso a `web.telegram.org` pode ser bloqueado em algumas redes; teste no
  navegador para confirmar.

### “Já existe uma instância” / o atalho não abre uma nova janela

É o comportamento esperado (instância única). O atalho restaura a janela existente — procure
o ícone na **bandeja**. Se o app estiver travado, encerre `nexora.exe` no Gerenciador de
Tarefas e abra de novo.

### Não recebo notificações

1. Confirme que o app está em execução (pode estar na bandeja).
2. **Configurações → Notificações → Testar notificação**.
3. Verifique **Assistente de Foco** / **Não perturbe**.
4. Verifique **Configurações → Sistema → Notificações** e se o Nexora está permitido.
5. Confirme que **Exibir notificações** está ligado e que o app não está silenciado (`🔇`).

### O ícone da bandeja sumiu

- Clique na seta **^** da bandeja para ver ícones ocultos.
- Reinicie o Explorer (`taskkill /f /im explorer.exe && start explorer.exe`) ou o Nexora.
- Confirme que **Mostrar ícone na bandeja** está ligado.

### O link não abre com clique esquerdo

- Confirme que existe navegador padrão definido no Windows.
- Teste pelo botão direito → **Abrir link em nova janela**.
- Alguns links são internos do serviço e abrem dentro do app de propósito.
- Links `tg://` / `t.me` sem conta de Telegram vão para o navegador; crie uma conta ou
  confira **Configurações → Avançado → Links e protocolos**.
- Verifique o log (`clique em link (shim)`, `link aberto no navegador`, `foco no navegador`).
- Se persistir, abra uma issue com a URL de exemplo e o trecho do log.

### O navegador abre, mas fica atrás do Nexora

O Nexora restaura e foca a janela do navegador padrão, mas o Windows pode negar o
primeiro plano em algumas situações. Clique no navegador ou tente novamente. Evite janelas
em Picture-in-Picture, que são ignoradas de propósito.

### “Usar foto do WhatsApp” não encontra a foto

- Abra a conta e aguarde o WhatsApp Web terminar de carregar.
- Role até o topo da lista de conversas para garantir que o cabeçalho do perfil está
  renderizado.
- Tente novamente após alguns segundos.
- Use **Enviar imagem…** como alternativa.

### A foto não aparece na barra lateral

- Feche e abra o Nexora.
- Confirme em **Configurações → Contas e perfis** se a prévia aparece.
- Se a conta foi editada com o app aberto em outra janela, recarregue a lista reiniciando.

### Consumo alto de memória/CPU

Cada conta é um WebView2 completo (processos do Chromium). O consumo cresce com o número de
contas configuradas. Para reduzir:

- evite CSS/JS customizados pesados;
- feche mídias/abas internas do serviço que não usa;
- encerre o app quando não estiver usando (você deixa de receber notificações).

### A atualização não aparece ou falha

- Confirme que está no **5.1.0 ou superior**; o 5.0.0 não tem atualizador.
- Verifique a conexão com a internet e se `github.com` não está bloqueado por proxy/firewall.
- Abra **Configurações → Versão** e clique em **Verificar atualizações**.
- Se a assinatura for inválida, o app recusa o pacote por segurança: baixe novamente das
  **Releases oficiais** e, se persistir, abra uma issue com o log.
- Na versão portátil, prefira substituir o `nexora.exe` manualmente.

### Como enviar um relatório útil

Inclua:

- versão do Nexora (canto da barra lateral ou **Configurações**);
- versão do Windows e do WebView2;
- passos para reproduzir;
- comportamento esperado e obtido;
- trecho do `nexora.log` (e `panic.log`, se existir);
- captura de tela, se possível.

## 12. Busca global Ctrl+K

Pressione **Ctrl+K** para abrir a paleta de busca. Ela lista todas as contas cadastradas,
filtradas pelo nome ou pelo serviço (WhatsApp, Telegram, Discord, Instagram). Use **↑/↓** para
navegar e **Enter** para abrir a conta escolhida. **Esc** fecha a paleta.

A busca usa apenas dados da casca do Nexora (nomes de contas, serviços e não lidas) — nunca
raspa o conteúdo das conversas dentro dos webviews.

## 13. Modo foco

Em **Configurações > Modo foco**, defina um horário de início e término. Durante esse período,
o Nexora suspende notificações nativas (exceto para contas marcadas como exceção). O modo foco
se integra ao silenciar geral (**Ctrl+M**) e mostra um indicador na barra lateral e na bandeja
quando ativo.

## 14. Respostas rápidas

Em **Configurações > Respostas rápidas**, crie modelos de texto (nome + conteúdo). Na conversa
aberta, use a paleta para inserir um modelo no campo de mensagem. O texto fica à sua revisão:
você edita se quiser e clica em **Enviar** manualmente. Nunca há envio automático.

## 15. Sons de notificação

Em **Configurações > Sons**, ative sons distintos por serviço (WhatsApp, Telegram, Discord,
Instagram). Os sons são leves (gerados pelo próprio app, sem arquivos de áudio pesados) e
podem ser desativados individualmente ou totalmente pelo silenciar geral. Eles não tocam
durante o modo foco (salvo contas de exceção).

## 16. Dados, backup e migração

### Backup

Em **Configurações > Backup**, clique em **Exportar configuração**. O arquivo `.zip` contém
configurações, nomes e cores das contas, fotos de perfis e todos os temas instalados.

**Nunca entram no backup:** contas logadas, cookies, tokens, sessões e caches dos webviews
(WebView2 no Windows, WebKitGTK no Linux) e dados de conversas locais. Ao restaurar, as contas
voltam com o mesmo nome e foto, mas você precisa fazer login novamente em cada uma.

### Backup automático agendado (7.0.0)

Em **Configurações > Backup** você pode ativar o **backup automático agendado**, que salva
periodicamente configurações, fotos de perfis e temas (nunca sessões/cookies) reaproveitando o
mesmo formato de exportação. O intervalo é configurável em horas.

### Restaurar em outro PC

1. Instale o Nexora no novo computador.
2. Abra **Configurações > Backup > Importar backup** e selecione o `.zip`.
3. Faça login novamente em cada conta.

### Apagar tudo

Desinstale o app e apague as pastas:
- `%APPDATA%\com.nexora.app` (Windows) ou `~/.local/share/com.nexora.app` (Linux)
- `%LOCALAPPDATA%\com.nexora.app\profiles` (Windows) ou
  `~/.local/share/com.nexora.app/profiles` (Linux)

## 17. Atualização e desinstalação

### Atualizar pelo app (OTA)

O Nexora verifica atualizações ao iniciar. Em **Configurações → Versão**, clique em
**Verificar atualizações**, leia as notas e escolha **Baixar e instalar** ou **Depois**.

### Atualizar manualmente (instalador)

Baixe o instalador mais recente das **Releases oficiais** e execute por cima — seus dados e
configurações são preservados. No Linux, reinstale o `.deb`/`.rpm` mais recente por cima.

### Desinstalar

Use o Painel de Controle (Windows) ou o gerenciador de pacotes (Linux). Para remover todos os
dados, apague as pastas indicadas em “Apagar tudo” acima.

## 18. Solução de problemas

### O Windows bloqueou o instalador

O binário pode não estar assinado digitalmente até que um certificado seja configurado. Clique
em **Mais informações → Executar assim mesmo**. Veja a [política de code
signing](../CODE_SIGNING.md).

### A janela abre em branco / o serviço não carrega

- No Windows, confirme que o **WebView2 Runtime** está instalado.
- No Linux, confirme `libwebkit2gtk-4.1` e rode
  `WEBKIT_DISABLE_DMABUF_RENDERER=1 nexora` se houver problemas com drivers NVIDIA.

### “Já existe uma instância” / o atalho não abre uma nova janela

O Nexora permite uma única instância. Clique no ícone da bandeja para restaurar a janela
existente.

### Não recebo notificações

- Confirme **Configurações → Geral → Mostrar ícone na bandeja** e notificações ativadas.
- Se o **Modo foco** estiver ativo, as notificações ficam suspensas (exceto exceções).
- Use o silenciar geral (**Ctrl+M**) para mutar/desmutar todas as contas.

### O ícone da bandeja sumiu

No GNOME, instale a extensão *AppIndicator and KStatusNotifier Item Support*. KDE, XFCE e
Cinnamon exibem o ícone nativamente.

### O link não abre com clique esquerdo

Verifique **Configurações → Avançado → Links e protocolos**. Links externos sempre abrem no
navegador padrão.

### O navegador abre, mas fica atrás do Nexora

É o comportamento esperado em algumas versões do Windows; traga a janela do navegador para a
frente manualmente.

### “Usar foto do WhatsApp” não encontra a foto

A captura é feita **sob demanda, após o login**, e só em páginas autenticadas. Abra a conta,
aguarde carregar e tente novamente. Você também pode enviar uma imagem do computador.

### A foto não aparece na barra lateral

Confirme que a foto foi salva (menu de contexto da conta → foto do perfil ou upload). Sem foto,
usa cor + iniciais.

### Consumo alto de memória/CPU

Cada conta é um WebView2 completo (processos do Chromium). O consumo cresce com o número de
contas configuradas. Para reduzir:

- evite CSS/JS customizados pesados;
- feche mídias/abas internas do serviço que não usa;
- encerre o app quando não estiver usando (você deixa de receber notificações).

### A atualização não aparece ou falha

- Confirme que está no **5.1.0 ou superior**; o 5.0.0 não tem atualizador.
- Verifique a conexão com a internet e se `github.com` não está bloqueado por proxy/firewall.
- Abra **Configurações → Versão** e clique em **Verificar atualizações**.
- Se a assinatura for inválida, o app recusa o pacote por segurança: baixe novamente das
  **Releases oficiais** e, se persistir, abra uma issue com o log.
- Na versão portátil, prefira substituir o `nexora.exe` manualmente.

### Como enviar um relatório útil

Inclua:

- versão do Nexora (canto da barra lateral ou **Configurações**);
- versão do Windows e do WebView2;
- passos para reproduzir;
- comportamento esperado e obtido;
- trecho do `nexora.log` (e `panic.log`, se existir);
- captura de tela, se possível.

Use o template de bug em
**[Issues](https://github.com/seerjo0/Nexora/issues/new/choose)**. Para falhas de
segurança, **não** abra issue pública: siga [SECURITY.md](../SECURITY.md).
