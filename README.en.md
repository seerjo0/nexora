<div align="center">

<img src="docs/images/icon.png" alt="Nexora icon" width="96" height="96">

<a href="https://github.com/seerjo0/Nexora">
  <img src="docs/images/banner.png" alt="Nexora - native multichat hub for Windows and Linux" width="100%">
</a>

<p>
  <img src="https://img.shields.io/github/v/release/seerjo0/Nexora?style=flat-square&color=229ED9&label=version" alt="Version">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=flat-square&logo=windows11&logoColor=white" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/Linux-x64-FCC624?style=flat-square&logo=linux&logoColor=black" alt="Linux x64">
  <img src="https://img.shields.io/badge/Rust-1.92%2B-000000?style=flat-square&logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/Tauri-2-24C8DB?style=flat-square&logo=tauri&logoColor=white" alt="Tauri 2">
  <img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue?style=flat-square" alt="GPL-3.0-or-later">
</p>

<p>
  <a href="https://livepix.gg/seerjo0"><img src="https://img.shields.io/badge/Donate-LivePix-00C853?style=flat-square&logo=pix&logoColor=white" alt="Donate via LivePix"></a>
  <a href="https://ko-fi.com/seerjo0"><img src="https://img.shields.io/badge/Donate-Ko--fi-FF5E5B?style=flat-square&logo=kofi&logoColor=white" alt="Donate via Ko-fi"></a>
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

**A native multichat hub for Windows and Linux.** Bring **WhatsApp Web** and **Telegram Web**
accounts together in one window. Every account runs in an isolated profile — WebView2 on
Windows, WebKitGTK on Linux — with separate cookies, session, cache and storage, plus a
collapsible sidebar, native notifications, system tray integration, smart links and deep
customization.

Built with **Rust + Tauri 2** (the previous iteration was Python + PyQt6 + QtWebEngine).

