<div align="center">

<img src="docs/images/icon.png" alt="Nexora icon" width="96" height="96">

<a href="https://github.com/seerjo0/Nexora">
  <img src="docs/images/banner.png" alt="Nexora - native multichat hub for Windows" width="100%">
</a>

<p>
  <img src="https://img.shields.io/github/v/release/seerjo0/Nexora?style=flat-square&color=229ED9&label=version" alt="Version">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/Rust-1.92%2B-000000?style=flat-square&logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/Tauri-2-24C8DB?style=flat-square&logo=tauri&logoColor=white" alt="Tauri 2">
  <img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue?style=flat-square" alt="GPL-3.0-or-later">
</p>

<p>
  <a href="README.md">Português</a> ·
  <b>English</b> ·
  <a href="https://github.com/seerjo0/Nexora/releases/latest">Download</a> ·
  <a href="docs/TUTORIAL.md">Tutorial (PT)</a> ·
  <a href="CHANGELOG.md">Changelog</a>
</p>

</div>

# Nexora

### All your conversations. One place.

**A native multichat hub for Windows.** Bring **WhatsApp Web** and **Telegram Web** accounts
together in one window. Every account runs in its own isolated WebView2 profile — separate
cookies, session, cache and storage — with a collapsible sidebar, native notifications,
system tray integration, smart links and deep customization.

Built with **Rust + Tauri 2** (the previous iteration was Python + PyQt6 + QtWebEngine).

