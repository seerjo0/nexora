# Instalação, atualização e desinstalação

Guia específico de instalação do **Nexora 5.2.0** no Windows. Para o uso do dia a dia, veja
o [tutorial](TUTORIAL.md).

## Requisitos

| Item | Requisito |
|---|---|
| Sistema | Windows 10 ou 11, **x64** |
| WebView2 | Runtime do Microsoft Edge WebView2 (já incluso no Windows 11) |
| Espaço em disco | ~120 MB (programa + perfis podem crescer com o uso) |
| Internet | Necessária para o WhatsApp Web, o Telegram Web e o bootstrapper do WebView2 |
| Administrador | **Não** é necessário para o instalador NSIS (instalação por usuário) |

O Nexora **não** requer Python, Java, .NET adicional ou runtime próprio: usa o WebView2 do
sistema e um executável Rust nativo.

## Baixar

Abra **[Releases](https://github.com/seerjo0/Nexora/releases/latest)** e escolha um asset:

| Asset | Quando usar |
|---|---|
| `Nexora_5.2.0_x64-setup.exe` | **Recomendado.** Instalador NSIS, por usuário, com atalhos |
| `Nexora_5.2.0_x64_pt-BR.msi` | Implantação corporativa / GPO (interface em português) |
| `Nexora_5.2.0_x64_en-US.msi` | Implantação corporativa / GPO (interface em inglês) |
| `Nexora_5.2.0_x64-portable.zip` | Executar sem instalar (quando publicado) |
| `SHA256SUMS.txt` | Conferir a integridade dos downloads |

> [!NOTE]
> Os nomes exatos dos assets seguem a versão publicada (por exemplo, `5.2.0`). O formato é
> sempre `Nexora_<versão>_x64-...`.

### Conferir o download (opcional)

No PowerShell, na pasta do arquivo:

```powershell
Get-FileHash .\Nexora_5.2.0_x64-setup.exe -Algorithm SHA256
```

Compare com a linha correspondente em `SHA256SUMS.txt`.

## Instalação com NSIS (recomendada)

1. Feche qualquer instância do Nexora (inclusive na bandeja: **Sair**).
2. Execute `Nexora_5.2.0_x64-setup.exe`.
3. Se o **SmartScreen** aparecer:
   - clique em **Mais informações**;
   - clique em **Executar assim mesmo**.
   O aviso aparece porque o executável **não é assinado digitalmente** — não porque o
   arquivo seja necessariamente malicioso.
4. Siga o assistente. A instalação é **por usuário** e não pede UAC; por padrão o programa
   vai para `%LOCALAPPDATA%\Nexora`.
5. Ao final, abra o Nexora pelo atalho do Menu Iniciar.

O instalador:

- cria atalhos no Menu Iniciar (pasta **Nexora**);
- instala o **WebView2** via bootstrapper, se necessário;
- permite **atualizar por cima** de uma versão anterior, preservando os dados;
- inclui ícones próprios de instalador/desinstalador e limpa o cache de ícones do Windows.

### Instalação silenciosa

Para scripts ou implantação:

```bat
Nexora_5.2.0_x64-setup.exe /S /D=C:\Apps\Nexora
```

Regras do NSIS:

- `/S` = silencioso (sem interface).
- `/D=` define o diretório e **precisa ser o último argumento**.
- **Não** use aspas no caminho, mesmo com espaços: `/D=C:\Minha Pasta\Nexora`.
- O caminho deve ser absoluto.

Exemplo em PowerShell:

```powershell
Start-Process .\Nexora_5.2.0_x64-setup.exe `
  -ArgumentList '/S','/D=C:\Apps\Nexora' -Wait
```

### Instalação com MSI

Use os MSI para ambientes gerenciados:

```bat
msiexec /i Nexora_5.2.0_x64_pt-BR.msi /qn
```

Dependendo da política do Windows, o MSI pode solicitar elevação. Para desinstalar:

```bat
msiexec /x Nexora_5.2.0_x64_pt-BR.msi /qn
```

## Versão portátil

O ZIP portátil contém `nexora.exe` e pode ser extraído em qualquer pasta.

1. Extraia o ZIP (ex.: `C:\Apps\Nexora-portable`).
2. Execute `nexora.exe`.

Limitações da versão portátil:

- não cria atalhos nem entrada de desinstalação;
- os protocolos `whatsapp://`, `tg://` e `nexora://` são registrados pelo **próprio app** na
  primeira execução, então funcionam também na versão portátil;
- a atualização OTA é pensada para a instalação NSIS; na versão portátil, substitua o
  `nexora.exe` manualmente com o app fechado (ou instale o NSIS para receber OTA);
- os dados continuam em `%APPDATA%\com.nexora.app` e `%LOCALAPPDATA%\com.nexora.app`.

Para integração completa com o Windows, prefira o instalador.

## Primeiro acesso

1. Abra o Nexora. A conta **Pessoal** (WhatsApp) é criada e o WhatsApp Web carrega.
2. No celular: **WhatsApp → Dispositivos conectados → Conectar dispositivo**.
3. Escaneie o QR code.
4. Adicione outras contas com **＋** / `Ctrl+N` (até 8). Para Telegram, escolha **Telegram**
   no campo **Serviço** e faça login no Telegram Web.

Detalhes em [TUTORIAL.md](TUTORIAL.md#2-primeiro-acesso).

## Atualização

### Pelo próprio app (OTA, recomendado)

A partir do 5.1.0, o Nexora se atualiza pelos **releases oficiais do GitHub**:

1. Ao iniciar, o app verifica **uma vez** se há uma versão nova. Quando existe, um ponto
   verde/azul aparece no ícone de configurações.
2. Abra **Configurações → Versão**.
3. Clique em **Verificar atualizações** (ou aguarde a verificação automática).
4. Se houver versão nova, leia as notas e clique em **Baixar e instalar**.
5. O download mostra o progresso; ao concluir, o app reinicia já atualizado.

As atualizações são **assinadas digitalmente** (minisign) e o app recusa pacotes sem
assinatura válida. O endpoint usado é
`https://github.com/seerjo0/nexora/releases/latest/download/latest.json`.

> [!NOTE]
> Quem está no **5.0.0** precisa instalar o 5.1.0 manualmente **uma vez**, porque o 5.0.0 não
> tinha atualizador. Depois disso, as versões seguintes chegam pelo app.

### Manual (instalador)

1. Baixe o instalador da versão nova.
2. Feche o Nexora (**Sair** na bandeja ou `Ctrl+Q`).
3. Execute o instalador e instale por cima.

Contas, fotos, configurações e perfis WebView2 são mantidos. Recomenda-se fazer backup de
`accounts.json` antes de atualizações grandes (veja
[TUTORIAL.md](TUTORIAL.md#12-dados-backup-e-migração)).

> [!TIP]
> Se o Explorer continuar mostrando o ícone antigo após uma atualização, o instalador
> dispara `SHChangeNotify` para atualizar o cache. Em casos teimosos, reinicie o Explorer.

## Desinstalação

### Pelo Windows

**Configurações → Aplicativos → Aplicativos instalados → Nexora → Desinstalar**.

Ou, no Painel de Controle, **Programas e Recursos**.

### Silenciosa (NSIS)

```bat
"%LOCALAPPDATA%\Nexora\uninstall.exe" /S
```

### O que é removido

- executável e arquivos do programa;
- atalhos do Menu Iniciar e entrada de desinstalação.

Registros criados pelo próprio app (protocolos `whatsapp://`, `tg://` e `nexora://`, além da
entrada de autostart) podem permanecer no `HKCU`; para removê-los, desligue o autostart nas
configurações antes de desinstalar ou apague as chaves manualmente.

### O que é mantido

Os **dados do usuário** são preservados de propósito:

```text
%APPDATA%\com.nexora.app\          (contas, configurações, logs)
%LOCALAPPDATA%\com.nexora.app\     (perfis WebView2 / sessões)
```

Para remover tudo depois de desinstalar:

```powershell
Remove-Item "$env:APPDATA\com.nexora.app" -Recurse -Force
Remove-Item "$env:LOCALAPPDATA\com.nexora.app" -Recurse -Force
```

> [!WARNING]
> Apagar `%LOCALAPPDATA%\com.nexora.app\profiles` encerra as sessões: será preciso fazer
> login novamente em todas as contas.

## Problemas de instalação

| Sintoma | Causa provável | Solução |
|---|---|---|
| SmartScreen bloqueia | executável sem assinatura de código | **Mais informações → Executar assim mesmo** |
| “WebView2 Runtime não encontrado” | runtime ausente e bootstrapper sem internet | instale `winget install Microsoft.EdgeWebView2Runtime` e rode de novo |
| Instalador não inicia | download incompleto / antivírus | confira o SHA-256, baixe de novo, libere no antivírus |
| App abre em branco | WebView2/proxy/rede | veja [TUTORIAL.md](TUTORIAL.md#a-janela-abre-em-branco--o-serviço-não-carrega) |
| “Já existe uma instância” | instância única | abra pela bandeja ou encerre `nexora.exe` |
| Instalação silenciosa ignorou a pasta | `/D=` não era o último argumento ou tinha aspas | use `/S /D=C:\Pasta\Sem\Espacos` ou sem aspas |

Se precisar de ajuda, abra uma issue com a versão do Windows, a versão do Nexora e o log
indicado em [TUTORIAL.md](TUTORIAL.md#como-enviar-um-relatório-útil).