> [!IMPORTANT]
> **Unofficial fork of [ZapZap](https://github.com/rafatosta/zapzap)** by
> [Rafael Tosta](https://github.com/rafatosta), licensed under **GPL-3.0**.
> Nexora is not affiliated with, endorsed by or maintained by ZapZap, Meta, WhatsApp or
> Telegram. “WhatsApp”, “Meta” and “Telegram” are trademarks of their respective owners.

> [!NOTE]
> Nexora embeds the web versions of each service in WebView2 (Windows) or WebKitGTK (Linux).
> It is not an official client and has no access to encryption keys — end-to-end encryption is
> handled by the services themselves. Using unofficial clients may violate their Terms of
> Service. Use at your own risk.

---

## Why a fork?

ZapZap is a well-known multi-account client for Linux. Nexora started as a Windows port
and became a full rewrite in Rust + Tauri 2, built around each platform's pieces: WebView2 on
Windows, WebKitGTK on Linux, the system tray, native notifications, single-instance handling,
protocols and NSIS/MSI (.exe/.msi) or .deb/.rpm installers. Version 5.0.0 took the next step:
**one app for more than one messenger**.

| | **ZapZap** (upstream) | **Nexora** (this fork) |
|---|---|---|
| Language / UI | Python + PyQt6 + QtWebEngine | **Rust + Tauri 2 + WebView2/WebKitGTK** |
| Target platform | Linux-first | **Windows 10/11 x64 and Linux x86_64** |
| Services | WhatsApp | **WhatsApp + Telegram** |
| Accounts | Multi-account | **Up to 16 accounts in one window**, isolated profiles |
| Notifications | Qt | **Native toasts** (AUMID on Windows; zbus on Linux), account name as title |
| Tray | Qt | **Native tray** with unread count, menu and close-to-tray |
| Installer | Distro package / AppImage | **NSIS + MSI/WiX** and **.deb + .rpm** with in-place upgrades |
| Theming | Qt | Light/dark/auto, accent color, fonts, density and custom CSS/JS |
| License | GPL-3.0 | **GPL-3.0-or-later** (same license) |

The upstream codebase (v7.5.2) was studied for feature parity. No Python code is reused: the
implementation is independent and distributed under the same GPL-3.0 license.

## What's new in 7.0.0

**"Aurora" identity** — deep teal-green signature with subtle gradients only on details
(logo, active account, badges, highlights); lightweight display font for titles/logo only;
~800 ms splash with fade + scale that doesn't delay account opening.

**Microinteractions** — ~150 ms fade/slide when switching accounts, intentional hover (1 px
lift), discreet badge pulse on new message, and an empty state with inline SVG + phrase of the day.

**Themes with history** — Aurora (signature), Hyrule (green/gold), Meia-noite (OLED black) and
Papel (warm tones), applied instantly via CSS variables and compatible with ZIP themes and
current customization.

**Global search `Ctrl+K`** — palette that searches accounts by name and service across all
profiles and jumps straight to the chosen account, using shell data only (no message content
scraping).

**`Ctrl+Tab` / `Ctrl+Shift+Tab`** — next/previous profile in sidebar order, with wrap-around,
working even with focus inside the webview and a brief visual indicator.

**Focus mode** — do-not-disturb by configurable schedule, with per-account exceptions,
integrated with mute (`Ctrl+M`) and system tray.

**Quick replies** — manageable templates in Settings, inserted into the active conversation
without auto-send (user reviews and sends manually).

**Distinct notification sounds per service**, disableable; scheduled automatic backup of
settings, profile photos and themes (never sessions/cookies); and an **official portable ZIP
build** in release assets.

## Features

- **WhatsApp Web and Telegram Web** in the same window, with a service selector when
  creating an account.
- **Up to 16 accounts** in the **same Nexora window**, each with a dedicated webview
  `data_directory` + `profile_identifier` (WebView2 on Windows, WebKitGTK on Linux).
- **Modular service registry in Rust**: URL, allowed hosts, window prefix, color and
  capabilities live in one place — easy to extend.
- **Profile photos per account**: upload an image (automatic square crop) or, for WhatsApp,
  import the **connected profile picture**. Falls back to color + initials.
- **Smart links**: `whatsapp://`, `wa.me`, `tg://` and `t.me` open in the matching account
  inside the app; ordinary links open in your default browser (and the browser window is
  brought to the foreground, even when minimized).
- **Native notifications** (Windows and Linux): account name as the title, `Contact: message`
  as the body; contact name and message content can be hidden. Clicking a toast opens the
  originating account and conversation.
- **System tray** with unread count and a menu (open, settings, mute, quit); closing the
  window can minimize to tray instead of quitting.
- **Collapsible sidebar** (`Ctrl+B`), unread badges, service indicators, light/dark/auto
  theme, accent color, font family/size and compact density.
- **Drag-and-drop files** straight into a chat; configurable download folder (native folder
  picker), “Save as…” and open-folder-after-download.
- **Single instance** with argument forwarding and **deep links** (`nexora://`,
  `whatsapp://`, `tg://`).
- **Start with the system**, **start minimized**, and persisted window size/position.
- **OTA updates on Windows** from GitHub releases: automatic check on startup, a **popup with
  “Download now” or “Later”**, manual check, and signed download/install in
  **Settings → Version**. On Linux, update by reinstalling the latest `.deb`/`.rpm` — your data
  is preserved.


### Customization & themes
- **Simple tweaks** in **Settings > Personalization**: accent color, compact density, collapsed sidebar by default and font size.
- **ZIP themes are the basis of customization.** Install, apply, **rename** and remove themes from the installed themes list.
- ZIP format (root or 1 subfolder): `app.css` (or `*-app.css`) for Nexora UI, `services.css` (or `*-services.css`) and `services.js` (or `*-services.js`) for WhatsApp/Telegram Web, and `app.html` (or `*-app.html`) for the app UI.
- Deep HTML is managed **only by the imported theme** — there is no HTML editor in the UI anymore.
- Applying a theme saves it and **reloads profile pages automatically**.
- **Clear personalization** / **Restore default look** removes theme CSS/JS/HTML and returns to the default visuals.
- **Backup** in **Settings > Backup**: exports/imports settings, profile photos and themes. Logged-in accounts, cookies and sessions are never included.
- Visual/privacy mods (CSS/JS injection) remain available in **Settings > Mods**.

## Installation

### Requirements

**Windows**
- **Windows 10 or 11 (x64)**
- **WebView2 Runtime** — included in Windows 11; on Windows 10 the installer ships the
  bootstrapper and installs it when needed.
- No Python, Java or extra runtime.

**Linux**
- **x86_64 with glibc 2.35+** (Ubuntu 22.04+, Debian 12+, Fedora 36+, Linux Mint 21+ and
  derivatives).
- **WebKitGTK 4.1**, **GTK 3** and **AppIndicator** — the `.deb`/`.rpm` declares and installs
  them through the package manager.
- No Python, Java or extra runtime.

### Windows (recommended installer)

1. Open the **[Releases](https://github.com/seerjo0/Nexora/releases/latest)** page.
2. Download **`Nexora_7.0.0_x64-setup.exe`** (NSIS, per-user install).
3. Run it. Until a certificate is configured, the binary is **not code-signed**, so
   SmartScreen may show “Windows protected your PC”. Click **More info → Run anyway**.
   See the **[Code signing policy](docs/CODE_SIGNING.md)** for signing, privacy and
   verification.
4. Launch Nexora from the Start Menu shortcut.

MSI installers (`pt-BR` and `en-US`) and a portable ZIP may also be published as release
assets.

> [!TIP]
> Silent install: `Nexora_7.0.0_x64-setup.exe /S /D=C:\Path\Nexora`

### Linux (.deb and .rpm)

Download the **x86_64** package from the
**[Releases](https://github.com/seerjo0/Nexora/releases/latest)** page.

**Debian, Ubuntu, Linux Mint and derivatives:**

```bash
sudo apt install ./Nexora_7.0.0_amd64.deb
```

**Fedora, RHEL, openSUSE and derivatives:**

```bash
sudo dnf install ./Nexora-7.0.0-1.x86_64.rpm
# openSUSE: sudo zypper install ./Nexora-7.0.0-1.x86_64.rpm
```

Launch **Nexora** from the application menu or run `nexora`. If the window is blank on
systems with the proprietary NVIDIA driver or an older WebKitGTK, run:

```bash
WEBKIT_DISABLE_DMABUF_RENDERER=1 nexora
```

> [!TIP]
> On GNOME the tray requires the *AppIndicator and KStatusNotifierItem Support* extension.
> KDE, XFCE and Cinnamon show the icon natively.

> [!NOTE]
> On Linux, update by reinstalling the latest `.deb`/`.rpm` — accounts, settings and profiles
> are preserved. The built-in OTA updater is available on Windows.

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
| `Ctrl+1` … `Ctrl+9` | Switch to account 1–9, even while a conversation has focus (10–16 by click or `Ctrl+PgUp`/`Ctrl+PgDn`) |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Previous / next profile in sidebar order, wrap-around (7.0.0) |
| `Ctrl+PgUp` / `Ctrl+PgDn` | Previous / next account |
| `Ctrl+K` | Global search for accounts and conversations (7.0.0) |
| `Ctrl+N` | New account |
| `Ctrl+,` | Settings |
| `Ctrl+B` | Collapse/expand sidebar |
| `Ctrl+R` | Reload the active account |
| `Ctrl+M` | Mute/unmute all accounts |
| `Ctrl+Shift+I` | DevTools (if enabled) |
| `Ctrl+Q` | Quit |
| `Esc` | Close dialogs |

## Where data lives

| Content | Windows | Linux |
|---|---|---|
| Accounts (service, name, color, photo, unread) | `%APPDATA%\com.nexora.app\accounts.json` | `~/.local/share/com.nexora.app/accounts.json` |
| Settings | `%APPDATA%\com.nexora.app\nexora-settings.json` | `~/.local/share/com.nexora.app/nexora-settings.json` |
| Logs | `%APPDATA%\com.nexora.app\logs\nexora.log` | `~/.local/share/com.nexora.app/logs/nexora.log` |
| Isolated per-account profiles | `%LOCALAPPDATA%\com.nexora.app\profiles\` | `~/.local/share/com.nexora.app/profiles/` |

Nexora has **no telemetry**. Messages travel directly between the webview and each service's
servers. Back up `accounts.json` and the `profiles` folder to keep your sessions.

## Development

**Windows:** **Rust (MSVC)**, **Node.js 18+**, **Visual Studio 2022 Build Tools** with the
“Desktop development with C++” workload, and **WebView2**.

**Linux:** **Rust**, **Node.js 18+**, `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`,
`libayatana-appindicator3-dev`, `librsvg2-dev` and `build-essential`.

```powershell
git clone https://github.com/seerjo0/Nexora.git
cd Nexora
npm ci
npm run tauri dev      # development
npm run tauri build    # installers
```

On Linux, to build only the requested packages:

```bash
npm run tauri build -- --bundles deb,rpm
```

Artifacts land in `src-tauri/target/release/bundle/` (NSIS + MSI on Windows; `.deb` + `.rpm`
on Linux); the executable is `src-tauri/target/release/nexora` (`nexora.exe` on Windows). See
**[docs/BUILD.md](docs/BUILD.md)** for details and common build errors.

## Documentation (Portuguese)

| Document | Content |
|---|---|
| [Tutorial](docs/TUTORIAL.md) | Full usage guide and troubleshooting |
| [Installation](docs/INSTALL.md) | Windows installers, Linux packages, portable, update, uninstall |
| [Build](docs/BUILD.md) | Build from source, tests, common errors |
| [Architecture](docs/ARCHITECTURE.md) | Services, webview isolation, shims, notifications, links |
| [FAQ](docs/FAQ.md) | Frequently asked questions |
| [Changelog](CHANGELOG.md) | Version history |
| [Releasing](docs/RELEASING.md) | Versioning, tags and GitHub Actions |
| [Contributing](CONTRIBUTING.md) | How to contribute |
| [Security](SECURITY.md) | Reporting vulnerabilities |

## Known limitations

- **Windows 10/11 x64 and Linux x86_64.** No official macOS or ARM build.
- On Linux the tray depends on the desktop's AppIndicator support, and built-in OTA is
  Windows-only (reinstall the `.deb`/`.rpm` to update).
- **Unofficial** WhatsApp and Telegram clients; web changes may break features.
- The app must be running (including in the tray) to receive notifications.
- **16 accounts** maximum (across all services).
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

## Support & donate

Nexora is free, has no telemetry, and is maintained by one person. Any amount, however small, helps keep development active and every detail cared for.

<p align="center">
  <a href="https://livepix.gg/seerjo0"><img src="https://img.shields.io/badge/Donate-LivePix-00C853?style=flat-square&logo=pix&logoColor=white" alt="Donate via LivePix" height="32"></a>
  <a href="https://ko-fi.com/seerjo0"><img src="https://img.shields.io/badge/Donate-Ko--fi-FF5E5B?style=flat-square&logo=kofi&logoColor=white" alt="Donate via Ko-fi" height="32"></a>
</p>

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
