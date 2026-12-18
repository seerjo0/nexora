# Recuperação de mensagens apagadas

Módulo do Nexora que preserva mensagens de texto enviadas/recebidas nos serviços
conectados (WhatsApp Web e Telegram Web) e detecta quando elas são apagadas pelo
remetente, permitindo restaurar ou visualizar o conteúdo preservado.

## Como funciona

1. Um **shim JavaScript** é injetado nas janelas de conta ANTES dos scripts do
   serviço (`initialization_script` do Tauri). Ele observa o DOM da conversa,
   captura o texto das mensagens enquanto estão visíveis e detecta quando uma
   mensagem conhecida desaparece ou é substituída por um aviso de exclusão.
2. Cada captura/exclusão é enviada ao backend Rust pelo **canal `document.title`**
   (mesmo padrão usado por notificações e avatares), com marcador `\u2063WR\u2063`.
3. O Rust grava cada mensagem em um arquivo local por conta:
   `%LOCALAPPDATA%\com.nexora.app\recovery\<conta>.json` (Windows) ou
   `~/.local/share/com.nexora.app/recovery/<conta>.json` (Linux).
4. Quando uma exclusão é correlacionada com uma cópia local, o conteúdo é
   devolvido ao webview e exibido como anotação inline na mensagem apagada.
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
| Ativar recuperação | desativado | Liga/desliga o observador em todas as contas abertas. |
| Capturar texto | ativado | Preserva o texto das mensagens enquanto estão visíveis. |
| Anotação inline | ativado | Mostra um aviso na mensagem apagada quando o conteúdo for recuperado. |
| Retenção (dias) | 30 | Registros mais antigos que isso são removidos automaticamente. |
| Limite de armazenamento | 10 MB | Tamanho máximo do histórico por conjunto de contas. |

## Arquivos afetados

- `src-tauri/src/lib.rs`: `Settings` (novos campos `deleted_recovery_*`), comandos
  `recovery_stats`, `recovery_list`, `recovery_export`, `recovery_clear`,
  `recovery_cleanup`, `set_settings`, `set_recovery_enabled_in_webviews`,
  `RECOVERY_MARK`, `parse_recovery_title`, `handle_recovery_event`,
  `recovery_shim_js`, `initialization_script(recovery_shim_js(...))`.
- `src/main.js`: sincronização de campos, bindings, painel de histórico,
  exportar/limpar, listener `recovery-updated`, botão `#apply-mods`.
- `src/index.html`: aba "Recuperação" e painel de configuração/histórico.
- `src/styles.css`: estilos do painel de recuperação.
- `docs/RECOVERY.md`: este documento.
- `CHANGELOG.md`: entradas em "[Não lançado]".

## Riscos conhecidos

- Seletores do WhatsApp Web / Telegram Web podem mudar a qualquer momento, o que
  pode impedir a captura ou a detecção de exclusão. Falha isolada: não gera
  falsas recuperações.
- Mensagens apagadas **antes** de o módulo ser ativado não podem ser recuperadas.
- O canal `document.title` tem limite de tamanho; textos longos são truncados
  com segurança (máx. 1200 caracteres).
- A anotação inline depende da estrutura do DOM do serviço; o histórico no
  Nexora continua funcionando mesmo se o overlay falhar.
- Testes de WhatsApp exigem sessão real conectada.

## Validação

- `node --check src/main.js`
- `cargo fmt --check`
- `cargo check --quiet`
- Teste manual com sessão real: ativar recuperação, trocar de conversa, apagar
  uma mensagem do remetente e conferir a anotação inline + histórico.
