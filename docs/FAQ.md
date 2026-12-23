# Perguntas frequentes (FAQ)

## O Nexora é o ZapZap?

Não. O Nexora é um **fork não oficial** do [ZapZap](https://github.com/rafatosta/zapzap),
feito para Windows. O código foi **reescrito em Rust + Tauri 2** e ganhou recursos
específicos da plataforma (WebView2 isolado, bandeja, notificações nativas, instalador
NSIS/MSI). O ZapZap original é Python + PyQt6/QtWebEngine e tem foco em Linux.

## É um cliente oficial do WhatsApp ou do Telegram?

Não. O Nexora apenas incorpora o **WhatsApp Web** e o **Telegram Web** em WebViews isolados.
Não é afiliado à Meta, ao WhatsApp ou ao Telegram, e não tem acesso às chaves de criptografia.
O uso de clientes não oficiais pode contrariar os Termos de Serviço de cada serviço — use por
sua conta e risco.

## O Nexora suporta Telegram?

Sim, desde a 5.0.0. Ao criar uma conta, escolha o serviço **Telegram** e faça login com
número de telefone ou QR code na tela do Telegram Web. Contas de WhatsApp e Telegram convivem
na mesma janela e no mesmo limite de contas.

## É gratuito?

Sim. O Nexora é software livre sob **GPL-3.0-or-later**, sem anúncios, assinatura ou
telemetria. Se o projeto for útil, contribua com código, documentação ou relatos de bugs.

## Quantas contas posso usar?

Até **16 contas simultâneas**, somando WhatsApp e Telegram, todas na mesma janela. Cada uma
tem um perfil WebView2 separado (cookies, sessão, cache e storage independentes).

## Preciso instalar o WhatsApp Desktop ou o Telegram Desktop?

Não. O Nexora usa as versões web dos dois serviços. Também não é necessário ter os aplicativos
desktop abertos.

## Preciso de Python, Java ou .NET?

Não. O app é um executável Rust nativo e usa o **WebView2** do Windows (já presente no
Windows 11; o instalador resolve no Windows 10).

## Funciona no Linux ou macOS?

Não há build oficial. O código usa APIs específicas do Windows (bandeja, `ShellExecuteW`,
registro, notificações). Tecnicamente o Tauri é multiplataforma, mas o port exigiria trabalho
dedicado.

## Por que o SmartScreen avisa que o app é perigoso?

Porque o executável **não é assinado digitalmente**. O aviso é esperado para binários novos
sem certificado de assinatura de código. Clique em **Mais informações → Executar assim
mesmo** ou compile você mesmo. Sempre baixe apenas das Releases oficiais do repositório e
confira o SHA-256.

> [!NOTE]
> Isso é diferente da **assinatura das atualizações OTA**: os pacotes de atualização usam uma
> chave minisign do projeto, verificada pelo app. O executável não tem certificado Authenticode
> comercial pago, por isso o SmartScreen ainda pode avisar no primeiro download.

## Por que o Windows Defender acusou `Trojan:Win32/Bearfoos.B!ml`?

O sufixo **`!ml`** indica uma decisão do modelo de **machine learning** do Defender (não uma
assinatura de malware conhecido). Apps **Tauri/Rust sem assinatura de código**, recém-compilados
e com auto-updater, inicialização automática e atalhos se encaixam no padrão que esse modelo
costuma marcar como suspeito — é um falso positivo conhecido upstream
([tauri-apps/tauri#2486](https://github.com/tauri-apps/tauri/issues/2486)), não um comportamento
do Instagram nem das contas conectadas.

**Como conferir se o arquivo é o oficial:**

1. Baixe o instalador/ZIP apenas da [página de Releases](https://github.com/seerjo0/nexora/releases/latest).
2. Compare o SHA-256 com o `SHA256SUMS.txt` da mesma release:
   ```powershell
   Get-FileHash .\Nexora_<versão>_x64-setup.exe -Algorithm SHA256
   ```
3. Se o arquivo for o **updater OTA**, o `nexora.exe` instalado pode diferir do ZIP em 3 bytes
   no marcador de tipo de bundle (`BUNDLE_TYPE_VAR_NSS` → `UNK`); isso é gravado pelo próprio
   updater Tauri e é esperado.

Se o Defender colocou o Nexora em quarentena, abra **Segurança do Windows → Proteção contra
vírus e ameaças → Histórico de proteção → Restaurar** e, se desejar, adicione
`C:\Users\<seu-usuário>\AppData\Local\Nexora` às exclusões. Para ajudar **todos os usuários**,
envie o instalador oficial ao portal gratuito
[Microsoft Defender File Submission](https://www.microsoft.com/en-us/wdsi/filesubmission),
marcando como *false positive* e informando que é um aplicativo Tauri de código aberto.
A longo prazo, a assinatura Authenticode elimina o problema na origem — veja
[docs/RELEASING.md](RELEASING.md#assinatura-de-código-authenticode-recomendado).

## As notificações mostram o conteúdo das mensagens?

Por padrão, sim: o título é o **nome da conta** e o corpo é `Contato: mensagem`. Em
**Configurações → Notificações** você pode ocultar o contato e/ou o conteúdo, deixando apenas
`Nova mensagem…`.

## Por que não recebo notificações com a janela fechada?

O Nexora precisa estar **em execução**, mesmo que minimizado na bandeja, para manter os
serviços web conectados. Verifique também o **Assistente de Foco** do Windows e as permissões
de notificação do app.

## Clicar com o botão esquerdo em um link não abre nada. O que fazer?

Na versão 5.0, links externos abrem no navegador padrão e links de conversa abrem na conta do
serviço certo. Se não abrir:

1. confirme que há um navegador padrão definido no Windows;
2. teste pelo botão direito → **Abrir link em nova janela**;
3. veja o log em `%APPDATA%\com.nexora.app\logs\nexora.log`;
4. abra uma issue com a URL de exemplo e o trecho do log.

Links do próprio WhatsApp (`wa.me`, `*.whatsapp.com`) e do Telegram (`t.me`,
`*.telegram.org`) abrem dentro do app de propósito.

## Um link `tg://` ou `t.me` não abre na conta de Telegram. Por quê?

O Nexora usa a conta ativa se ela for de Telegram; senão, a primeira conta de Telegram. Sem
nenhuma conta do serviço, o link vai para o navegador padrão. Confira também
**Configurações → Avançado → Links e protocolos** e se o protocolo `tg://` está registrado
no Windows (o app registra na primeira execução).

## O navegador abre atrás do Nexora. É normal?

O Nexora restaura e tenta focar a janela do navegador padrão. O Windows pode negar o
primeiro plano em algumas situações (políticas, foco roubado, PiP). Clique no navegador ou
tente novamente.

## “Usar foto do WhatsApp” não funciona. Por quê?

A captura lê a imagem do **seu perfil** no DOM do WhatsApp Web. Ela precisa que a conta
esteja aberta, carregada e com o cabeçalho da barra lateral renderizado. Abra a conta, aguarde
alguns segundos e tente de novo. Se o WhatsApp mudar o layout, o seletor pode precisar de
atualização — use **Enviar imagem…** como alternativa.

## Onde ficam meus dados? O app envia algo para vocês?

Nada é enviado para servidores do projeto (não há telemetria). Os dados ficam em:

- `%APPDATA%\com.nexora.app\` — contas, configurações e logs;
- `%LOCALAPPDATA%\com.nexora.app\profiles\` — perfis WebView2 (sessões).

As mensagens trafegam diretamente entre o WebView2 e os servidores de cada serviço (WhatsApp
ou Telegram).

## Como faço backup ou mudo de PC?

Feche o app e copie `accounts.json`, `nexora-settings.json` e a pasta `profiles`. No novo
PC, instale o Nexora, abra uma vez, feche e copie os arquivos para os mesmos caminhos. Veja
o [tutorial](TUTORIAL.md#12-dados-backup-e-migração).

## Desinstalar apaga minhas conversas?

A desinstalação remove o programa, mas **mantém** `%APPDATA%\com.nexora.app` e
`%LOCALAPPDATA%\com.nexora.app` para uma futura reinstalação. Para apagar tudo, remova essas
duas pastas manualmente.

## Como o Nexora se atualiza?

Desde o 5.1.0 há **atualização OTA**: o app consulta os releases oficiais do GitHub uma vez ao
iniciar e mostra um ponto no ícone de configurações quando há versão nova. Em
**Configurações → Versão** você pode verificar manualmente, ler as notas e baixar/instalar. As
atualizações são assinadas digitalmente.

Quem está no **5.0.0** precisa instalar o 5.1.0 manualmente uma vez; depois disso o próprio app
cuida das próximas versões.

## Atualizar por cima perde as contas?

Não. O instalador e a atualização OTA preservam contas, fotos, configurações e sessões. Ainda
assim, faça backup de `accounts.json` antes de atualizações grandes.

## Posso usar a versão portátil?

Sim. Ela não cria atalhos nem entrada de desinstalação, mas o app registra os protocolos
`whatsapp://`, `tg://` e `nexora://` na primeira execução. Para integração completa com o
Windows, prefira o instalador. Os dados são os mesmos.

## O app consome muita memória. É normal?

Cada conta é um WebView2 completo (processos do Chromium). O consumo cresce com o número de
contas configuradas e tende a aumentar com o uso; evite CSS/JS pesados.

## Como habilitar o DevTools?

**Configurações → Avançado → Habilitar DevTools**. Depois use `Ctrl+Shift+I` para abrir ou
fechar o inspetor da conta ativa. Use apenas para depuração; não cole scripts de terceiros sem
revisar.

## Como reporto um bug ou uma falha de segurança?

- Bug/feature: use os templates em
  [Issues](https://github.com/seerjo0/Nexora/issues/new/choose).
- Vulnerabilidade: **não** abra issue pública; siga [SECURITY.md](../SECURITY.md).

Inclua versão do Nexora, versão do Windows/WebView2, passos, resultado esperado/obtido e o
log.

## Posso contribuir? Como?

Sim! Leia [CONTRIBUTING.md](../CONTRIBUTING.md). Código, traduções, documentação e testes são
bem-vindos. O projeto é GPL-3.0: contribuições são incorporadas sob a mesma licença.

## O ícone e o nome “Nexora” podem ser usados?

O código é GPL-3.0, mas o nome e o ícone identificam este projeto. Se você criar um fork,
deixe claro que é um fork e não o projeto oficial. “WhatsApp” e “Meta” pertencem à Meta
Platforms, Inc.; “Telegram” pertence à Telegram FZ-LLC.