> [!IMPORTANT]
> **Unofficial fork of [ZapZap](https://github.com/rafatosta/zapzap)** by
> [Rafael Tosta](https://github.com/rafatosta), licensed under **GPL-3.0**.
> Nexora is not affiliated with, endorsed by or maintained by ZapZap, Meta, WhatsApp or
> Telegram. “WhatsApp”, “Meta” and “Telegram” are trademarks of their respective owners.

> [!NOTE]
> Nexora embeds the web versions of each service in WebView2. It is not an official client
> and has no access to encryption keys — end-to-end encryption is handled by the services
> themselves. Using unofficial clients may violate their Terms of Service. Use at your own
> risk.

---

## Why a fork?

ZapZap is a well-known multi-account client for Linux. Nexora started as a Windows port
and became a full rewrite in Rust + Tauri 2, built around Windows-specific pieces:
WebView2, the system tray, native notifications, single-instance handling, protocols and an
NSIS/MSI installer. Version 5.0.0 takes the next step: **one app for more than one
messenger**.

| | **ZapZap** (upstream) | **Nexora** (this fork) |
|---|---|---|
| Language / UI | Python + PyQt6 + QtWebEngine | **Rust + Tauri 2 + WebView2** |
| Target platform | Linux-first | **Windows 10/11 x64** |
| Services | WhatsApp | **WhatsApp + Telegram** |
| Accounts | Multi-account | **Up to 8 accounts in one window**, isolated WebView2 profiles |
| Notifications | Qt | **Native Windows toasts** (account name as title) |
| Tray | Qt | **Native tray** with unread count, menu and close-to-tray |
| Installer | Distro package / AppImage | **NSIS + MSI/WiX** with shortcuts and in-place upgrades |
| Theming | Qt | Light/dark/auto, accent color, fonts, density and custom CSS/JS |
| License | GPL-3.0 | **GPL-3.0-or-later** (same license) |

The upstream codebase (v7.5.2) was studied for feature parity. No Python code is reused: the
Windows implementation is independent and distributed under the same GPL-3.0 license.

## Features

- **WhatsApp Web and Telegram Web** in the same window, with a service selector when
  creating an account.
- **Up to 8 accounts** in the **same Nexora window**, each with a dedicated WebView2
  `data_directory` + `profile_identifier`.
- **Modular service registry in Rust**: URL, allowed hosts, window prefix, color and
  capabilities live in one place — easy to extend.
- **Profile photos per account**: upload an image (automatic square crop) or, for WhatsApp,
  import the **connected profile picture**. Falls back to color + initials.
- **Smart links**: `whatsapp://`, `wa.me`, `tg://` and `t.me` open in the matching account
  inside the app; ordinary links open in your default browser (and the browser window is
  brought to the foreground, even when minimized).
- **Native Windows notifications**: account name as the title, `Contact: message` as the
  body; contact name and message content can be hidden.
- **System tray** with unread count and a menu (open, settings, mute, quit); closing the
  window can minimize to tray instead of quitting.
- **Collapsible sidebar** (`Ctrl+B`), unread badges, service indicators, light/dark/auto
  theme, accent color, font family/size and compact density.
- **Drag-and-drop files** straight into a chat; configurable download folder, “Save as…” and
  open-folder-after-download.
- **Single instance** with argument forwarding and **deep links** (`nexora://`,
  `whatsapp://`, `tg://`).
- **Start with Windows**, **start minimized**, and persisted window size/position.
- **OTA updates** from GitHub releases: automatic check on startup, manual check, and signed
  download/install in **Settings → Version**.

## Installation

### Requirements
- **Windows 10 or 11 (x64)**
- **WebView2 Runtime** — included in Windows 11; on Windows 10 the installer ships the
  bootstrapper and installs it when needed.
- No Python, Java or extra runtime.

### Installer (recommended)

1. Open the **[Releases](https://github.com/seerjo0/Nexora/releases/latest)** page.
2. Download **`Nexora_5.2.0_x64-setup.exe`** (NSIS, per-user install).
3. Run it. The binary is **not code-signed**, so SmartScreen may show “Windows protected
   your PC”. Click **More info → Run anyway**.
4. Launch Nexora from the Start Menu shortcut.

MSI installers (`pt-BR` and `en-US`) and a portable ZIP may also be published as release
assets.

> [!TIP]
> Silent install: `Nexora_5.2.0_x64-setup.exe /S /D=C:\Path\Nexora`

### First run

1. Nexora creates the **“Pessoal”** WhatsApp account and opens WhatsApp Web.
2. On your phone: **WhatsApp → Linked devices → Link a device**, then scan the QR code.
3. To add a Telegram account, click **＋** (`Ctrl+N`), choose **Telegram** and sign in.
4. Use the sidebar to switch between accounts.

> [!IMPORTANT]
> Nexora 5.1.0 uses a new app identifier (`com.nexora.app`) and **starts empty**: data from
> WappHub 4.x (`com.wapphub.app`) is not migrated automatically. Sign in again or copy the
> folders listed in [Where data lives](#where-data-lives) manually.

The full walkthrough (notifications, tray, profile photos, links and troubleshooting) is in
the **[Portuguese tutorial](docs/TUTORIAL.md)**.

## Updates

Nexora uses **OTA updates** based on the official GitHub releases:

- on startup the app checks **once** for a new version and shows a dot on the settings icon
  when one is available;
- **Settings → Version** shows the current version, lets you **check manually**, read the
  release notes and **download and install** with a progress bar;
- updates are **digitally signed** and the app rejects packages without a valid signature;
- downloads come from `github.com/seerjo0/nexora/releases/latest/download/latest.json`.

> [!NOTE]
> Nexora 5.0.0 users must install 5.1.0 manually **once** (5.0.0 had no updater). From 5.1.0
> onward, new versions arrive through the app itself.

## Shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl+1` … `Ctrl+8` | Switch to account 1–8 |
| `Ctrl+PgUp` / `Ctrl+PgDn` | Previous / next account |
| `Ctrl+N` | New account |
| `Ctrl+,` | Settings |
| `Ctrl+B` | Collapse/expand sidebar |
| `Ctrl+R` | Reload the active account |
| `Ctrl+M` | Mute/unmute all accounts |
| `Ctrl+Shift+I` | DevTools (if enabled) |
| `Ctrl+Q` | Quit |
| `Esc` | Close dialogs |

## Where data lives

| Content | Path |
|---|---|
| Accounts (service, name, color, photo, unread) | `%APPDATA%\com.nexora.app\accounts.json` |
| Settings | `%APPDATA%\com.nexora.app\nexora-settings.json` |
| Logs | `%APPDATA%\com.nexora.app\logs\nexora.log` |
| Isolated WebView2 profiles | `%LOCALAPPDATA%\com.nexora.app\profiles\` |

Nexora has **no telemetry**. Messages travel directly between WebView2 and each service's
servers. Back up `accounts.json` and the `profiles` folder to keep your sessions.

## Development

Requirements: **Rust (MSVC)**, **Node.js 18+**, **Visual Studio 2022 Build Tools** with the
“Desktop development with C++” workload, and **WebView2**.

```powershell
git clone https://github.com/seerjo0/Nexora.git
cd Nexora
npm ci
npm run tauri dev      # development
npm run tauri build    # installers
```

Artifacts land in `src-tauri\target\release\bundle\` (NSIS + MSI); the executable is
`src-tauri\target\release\nexora.exe`. See **[docs/BUILD.md](docs/BUILD.md)** for details
and common build errors.

## Documentation (Portuguese)

| Document | Content |
|---|---|
| [Tutorial](docs/TUTORIAL.md) | Full usage guide and troubleshooting |
| [Installation](docs/INSTALL.md) | Installer, portable, SmartScreen, update, uninstall |
| [Build](docs/BUILD.md) | Build from source, tests, common errors |
| [Architecture](docs/ARCHITECTURE.md) | Services, WebView2 isolation, shims, notifications, links |
| [FAQ](docs/FAQ.md) | Frequently asked questions |
| [Changelog](CHANGELOG.md) | Version history |
| [Releasing](docs/RELEASING.md) | Versioning, tags and GitHub Actions |
| [Contributing](CONTRIBUTING.md) | How to contribute |
| [Security](SECURITY.md) | Reporting vulnerabilities |

## Known limitations

- **Windows 10/11 x64 only.** No official Linux/macOS build.
- **Unofficial** WhatsApp and Telegram clients; web changes may break features.
- The app must be running (including in the tray) to receive notifications.
- **8 accounts** maximum (across all services).
- The installer is **unsigned**; SmartScreen warnings are expected.
- Automatic profile-picture capture is WhatsApp-only and depends on the current page
  layout; for Telegram, upload an image instead.
- Telegram Web may require extra sign-in/verification and depends on service availability
  in your region/network.
- Nexora does not automatically import data from WappHub 4.x.

## Contributing

Contributions are welcome — code, translations, docs and bug reports. Read
**[CONTRIBUTING.md](CONTRIBUTING.md)** and use the issue templates. For security issues,
follow **[SECURITY.md](SECURITY.md)** (do not open a public issue).

## License and credits

- **Nexora** © 2026 Nexora contributors — **GPL-3.0-or-later**.
- Fork of **[ZapZap](https://github.com/rafatosta/zapzap)** © Rafael Tosta — GPL-3.0.
- Original Nexora icon; third-party libraries under their own licenses (Tauri, WebView2,
  `notify-rust`, and others).
- “WhatsApp” and “Meta” are trademarks of Meta Platforms, Inc.; “Telegram” is a trademark
  of Telegram FZ-LLC. This project is not affiliated with any of them.

Full text in [LICENSE](LICENSE); credits in [NOTICE.md](NOTICE.md).

---

<div align="center">
  <sub>All your conversations. One place.</sub>
</div>
