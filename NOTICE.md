# Atribuição, créditos e licenças

## Nexora

**Nexora** — hub multichat para Windows (WhatsApp Web + Telegram Web).

Copyright © 2026 **contribuidores do Nexora**.

Licenciado sob **GNU General Public License v3.0 ou posterior** (`GPL-3.0-or-later`).
O texto completo está em [LICENSE](LICENSE).

O código-fonte correspondente é distribuído neste repositório:
<https://github.com/seerjo0/Nexora>.

## Fork do ZapZap

O Nexora é um **fork não oficial** do projeto
**[ZapZap](https://github.com/rafatosta/zapzap)**, criado por **Rafael Tosta** e distribuído
sob **GPL-3.0**.

- Upstream estudado para paridade de funcionalidades: **ZapZap 7.5.2**.
- O Nexora é uma implementação independente para Windows: **não reutiliza o código Python**
  do ZapZap. A interface, o backend Rust/Tauri 2, o instalador e os recursos específicos do
  Windows foram escritos para este fork.
- Créditos ao ZapZap e aos seus contribuidores pelo trabalho original, pela arquitetura de
  multi-contas e pela inspiração do projeto.
- O Nexora não é afiliado, endossado ou mantido pelo ZapZap. Não há canal oficial de suporte
  do ZapZap para o Nexora.

Se você redistribuir o Nexora ou um trabalho derivado, mantenha esta atribuição e os termos
da GPL-3.0.

## Componentes de terceiros

O Nexora usa bibliotecas e runtimes de terceiros, cada um sob sua própria licença. As versões
exatas estão em `src-tauri/Cargo.lock` e `package-lock.json`.

| Componente | Uso | Licença |
|---|---|---|
| [Tauri](https://tauri.app/) | framework do app | MIT ou Apache-2.0 |
| [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) | motor Chromium/Edge (runtime do sistema) | termos da Microsoft |
| [Rust](https://www.rust-lang.org/) | linguagem/backend | MIT ou Apache-2.0 |
| [serde](https://serde.rs/) / [serde_json](https://github.com/serde-rs/json) | serialização JSON | MIT ou Apache-2.0 |
| [uuid](https://github.com/uuid-rs/uuid) | IDs das contas | Apache-2.0 ou MIT |
| [base64](https://github.com/marshallpierce/rust-base64) | canal de título | MIT ou Apache-2.0 |
| [url](https://github.com/servo/rust-url) | parsing de URLs | MIT ou Apache-2.0 |
| [anyhow](https://github.com/dtolnay/anyhow) | erros | MIT ou Apache-2.0 |
| [notify-rust](https://github.com/hoodie/notify-rust) | notificações no Windows | MIT ou Apache-2.0 |
| [winreg](https://github.com/gentoo90/winreg-rs) | registro do Windows | MIT |
| [windows-sys](https://github.com/microsoft/windows-rs) | APIs Win32 (`ShellExecuteW`) | MIT ou Apache-2.0 |
| [tauri-plugin-notification](https://github.com/tauri-apps/plugins-workspace) | notificações | MIT ou Apache-2.0 |
| [tauri-plugin-single-instance](https://github.com/tauri-apps/plugins-workspace) | instância única | MIT ou Apache-2.0 |
| [tauri-plugin-deep-link](https://github.com/tauri-apps/plugins-workspace) | protocolos | MIT ou Apache-2.0 |
| [tauri-plugin-autostart](https://github.com/tauri-apps/plugins-workspace) | autostart | MIT ou Apache-2.0 |
| [tauri-plugin-window-state](https://github.com/tauri-apps/plugins-workspace) | estado da janela | MIT ou Apache-2.0 |
| [tauri-plugin-shell](https://github.com/tauri-apps/plugins-workspace) | shell | MIT ou Apache-2.0 |
| [tauri-plugin-process](https://github.com/tauri-apps/plugins-workspace) | processo | MIT ou Apache-2.0 |

Os avisos completos de licença das dependências podem ser obtidos com
`cargo metadata`/`cargo about` ou nos repositórios correspondentes.

## Ícone e identidade visual

O ícone do Nexora é original do projeto e não deriva do ícone do ZapZap, do WhatsApp, da
Meta ou do Telegram. O banner em `docs/images/banner.png` foi criado para este repositório.

## Marcas registradas

- **WhatsApp** e **Meta** são marcas da **Meta Platforms, Inc.**
- **Telegram** é uma marca da **Telegram FZ-LLC**.
- **Windows**, **Microsoft Edge** e **WebView2** são marcas da **Microsoft Corporation**.
- **ZapZap** é o nome do projeto original de Rafael Tosta.
- **Tauri** é uma marca do projeto Tauri.

Este projeto **não é afiliado, patrocinado ou endossado** pela Meta, WhatsApp, Telegram,
Microsoft, ZapZap ou Tauri. Os nomes são usados apenas para descrever interoperabilidade e
origem.

## Isenção de responsabilidade

O software é fornecido “como está”, sem garantias. Os autores não se responsabilizam por
bloqueios de conta, perda de dados, violações de termos de terceiros ou danos decorrentes do
uso. Leia a [LICENSE](LICENSE) e os termos do WhatsApp e do Telegram antes de usar.
