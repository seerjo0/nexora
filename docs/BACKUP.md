# Backup e restauração — Nexora

O Nexora pode exportar e importar um arquivo `.zip` com sua configuração. O objetivo é permitir trocar de computador ou reinstalar o app sem perder personalizações — **sem carregar sessões de contas**.

## O que entra no backup

- Configurações gerais, aparência, notificações, downloads, links/protocolos e mods ativos
- Cor de destaque, densidade compacta, barra lateral recolhida e tamanho da fonte
- Nomes, cores, serviço, zoom, CSS/JS personalizado e **fotos de perfis** das contas
- **Todos os temas instalados** (`app.css`, `services.css`, `services.js`, `app.html`)
- Tema ativo e HTML da interface aplicado pelo tema

## O que **nunca** entra no backup

- Contas logadas / autenticação
- Cookies, tokens, sessões e caches dos webviews (WebView2 no Windows, WebKitGTK no Linux)
- Dados de conversas locais

Ao restaurar, as contas aparecem com o mesmo nome e foto, mas **você precisa fazer login novamente** em cada uma.

## Como exportar

1. Abra **Configurações > Backup**.
2. Clique em **Exportar configuração**.
3. Escolha onde salvar (o nome sugerido é `nexora-backup-AAAA-MM-DD-HHMMSS.zip`).
4. O status mostra o caminho do arquivo e quantas contas, fotos e temas foram incluídos.

## Como importar

1. Abra **Configurações > Backup**.
2. Clique em **Importar backup** e selecione o `.zip`.
3. Confirme a substituição das configurações atuais.
4. O Nexora restaura configurações, fotos e temas e atualiza a interface.
5. Faça login novamente em cada conta.

## Backup automático agendado (7.0.0)

O Nexora pode fazer backups automáticos periódicos de **configurações, fotos de perfis e
temas** (nunca sessões/cookies), reaproveitando o mesmo formato de exportação acima.

1. Abra **Configurações > Backup**.
2. Ative **Backup automático agendado**.
3. Defina o intervalo em horas (mínimo 1, máximo 8760 — um ano).
4. O backup é salvo automaticamente na pasta de dados do app com carimbo de data/hora.

O agendamento roda em segundo plano e não interrompe o uso do app. Restaure a qualquer momento
em **Configurações > Backup > Importar backup**.

## Formato do arquivo

```text
nexora-backup-AAAA-MM-DD-HHMMSS.zip
├── manifest.json        # formato, versão, data, versão do app e o que foi incluído
├── settings.json        # todas as configurações do app
├── accounts-meta.json   # metadados das contas (sem sessão) + fotos em data URL
└── themes/
    ├── hyrule/
    │   ├── app.css
    │   ├── services.css
    │   ├── services.js
    │   └── app.html
    └── outro-tema/
        └── app.css
```

O `manifest.json` usa `"format": "nexora-backup"` e `"version": 1`. Backups manuais sem manifesto também são aceitos, desde que contenham `settings.json` e `accounts-meta.json` (ou `accounts.json`).

## Boas práticas

- Guarde o backup em local seguro: ele contém fotos de perfil e configurações pessoais.
- Exporte um backup antes de atualizar o app ou testar temas novos.
- Para migrar para outro computador, instale o Nexora, restaure o backup e faça login nas contas.
- Temas restaurados são mesclados com os já instalados; temas com o mesmo nome são substituídos.

## Perguntas frequentes

**O backup restaura minhas conversas?** Não. Conversas ficam nos perfis isolados dos serviços e não são exportadas.

**Por que preciso fazer login de novo?** Porque sessões e cookies são deliberadamente excluídos — isso evita expor credenciais em um arquivo que pode ser compartilhado.

**Posso usar o backup em outra versão do Nexora?** Sim, desde que a versão seja 6.1.0 ou superior. Configurações desconhecidas são ignoradas com segurança.

**O backup substitui meus temas atuais?** Temas com o mesmo nome são sobrescritos; os demais permanecem instalados.
