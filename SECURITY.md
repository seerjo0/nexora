# Política de segurança

## Versões suportadas

| Versão | Suporte |
|---|---|
| 5.1.x | ✅ correções de segurança |
| 5.0.x | ✅ correções de segurança |
| 4.0.x e anteriores | ❌ sem suporte; atualize |

Sempre use a versão mais recente publicada em
[Releases](https://github.com/seerjo0/Nexora/releases).

## Como relatar uma vulnerabilidade

**Não abra uma issue pública para vulnerabilidades.**

Use o canal privado do GitHub:

➡️ **[Reportar vulnerabilidade (Security Advisory)](https://github.com/seerjo0/Nexora/security/advisories/new)**

Inclua, se possível:

- descrição do problema e impacto;
- versão do Nexora, Windows e WebView2;
- passos para reproduzir (PoC mínimo);
- arquivos/linhas afetadas;
- sugestão de correção, se tiver;
- se deseja crédito público (nome/handle) na divulgação.

**Nunca envie** dados reais de terceiros: números de telefone, QR codes de pareamento,
tokens de sessão, conteúdo de conversas ou arquivos de perfil. Anonimize capturas e logs.

### O que esperar

- Confirmação de recebimento em até **7 dias** (melhor esforço).
- Avaliação inicial e classificação em até **14 dias**.
- Atualizações durante a correção.
- Divulgação coordenada após a correção, com crédito se autorizado.

Este é um projeto de voluntários: os prazos são estimativas, não um SLA contratual.

## Escopo

São consideradas vulnerabilidades:

- execução de código ou comandos a partir de links/argumentos manipulados;
- bypass do isolamento entre contas (vazamento de cookies/sessão/storage entre perfis);
- injeção de HTML/JS no frontend do Nexora por dados controlados pelo atacante;
- exposição de dados locais sensíveis por permissões indevidas;
- falhas no instalador/atualizador que permitam substituição de binários ou bypass da
  verificação de assinatura das atualizações;
- escalada de privilégio no Windows causada pelo app.

## Fora de escopo

- **Banimento ou restrição de conta pelo WhatsApp/Meta ou pelo Telegram** pelo uso de
  cliente não oficial.
- Falhas nos servidores ou nos aplicativos do WhatsApp/Meta ou do Telegram — reporte aos
  respectivos provedores.
- Avisos do SmartScreen por ausência de assinatura de código.
- Ataques que exigem acesso físico/administrador à máquina já comprometida.
- Engenharia social, phishing ou conteúdo de terceiros.
- Vulnerabilidades em dependências de terceiros sem impacto demonstrável no Nexora
  (reporte também ao projeto upstream).
- “Achar” que o app é inseguro por usar versões web: ele não tem acesso às chaves de
  criptografia, que ficam nos próprios serviços.

## Boas práticas para usuários

- Baixe somente das **Releases oficiais** e confira o `SHA256SUMS.txt`.
- Use o atualizador do próprio app: as atualizações OTA são **assinadas** e verificadas antes
  da instalação; não instale pacotes de atualização de fontes desconhecidas.
- Mantenha Windows e WebView2 atualizados.
- Não cole CSS/JS de terceiros em **Personalização** sem revisar: esse código roda no contexto
  da página do serviço.
- Proteja sua conta do Windows; os dados locais ficam em `%APPDATA%`/`%LOCALAPPDATA%`.
- Em caso de dispositivo perdido, revogue a sessão em **WhatsApp → Dispositivos conectados**
  e/ou **Telegram → Dispositivos**.

## Divulgação responsável

Pedimos que você:

- dê tempo razoável para a correção antes de publicar detalhes;
- não explore a falha além do necessário para demonstrar o problema;
- não acesse dados de outras pessoas;
- não cause indisponibilidade.

Não tomaremos medidas legais contra pesquisadores que atuem de boa-fé, dentro deste escopo e
das leis aplicáveis.
