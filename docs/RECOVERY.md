# Recuperação de mensagens apagadas

Módulo do Nexora **exclusivo para WhatsApp Web** que preserva mensagens de texto
enquanto estão visíveis na conversa e permite consultar o conteúdo depois que a
mensagem é apagada. Discord, Telegram e Instagram não possuem recuperação.

## Como ver uma mensagem recuperada

Com a recuperação ativada (**Configurações > Recuperação > Ativar recuperação de
mensagens apagadas**), toda mensagem apagada no WhatsApp Web passa a mostrar uma
setinha **「↳ Recuperar mensagem」** ao lado do aviso de apagamento.

Ao clicar nessa setinha, o Nexora procura a cópia preservada localmente e abre,
**no mesmo balão e embaixo do aviso**, um bloco separado por uma divisória
**「Mensagem Apagada」** com o texto original (e remetente/horário, quando
disponíveis). Clicar em **「↴ Ocultar mensagem」** esconde o bloco novamente.
Quando não há cópia local, o bloco informa「Sem cópia local desta mensagem」em
vez de inventar conteúdo.

> A mensagem precisa ter sido **vista no Nexora com a recuperação ativada antes
> de ser apagada**. O Nexora não acessa o histórico dos servidores do WhatsApp.
> O histórico completo também pode ser consultado em
> **Configurações > Recuperação > Histórico** (com filtro, exportação JSON e limpeza).

## Como funciona

1. Um **shim JavaScript** é injetado nas janelas de conta ANTES dos scripts do
   serviço (`initialization_script` do Tauri). Ele observa o DOM da conversa,
   captura o texto das mensagens enquanto estão visíveis, detecta a substituição
   por aviso de exclusão e decora balões apagados com a setinha de recuperação.
2. Cada captura/exclusão/consulta é enviada ao backend Rust pelo **canal
   `document.title`** (mesmo padrão usado por notificações e avatares), com
   marcador `\u2063WR\u2063`.
3. O Rust grava cada mensagem em um arquivo local por conta:
   `%APPDATA%\com.nexora.app\recovery\<conta>.json` (Windows) ou
   `~/.local/share/com.nexora.app/recovery/<conta>.json` (Linux).
4. No clique da setinha, `handle_recovery_lookup` correlaciona a conversa,
   direção, horário e remetente com as cópias locais (`state = "recovered"`),
   devolve o texto ao webview e o shim renderiza o painel com a divisória
   「Mensagem Apagada」. Se a exclusão for detectada ao vivo e o nó da mensagem
   ainda existir, o painel é exibido automaticamente.
5. O painel **Configurações > Recuperação** exibe estatísticas, histórico com
   busca, exportação (JSON) e limpeza.

## Privacidade

- O histórico é armazenado **somente localmente** no computador do usuário.
- Nunca é enviado a servidores externos e nunca entra no backup de configuração
  do Nexora por padrão.
- Só texto nesta versão; mídia (imagens, áudio, vídeo, documentos) fica para
  uma próxima etapa.
- O módulo é **desativado por padrão** e só captura quando o usuário o ativa.

## Configurações (Configurações > Recuperação)

| Opção | Padrão | Descrição |
|-------|--------|-----------|
| Ativar recuperação | desativado | Liga/desliga a captura e a setinha em todas as contas abertas. |
| Capturar texto | ativado | Preserva o texto das mensagens enquanto estão visíveis. |
| Anotação inline | ativado | Mostra a setinha「Recuperar mensagem」e permite abrir o painel「Mensagem Apagada」. |
| Retenção (dias) | 30 | Registros mais antigos que isso são removidos automaticamente. |
| Limite de armazenamento | 10 MB | Tamanho máximo do histórico por conjunto de contas. |

## Arquivos afetados

- `src-tauri/src/lib.rs`: `Settings` (campos `deleted_recovery_*`), comandos
  `recovery_stats`, `recovery_list`, `recovery_export`, `recovery_clear`,
  `recovery_cleanup`, `set_settings`, `set_recovery_enabled_in_webviews`,
  `RECOVERY_MARK`, `parse_recovery_title`, `handle_recovery_event`,
  `handle_recovery_lookup`, `recovery_render_js`, `recovery_shim_js`,
  `initialization_script(recovery_shim_js(...))`.
- `src/main.js`: sincronização de campos, bindings, painel de histórico,
  exportar/limpar, listener `recovery-updated`, botão `#apply-mods`.
- `src/index.html`: aba "Recuperação" e painel de configuração/histórico.
- `src/styles.css`: estilos do painel de recuperação.
- `docs/RECOVERY.md`: este documento.
- `CHANGELOG.md`: entradas de versão.

## Riscos conhecidos

- Seletores do WhatsApp Web podem mudar a qualquer momento, o que pode impedir
  a captura, a detecção de exclusão ou a decoração da setinha. Falha isolada:
  não gera falsas recuperações.
- Mensagens apagadas **antes** de o módulo ser ativado não podem ser recuperadas.
- O canal `document.title` tem limite de tamanho; textos longos são truncados
  com segurança (máx. 1200 caracteres).
- A exibição inline depende da estrutura do DOM do WhatsApp Web; o histórico no
  Nexora continua funcionando mesmo se o overlay falhar.
- Testes de WhatsApp exigem sessão real conectada.

## Validação

- `node --check src/main.js`
- `node --check` no `RECOVERY_SHIM_TEMPLATE` (com placeholders resolvidos)
- `cargo fmt --check`
- `cargo check --quiet`
- Teste manual com sessão real: ativar recuperação, abrir uma conversa, apagar
  uma mensagem do remetente, clicar em「Recuperar mensagem」e conferir o bloco
  com a divisória「Mensagem Apagada」+ histórico.
