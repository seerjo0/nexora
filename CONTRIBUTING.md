# Como contribuir

Obrigado por querer ajudar o **Nexora**! Este projeto é um fork livre (GPL-3.0) e aceita
contribuições de código, documentação, traduções, testes e relatos de bugs.

Ao participar, você concorda em seguir o [Código de Conduta](CODE_OF_CONDUCT.md).

## Formas de contribuir

- **Relatar bugs** com passos claros e logs.
- **Sugerir recursos** com o problema que resolvem.
- **Melhorar a documentação** (português e inglês).
- **Traduzir** textos e revisar a redação.
- **Corrigir código** ou implementar recursos aprovados.
- **Testar** builds em versões diferentes do Windows/WebView2.

## Antes de abrir uma issue

1. Leia o [FAQ](docs/FAQ.md) e o [tutorial](docs/TUTORIAL.md).
2. Procure issues existentes (abertas e fechadas).
3. Confirme que está na versão mais recente.
4. **Remova dados sensíveis** dos logs: números de telefone, nomes de contatos, QR codes,
   tokens e conteúdo de conversas.

Use os templates:

- [Bug report](https://github.com/seerjo0/Nexora/issues/new?template=bug_report.yml)
- [Feature request](https://github.com/seerjo0/Nexora/issues/new?template=feature_request.yml)

Para vulnerabilidades, **não** abra issue pública: siga [SECURITY.md](SECURITY.md).

## Ambiente de desenvolvimento

Siga [docs/BUILD.md](docs/BUILD.md). Resumo:

```powershell
git clone https://github.com/seerjo0/Nexora.git
cd Nexora
npm ci
npm run tauri dev
```

Requisitos: Windows 10/11 x64, Rust MSVC, Visual Studio 2022 Build Tools (workload C++),
Node.js 18+ e WebView2.

## Fluxo de contribuição

1. Faça um fork do repositório.
2. Crie uma branch descritiva a partir de `main`:
   - `fix/links-clique-esquerdo`
   - `feat/foto-por-conta`
   - `docs/tutorial-instalacao`
3. Faça mudanças pequenas e focadas (um assunto por PR).
4. Rode as verificações locais.
5. Abra um Pull Request descrevendo o problema, a solução e como testou.
6. Responda aos comentários da revisão.

### Commits

Use mensagens curtas e no imperativo, em português ou inglês:

```text
fix: abrir links externos no clique esquerdo
feat: foto de perfil por conta
docs: detalhar instalação silenciosa
```

Evite commits gigantes que misturam refatoração, formatação e correção.

## Padrões de código

### Rust (`src-tauri/`)

- `cargo fmt` antes de enviar.
- `cargo check` precisa passar.
- Prefira `Result<_, String>` nos comandos Tauri, seguindo o padrão existente.
- Não bloqueie a main thread: `add_child` e operações de janela devem rodar fora dela.
- Novas dependências exigem justificativa no PR (tamanho, manutenção, licença).
- Comentários explicam **por que**, não o óbvio.

### JavaScript/HTML/CSS (`src/`)

- JavaScript puro (ES modules), sem framework e sem bundler.
- Mantenha o estilo existente (2 espaços, aspas duplas, ponto e vírgula).
- Prefira `textContent` a `innerHTML` para dados de usuário.
- Evite dependências novas no frontend.
- Valide com `node --check src/main.js`.

### Documentação

- Português claro e direto; inglês no `README.en.md`.
- Use caminhos reais e comandos testados.
- Atualize `CHANGELOG.md` quando a mudança for visível ao usuário.
- Se mudar a versão, siga [docs/RELEASING.md](docs/RELEASING.md).

## Testes

Não há suíte automatizada de UI. Antes de abrir o PR:

```powershell
node --check src/main.js
cd src-tauri
cargo fmt --check
cargo check
```

Teste manualmente o que sua mudança afeta. O checklist completo está em
[docs/BUILD.md](docs/BUILD.md#testes-manuais-checklist). No mínimo:

- abrir o app e alternar entre duas contas;
- notificação de teste;
- fechar para a bandeja e restaurar;
- link externo no clique esquerdo;
- persistência após reiniciar.

Se o seu PR mexe em links/notificações/avatar, inclua no PR o trecho relevante de
`%APPDATA%\com.nexora.app\logs\nexora.log`.

## Licença das contribuições

O Nexora é distribuído sob **GPL-3.0-or-later**. Ao enviar um PR, você concorda que sua
contribuição seja licenciada sob os mesmos termos e que você tem o direito de contribuí-la.
Não inclua código de terceiros com licença incompatível.

## Escopo e prioridades

Antes de implementar um recurso grande, abra uma issue para discutir. O projeto prioriza:

1. estabilidade e segurança;
2. paridade com o uso diário do WhatsApp Web e do Telegram Web;
3. experiência nativa no Windows;
4. documentação e acessibilidade.

Recursos que dependem de engenharia reversa agressiva, automação de mensagens em massa ou
violação dos Termos de Serviço de qualquer um dos serviços não serão aceitos.

## Dúvidas

Abra uma issue de discussão ou comente no PR. Seja paciente: o projeto é mantido por
voluntários.
