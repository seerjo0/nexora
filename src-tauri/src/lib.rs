// =============================================================================
// Nexora 5.0.0 — hub multichat modular (WhatsApp + Telegram)
//
// Reescrita completa em **Rust + Tauri 2** (era Python + PyQt6 + QtWebEngine),
// mantendo a funcionalidade do fork ZapZazp/ZapZap com melhor desempenho:
//
//   • contas de **múltiplos serviços** (WhatsApp Web e Telegram Web) com
//     **webview isolado por conta** (WebView2 no Windows, WebKitGTK no Linux;
//     perfil próprio, cookies/storage/cache independentes) em
//     %LOCALAPPDATA%\com.nexora.app\profiles\<id> (Windows) ou
//     ~/.local/share/com.nexora.app/profiles/<id> (Linux)
//   • arquitetura modular: `Service` descreve URL, hosts permitidos, prefixo de
//     janela, cor padrão e capacidades de cada mensageiro
//   • instância única + repasse de argumentos/deep-links
//     `nexora://`, `whatsapp://`, `tg://` e `https://t.me/*`
//   • notificações nativas (Windows: notify-rust/WinRT; Linux: notify-rust/zbus)
//     com clique abrindo a conversa + badge de não-lidas
//   • bandeja do sistema com badge/menu + fechar→bandeja
//   • tema claro/escuro/auto + **accent color** + fonte + densidade + **CSS/JS customizado**
//     global e por conta + CSS extra (`custom_css_app`, ex-QSS) + tema escuro do WA
//   • downloads (pasta padrão do sistema / "Salvar como" no Windows), CSS/JS por conta, atalhos
//   • autostart no logon (HKCU Run no Windows / ~/.config/autostart no Linux), estado da janela
//   • persistência JSON no diretório de dados do app (%APPDATA% no Windows,
//     ~/.local/share no Linux) + protocolos `nexora://` + `whatsapp://` + `tg://`
// =============================================================================

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use serde::{Deserialize, Serialize};
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, State, WebviewUrl, WindowEvent,
};
#[cfg(not(windows))]
use tauri_plugin_notification::NotificationExt;
#[cfg(not(windows))]
use tauri_plugin_shell::ShellExt;
use tauri_plugin_updater::UpdaterExt;

// --------------------------------------------------------------- diagnóstico
/// Log simples em `%APPDATA%\com.nexora.app\logs\nexora.log` para depurar em campo.
static LOG_LOCK: Mutex<()> = Mutex::new(());
fn log_line(app: &AppHandle, msg: &str) {
    let dir = app_data_dir(app).join("logs");
    let _g = LOG_LOCK.lock();
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    if let Ok(mut f) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("nexora.log"))
    {
        let _ = writeln!(f, "[{}] {}", APP_NAME, msg);
    }
}

// ----------------------------------------------------------------- constantes
pub const APP_NAME: &str = "Nexora";
pub const APP_ID: &str = "com.nexora.app";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const WHATSAPP_URL: &str = "https://web.whatsapp.com/";
pub const TELEGRAM_URL: &str = "https://web.telegram.org/a/";
pub const DISCORD_URL: &str = "https://discord.com/channels/@me";
pub const INSTAGRAM_URL: &str = "https://www.instagram.com/direct/inbox/";
/// User-Agent desktop fixo e estável entre aberturas para o Instagram.
/// Aplicado nativamente no WebView2 (sem script injetado) para não disparar
/// challenge/checkpoint por "dispositivo novo".
pub const INSTAGRAM_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
pub const MAX_ACCOUNTS: usize = 16;

pub const ACCOUNT_COLORS: [&str; 16] = [
    "#21c063", "#00a8f3", "#ff8c00", "#e01b24", "#9141ac", "#13c2c2", "#d63384", "#6c757d",
    "#2f9e44", "#1971c2", "#e8590c", "#c92a2a", "#ae3ec9", "#0c8599", "#f06595", "#495057",
];

// --------------------------------------------------------------- serviços
/// Serviços de mensagem suportados. Cada serviço é uma pequena "receita" que o
/// restante do app consulta em vez de assumir WhatsApp em todo lugar. Para
/// adicionar um novo mensageiro, basta acrescentar uma variante e preencher os
/// métodos abaixo (URL, hosts internos, prefixo de janela, cor e capacidades).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Service {
    Whatsapp,
    Telegram,
    Discord,
    Instagram,
}

impl Default for Service {
    fn default() -> Self {
        Self::Whatsapp
    }
}

impl Service {
    pub const ALL: [Service; 4] = [
        Service::Whatsapp,
        Service::Telegram,
        Service::Discord,
        Service::Instagram,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Service::Whatsapp => "whatsapp",
            Service::Telegram => "telegram",
            Service::Discord => "discord",
            Service::Instagram => "instagram",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Service::Whatsapp => "WhatsApp",
            Service::Telegram => "Telegram",
            Service::Discord => "Discord",
            Service::Instagram => "Instagram",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        match id.trim().to_ascii_lowercase().as_str() {
            "whatsapp" | "wa" => Some(Service::Whatsapp),
            "telegram" | "tg" => Some(Service::Telegram),
            "discord" | "dc" => Some(Service::Discord),
            "instagram" | "ig" => Some(Service::Instagram),
            _ => None,
        }
    }

    pub fn url(self) -> &'static str {
        match self {
            Service::Whatsapp => WHATSAPP_URL,
            Service::Telegram => TELEGRAM_URL,
            Service::Discord => DISCORD_URL,
            Service::Instagram => INSTAGRAM_URL,
        }
    }

    /// Prefixo dos labels dos webviews filhos (`wa-<id>` / `tg-<id>` / `dc-<id>` / `ig-<id>`).
    pub fn window_prefix(self) -> &'static str {
        match self {
            Service::Whatsapp => "wa",
            Service::Telegram => "tg",
            Service::Discord => "dc",
            Service::Instagram => "ig",
        }
    }

    pub fn default_color(self) -> &'static str {
        match self {
            Service::Whatsapp => "#21c063",
            Service::Telegram => "#229ED9",
            Service::Discord => "#5865F2",
            Service::Instagram => "#E1306C",
        }
    }

    /// Foto do próprio perfil capturada do DOM sob demanda (após o login), sem
    /// bridge permanente injetado na página.
    pub fn supports_avatar_capture(self) -> bool {
        matches!(
            self,
            Service::Whatsapp | Service::Telegram | Service::Discord | Service::Instagram
        )
    }

    /// Domínios que devem continuar DENTRO do webview da conta (navegação,
    /// mídia, CDNs e links internos do próprio serviço).
    pub fn allowed_hosts(self) -> &'static [&'static str] {
        match self {
            Service::Whatsapp => &[
                "web.whatsapp.com",
                "web.whatsapp.net",
                "wa.me",
                "whatsapp.com",
                "webtp.whatsapp.net",
                "static.whatsapp.net",
                "mmg.whatsapp.net",
                "mmg.fbna1.com",
                "lookaside.fbsbx.com",
                "scontent.whatsapp.net",
                "static.mmast.whatsapp.net",
                "i.wa.cdn.whatsapp.net",
            ],
            Service::Telegram => &[
                "web.telegram.org",
                "telegram.org",
                "t.me",
                "telegram.me",
                "telegram.dog",
                "telesco.pe",
                "cdn-telegram.org",
                "telegram-cdn.org",
            ],
            Service::Discord => &[
                "discord.com",
                "canary.discord.com",
                "ptb.discord.com",
                "discord.gg",
                "discordapp.com",
                "cdn.discordapp.com",
                "media.discordapp.net",
                "images-ext-1.discordapp.net",
                "images-ext-2.discordapp.net",
            ],
            // Toda navegação dentro do instagram.com continua no webview:
            // login, 2FA, /accounts/onetap, challenge e checkpoint.
            // Subdomínios (www., i., scontent.*) são cobertos pelo sufixo em is_allowed_url.
            Service::Instagram => &["instagram.com", "cdninstagram.com", "fbcdn.net"],
        }
    }

    /// Domínios usados pelo shim JS para não interceptar navegação interna.
    pub fn internal_domains(self) -> &'static [&'static str] {
        match self {
            Service::Whatsapp => &["whatsapp.com", "whatsapp.net", "wa.me"],
            Service::Telegram => &[
                "telegram.org",
                "telegram.me",
                "telegram.dog",
                "t.me",
                "telesco.pe",
                "cdn-telegram.org",
                "telegram-cdn.org",
            ],
            Service::Discord => &[
                "discord.com",
                "canary.discord.com",
                "ptb.discord.com",
                "discord.gg",
                "discordapp.com",
            ],
            Service::Instagram => &["instagram.com", "cdninstagram.com", "fbcdn.net"],
        }
    }

    pub fn is_allowed_url(self, raw: &str) -> bool {
        let s = raw.trim();
        let lower = s.to_ascii_lowercase();
        // Navegações internas do Chromium (blob de mídia, about:blank, data: etc.)
        if lower.starts_with("about:")
            || lower.starts_with("blob:")
            || lower.starts_with("data:")
            || lower.starts_with("devtools:")
            || lower.starts_with("chrome-extension:")
            || lower.starts_with("edge:")
        {
            return true;
        }
        if self == Service::Telegram && lower.starts_with("tg://") {
            return true;
        }
        if self == Service::Whatsapp && lower.starts_with("whatsapp://") {
            return true;
        }
        if lower.starts_with("nexora://") {
            return true;
        }
        match url::Url::parse(s) {
            Ok(u) => match u.host_str() {
                Some(host) => {
                    let host = host.to_ascii_lowercase();
                    self.allowed_hosts()
                        .iter()
                        .any(|a| host == *a || host.ends_with(&format!(".{a}")))
                }
                None => false,
            },
            Err(_) => false,
        }
    }
}

// ---------------------------------------------------------------------- tipos
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub name: String,
    pub color: String,
    /// Serviço de mensagem desta conta. Contas antigas (ou arquivos sem o campo)
    /// caem em WhatsApp por compatibilidade.
    #[serde(default)]
    pub service: Service,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_true")]
    pub notifications: bool,
    #[serde(default)]
    pub unread: u32,
    #[serde(default = "default_zoom")]
    pub zoom: f64,
    #[serde(default)]
    pub custom_css: String,
    #[serde(default)]
    pub custom_js: String,
    /// Foto personalizada do perfil (data URL JPEG/PNG). Vazio = iniciais + cor.
    #[serde(default)]
    pub avatar: String,
}

fn default_true() -> bool {
    true
}
fn default_zoom() -> f64 {
    1.0
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AccountsFile {
    pub version: u32,
    pub accounts: Vec<Account>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    // geral
    #[serde(default)]
    pub autostart: bool,
    #[serde(default)]
    pub start_minimized: bool,
    #[serde(default = "default_true")]
    pub close_to_tray: bool,
    #[serde(default = "default_true")]
    pub tray_enabled: bool,
    #[serde(default)]
    pub mute_all: bool,
    // aparência
    #[serde(default = "default_theme")]
    pub theme: String, // "auto" | "light" | "dark"
    #[serde(default = "default_accent")]
    pub accent_color: String,
    #[serde(default)]
    pub compact: bool,
    #[serde(default = "default_font_size")]
    pub font_size: u32,
    #[serde(default)]
    pub font_family: String,
    #[serde(default)]
    pub custom_css_app: String, // CSS extra da nossa UI (ex-QSS)
    #[serde(default)]
    pub force_wa_dark: bool,
    // WhatsApp customizado (global; por conta em Account)
    #[serde(default)]
    pub global_css: String,
    #[serde(default)]
    pub global_js: String,
    // notificações
    #[serde(default = "default_true")]
    pub notifications_enabled: bool,
    #[serde(default = "default_true")]
    pub notifications_show_title: bool,
    #[serde(default = "default_true")]
    pub notifications_show_message: bool,
    // downloads
    #[serde(default)]
    pub downloads_path: String,
    #[serde(default)]
    pub downloads_ask: bool,
    #[serde(default)]
    pub downloads_open_folder: bool,
    // avançado
    #[serde(default)]
    pub devtools: bool,
    // links e protocolos
    #[serde(default = "default_true")]
    pub links_whatsapp: bool,
    #[serde(default = "default_true")]
    pub links_telegram: bool,
    #[serde(default = "default_true")]
    pub links_discord: bool,
    // UI
    #[serde(default)]
    pub sidebar_collapsed: bool,
    // tema instalado via ZIP (gerenciador de temas)
    #[serde(default)]
    pub active_theme: String,
    // HTML personalizado do app (injeção avançada)
    #[serde(default)]
    pub custom_html_app: String,
    // mods ativos (JSON array de ids, preservado entre reinícios)
    #[serde(default = "default_active_mods")]
    pub active_mods: String,
    // tema pré-definido herdado das versões 6.0.x (mantido por compatibilidade)
    #[serde(default)]
    pub theme_preset: String,
    // Personalidade leve (6.2.0): apenas variáveis CSS, sem assets pesados
    #[serde(default = "default_ui_radius")]
    pub ui_radius: i32,
    #[serde(default = "default_ui_density")]
    pub ui_density: i32,
    #[serde(default = "default_ui_glow")]
    pub ui_glow: i32,
    #[serde(default)]
    pub ui_font_preset: String,
    #[serde(default = "default_true")]
    pub per_profile_tint: bool,
    // Deleted Message Recovery — preservação local de mensagens de texto
    #[serde(default)]
    pub deleted_recovery_enabled: bool,
    #[serde(default = "default_true")]
    pub deleted_recovery_capture_text: bool,
    #[serde(default = "default_true")]
    pub deleted_recovery_show_inline: bool,
    #[serde(default = "default_recovery_retention_days")]
    pub deleted_recovery_retention_days: u32,
    #[serde(default = "default_recovery_max_mb")]
    pub deleted_recovery_max_mb: u32,
    // ---------- v7.0.0: Modo Foco ----------
    #[serde(default)]
    pub focus_mode: bool, // não perturbar ativo?
    #[serde(default)]
    pub focus_start: String, // "HH:MM"
    #[serde(default)]
    pub focus_end: String, // "HH:MM"
    #[serde(default = "default_focus_exceptions")]
    pub focus_exceptions: String, // JSON array de ids de conta exceção
    // ---------- v7.0.0: Respostas rápidas ----------
    #[serde(default = "default_quick_replies")]
    pub quick_replies: String, // JSON array de {id, nome, texto}
    // ---------- v7.0.0: Sons de notificação por serviço ----------
    #[serde(default = "default_true")]
    pub sound_whatsapp: bool,
    #[serde(default = "default_true")]
    pub sound_telegram: bool,
    #[serde(default = "default_true")]
    pub sound_discord: bool,
    #[serde(default = "default_true")]
    pub sound_instagram: bool,
    // ---------- v7.0.0: Backup agendado ----------
    #[serde(default)]
    pub scheduled_backup: bool, // backup automático ativado
    #[serde(default = "default_scheduled_backup_interval")]
    pub scheduled_backup_interval: u32, // horas entre backups
}

fn default_theme() -> String {
    "auto".into()
}
fn default_accent() -> String {
    "#21c063".into()
}
fn default_font_size() -> u32 {
    9
}
fn default_active_mods() -> String {
    "[]".into()
}
fn default_ui_radius() -> i32 {
    10
}
fn default_ui_density() -> i32 {
    8
}
fn default_ui_glow() -> i32 {
    30
}
fn default_recovery_retention_days() -> u32 {
    30
}
fn default_recovery_max_mb() -> u32 {
    10
}
fn default_focus_exceptions() -> String {
    "[]".into()
}
fn default_quick_replies() -> String {
    "[]".into()
}
fn default_scheduled_backup_interval() -> u32 {
    24
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            autostart: false,
            start_minimized: false,
            close_to_tray: true,
            tray_enabled: true,
            mute_all: false,
            theme: default_theme(),
            accent_color: default_accent(),
            compact: false,
            font_size: default_font_size(),
            font_family: String::new(),
            custom_css_app: String::new(),
            force_wa_dark: false,
            global_css: String::new(),
            global_js: String::new(),
            notifications_enabled: true,
            notifications_show_title: true,
            notifications_show_message: true,
            downloads_path: String::new(),
            downloads_ask: false,
            downloads_open_folder: false,
            devtools: false,
            links_whatsapp: true,
            links_telegram: true,
            links_discord: true,
            sidebar_collapsed: false,
            active_theme: String::new(),
            custom_html_app: String::new(),
            active_mods: default_active_mods(),
            theme_preset: String::new(),
            ui_radius: default_ui_radius(),
            ui_density: default_ui_density(),
            ui_glow: default_ui_glow(),
            ui_font_preset: String::new(),
            per_profile_tint: true,
            deleted_recovery_enabled: false,
            deleted_recovery_capture_text: true,
            deleted_recovery_show_inline: true,
            deleted_recovery_retention_days: default_recovery_retention_days(),
            deleted_recovery_max_mb: default_recovery_max_mb(),
            // v7.0.0
            focus_mode: false,
            focus_start: String::new(),
            focus_end: String::new(),
            focus_exceptions: default_focus_exceptions(),
            quick_replies: default_quick_replies(),
            sound_whatsapp: true,
            sound_telegram: true,
            sound_discord: true,
            sound_instagram: true,
            scheduled_backup: false,
            scheduled_backup_interval: default_scheduled_backup_interval(),
        }
    }
}

pub struct AppState {
    accounts: Mutex<Vec<Account>>,
    settings: Mutex<Settings>,
    active_account: Mutex<String>,
    /// false enquanto um modal (configurações / nova conta) está aberto —
    /// webviews nativos tapariam o HTML do diálogo por cima.
    webviews_visible: Mutex<bool>,
    /// largura lógica da sidebar (muda ao colapsar) — usada no layout dos webviews.
    sidebar_px: Mutex<f64>,
    /// instante (epoch ms) da última notificação mostrada **por conta** — evita toast
    /// duplicado quando o mesmo evento chega pelo shim JS e pelo título da página,
    /// sem bloquear notificações simultâneas de contas diferentes.
    last_notify_ms: Mutex<std::collections::HashMap<String, u128>>,
    /// Anti-duplicidade de abertura de links (shim JS + `on_new_window`/`on_navigation`).
    last_link_ms: Mutex<std::collections::HashMap<String, u128>>,
    /// Deep link pendente por conta: se o webview ainda está carregando, a URL é
    /// aplicada em `on_page_load`. Também funciona para contas recém-criadas.
    pending_nav: Mutex<std::collections::HashMap<String, String>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            accounts: Mutex::new(Vec::new()),
            settings: Mutex::new(Settings::default()),
            active_account: Mutex::new(String::new()),
            webviews_visible: Mutex::new(true),
            sidebar_px: Mutex::new(SIDEBAR_EXPANDED),
            last_notify_ms: Mutex::new(std::collections::HashMap::new()),
            last_link_ms: Mutex::new(std::collections::HashMap::new()),
            pending_nav: Mutex::new(std::collections::HashMap::new()),
        }
    }
}

// -------------------------------------------------------------------- caminhos
fn app_data_dir(app: &AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
}
fn local_data_dir(app: &AppHandle) -> PathBuf {
    // Windows: %LOCALAPPDATA%\com.nexora.app (Tauri app_local_data_dir); fallback app_data.
    app.path()
        .app_local_data_dir()
        .unwrap_or_else(|_| app_data_dir(app))
}
fn profiles_dir(app: &AppHandle) -> PathBuf {
    local_data_dir(app).join("profiles")
}
fn accounts_file(app: &AppHandle) -> PathBuf {
    app_data_dir(app).join("accounts.json")
}
fn settings_file(app: &AppHandle) -> PathBuf {
    app_data_dir(app).join("nexora-settings.json")
}

// ----------------------------------------------------------------- persistência
fn load_json<T: serde::de::DeserializeOwned + Default>(path: &PathBuf) -> T {
    match fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
        Err(_) => T::default(),
    }
}

fn save_json<T: Serialize>(path: &PathBuf, value: &T) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(text) = serde_json::to_string_pretty(value) {
        let tmp = path.with_extension("tmp");
        if fs::write(&tmp, text).is_ok() {
            let _ = fs::rename(&tmp, path);
        }
    }
}

fn load_accounts(app: &AppHandle) -> Vec<Account> {
    let file: AccountsFile = load_json(&accounts_file(app));
    file.accounts
}
fn save_accounts(app: &AppHandle, accounts: &[Account]) {
    save_json(
        &accounts_file(app),
        &AccountsFile {
            version: 1,
            accounts: accounts.to_vec(),
        },
    );
}
fn load_settings(app: &AppHandle) -> Settings {
    load_json(&settings_file(app))
}
fn save_settings(app: &AppHandle, settings: &Settings) {
    save_json(&settings_file(app), settings);
}

// -------------------------------------------- Deleted Message Recovery (archive)
const RECOVERY_SCHEMA_VERSION: u32 = 1;

/// Nome de arquivo seguro para o id da conta (evita traversal e caracteres inválidos).
fn safe_file_name(value: &str) -> String {
    let mut out: String = value
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if out.is_empty() {
        out.push_str("conta");
    }
    out
}

fn recovery_dir(app: &AppHandle) -> PathBuf {
    app_data_dir(app).join("recovery")
}
fn recovery_file(app: &AppHandle, account_id: &str) -> PathBuf {
    recovery_dir(app).join(format!("{}.json", safe_file_name(account_id)))
}

/// Uma cópia preservada. Campos desconhecidos ficam vazios — nunca inventamos texto.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RecoveredMessage {
    pub id: String,
    pub account_id: String,
    pub service: String,
    pub conversation_id: String,
    pub conversation_name: String,
    pub sender_id: String,
    pub sender_name: String,
    pub original_message_id: String,
    pub dom_key: String,
    pub text: String,
    pub direction: String,
    pub message_type: String,
    pub timestamp_text: String,
    pub captured_at: i64,
    pub deletion_detected: bool,
    pub deletion_detected_at: Option<i64>,
    /// `archived`, `recovered` ou `unrecoverable`.
    pub state: String,
    /// `high`, `medium`, `low` ou `ambiguous`.
    pub confidence: String,
    pub capture_source: String,
    pub schema_version: u32,
}

impl Default for RecoveredMessage {
    fn default() -> Self {
        Self {
            id: String::new(),
            account_id: String::new(),
            service: String::new(),
            conversation_id: String::new(),
            conversation_name: String::new(),
            sender_id: String::new(),
            sender_name: String::new(),
            original_message_id: String::new(),
            dom_key: String::new(),
            text: String::new(),
            direction: "unknown".into(),
            message_type: "text".into(),
            timestamp_text: String::new(),
            captured_at: 0,
            deletion_detected: false,
            deletion_detected_at: None,
            state: "archived".into(),
            confidence: "low".into(),
            capture_source: "dom-observer".into(),
            schema_version: RECOVERY_SCHEMA_VERSION,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RecoveryArchive {
    pub version: u32,
    pub messages: Vec<RecoveredMessage>,
}

impl Default for RecoveryArchive {
    fn default() -> Self {
        Self {
            version: RECOVERY_SCHEMA_VERSION,
            messages: Vec::new(),
        }
    }
}

/// Evento enviado pelo shim injetado no webview pelo canal `document.title`.
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
struct RecoveryPageEvent {
    v: u32,
    kind: String,
    key: String,
    text: String,
    #[serde(rename = "conversationId")]
    conversation_id: String,
    #[serde(rename = "conversationName")]
    conversation_name: String,
    #[serde(rename = "senderName")]
    sender_name: String,
    direction: String,
    #[serde(rename = "timestampText")]
    timestamp_text: String,
    #[serde(rename = "originalMessageId")]
    original_message_id: String,
}

impl Default for RecoveryPageEvent {
    fn default() -> Self {
        Self {
            v: 0,
            kind: String::new(),
            key: String::new(),
            text: String::new(),
            conversation_id: String::new(),
            conversation_name: String::new(),
            sender_name: String::new(),
            direction: "unknown".into(),
            timestamp_text: String::new(),
            original_message_id: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct RecoveryStats {
    pub enabled: bool,
    pub preserved: usize,
    pub deletions_detected: usize,
    pub recovered: usize,
    pub unrecoverable: usize,
    pub accounts: usize,
    pub bytes: usize,
}

fn load_recovery_archive(app: &AppHandle, account_id: &str) -> RecoveryArchive {
    load_json(&recovery_file(app, account_id))
}
fn save_recovery_archive(app: &AppHandle, account_id: &str, archive: &RecoveryArchive) {
    save_json(&recovery_file(app, account_id), archive);
}

fn recovery_archives(app: &AppHandle) -> Vec<RecoveryArchive> {
    let mut out = Vec::new();
    if let Ok(rd) = fs::read_dir(recovery_dir(app)) {
        for entry in rd.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            if let Ok(text) = fs::read_to_string(&path) {
                if let Ok(archive) = serde_json::from_str::<RecoveryArchive>(&text) {
                    out.push(archive);
                }
            }
        }
    }
    out
}

/// FNV-1a estável: usada apenas para compor chave de deduplicação local.
fn recovery_hash(value: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in value.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn recovery_identity(event: &RecoveryPageEvent, account_id: &str) -> String {
    // A chave gerada no webview é a forma mais segura de correlacionar captura e
    // exclusão — mesmo quando o DOM troca o nó da mensagem.
    if !event.original_message_id.trim().is_empty() {
        return format!("id:{}:{}", account_id, event.original_message_id);
    }
    if !event.key.trim().is_empty() {
        return format!("key:{}:{}", account_id, event.key);
    }
    let bucket = event.timestamp_text.chars().take(4).collect::<String>();
    format!(
        "key:{}:{}:{}:{:08x}:{}",
        account_id,
        event.conversation_id,
        event.direction,
        recovery_hash(&event.text),
        bucket
    )
}

fn recovery_limit_bytes(max_mb: u32) -> usize {
    (max_mb as usize).saturating_mul(1024 * 1024)
}

/// Aplica retenção e limite de tamanho. Mantém registros recuperados primeiro.
fn trim_recovery_archive(archive: &mut RecoveryArchive, settings: &Settings) -> bool {
    let before = archive.messages.len();
    let now = now_ms() as i64;
    let retention_ms =
        (settings.deleted_recovery_retention_days as i64).saturating_mul(24 * 60 * 60 * 1000);
    if retention_ms > 0 {
        archive
            .messages
            .retain(|m| now.saturating_sub(m.captured_at) <= retention_ms);
    }

    let limit = recovery_limit_bytes(settings.deleted_recovery_max_mb);
    if limit > 0 {
        let mut current = serde_json::to_string(archive).map(|s| s.len()).unwrap_or(0);
        while current > limit && !archive.messages.is_empty() {
            let victim = archive
                .messages
                .iter()
                .enumerate()
                .min_by_key(|(i, m)| {
                    (
                        if m.state == "recovered" { 1 } else { 0 },
                        m.captured_at,
                        *i as i64,
                    )
                })
                .map(|(i, _)| i);
            match victim {
                Some(i) => {
                    archive.messages.remove(i);
                }
                None => break,
            }
            current = serde_json::to_string(archive).map(|s| s.len()).unwrap_or(0);
        }
    }
    before != archive.messages.len()
}

fn cleanup_recovery_archives(app: &AppHandle, settings: &Settings) -> usize {
    let mut removed = 0usize;
    for mut archive in recovery_archives(app) {
        let account_id = archive
            .messages
            .first()
            .map(|m| m.account_id.clone())
            .unwrap_or_default();
        if trim_recovery_archive(&mut archive, settings) {
            if !account_id.is_empty() {
                save_recovery_archive(app, &account_id, &archive);
            }
            removed += 1;
        }
    }
    removed
}

fn compute_recovery_stats(app: &AppHandle, settings: &Settings) -> RecoveryStats {
    let archives = recovery_archives(app);
    let mut bytes = 0usize;
    if let Ok(rd) = fs::read_dir(recovery_dir(app)) {
        for entry in rd.flatten() {
            if let Ok(meta) = entry.metadata() {
                bytes += meta.len() as usize;
            }
        }
    }
    let mut preserved = 0usize;
    let mut deletions_detected = 0usize;
    let mut recovered = 0usize;
    let mut unrecoverable = 0usize;
    for archive in &archives {
        for m in &archive.messages {
            if m.state != "unrecoverable" {
                preserved += 1;
            }
            if m.deletion_detected {
                deletions_detected += 1;
            }
            match m.state.as_str() {
                "recovered" => recovered += 1,
                "unrecoverable" => unrecoverable += 1,
                _ => {}
            }
        }
    }
    RecoveryStats {
        enabled: settings.deleted_recovery_enabled,
        preserved,
        deletions_detected,
        recovered,
        unrecoverable,
        accounts: archives.len(),
        bytes,
    }
}

fn recovery_render_js(
    app: &AppHandle,
    service: Service,
    account_id: &str,
    payload: serde_json::Value,
) {
    let label = account_window_label(service, account_id);
    let Some(view) = app.get_webview(&label) else {
        return;
    };
    let Ok(json) = serde_json::to_string(&payload) else {
        return;
    };
    let function = if payload
        .get("unavailable")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
    {
        "window.__nexoraRecoveryUnavailable"
    } else {
        "window.__nexoraRecoveryShow"
    };
    let _ = view.eval(format!("if ({function}) {{ {function}({json}); }}"));
}

/// Consulta sob demanda o arquivo local quando o usuário clica na setinha
/// "Recuperar mensagem" ao lado de um aviso de mensagem apagada.
/// Busca exata primeiro pelo `original_message_id` (ID real do WhatsApp) e,
/// só se não houver, pela `dom_key` da captura. Sem fallback de mesma
/// conversa, para nunca devolver o texto de outra mensagem antiga.
fn handle_recovery_lookup(
    app: &AppHandle,
    account_id: &str,
    service: Service,
    event: &RecoveryPageEvent,
) {
    let mut archive = load_recovery_archive(app, account_id);
    let key = event.key.trim();
    let original_message_id = event.original_message_id.trim();

    let found_idx = archive.messages.iter().position(|m| {
        if m.text.trim().is_empty() {
            return false;
        }
        // Só devolve mensagens que já foram apagadas (recovered) ou que
        // batem exatamente por ID/chave (pode estar ainda como archived se o
        // evento de exclusão não foi processado). Nunca por heurística.
        let id_match = !original_message_id.is_empty()
            && !m.original_message_id.is_empty()
            && m.original_message_id == original_message_id;
        let key_match = if !key.is_empty() {
            let variants = [
                key.to_string(),
                format!("id:{}:{}", account_id, key),
                format!("key:{}:{}", account_id, key),
            ];
            variants.iter().any(|v| m.dom_key == *v)
        } else {
            false
        };
        if !(id_match || key_match) {
            return false;
        }
        // recovered sempre ok; archived só se bateu por ID/chave exata (já é o caso aqui)
        m.state == "recovered" || m.state == "archived"
    });

    let payload = match found_idx {
        Some(idx) => {
            // Se ainda estava como archived, marca como recovered agora (o usuário clicou).
            if archive.messages[idx].state == "archived" {
                archive.messages[idx].state = "recovered".into();
                archive.messages[idx].deletion_detected = true;
                if archive.messages[idx].deletion_detected_at.is_none() {
                    archive.messages[idx].deletion_detected_at = Some(now_ms() as i64);
                }
                save_recovery_archive(app, account_id, &archive);
            }
            let m = &archive.messages[idx];
            serde_json::json!({
                "key": key,
                "text": m.text,
                "senderName": m.sender_name,
                "timestampText": m.timestamp_text,
                "conversationName": m.conversation_name,
                "unavailable": false
            })
        }
        None => serde_json::json!({ "key": key, "unavailable": true }),
    };
    recovery_render_js(app, service, account_id, payload);
    log_line(
        app,
        &format!("recovery: consulta inline na conta {account_id}"),
    );
}

fn handle_recovery_event(
    app: &AppHandle,
    account_id: &str,
    service: Service,
    event: RecoveryPageEvent,
) {
    // Recuperacao de mensagens apagadas eh exclusiva para WhatsApp.
    if service != Service::Whatsapp {
        return;
    }
    if event.v != 1 {
        return;
    }
    let settings = {
        let st = app.state::<AppState>();
        let snapshot = st.settings.lock().unwrap().clone();
        snapshot
    };
    if !settings.deleted_recovery_enabled {
        return;
    }
    if event.kind == "lookup" {
        handle_recovery_lookup(app, account_id, service, &event);
        return;
    }
    if event.kind == "capture" && !settings.deleted_recovery_capture_text {
        return;
    }

    let text = event.text.trim().chars().take(1200).collect::<String>();
    if event.kind == "capture" && text.is_empty() {
        return;
    }

    let identity = recovery_identity(&event, account_id);
    let mut archive = load_recovery_archive(app, account_id);
    let now = now_ms() as i64;

    if event.kind == "capture" {
        if let Some(existing) = archive.messages.iter_mut().find(|m| m.dom_key == identity) {
            if existing.text != text && !existing.text.is_empty() {
                existing.confidence = "ambiguous".into();
            } else {
                existing.captured_at = now;
            }
        } else {
            archive.messages.push(RecoveredMessage {
                id: uuid::Uuid::new_v4().simple().to_string(),
                account_id: account_id.to_string(),
                service: format!("{service:?}").to_lowercase(),
                conversation_id: event.conversation_id.clone(),
                conversation_name: event.conversation_name.clone(),
                sender_name: if event.sender_name.trim().is_empty() {
                    if event.direction == "outgoing" {
                        "Você".into()
                    } else {
                        String::new()
                    }
                } else {
                    event.sender_name.clone()
                },
                original_message_id: event.original_message_id.clone(),
                dom_key: identity.clone(),
                text: text.clone(),
                direction: event.direction.clone(),
                timestamp_text: event.timestamp_text.clone(),
                captured_at: now,
                confidence: if event.original_message_id.trim().is_empty() {
                    "medium".into()
                } else {
                    "high".into()
                },
                ..Default::default()
            });
        }
    } else if event.kind == "delete" {
        let found = archive
            .messages
            .iter()
            .position(|m| m.dom_key == identity && m.state != "unrecoverable");
        if let Some(i) = found {
            let record = &mut archive.messages[i];
            let recovered = record.confidence != "ambiguous";
            let payload = if recovered {
                record.deletion_detected = true;
                record.deletion_detected_at = Some(now);
                record.state = "recovered".into();
                serde_json::json!({
                    "key": record.dom_key,
                    "text": record.text,
                    "senderName": record.sender_name,
                    "timestampText": record.timestamp_text,
                    "conversationName": record.conversation_name,
                    "unavailable": false
                })
            } else {
                // Correlação dúbia: não inventamos conteúdo. A cópia é marcada
                // como não recuperável para evitar exibir texto errado.
                record.state = "unrecoverable".into();
                serde_json::json!({ "key": record.dom_key, "unavailable": true })
            };
            if settings.deleted_recovery_show_inline {
                recovery_render_js(app, service, account_id, payload);
            }
            let kind = if recovered {
                "recovered"
            } else {
                "unrecoverable"
            };
            let _ = app.emit(
                "recovery-updated",
                serde_json::json!({ "kind": kind, "accountId": account_id }),
            );
            log_line(
                app,
                &format!("recovery: exclusão {kind} na conta {account_id}"),
            );
        } else {
            archive.messages.push(RecoveredMessage {
                id: uuid::Uuid::new_v4().simple().to_string(),
                account_id: account_id.to_string(),
                service: format!("{service:?}").to_lowercase(),
                conversation_id: event.conversation_id.clone(),
                conversation_name: event.conversation_name.clone(),
                dom_key: identity.clone(),
                state: "unrecoverable".into(),
                confidence: "low".into(),
                captured_at: now,
                deletion_detected: true,
                deletion_detected_at: Some(now),
                ..Default::default()
            });
            if settings.deleted_recovery_show_inline {
                recovery_render_js(
                    app,
                    service,
                    account_id,
                    serde_json::json!({
                        "key": identity,
                        "unavailable": true
                    }),
                );
            }
            let _ = app.emit(
                "recovery-updated",
                serde_json::json!({ "kind": "unrecoverable", "accountId": account_id }),
            );
            log_line(
                app,
                &format!("recovery: exclusão sem cópia local na conta {account_id}"),
            );
        }
    } else {
        return;
    }

    if trim_recovery_archive(&mut archive, &settings) {
        log_line(
            app,
            &format!("recovery: limpeza por retenção/limite na conta {account_id}"),
        );
    }
    save_recovery_archive(app, account_id, &archive);
}

#[tauri::command]
fn recovery_stats(app: AppHandle, state: State<'_, AppState>) -> RecoveryStats {
    let settings = state.settings.lock().unwrap().clone();
    compute_recovery_stats(&app, &settings)
}

#[tauri::command]
fn recovery_list(
    app: AppHandle,
    account_id: Option<String>,
    filter: Option<String>,
    limit: Option<usize>,
) -> Vec<RecoveredMessage> {
    let needle = filter.unwrap_or_default().trim().to_lowercase();
    let wanted_id = account_id.unwrap_or_default();
    let mut out: Vec<RecoveredMessage> = recovery_archives(&app)
        .into_iter()
        .flat_map(|a| a.messages)
        .filter(|m| wanted_id.is_empty() || m.account_id == wanted_id)
        .filter(|m| {
            if needle.is_empty() {
                true
            } else {
                m.text.to_lowercase().contains(&needle)
                    || m.conversation_name.to_lowercase().contains(&needle)
                    || m.sender_name.to_lowercase().contains(&needle)
            }
        })
        .collect();
    out.sort_by(|a, b| b.captured_at.cmp(&a.captured_at));
    if let Some(limit) = limit {
        out.truncate(limit);
    }
    out
}

#[tauri::command]
fn recovery_export(app: AppHandle, path: String) -> Result<usize, String> {
    let mut out = PathBuf::from(path.trim());
    if out.as_os_str().is_empty() {
        return Err("Caminho inválido para exportar o histórico.".into());
    }
    if out.extension().and_then(|e| e.to_str()) != Some("json") {
        out.set_extension("json");
    }
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let records: Vec<RecoveredMessage> = recovery_archives(&app)
        .into_iter()
        .flat_map(|a| a.messages)
        .collect();
    let count = records.len();
    let document = serde_json::json!({
        "format": "nexora-recovery",
        "version": RECOVERY_SCHEMA_VERSION,
        "exported_at_ms": now_ms() as u64,
        "note": "Registros preservados localmente pelo módulo Deleted Message Recovery.",
        "records": records
    });
    let text = serde_json::to_string_pretty(&document).map_err(|e| e.to_string())?;
    fs::write(&out, text).map_err(|e| format!("não foi possível salvar o histórico: {e}"))?;
    log_line(
        &app,
        &format!("histórico de recuperação exportado: {}", out.display()),
    );
    Ok(count)
}

#[tauri::command]
fn recovery_clear(
    app: AppHandle,
    account_id: Option<String>,
    only_recovered: Option<bool>,
) -> Result<usize, String> {
    let wanted_id = account_id.unwrap_or_default();
    let only_recovered = only_recovered.unwrap_or(false);
    let mut removed = 0usize;
    for path in fs::read_dir(recovery_dir(&app))
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("json"))
    {
        let text = match fs::read_to_string(&path) {
            Ok(t) => t,
            Err(_) => continue,
        };
        let mut archive: RecoveryArchive = match serde_json::from_str(&text) {
            Ok(a) => a,
            Err(_) => continue,
        };
        let belongs = archive
            .messages
            .first()
            .map(|m| m.account_id == wanted_id)
            .unwrap_or(false);
        if !wanted_id.is_empty() && !belongs {
            continue;
        }
        if only_recovered {
            let before = archive.messages.len();
            archive.messages.retain(|m| m.state != "recovered");
            removed += before - archive.messages.len();
            save_json(&path, &archive);
        } else {
            removed += archive.messages.len();
            let _ = fs::remove_file(&path);
        }
    }
    let _ = app.emit("recovery-updated", serde_json::json!({ "kind": "cleared" }));
    Ok(removed)
}

/// Aplica a política de retenção e limite de tamanho em todos os arquivos de
/// recuperação locais (útil para forçar a limpeza após mudar as configurações).
#[tauri::command]
fn recovery_cleanup(app: AppHandle, state: State<'_, AppState>) -> Result<usize, String> {
    let settings = state.settings.lock().unwrap().clone();
    let removed = cleanup_recovery_archives(&app, &settings);
    let _ = app.emit("recovery-updated", serde_json::json!({ "kind": "cleaned" }));
    Ok(removed)
}

// --------------------------------------------------------------- WebView por conta
fn profile_dir(app: &AppHandle, id: &str) -> PathBuf {
    profiles_dir(app).join(format!("nexora-{id}"))
}

/// Pasta de perfil WebView2 por conta. O Instagram usa uma pasta exclusiva do
/// serviço para que cookies/localStorage da sessão não compartilhem perfil com
/// os outros mensageiros e sobrevivam ao restart do Nexora.
fn account_profile_dir(app: &AppHandle, service: Service, id: &str) -> PathBuf {
    if service == Service::Instagram {
        profiles_dir(app).join(format!("nexora-instagram-{id}"))
    } else {
        profile_dir(app, id)
    }
}

/// Identificador do perfil nomeado do WebView2. Distinto para o Instagram
/// (mesmo id de conta) para garantir isolamento total da sessão.
fn account_profile_ident(service: Service, id: &str) -> [u8; 16] {
    if service == Service::Instagram {
        profile_ident(&format!("ig-{id}"))
    } else {
        profile_ident(id)
    }
}

/// Onde o WebView2 pode ter gravado o perfil nomeado de uma conta: no `data_directory`
/// da própria conta e no diretório de dados local padrão (caso o ambiente seja
/// compartilhado entre os webviews da mesma janela).
fn profile_lookup_roots(app: &AppHandle) -> Vec<PathBuf> {
    let mut v = vec![local_data_dir(app), profiles_dir(app)];
    if let Some(parent) = local_data_dir(app).parent() {
        v.push(parent.join(APP_ID));
    }
    v
}

fn account_window_label(service: Service, id: &str) -> String {
    format!("{}-{id}", service.window_prefix())
}

fn is_account_window_label(label: &str) -> bool {
    Service::ALL
        .iter()
        .any(|s| label.starts_with(&format!("{}-", s.window_prefix())))
}

/// Label do webview de uma conta, prefirindo o que já existe (o serviço pode ter
/// mudado em um arquivo editado à mão). Cai para o serviço salvo ou WhatsApp.
fn window_label_for_id(app: &AppHandle, id: &str) -> String {
    for service in Service::ALL {
        let label = account_window_label(service, id);
        if app.get_webview(&label).is_some() {
            return label;
        }
    }
    let service = app
        .state::<AppState>()
        .accounts
        .lock()
        .ok()
        .and_then(|accounts| accounts.iter().find(|a| a.id == id).map(|a| a.service))
        .unwrap_or_default();
    account_window_label(service, id)
}

/// **Tudo na MESMA janela do Nexora** (Etapa 10): em vez de janelas separadas por
/// conta, cada conta vira um **webview filho embutido** na janela `main`, à direita
/// da sidebar; troca de conta = mostrar/esconder o webview certo. Sessão WebView2
/// continua **isolada por conta** (`data_directory`).
const SIDEBAR_EXPANDED: f64 = 200.0;
const SIDEBAR_COLLAPSED: f64 = 56.0;

fn main_window(app: &AppHandle) -> Option<tauri::window::Window> {
    app.get_window("main")
}

/// Área de conteúdo (à direita da sidebar) em **pixels físicos**, respeitando o
/// DPI/scale do Windows. Retorna (x, y, w, h).
fn content_bounds(app: &AppHandle) -> (f64, f64, f64, f64) {
    let sidebar_logical = app
        .state::<AppState>()
        .sidebar_px
        .lock()
        .map(|v| *v)
        .unwrap_or(SIDEBAR_EXPANDED);
    if let Some(win) = main_window(app) {
        let scale = win.scale_factor().unwrap_or(1.0);
        if let Ok(phys) = win.inner_size() {
            let sidebar = sidebar_logical * scale;
            let w = (phys.width as f64 - sidebar).max(1.0);
            let h = (phys.height as f64).max(1.0);
            return (sidebar, 0.0, w, h);
        }
    }
    (sidebar_logical, 0.0, 900.0, 700.0)
}

/// Posiciona todos os webviews de conta na área de conteúdo (à direita da sidebar)
/// e mostra só o da conta ativa; esconde os demais. Chamado no start, resize,
/// scale-change e troca de conta. Se um modal estiver aberto (`webviews_visible=false`),
/// esconde TODOS (senão o webview nativo taparia o diálogo HTML por cima).
fn layout_account_webviews(app: &AppHandle) {
    let (x, y, w, h) = content_bounds(app);

    let st = app.state::<AppState>();
    let active = st.active_account.lock().unwrap().clone();
    let active_label = if active.is_empty() {
        String::new()
    } else {
        window_label_for_id(app, &active)
    };
    let visible = st.webviews_visible.lock().map(|v| *v).unwrap_or(true);

    for (label, webview) in app.webviews() {
        if !is_account_window_label(&label) {
            continue;
        }
        // webviews nativos precisam de coordenadas FÍSICAS (com escala do SO)
        let _ = webview.set_position(tauri::Position::Physical(tauri::PhysicalPosition {
            x: x.round() as i32,
            y: y.round() as i32,
        }));
        let _ = webview.set_size(tauri::Size::Physical(tauri::PhysicalSize {
            width: w.round() as u32,
            height: h.round() as u32,
        }));
        if visible && label == active_label {
            let _ = webview.show();
        } else {
            let _ = webview.hide();
        }
    }
}

/// Reposiciona/mostra os webviews SEM bloquear a thread chamadora: envia para a
/// *main thread* (as APIs de webview só funcionam lá). Chamado de comandos (worker
/// threads) e do `setup` diferido. Nunca chamar `add_child` da main thread!
fn schedule_layout(app: &AppHandle) {
    let app2 = app.clone();
    let _ = app.run_on_main_thread(move || layout_account_webviews(&app2));
}

/// **Isolamento real de sessão por conta (WebView2):** além de `data_directory`,
/// cada conta recebe um `profile_identifier` (16 bytes) único. No Windows o WebView2
/// cria um **perfil por identificador** (cookies, IndexedDB, storage independentes),
/// então duas contas nunca abrem a mesma sessão. Determinístico pelo id da conta.
fn profile_ident(id: &str) -> [u8; 16] {
    let mut bytes = [0u8; 16];
    for (i, b) in id.bytes().take(16).enumerate() {
        bytes[i] = b;
    }
    bytes
}

fn create_or_focus_account_window(app: &AppHandle, account: &Account) -> tauri::Result<()> {
    let service = account.service;
    let label = account_window_label(service, &account.id);

    // já existe nesta janela? apenas mostra/reposiciona.
    if let Some(view) = app.get_webview(&label) {
        let _ = view.show();
        let _ = view.set_focus();
        schedule_layout(app);
        return Ok(());
    }

    // garante que é a conta ativa antes de reposicionar
    {
        let st = app.state::<AppState>();
        *st.active_account.lock().unwrap() = account.id.clone();
    }

    let url = url::Url::parse(service.url()).expect("valid service url");
    let data_dir = account_profile_dir(app, service, &account.id);
    let _ = fs::create_dir_all(&data_dir);
    let ident = account_profile_ident(service, &account.id);
    let ident_hex: String = ident.iter().map(|b| format!("{b:02x}")).collect();
    log_line(
        app,
        &format!("create webview label={} profile={}", label, ident_hex),
    );

    let settings = app.state::<AppState>().settings.lock().unwrap().clone();

    let app_for_load = app.clone();
    let id_for_load = account.id.clone();
    let label_for_load = label.clone();

    let mut builder = tauri::WebviewBuilder::new(&label, WebviewUrl::External(url))
        .data_directory(data_dir)
        // perfil WebView2 exclusivo → cookies/storage separados mesmo se o ambiente for compartilhado
        .profile_identifier(ident);

    if service == Service::Instagram {
        // Instagram: só a webview oficial. Nenhum bridge/shim injetado (inclusive
        // na página de login/2FA/challenge). User-Agent desktop fixo e estável,
        // aplicado nativamente pelo WebView2 — sem rotação nem limpeza de cookies.
        builder = builder.user_agent(INSTAGRAM_USER_AGENT);
    } else {
        builder = builder
            // Força User-Agent de Chrome no Linux para serviços web exibirem
            // "Continuar conectado / Manter sessão" (ex.: WhatsApp Web).
            .initialization_script(USER_AGENT_SHIM_JS)
            // intercepta a Notification API ANTES dos scripts do serviço: assim os
            // toasts nativos do Windows usam o remetente/mensagem reais.
            // O Discord usa seu próprio shim (marcador DI); WA/TG usam o shim WN.
            .initialization_script(if service == Service::Discord {
                discord_shim_js(service)
            } else {
                notify_shim_js(service)
            })
            // Deleted Message Recovery: observa mensagens acessíveis ANTES dos scripts
            // do serviço. Exclusivo para WhatsApp nesta fase; Discord, Telegram e
            // Instagram não recebem o shim de recuperacao.
            .initialization_script(if service == Service::Whatsapp {
                recovery_shim_js(
                    settings.deleted_recovery_enabled,
                    settings.deleted_recovery_show_inline,
                )
            } else {
                String::new()
            });
        // Linux: fallback de colagem de imagem do clipboard para as conversas
        // (WebKitGTK < 2.54.1 omite imagens do clipboardData do paste).
        #[cfg(target_os = "linux")]
        {
            builder = builder.initialization_script(LINUX_CLIPBOARD_PASTE_JS);
        }
    }
    // Linux: sem o plugin `autoaudiosink`, qualquer mídia aborta o WebKitWebProcess.
    // Aplica a todas as contas (inclusive Instagram), antes do carregamento da página.
    #[cfg(target_os = "linux")]
    {
        if !linux_gst_audio_ok() {
            builder = builder.initialization_script(LINUX_NO_GST_AUDIO_SINK_JS);
        }
    }
    let mut builder = builder
        // **arrastar-e-soltar arquivos no WhatsApp**: o Tauri por padrão instala um handler
        // OLE que CONSOME o drag-drop e impede o HTML5 nativo do WebView2. Desativar →
        // soltar arquivo em web.whatsapp.com funciona (anexos, imagens, docs).
        .disable_drag_drop_handler();

    // Links abertos via `window.open`/target=_blank → o `on_navigation` não vê.
    // Aqui negamos a janela popup e mandamos o link para o destino certo (navegador,
    // ou o próprio webview do serviço quando é um deep link do Telegram).
    let app_for_popup = app.clone();
    let label_popup = label.clone();
    builder = builder.on_new_window(move |popup_url, _features| {
        let target = popup_url.to_string();
        log_line(&app_for_popup, &format!("on_new_window: {target}"));
        if service == Service::Telegram {
            if let Some(web) = telegram_web_url(&target) {
                if let Some(view) = app_for_popup.get_webview(&label_popup) {
                    let _ = view.eval(format!("window.location.href = {web:?};"));
                }
                return tauri::webview::NewWindowResponse::Deny;
            }
        }
        // No Instagram, login/2FA/onetap/challenge/checkpoint podem abrir popup
        // interno: mantém a navegação dentro do próprio webview (mesma sessão).
        if service == Service::Instagram && service.is_allowed_url(&target) {
            if let Some(view) = app_for_popup.get_webview(&label_popup) {
                let _ = view.eval(format!("window.location.href = {target:?};"));
            }
            return tauri::webview::NewWindowResponse::Deny;
        }
        // link de conversa de outro serviço (ex.: wa.me aberto no Telegram)
        if service_link(&target).is_some_and(|(svc, _)| svc != service)
            && route_service_link(&app_for_popup, &target)
        {
            return tauri::webview::NewWindowResponse::Deny;
        }
        if target.starts_with("http://") || target.starts_with("https://") {
            if !service.is_allowed_url(&target) {
                let app = app_for_popup.clone();
                #[cfg(target_os = "linux")]
                {
                    // No Linux, não abrir navegador sozinho por popups dos serviços.
                    log_line(&app, &format!("popup externo bloqueado no Linux: {target}"));
                    return tauri::webview::NewWindowResponse::Deny;
                }
                #[cfg(not(target_os = "linux"))]
                {
                    tauri::async_runtime::spawn(async move {
                        let _ = open_external(&app, &target).await;
                    });
                }
                return tauri::webview::NewWindowResponse::Deny;
            }
        }
        tauri::webview::NewWindowResponse::Deny
    });

    // Permissões do WebView2: microfone liberado (gravação de áudio). Notificações
    // ficam negadas DE PROPÓSITO: o toast é emitido pelo Rust (shim JS + fallback por
    // título); se o WebView2 também notificasse, o usuário veria toast duplicado.
    builder = builder.on_permission_request(|_webview, kind| match kind {
        tauri::webview::PermissionKind::Microphone => tauri::webview::PermissionResponse::Allow,
        tauri::webview::PermissionKind::Notifications => tauri::webview::PermissionResponse::Deny,
        _ => tauri::webview::PermissionResponse::Default,
    });

    // Downloads: pasta configurável, "Salvar como…" e abrir a pasta ao concluir.
    // AppState é lido a cada evento, então mudanças em Configurações valem na hora.
    let app_for_dl = app.clone();
    builder = builder.on_download(move |webview, event| match event {
        tauri::webview::DownloadEvent::Requested { destination, .. } => {
            let (ask, folder) = {
                let st = app_for_dl.state::<AppState>();
                let s = st.settings.lock().unwrap();
                (s.downloads_ask, s.downloads_path.clone())
            };
            // pasta só é usada se existir/criar com sucesso (senão mantém o padrão)
            let folder = {
                let trimmed = folder.trim();
                if trimmed.is_empty() {
                    None
                } else {
                    let dir = PathBuf::from(trimmed);
                    if dir.is_absolute() && fs::create_dir_all(&dir).is_ok() {
                        Some(dir)
                    } else {
                        None
                    }
                }
            };

            #[cfg(windows)]
            {
                if ask {
                    let owner = webview
                        .window()
                        .hwnd()
                        .map(|h| h.0 as windows_sys::Win32::Foundation::HWND)
                        .unwrap_or(std::ptr::null_mut());
                    match save_as_dialog(
                        owner,
                        destination,
                        folder.as_ref().and_then(|p| p.to_str()),
                    ) {
                        Some(path) => {
                            *destination = path;
                            return true;
                        }
                        None => return false, // cancelado → cancela o download
                    }
                }
            }
            #[cfg(not(windows))]
            let _ = ask;

            if let Some(dir) = folder {
                if let Some(name) = destination.file_name().map(|n| n.to_os_string()) {
                    *destination = dir.join(name);
                }
            }
            true
        }
        tauri::webview::DownloadEvent::Finished { path, success, .. } => {
            let open_folder = {
                let st = app_for_dl.state::<AppState>();
                let s = st.settings.lock().unwrap();
                s.downloads_open_folder
            };
            if success && open_folder {
                if let Some(p) = path {
                    #[cfg(windows)]
                    reveal_in_explorer(&p);
                    #[cfg(not(windows))]
                    let _ = p;
                }
            }
            true
        }
        _ => true,
    });

    // Política de links: só domínios do serviço na janela; resto abre no navegador.
    // No Telegram, t.me/tg:// viram deep link dentro do próprio Telegram Web.
    builder = builder.on_navigation(move |nav_url| {
        let target = nav_url.to_string();
        if service == Service::Telegram {
            if let Some(web) = telegram_web_url(&target) {
                if let Some(view) = app_for_load.get_webview(&label_for_load) {
                    let _ = view.eval(format!("window.location.href = {web:?};"));
                }
                return false;
            }
        }
        // link de conversa de outro serviço → conta correspondente
        if service_link(&target).is_some_and(|(svc, _)| svc != service)
            && route_service_link(&app_for_load, &target)
        {
            return false;
        }
        if service.is_allowed_url(&target) {
            true
        } else {
            let app = app_for_load.clone();
            log_line(&app, &format!("on_navigation (bloqueado): {target}"));
            #[cfg(target_os = "linux")]
            {
                // No Linux, não abrir navegador sozinho por navegação interna dos serviços.
                return false;
            }
            #[cfg(not(target_os = "linux"))]
            {
                tauri::async_runtime::spawn(async move {
                    let _ = open_external(&app, &target).await;
                });
            }
            false
        }
    });

    // Não-lidas a partir do título `(N) WhatsApp` + toast quando o número sobe.
    let app_title = app.clone();
    let id_title = id_for_load.clone();
    builder = builder.on_document_title_changed(move |_win, title| {
        // clique esquerdo num link externo (capturado pelo shim JS antes do WhatsApp)
        if let Some(target) = parse_link_title(&title) {
            let target = target.trim().to_string();
            log_line(&app_title, &format!("clique em link (shim): {target}"));
            #[cfg(target_os = "linux")]
            {
                // No Linux, não abrir navegador sozinho por cliques automáticos do shim JS.
                // Cliques explícitos do usuário ainda funcionam pelo comando `open_external_url`.
                log_line(
                    &app_title,
                    &format!("clique externo bloqueado no Linux: {target}"),
                );
                return;
            }
            #[cfg(not(target_os = "linux"))]
            {
                let app = app_title.clone();
                tauri::async_runtime::spawn(async move {
                    if !route_service_link(&app, &target)
                        && (target.starts_with("http://") || target.starts_with("https://"))
                    {
                        let _ = open_external(&app, &target).await;
                    }
                });
            }
            return;
        }
        // foto de perfil capturada da página do WhatsApp (canvas → data URL)
        if let Some(data) = parse_avatar_title(&title) {
            handle_captured_avatar(&app_title, &id_title, &data, service);
            return;
        }
        // foto de perfil capturada da página do Telegram (canvas → data URL)
        if let Some(data) = decode_marked(&title, TG_AVATAR_MARK) {
            handle_captured_avatar(&app_title, &id_title, &data, service);
            return;
        }
        // foto de perfil capturada da página do Discord (canvas → data URL)
        if let Some(data) = decode_marked(&title, DISCORD_AVATAR_MARK) {
            handle_captured_avatar(&app_title, &id_title, &data, service);
            return;
        }
        // foto de perfil capturada da página do Instagram (canvas → data URL)
        if let Some(data) = decode_marked(&title, INSTAGRAM_AVATAR_MARK) {
            handle_captured_avatar(&app_title, &id_title, &data, service);
            return;
        }
        // canal de notificação rica do shim JS (conta + contato + mensagem)
        if let Some(notification) = parse_notify_title(&title) {
            notify_from_page(&app_title, &id_title, &notification);
            return;
        }
        // canal de notificação do Discord (shim JS → Rust)
        if let Some(notification) = parse_discord_title(&title) {
            notify_from_page(&app_title, &id_title, &notification);
            return;
        }
        // Deleted Message Recovery: captura/exclusão enviados pelo shim do webview
        if let Some(event) = parse_recovery_title(&title) {
            let app = app_title.clone();
            let id = id_title.clone();
            tauri::async_runtime::spawn(async move {
                handle_recovery_event(&app, &id, service, event);
            });
            return;
        }
        let unread = parse_unread(&title);
        let prev = {
            let st = app_title.state::<AppState>();
            let accs = st.accounts.lock().unwrap();
            accs.iter()
                .find(|a| a.id == id_title)
                .map(|a| a.unread)
                .unwrap_or(0)
        };
        set_account_unread(&app_title, &id_title, unread);
        if unread > prev {
            maybe_notify_unread(&app_title, &id_title, unread);
        }
    });

    // aplica customizações (CSS/JS global + por conta, tema escuro WA), zoom e mute ao carregar
    let app_load = app.clone();
    let id_load = id_for_load.clone();
    let zoom = account.zoom;
    let acc_custom_js = account.custom_js.clone();
    let mute = settings.mute_all;
    let builder = builder
        .background_color(if settings.force_wa_dark {
            tauri::webview::Color(11, 20, 26, 255) // #0b141a
        } else {
            tauri::webview::Color(245, 245, 245, 255)
        })
        .on_page_load(move |win, payload| {
            if payload.event() == tauri::webview::PageLoadEvent::Finished {
                let app = app_load.clone();
                let id = id_load.clone();
                let win = win.clone();
                let acc_custom_js = acc_custom_js.clone();
                tauri::async_runtime::spawn(async move {
                    apply_account_customizations(
                        &app,
                        &win,
                        &id,
                        service,
                        zoom,
                        mute,
                        &acc_custom_js,
                    );
                    // deep link recebido antes da página terminar de carregar
                    let pending = app
                        .state::<AppState>()
                        .pending_nav
                        .lock()
                        .unwrap()
                        .remove(&id);
                    if let Some(target) = pending {
                        let _ = win.eval(format!("window.location.href = {target:?};"));
                    }
                });
            }
        });

    // insere como webview filho NA MESMA janela `main`, ocupando a área de conteúdo.
    // Coordenadas FÍSICAS (com escala do SO), senão fica 1x1 no HiDPI e parece "nada".
    if let Some(window) = main_window(app) {
        let (x, y, w, h) = content_bounds(app);
        let _child = window.add_child(
            builder,
            tauri::Position::Physical(tauri::PhysicalPosition {
                x: x.round() as i32,
                y: y.round() as i32,
            }),
            tauri::Size::Physical(tauri::PhysicalSize {
                width: w.round() as u32,
                height: h.round() as u32,
            }),
        )?;
        schedule_layout(app);
    }

    Ok(())
}

fn parse_unread(title: &str) -> u32 {
    let title = title.trim();
    if let Some(rest) = title.strip_prefix('(') {
        if let Some(end) = rest.find(')') {
            if let Ok(n) = rest[..end].trim().parse::<u32>() {
                return n;
            }
        }
    }
    0
}

fn set_account_unread(app: &AppHandle, id: &str, unread: u32) {
    let st = app.state::<AppState>();
    let total = {
        let mut accounts = st.accounts.lock().unwrap();
        if let Some(acc) = accounts.iter_mut().find(|a| a.id == id) {
            acc.unread = unread;
        }
        accounts.iter().map(|a| a.unread).sum::<u32>()
    };
    update_tray_badge(app, total);
    let _ = app.emit("unread-changed", total);
    let _ = app.emit("accounts-changed", ());
}

/// Mostra/oculta o ícone da bandeja (o tray é criado sempre; a preferência só controla a
/// visibilidade). Sem isso, "Mostrar ícone na bandeja" não teria efeito.
fn apply_tray_visibility(app: &AppHandle, visible: bool) {
    if let Some(tray) = app.tray_by_id("main") {
        let _ = tray.set_visible(visible);
    }
}

fn update_tray_badge(app: &AppHandle, total: u32) {
    if let Some(tray) = app.tray_by_id("main") {
        let tip = if total > 0 {
            format!("{APP_NAME} — {total} não lidas")
        } else {
            APP_NAME.to_string()
        };
        let _ = tray.set_tooltip(Some(tip));
    }
    // título da janela com badge, como no app original
    if let Some(win) = main_window(app) {
        let title = if total > 0 {
            format!("({total}) {APP_NAME}")
        } else {
            APP_NAME.to_string()
        };
        let _ = win.set_title(&title);
    }
}

// ------------------------------------------------------------------- deep links
/// Converte um link de conversa do WhatsApp para a URL do WhatsApp Web.
fn whatsapp_chat_url(arg: &str) -> Option<String> {
    let lower = arg.to_ascii_lowercase();
    let looks_whatsapp = lower.starts_with("whatsapp://")
        || lower.starts_with("nexora://")
        || lower.contains("wa.me/")
        || lower.contains("api.whatsapp.com/send")
        || lower.contains("web.whatsapp.com/send");
    if !looks_whatsapp {
        return None;
    }
    extract_phone(arg).map(|phone| format!("{WHATSAPP_URL}send?phone={phone}"))
}

/// Converte links `https://t.me/...` em equivalentes `tg://...`.
fn tme_to_tg(raw: &str) -> Option<String> {
    let u = url::Url::parse(raw).ok()?;
    let host = u.host_str()?.to_ascii_lowercase();
    if !matches!(
        host.as_str(),
        "t.me" | "telegram.me" | "www.t.me" | "www.telegram.me"
    ) {
        return None;
    }
    let path = u.path().trim_start_matches('/').trim_end_matches('/');
    if path.is_empty() {
        return None;
    }
    let segs: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    if segs.is_empty() {
        return None;
    }
    let params: Vec<(String, String)> =
        url::form_urlencoded::parse(u.query().unwrap_or("").as_bytes())
            .into_owned()
            .collect();
    let param = |key: &str| {
        params
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v.clone())
    };

    let first = segs[0];
    let out = match first {
        // links de pré-visualização pública: /s/<canal>[/<post>]
        "s" | "S" => {
            let username = segs.get(1)?;
            let mut q = format!("tg://resolve?domain={username}");
            if let Some(post) = segs
                .get(2)
                .filter(|s| s.chars().all(|c| c.is_ascii_digit()))
            {
                q.push_str(&format!("&post={post}"));
            }
            q
        }
        // mensagem em canal privado: /c/<canal>/<post>
        "c" | "C" => {
            let channel = segs.get(1)?;
            let post = segs.get(2)?;
            if !channel.chars().all(|c| c.is_ascii_digit())
                || !post.chars().all(|c| c.is_ascii_digit())
            {
                return None;
            }
            format!("tg://privatepost?channel={channel}&post={post}")
        }
        "share" if segs.get(1) == Some(&"url") => {
            let mut q = String::from("tg://msg_url");
            if let Some(url) = param("url") {
                q.push_str("?url=");
                q.push_str(
                    &url::form_urlencoded::byte_serialize(url.as_bytes()).collect::<String>(),
                );
            }
            if let Some(text) = param("text") {
                q.push_str(if q.contains('?') { "&text=" } else { "?text=" });
                q.push_str(
                    &url::form_urlencoded::byte_serialize(text.as_bytes()).collect::<String>(),
                );
            }
            q
        }
        "joinchat" => format!("tg://join?invite={}", segs.get(1)?),
        "addstickers" => format!("tg://addstickers?set={}", segs.get(1)?),
        "addemoji" => format!("tg://addemoji?set={}", segs.get(1)?),
        "login" => format!("tg://login?token={}", segs.get(1)?),
        "setlanguage" => format!("tg://setlanguage?lang={}", segs.get(1)?),
        "socks" | "proxy" => {
            let mut q = format!("tg://{first}");
            for (i, (k, v)) in params.iter().enumerate() {
                q.push_str(if i == 0 { "?" } else { "&" });
                q.push_str(k);
                q.push('=');
                q.push_str(v);
            }
            q
        }
        invite if invite.starts_with('+') => format!("tg://join?invite={}", &invite[1..]),
        username => {
            let mut q = format!("tg://resolve?domain={username}");
            if let Some(post) = segs
                .get(1)
                .filter(|s| s.chars().all(|c| c.is_ascii_digit()))
            {
                q.push_str(&format!("&post={post}"));
            }
            for key in ["single", "comment", "start", "startgroup", "ref"] {
                match param(key) {
                    // `?single` é um flag sem valor
                    Some(value) if value.is_empty() && key == "single" => {
                        q.push_str("&single");
                    }
                    Some(value) if !value.is_empty() => {
                        q.push('&');
                        q.push_str(key);
                        q.push('=');
                        q.push_str(&value);
                    }
                    _ => {}
                }
            }
            q
        }
    };
    if out.starts_with("tg://msg_url") && !out.contains('?') {
        return None;
    }
    Some(out)
}

/// Converte `tg://...` / `https://t.me/...` na URL do Telegram Web A que processa
/// deep links via `#?tgaddr=`. Retorna `None` para links que não são do Telegram.
fn telegram_web_url(target: &str) -> Option<String> {
    let trimmed = target.trim();
    let lower = trimmed.to_ascii_lowercase();
    let tg = if lower.starts_with("tg://") {
        trimmed.to_string()
    } else if lower.starts_with("https://t.me/")
        || lower.starts_with("http://t.me/")
        || lower.starts_with("https://telegram.me/")
        || lower.starts_with("http://telegram.me/")
        || lower.starts_with("https://www.telegram.me/")
        || lower.starts_with("http://www.telegram.me/")
        || lower.starts_with("https://www.t.me/")
        || lower.starts_with("http://www.t.me/")
    {
        tme_to_tg(trimmed)?
    } else {
        return None;
    };
    let encoded: String = url::form_urlencoded::byte_serialize(tg.as_bytes()).collect();
    Some(format!("{TELEGRAM_URL}#?tgaddr={encoded}"))
}

/// Classifica um link externo e devolve o serviço + URL para abrir dentro do app.
fn service_link(target: &str) -> Option<(Service, String)> {
    if let Some(url) = whatsapp_chat_url(target) {
        return Some((Service::Whatsapp, url));
    }
    if let Some(url) = telegram_web_url(target) {
        return Some((Service::Telegram, url));
    }
    None
}

/// Extrai número de telefone de `whatsapp://send?phone=`, `whatsapp://chat?phone=`,
/// `whatsapp://NUM`, `nexora://...`, `wa.me/NUM`, `api.whatsapp.com/send?phone=NUM`.
pub fn extract_phone(message: &str) -> Option<String> {
    let lower = message.to_lowercase();
    // parâmetro `phone=` explícito tem prioridade
    for key in ["phone=", "?phone=", "&phone="] {
        if let Some(idx) = lower.find(key) {
            let after = &message[idx + key.len()..];
            let digits: String = after
                .chars()
                .take_while(|c| {
                    c.is_ascii_digit()
                        || *c == '+'
                        || *c == ' '
                        || *c == '-'
                        || *c == '('
                        || *c == ')'
                })
                .filter(|c| c.is_ascii_digit())
                .collect();
            if !digits.is_empty() {
                return Some(digits);
            }
        }
    }
    // whatsapp://NUM  /  nexora://NUM  /  wa.me/NUM
    for prefix in [
        "whatsapp://send?phone=",
        "whatsapp://chat?phone=",
        "whatsapp://",
        "nexora://",
        "wa.me/",
    ] {
        if let Some(idx) = lower.find(&prefix.to_lowercase()) {
            let after = &message[idx + prefix.len()..];
            let digits: String = after
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '+')
                .filter(|c| c.is_ascii_digit())
                .collect();
            if !digits.is_empty() {
                return Some(digits);
            }
        }
    }
    None
}

/// `ShellExecuteW` no próprio processo (quem entrega a URL ao navegador padrão).
#[cfg(windows)]
fn shell_open_url(url: &str) -> Result<(), isize> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AllowSetForegroundWindow, ASFW_ANY, SW_SHOWNORMAL,
    };

    fn wide(s: &str) -> Vec<u16> {
        OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    // Autoriza o navegador (outro processo) a ativar a própria janela.
    let _ = unsafe { AllowSetForegroundWindow(ASFW_ANY) };

    let op = wide("open");
    let file = wide(url);
    let h = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            op.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    // retorno <= 32 é código de erro do ShellExecute (SE_ERR_*)
    let code = h as isize;
    if code <= 32 {
        Err(code)
    } else {
        Ok(())
    }
}

/// Entrega a URL ao navegador padrão do Windows (com fallbacks).
#[cfg(windows)]
fn open_url_with_shell(url: &str) -> Result<&'static str, String> {
    use std::process::Command;

    match shell_open_url(url) {
        Ok(()) => Ok("ShellExecuteW"),
        Err(code) => {
            // intermediário clássico
            if Command::new("rundll32.exe")
                .args(["url.dll,FileProtocolHandler", url])
                .spawn()
                .is_ok()
            {
                return Ok("rundll32");
            }
            // último recurso: quoting explícito para o cmd não interpretar `&`/`^`
            if Command::new("cmd")
                .args(["/C", "start", "", &format!("\"{url}\"")])
                .spawn()
                .is_ok()
            {
                return Ok("cmd start");
            }
            Err(format!("ShellExecuteW={code}"))
        }
    }
}

// ------------------------------------------------------------ downloads (Windows)
//
// O WebView2 dispara `DownloadEvent::Requested` antes de gravar o arquivo; mudar
// `destination` e devolver `true` grava exatamente onde queremos. As preferências
// são lidas do `AppState` a cada download (refletem mudanças feitas em Configurações).

/// Diálogo nativo "Salvar como" (comdlg32) para o download em andamento.
/// Roda na thread da interface — o mesmo contexto do callback do WebView2.
#[cfg(windows)]
fn save_as_dialog(
    owner: windows_sys::Win32::Foundation::HWND,
    suggested: &std::path::Path,
    initial_dir: Option<&str>,
) -> Option<PathBuf> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Controls::Dialogs::{
        GetSaveFileNameW, OFN_EXPLORER, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST,
        OPENFILENAMEW,
    };

    fn wide(s: &OsStr) -> Vec<u16> {
        s.encode_wide().chain(std::iter::once(0)).collect()
    }

    let name = suggested
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_else(|| std::ffi::OsString::from("download"));
    let mut file_buf = vec![0u16; 1024];
    let name_w = wide(&name);
    let n = name_w.len().min(file_buf.len() - 1);
    file_buf[..n].copy_from_slice(&name_w[..n]);

    let filter: Vec<u16> = "Todos os arquivos\0*.*\0\0".encode_utf16().collect();
    let title: Vec<u16> = "Salvar download\0".encode_utf16().collect();
    let init_w: Option<Vec<u16>> = initial_dir
        .filter(|d| !d.is_empty())
        .map(|d| wide(OsStr::new(d)));

    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = owner;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = file_buf.as_mut_ptr();
    ofn.nMaxFile = file_buf.len() as u32;
    ofn.lpstrTitle = title.as_ptr();
    if let Some(dir) = &init_w {
        ofn.lpstrInitialDir = dir.as_ptr();
    }
    ofn.Flags = OFN_EXPLORER | OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;

    let ok = unsafe { GetSaveFileNameW(&mut ofn) };
    if ok == 0 {
        return None; // usuário cancelou
    }
    let len = file_buf
        .iter()
        .position(|&c| c == 0)
        .unwrap_or(file_buf.len());
    if len == 0 {
        return None;
    }
    Some(PathBuf::from(String::from_utf16_lossy(&file_buf[..len])))
}

/// Abre o Explorador com o arquivo baixado já selecionado.
#[cfg(windows)]
fn reveal_in_explorer(path: &std::path::Path) {
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new("explorer.exe")
        .raw_arg(format!("/select,\"{}\"", path.display()))
        .spawn();
}

// --------------------------------------------------- foco no navegador (Windows)
//
// Causa real do "cliquei no link e nada aconteceu": a URL CHEGA ao navegador
// (o Vivaldi registra a visita e cria um renderer no mesmo segundo), mas o
// Chromium abre a aba em segundo plano e/ou mantém a janela minimizada sem
// ativá-la. Nem `ShellExecuteW` nem `explorer.exe` mudam isso.
//
// Por isso, depois de entregar a URL, o Nexora — que é o processo em primeiro
// plano no momento do clique — localiza a janela do navegador padrão, restaura
// (se minimizada) e chama `SetForegroundWindow` explicitamente.

/// Executável associado a `https`. O Windows 11 grava a escolha **atual** em
/// `UserChoiceLatest`; a chave legada `UserChoice` pode estar desatualizada.
#[cfg(windows)]
fn default_browser_exe() -> Option<String> {
    use winreg::enums::HKEY_CLASSES_ROOT;
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let base = hkcu
        .open_subkey(r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\https")
        .ok()?;
    let prog_id: String = base
        .open_subkey(r"UserChoiceLatest\ProgId")
        .and_then(|k| k.get_value("ProgId"))
        .or_else(|_| {
            base.open_subkey("UserChoice")
                .and_then(|k| k.get_value("ProgId"))
        })
        .ok()?;

    let hkcr = RegKey::predef(HKEY_CLASSES_ROOT);
    let cmd: String = hkcr
        .open_subkey(format!(r"{prog_id}\shell\open\command"))
        .and_then(|k| k.get_value(""))
        .ok()?;

    // ex.: "C:\Program Files\Vivaldi\Application\vivaldi.exe" --single-argument %1
    let cmd = cmd.trim();
    let exe = if let Some(rest) = cmd.strip_prefix('"') {
        rest.split('"').next().unwrap_or("")
    } else {
        cmd.split_whitespace().next().unwrap_or("")
    };
    if exe.to_ascii_lowercase().ends_with(".exe") {
        Some(exe.to_string())
    } else {
        None
    }
}

#[cfg(windows)]
fn process_exe_path(pid: u32) -> Option<String> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(handle);
        if ok == 0 {
            None
        } else {
            Some(String::from_utf16_lossy(&buf[..len as usize]))
        }
    }
}

#[cfg(windows)]
struct BrowserWindowSearch {
    exe_lower: String,
    /// (janela, tem barra de título, área em px²)
    windows: Vec<(windows_sys::Win32::Foundation::HWND, bool, i64)>,
}

#[cfg(windows)]
unsafe extern "system" fn browser_window_enum(
    hwnd: windows_sys::Win32::Foundation::HWND,
    lparam: windows_sys::Win32::Foundation::LPARAM,
) -> windows_sys::core::BOOL {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetWindow, GetWindowLongW, GetWindowRect, GetWindowThreadProcessId, IsIconic,
        IsWindowVisible, GWL_EXSTYLE, GWL_STYLE, GW_OWNER, WS_CAPTION, WS_EX_TOOLWINDOW,
    };

    let search = &mut *(lparam as *mut BrowserWindowSearch);
    // só janelas principais visíveis (ignora tool windows/owned)
    if IsWindowVisible(hwnd) == 0 || !GetWindow(hwnd, GW_OWNER).is_null() {
        return 1;
    }
    let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
    if ex_style & WS_EX_TOOLWINDOW != 0 {
        return 1;
    }
    let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
    let has_caption = style & WS_CAPTION == WS_CAPTION;
    // minimizada: o rect fica fora da tela/pequeno; considera o tamanho restaurado
    let (w, h) = if IsIconic(hwnd) != 0 {
        (1280, 720)
    } else {
        let mut rect = RECT::default();
        if GetWindowRect(hwnd, &mut rect) == 0 {
            return 1;
        }
        (
            (rect.right - rect.left).max(0),
            (rect.bottom - rect.top).max(0),
        )
    };
    let area = w as i64 * h as i64;
    let mut pid = 0u32;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid != 0 {
        if let Some(exe) = process_exe_path(pid) {
            if exe.to_ascii_lowercase() == search.exe_lower {
                search.windows.push((hwnd, has_caption, area));
            }
        }
    }
    1
}

/// Janelas do processo do navegador, na ordem z (frente → fundo), preferindo a
/// janela principal (com barra de título e tamanho normal). Isso evita trazer o
/// "Picture-in-picture" para a frente em vez da janela do navegador.
#[cfg(windows)]
fn find_browser_windows(exe: &str) -> Vec<windows_sys::Win32::Foundation::HWND> {
    use windows_sys::Win32::Foundation::LPARAM;
    use windows_sys::Win32::UI::WindowsAndMessaging::EnumWindows;

    let mut search = BrowserWindowSearch {
        exe_lower: exe.to_ascii_lowercase(),
        windows: Vec::new(),
    };
    unsafe {
        EnumWindows(Some(browser_window_enum), &mut search as *mut _ as LPARAM);
    }
    let wins = search.windows;

    let strict: Vec<_> = wins
        .iter()
        .filter(|(_, caption, area)| *caption && *area >= 60_000)
        .map(|(hwnd, _, _)| *hwnd)
        .collect();
    if !strict.is_empty() {
        return strict;
    }
    let big: Vec<_> = wins
        .iter()
        .filter(|(_, _, area)| *area >= 60_000)
        .map(|(hwnd, _, _)| *hwnd)
        .collect();
    if !big.is_empty() {
        return big;
    }
    wins.into_iter().map(|(hwnd, _, _)| hwnd).collect()
}

#[cfg(windows)]
fn window_pid(hwnd: windows_sys::Win32::Foundation::HWND) -> u32 {
    use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
    pid
}

#[cfg(windows)]
fn bring_window_to_front(hwnd: windows_sys::Win32::Foundation::HWND) {
    use windows_sys::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        BringWindowToTop, GetForegroundWindow, GetWindowThreadProcessId, IsIconic,
        SetForegroundWindow, ShowWindow, SW_RESTORE,
    };

    unsafe {
        if IsIconic(hwnd) != 0 {
            ShowWindow(hwnd, SW_RESTORE);
        }
        // técnica clássica para vencer o "foreground lock" do Windows
        let fg = GetForegroundWindow();
        let cur_tid = GetCurrentThreadId();
        let fg_tid = if fg.is_null() {
            0
        } else {
            let mut fg_pid = 0u32;
            GetWindowThreadProcessId(fg, &mut fg_pid)
        };
        let attached =
            fg_tid != 0 && fg_tid != cur_tid && AttachThreadInput(cur_tid, fg_tid, 1) != 0;
        SetForegroundWindow(hwnd);
        BringWindowToTop(hwnd);
        if attached {
            AttachThreadInput(cur_tid, fg_tid, 0);
        }
    }
}

/// Traz a janela do navegador para a frente e **mantém** o foco por um instante.
///
/// O WhatsApp Web reativa a janela do Nexora logo após o clique (o `window.open`
/// é negado e o app recupera o foco), o que desfazia a ativação do navegador.
/// Por isso esperamos o clique terminar e reafirmamos o foco enquanto o primeiro
/// plano for o próprio Nexora; assim que o navegador fica estável, paramos.
#[cfg(windows)]
fn focus_browser_window(exe: &str) -> bool {
    use std::time::{Duration, Instant};
    use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

    let our_pid = std::process::id();
    std::thread::sleep(Duration::from_millis(350));

    let start = Instant::now();
    let mut stable_since: Option<Instant> = None;
    let mut ever = false;

    while start.elapsed() < Duration::from_secs(4) {
        if let Some(&hwnd) = find_browser_windows(exe).first() {
            let pid = window_pid(hwnd);
            let fg = unsafe { GetForegroundWindow() };
            let fg_pid = if fg.is_null() { 0 } else { window_pid(fg) };

            if fg_pid == pid {
                ever = true;
                let since = stable_since.get_or_insert_with(Instant::now);
                if since.elapsed() >= Duration::from_millis(700) {
                    return true;
                }
            } else if fg_pid == our_pid || fg_pid == 0 {
                // o Nexora recuperou o foco (ou está em transição): reativa
                bring_window_to_front(hwnd);
                stable_since = None;
            } else {
                // outro app assumiu o primeiro plano: não roubar o foco
                return ever;
            }
        }
        std::thread::sleep(Duration::from_millis(180));
    }
    ever
}

async fn open_external(app: &AppHandle, target: &str) -> tauri::Result<()> {
    // só http(s); abre no navegador padrão do sistema
    if target.starts_with("http://") || target.starts_with("https://") {
        // O mesmo clique pode chegar por dois caminhos (shim JS e on_new_window/
        // on_navigation): abre uma vez só.
        {
            let st = app.state::<AppState>();
            let now = now_ms();
            let mut last = st.last_link_ms.lock().unwrap();
            if now.saturating_sub(*last.get(target).unwrap_or(&0)) < 1500 {
                log_line(app, &format!("link duplicado ignorado: {target}"));
                return Ok(());
            }
            last.insert(target.to_string(), now);
            if last.len() > 64 {
                last.retain(|_, ts| now.saturating_sub(*ts) < 120_000);
            }
        }
        log_line(app, &format!("open_external: {target}"));
        #[cfg(windows)]
        {
            match open_url_with_shell(target) {
                Ok(method) => log_line(
                    app,
                    &format!("link aberto no navegador ({method}): {target}"),
                ),
                Err(err) => log_line(app, &format!("falha ao abrir link ({err}): {target}")),
            }
            // o shell entrega a URL, mas o navegador não se ativa sozinho
            if let Some(exe) = default_browser_exe() {
                let app_focus = app.clone();
                let current = target.to_string();
                std::thread::spawn(move || {
                    let ok = focus_browser_window(&exe);
                    log_line(
                        &app_focus,
                        &format!("foco no navegador ({exe}) ok={ok}: {current}"),
                    );
                });
            } else {
                log_line(app, "foco no navegador: executavel padrao nao resolvido");
            }
        }
        #[cfg(target_os = "linux")]
        {
            // No Linux, não abrir navegador sozinho por navegação interna dos serviços
            // (WhatsApp/Telegram). Isso evita abas aparecendo "do nada" ao iniciar ou logar.
            // Links explicitos do usuário ainda passam por `handle_external_message` /
            // `open_external_url` e seguem aqui, então só bloqueamos o fluxo automático.
            log_line(
                app,
                &format!("navegador externo bloqueado no Linux (auto): {target}"),
            );
        }
        #[cfg(not(any(windows, target_os = "linux")))]
        {
            let _ = app.shell().open(target.to_string(), None);
        }
    }
    Ok(())
}

/// Abre uma URL de conversa na conta do serviço mais adequada: primeiro a conta
/// ativa se for do serviço, senão a primeira conta daquele serviço. Se não houver
/// conta, abre no navegador padrão.
fn open_chat_in_service(app: &AppHandle, service: Service, url: String) {
    let st = app.state::<AppState>();
    let (account, active_id) = {
        let accounts = st.accounts.lock().unwrap();
        let active_id = st.active_account.lock().unwrap().clone();
        let account = accounts
            .iter()
            .find(|a| a.enabled && a.id == active_id && a.service == service)
            .or_else(|| accounts.iter().find(|a| a.enabled && a.service == service))
            .cloned();
        (account, active_id)
    };
    let Some(account) = account else {
        log_line(
            app,
            &format!(
                "sem conta {}; abrindo no navegador: {url}",
                service.display_name()
            ),
        );
        let app2 = app.clone();
        tauri::async_runtime::spawn(async move {
            let _ = open_external(&app2, &url).await;
        });
        return;
    };

    if active_id != account.id {
        *st.active_account.lock().unwrap() = account.id.clone();
        let _ = app.emit("active-account", account.id.clone());
    }

    let app2 = app.clone();
    let id = account.id.clone();
    let svc = account.service;
    st.pending_nav
        .lock()
        .unwrap()
        .insert(id.clone(), url.clone());
    std::thread::spawn(move || {
        if let Err(e) = create_or_focus_account_window(&app2, &account) {
            log_line(&app2, &format!("open_chat webview: {e}"));
            return;
        }
        let label = account_window_label(svc, &id);
        for _ in 0..100 {
            if let Some(view) = app2.get_webview(&label) {
                let result = view.eval(format!("window.location.href = {url:?};"));
                if result.is_ok() {
                    app2.state::<AppState>()
                        .pending_nav
                        .lock()
                        .unwrap()
                        .remove(&id);
                }
                log_line(
                    &app2,
                    &format!("deep link aberto em {} conta={id}", svc.display_name()),
                );
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        log_line(&app2, &format!("open_chat: webview {label} nao apareceu"));
    });
}

/// Roteia um link de mensageiro (WhatsApp/Telegram) para a conta do serviço,
/// respeitando as preferências de "Links e protocolos". Devolve `false` quando o
/// link não é de um serviço conhecido (o chamador decide o fallback).
fn route_service_link(app: &AppHandle, target: &str) -> bool {
    let Some((service, url)) = service_link(target) else {
        return false;
    };
    let allowed = {
        let st = app.state::<AppState>();
        let s = st.settings.lock().unwrap();
        match service {
            Service::Whatsapp => s.links_whatsapp,
            Service::Telegram => s.links_telegram,
            Service::Discord => s.links_discord,
            Service::Instagram => false,
        }
    };
    if allowed {
        open_chat_in_service(app, service, url);
    } else {
        let fallback = if target.starts_with("http://") || target.starts_with("https://") {
            target.to_string()
        } else {
            url
        };
        let app2 = app.clone();
        tauri::async_runtime::spawn(async move {
            let _ = open_external(&app2, &fallback).await;
        });
    }
    true
}

fn handle_external_message(app: &AppHandle, message: &str) {
    let msg = message.trim();
    if msg.is_empty() {
        return;
    }
    // 1) deep links de mensageiros (whatsapp://, tg://, t.me, wa.me) → conta no app
    if route_service_link(app, msg) {
        // tratado (conta do serviço ou navegador, conforme as preferências)
    }
    // 2) links http(s) comuns → navegador padrão
    else if msg.starts_with("http://") || msg.starts_with("https://") {
        let target = msg.to_string();
        let app_clone = app.clone();
        tauri::async_runtime::spawn(async move {
            let _ = open_external(&app_clone, &target).await;
        });
    }
    // 3) sempre traz a janela principal para frente
    schedule_show_main_window(app);
    let _ = app.emit("external-message", msg.to_string());
}

// ------------------------------------------------------------------- injeção WA
/// Converte `#RRGGBB` em `rgba(r,g,b,alpha)` sem dependências extras.
fn hex_to_rgba(hex: &str, alpha: f32) -> Option<String> {
    let h = hex.trim().trim_start_matches('#');
    if h.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&h[0..2], 16).ok()?;
    let g = u8::from_str_radix(&h[2..4], 16).ok()?;
    let b = u8::from_str_radix(&h[4..6], 16).ok()?;
    Some(format!("rgba({r},{g},{b},{alpha:.2})"))
}

/// CSS de identidade por perfil: reusa a cor da conta (já persistida) para
/// tintar discretamente o cabeçalho do serviço. Apenas 2 variáveis + 1 regra,
/// sem imagens, sem filtros e sem bloquear o layout do WhatsApp/Telegram/Discord.
fn profile_tint_css(app: &AppHandle, account_id: &str) -> String {
    let st = app.state::<AppState>();
    let enabled = st.settings.lock().unwrap().per_profile_tint;
    let acc = st
        .accounts
        .lock()
        .unwrap()
        .iter()
        .find(|a| a.id == account_id)
        .cloned();
    let Some(acc) = acc else { return String::new() };
    let color = if acc.color.trim().is_empty() {
        "#21c063".to_string()
    } else {
        acc.color.clone()
    };
    let tint = hex_to_rgba(&color, 0.10).unwrap_or("rgba(33,192,99,0.10)".into());
    let mut css =
        format!(":root {{ --nexora-account-color: {color}; --nexora-account-tint: {tint}; }}\n");
    if enabled {
        css.push_str(
            "/* identidade discreta do perfil: uma linha de 2px, sem mudar fundos */\n\
             [data-testid=\"cell-frame-header\"], #side header, .tgmes_header, .tgmes_col_header \
             {{ box-shadow: inset 0 -2px 0 var(--nexora-account-color) !important; }}\n",
        );
    }
    css
}

/// Reaplica o CSS de identidade sem recarregar a página (chamado ao trocar a cor
/// ou o interruptor de tintagem).
fn apply_profile_tint(app: &AppHandle, account_id: &str) {
    let label = window_label_for_id(app, account_id);
    if let Some(view) = app.get_webview(&label) {
        let css = profile_tint_css(app, account_id);
        if let Ok(json) = serde_json::to_string(&css) {
            let _ = view.eval(format!(
                "(function(){{var s=document.getElementById('nexora-profile-tint');\
                 if(!s){{s=document.createElement('style');s.id='nexora-profile-tint';document.head.appendChild(s);}}\
                 s.textContent={json};}})();"
            ));
        }
    }
}

/// Reaplica `global_css` (temas e mods CSS) em todos os webviews já abertos,
/// sem recarregar os serviços. JS injetado continua exigindo reinício/recarga.
#[tauri::command]
fn refresh_account_styles(app: AppHandle) -> Result<(), String> {
    let ids: Vec<String> = app
        .state::<AppState>()
        .accounts
        .lock()
        .unwrap()
        .iter()
        .map(|a| a.id.clone())
        .collect();
    for id in ids {
        let label = window_label_for_id(&app, &id);
        if let Some(view) = app.get_webview(&label) {
            let css = wa_customizations_css(&app, &id);
            if let Ok(json) = serde_json::to_string(&css) {
                let _ = view.eval(format!(
                    "(function(){{var s=document.getElementById('nexora-custom-css');\
                     if(!s){{s=document.createElement('style');s.id='nexora-custom-css';document.head.appendChild(s);}}\
                     s.textContent={json};}})();"
                ));
            }
        }
    }
    Ok(())
}

fn wa_customizations_css(app: &AppHandle, account_id: &str) -> String {
    let st = app.state::<AppState>();
    let s = st.settings.lock().unwrap().clone();
    let acc_css = st
        .accounts
        .lock()
        .unwrap()
        .iter()
        .find(|a| a.id == account_id)
        .map(|a| a.custom_css.clone())
        .unwrap_or_default();
    let mut css = profile_tint_css(app, account_id);
    if s.force_wa_dark {
        css.push_str(WA_DARK_CSS);
    }
    if !s.global_css.is_empty() {
        css.push_str("\n/* global */\n");
        css.push_str(&s.global_css);
    }
    if !acc_css.is_empty() {
        css.push_str("\n/* conta */\n");
        css.push_str(&acc_css);
    }
    css
}

const WA_DARK_CSS: &str = r#"
:root { color-scheme: dark; }
body { background-color: #0b141a !important; }
"#;

/// Substitui a `Notification` API da página para produzir toasts ricos no Windows
/// (conta + contato + prévia da mensagem).
///
/// O IPC do Tauri **bloqueia** comandos vindos de origem remota sem uma capability
/// `remote` explícita, e o CSP do WhatsApp bloqueia fetch para localhost. Por isso o
/// payload vai por um canal que o Rust já observa: o `document.title`.
/// Formato: `\u2063WN\u2063<base64(json{"t":contato,"b":mensagem})>` — restaurado
/// logo em seguida para o título original do WhatsApp.
/// Modelo do shim de notificação/links. O host `__NEXORA_INTERNAL_HOSTS__` é
/// substituído pelos domínios internos do serviço da conta.
const NOTIFY_SHIM_TEMPLATE: &str = r#"
(function () {
  if (window.__nexoraNotifyShim) return;
  window.__nexoraNotifyShim = true;
  var MARK = '\u2063WN\u2063';
  var notifSeq = 0;
  var notifMap = Object.create(null);
  function b64(str) {
    try {
      var bytes = new TextEncoder().encode(str);
      var bin = '';
      for (var i = 0; i < bytes.length; i++) bin += String.fromCharCode(bytes[i]);
      return btoa(bin);
    } catch (e) { return ''; }
  }
  // Referência da conversa enviada pelo serviço (tag/data). O WhatsApp usa o JID
  // (`5511...@c.us`, `...@g.us`); o Telegram costuma usar `peer<id>`.
  function chatRef(opts) {
    try {
      var cand = [];
      if (opts) {
        cand.push(String(opts.tag || ''));
        if (typeof opts.data === 'string' || typeof opts.data === 'number') {
          cand.push(String(opts.data));
        } else if (opts.data && typeof opts.data === 'object') {
          ['chatId', 'chatid', 'jid', 'peer', 'id', 'chat'].forEach(function (k) {
            if (opts.data[k]) cand.push(String(opts.data[k]));
          });
        }
      }
      for (var i = 0; i < cand.length; i++) {
        var v = cand[i];
        if (v && v.length <= 160) return v;
      }
    } catch (e) {}
    return '';
  }
  function send(title, opts, nid) {
    try {
      var body = String((opts && opts.body) || '');
      var payload = MARK + b64(JSON.stringify({
        t: String(title || ''), b: body, id: String(nid || ''), g: chatRef(opts), n: Date.now()
      }));
      var prev = document.title;
      document.title = payload;
      setTimeout(function () {
        try { if (document.title === payload) document.title = prev; } catch (e) {}
      }, 200);
    } catch (e) {}
  }
  function NexoraNotification(title, opts) {
    opts = opts || {};
    var self = this;
    var nid = String(++notifSeq) + '-' + String(Date.now());
    this.__nexoraId = nid;
    this.title = title;
    this.body = String(opts.body || '');
    this.tag = opts.tag || '';
    this.data = opts.data;
    this.icon = opts.icon || '';
    this.dir = opts.dir || 'auto';
    this.lang = opts.lang || '';
    this.renotify = !!opts.renotify;
    this.requireInteraction = !!opts.requireInteraction;
    this.silent = !!opts.silent;
    this.onclick = null;
    this.onclose = null;
    this.onerror = null;
    this.onshow = null;
    this.__listeners = Object.create(null);
    this.close = function () {
      try {
        if (typeof self.onclose === 'function') self.onclose.call(self, { type: 'close' });
      } catch (e) {}
      try { delete notifMap[nid]; } catch (e) {}
    };
    this.addEventListener = function (type, fn) {
      if (!type || typeof fn !== 'function') return;
      var arr = self.__listeners[type] || (self.__listeners[type] = []);
      if (arr.indexOf(fn) < 0) arr.push(fn);
    };
    this.removeEventListener = function (type, fn) {
      var arr = self.__listeners[type];
      if (!arr) return;
      var i = arr.indexOf(fn);
      if (i >= 0) arr.splice(i, 1);
    };
    notifMap[nid] = this;
    var keys = Object.keys(notifMap);
    while (keys.length > 50) { delete notifMap[keys.shift()]; }
    send(title, opts, nid);
    setTimeout(function () {
      try {
        if (typeof self.onshow === 'function') self.onshow.call(self, { type: 'show' });
      } catch (e) {}
    }, 0);
  }
  NexoraNotification.permission = 'granted';
  NexoraNotification.maxActions = 2;
  NexoraNotification.requestPermission = function (cb) {
    if (typeof cb === 'function') { try { cb('granted'); } catch (e) {} }
    return Promise.resolve('granted');
  };
  try {
    Object.defineProperty(window, 'Notification', {
      configurable: true, writable: true, value: NexoraNotification
    });
  } catch (e) {
    try { window.Notification = NexoraNotification; } catch (e2) {}
  }
  // alguns builds do WhatsApp Web notificam via Service Worker
  try {
    if (window.ServiceWorkerRegistration && ServiceWorkerRegistration.prototype.showNotification) {
      ServiceWorkerRegistration.prototype.showNotification = function (title, opts) {
        send(title, opts, '');
        return Promise.resolve();
      };
    }
  } catch (e) {}

  // -------------------------------------------------------------------------
  // Clique no toast do Windows → reabre a conversa que gerou a notificação.
  // -------------------------------------------------------------------------
  // O WhatsApp/Telegram registram o próprio `onclick`/`addEventListener` na
  // Notification. Guardamos cada instância e, quando o Rust avisa que o toast
  // foi clicado, chamamos esses handlers como se o próprio serviço tivesse
  // recebido o clique. Se a página não tiver handler (ou falhar), caímos para
  // abertura direta da conversa pelo JID e, por último, pela busca por nome.
  function findWaStore() {
    var found = { store: null, wid: null, cmd: null };
    function scan(exp) {
      try {
        if (!exp || typeof exp !== 'object') return;
        if (!found.store) {
          if (exp.ChatCollection) found.store = { Chat: exp.ChatCollection };
          else if (exp.Chat && typeof exp.Chat.find === 'function') found.store = { Chat: exp.Chat };
        }
        if (typeof exp.createWid === 'function' && !found.wid) found.wid = exp;
        if (exp.Cmd && exp.Cmd.openChatBottom && !found.cmd) found.cmd = exp;
        if (exp.default && typeof exp.default === 'object') scan(exp.default);
      } catch (e) {}
    }
    try { scan(window.Store); } catch (e) {}
    if (!found.store || !found.wid) {
      try {
        var req = null;
        var chunk = window.webpackChunkwhatsapp_web_client;
        if (chunk && chunk.push) {
          chunk.push([[ 'nexora-' + String(Date.now()) ], {}, function (r) { req = r; }]);
          if (req && req.c) {
            for (var k in req.c) scan(req.c[k] && req.c[k].exports);
          }
        }
      } catch (e) {}
    }
    return found;
  }
  function openChatRef(ref) {
    if (!ref) return false;
    try {
      var m = findWaStore();
      var wid = null;
      if (m.wid) {
        try { wid = m.wid.createWid(String(ref)); } catch (e) {}
      }
      var chat = null;
      if (m.store && m.store.Chat && wid) {
        try { chat = m.store.Chat.get(wid); } catch (e) {}
        if (!chat) {
          try {
            var maybe = m.store.Chat.find(wid);
            if (maybe && typeof maybe.then !== 'function') chat = maybe;
          } catch (e) {}
        }
      }
      if (chat) {
        if (m.cmd && m.cmd.Cmd && typeof m.cmd.Cmd.openChatBottom === 'function') {
          try {
            m.cmd.Cmd.openChatBottom({ chat: chat });
            return true;
          } catch (e) {
            try {
              m.cmd.Cmd.openChatBottom(chat);
              return true;
            } catch (e2) {}
          }
        }
        if (typeof chat.openChat === 'function') { chat.openChat(); return true; }
        if (m.cmd && m.cmd.Cmd && typeof m.cmd.Cmd.openChatAt === 'function') {
          m.cmd.Cmd.openChatAt(chat);
          return true;
        }
      }
    } catch (e) {}
    // contato comum: rota oficial do WhatsApp Web (navega só como último recurso)
    var m2 = /^([0-9]{6,20})@c\.us$/.exec(String(ref));
    if (m2) {
      try {
        window.location.href = 'https://web.whatsapp.com/send?phone=' + m2[1];
        return true;
      } catch (e) {}
    }
    return false;
  }
  function searchChatByName(name) {
    name = String(name || '').trim();
    if (!name) return false;
    try {
      var side = document.getElementById('side');
      if (!side) return false;
      var box = side.querySelector('div[contenteditable="true"]') ||
                side.querySelector('input[type="text"]');
      if (!box) return false;
      box.focus();
      if (box.isContentEditable) {
        try {
          var sel = window.getSelection();
          var range = document.createRange();
          range.selectNodeContents(box);
          sel.removeAllRanges();
          sel.addRange(range);
        } catch (e) {}
      } else if (typeof box.select === 'function') {
        box.select();
      }
      try { document.execCommand('insertText', false, name); } catch (e) {}
      var tries = 0;
      var timer = setInterval(function () {
        tries++;
        try {
          var pane = document.getElementById('pane-side');
          var row = null;
          if (pane) {
            var rows = pane.querySelectorAll('[role="listitem"], [role="row"], [role="button"]');
            var needle = name.toLowerCase();
            for (var i = 0; i < rows.length; i++) {
              var txt = String(rows[i].innerText || '').trim().toLowerCase();
              if (txt && txt.indexOf(needle) >= 0) { row = rows[i]; break; }
            }
            if (!row && rows.length) row = rows[0];
          }
          if (row) {
            clearInterval(timer);
            row.click();
            if (box.blur) box.blur();
          } else if (tries > 15) {
            clearInterval(timer);
          }
        } catch (e) {
          if (tries > 15) clearInterval(timer);
        }
      }, 120);
      return true;
    } catch (e) { return false; }
  }
  window.__nexoraNotifyActivate = function (nid, ref, name) {
    var fired = false;
    try {
      var n = nid ? notifMap[nid] : null;
      if (n) {
        var ev = {
          type: 'click', target: n, currentTarget: n,
          preventDefault: function () {}, stopPropagation: function () {}
        };
        try {
          if (typeof n.onclick === 'function') { n.onclick.call(n, ev); fired = true; }
        } catch (e) {}
        var ls = n.__listeners && n.__listeners.click;
        if (ls) {
          for (var i = 0; i < ls.length; i++) {
            try { ls[i].call(n, ev); fired = true; } catch (e) {}
          }
        }
        try { delete notifMap[nid]; } catch (e) {}
      }
    } catch (e) {}
    if (!fired) {
      try { if (openChatRef(ref)) fired = true; } catch (e) {}
    }
    if (!fired) {
      try { fired = searchChatByName(name); } catch (e) {}
    }
    try { window.focus(); } catch (e) {}
    return fired;
  };

  // -------------------------------------------------------------------------
  // Clique esquerdo em links externos
  // -------------------------------------------------------------------------
  // O clique esquerdo de links de conversa não passava pelo `on_new_window` do
  // Tauri (o WhatsApp trata o evento no próprio JS). Aqui, na fase de CAPTURA,
  // interceptamos o clique num <a href> externo ANTES do WhatsApp, cancelamos o
  // comportamento padrão e entregamos a URL ao Rust pelo título.
  var LINK_MARK = '\u2063WL\u2063';
  function sendLink(url) {
    try {
      var payload = LINK_MARK + b64(url);
      var prev = document.title;
      document.title = payload;
      setTimeout(function () {
        try { if (document.title === payload) document.title = prev; } catch (e) {}
      }, 250);
    } catch (e) {}
  }
  function externalHref(target) {
    try {
      var a = target && target.closest ? target.closest('a[href]') : null;
      if (!a) return '';
      var href = a.href || a.getAttribute('href') || '';
      if (!/^https?:\/\//i.test(href)) return '';
      var host = new URL(href).hostname.toLowerCase();
      var internal = __NEXORA_INTERNAL_HOSTS__;
      for (var i = 0; i < internal.length; i++) {
        var d = internal[i];
        if (host === d || host.endsWith('.' + d)) {
          return ''; // navegação interna do serviço: deixa o app cuidar
        }
      }
      return href;
    } catch (e) { return ''; }
  }
  var pendingLink = null;
  var suppressClickUntil = 0;
  window.addEventListener('click', function (ev) {
    try {
      if (ev.button !== 0) return;
      if (Date.now() < suppressClickUntil) {
        ev.preventDefault();
        if (ev.stopImmediatePropagation) ev.stopImmediatePropagation();
        ev.stopPropagation();
        return;
      }
      var href = externalHref(ev.target);
      if (!href) return;
      ev.preventDefault();
      if (ev.stopImmediatePropagation) ev.stopImmediatePropagation();
      ev.stopPropagation();
      sendLink(href);
    } catch (e) {}
  }, true);

  // Fallback: alguns builds do WhatsApp abrem o link no `mouseup`/`pointerup` e o
  // evento `click` acaba não chegando. Detecta mouseup sobre o mesmo link, com pouco
  // deslocamento (para não abrir ao arrastar/selecionar texto).
  window.addEventListener('mousedown', function (ev) {
    if (ev.button !== 0) { pendingLink = null; return; }
    var href = externalHref(ev.target);
    pendingLink = href
      ? { x: ev.clientX, y: ev.clientY, href: href, t: Date.now() }
      : null;
  }, true);
  window.addEventListener('mouseup', function (ev) {
    try {
      if (ev.button !== 0 || !pendingLink) { pendingLink = null; return; }
      var href = externalHref(ev.target);
      var dx = Math.abs(ev.clientX - pendingLink.x);
      var dy = Math.abs(ev.clientY - pendingLink.y);
      var same = !!href && href === pendingLink.href &&
        dx < 8 && dy < 8 && (Date.now() - pendingLink.t) < 1500;
      pendingLink = null;
      if (!same) return;
      ev.preventDefault();
      if (ev.stopImmediatePropagation) ev.stopImmediatePropagation();
      ev.stopPropagation();
      suppressClickUntil = Date.now() + 700;
      sendLink(href);
    } catch (e) {}
  }, true);
})();
"#;

/// Monta o shim JS para o serviço da conta, trocando a lista de domínios internos.
fn notify_shim_js(service: Service) -> String {
    let hosts = serde_json::to_string(service.internal_domains()).unwrap_or_else(|_| "[]".into());
    NOTIFY_SHIM_TEMPLATE.replace("__NEXORA_INTERNAL_HOSTS__", &hosts)
}

/// Shim de notificação do Discord: não precisa de hosts internos (o Discord não
/// usa o mesmo mecanismo de link do WhatsApp). Retorna o template pronto.
fn discord_shim_js(_service: Service) -> String {
    DISCORD_NOTIFY_SHIM_TEMPLATE.to_string()
}

/// Shim injetado ANTES dos scripts do serviço. Observa somente mensagens visíveis,
/// preserva texto enquanto está acessível e detecta a substituição por aviso de
/// exclusão. Seletores ficam isolados aqui para manutenção; falha isolada nunca
/// inventa conteúdo.
const RECOVERY_SHIM_TEMPLATE: &str = r#"
(function () {
  if (window.__nexoraRecoveryInstalled) return;
  window.__nexoraRecoveryInstalled = true;

  var MARK = '\u2063WR\u2063';
  var enabled = __NEXORA_RECOVERY_ENABLED__;
  var showInline = __NEXORA_RECOVERY_INLINE__;
  var observer = null;
  var booted = false;
  var sent = Object.create(null);
  var queue = [];
  var pumping = false;
  var targetSeq = 0;
  var pending = Object.create(null);
  var pendingKeys = [];

  var ROW_SELECTORS = [
    '[data-testid="msg-container"]',
    '[data-message-id]',
    '.message-in',
    '.message-out',
    '[role="row"]'
  ].join(',');
  var TEXT_SELECTORS = [
    '.selectable-text',
    '[data-testid="message-text"]',
    '.copyable-text',
    'span'
  ].join(',');
  var DELETED_RE = /(esta mensagem foi apagada|mensagem apagada|voc\u00ea apagou esta mensagem|this message was deleted|you deleted this message|message deleted)/i;

  function isDeleted(text) {
    return DELETED_RE.test(clean(text));
  }
  function hasDeletedIcon(row) {
    try {
      if (row.querySelector('[data-testid="deleted-message-icon"], [data-icon="msg-deleted"], .message-deleted')) return true;
      var icons = row.querySelectorAll('svg[data-icon], [aria-label]');
      for (var i = 0; i < icons.length; i++) {
        var label = icons[i].getAttribute('aria-label') || icons[i].getAttribute('data-icon') || '';
        if (/(apagad|delet)/i.test(label)) return true;
      }
    } catch (e) {}
    return isDeleted(row.innerText || row.textContent || '');
  }
  function deletedTextElement(row) {
    try {
      var texts = row.querySelectorAll('[data-testid="conversation-text"], .selectable-text, .copyable-text, [data-testid="message-text"]');
      var best = null;
      for (var i = 0; i < texts.length; i++) {
        if (isDeleted(texts[i].innerText || texts[i].textContent || '')) {
          if (!best || best.contains(texts[i])) best = texts[i];
        }
      }
      if (best) return best;
    } catch (e) {}
    return null;
  }
  function deletedBubble(row) {
    var textEl = deletedTextElement(row);
    if (textEl) {
      var bubble = textEl.closest ? textEl.closest('.bubble, [data-testid="conversation-text"]') : null;
      if (bubble && bubble !== textEl) return bubble;
      return textEl.parentElement || textEl;
    }
    return row.querySelector('[data-testid="conversation-text"], .bubble, .message-text') || row;
  }

  function b64(str) {
    try {
      var bytes = new TextEncoder().encode(str);
      var bin = '';
      for (var i = 0; i < bytes.length; i++) bin += String.fromCharCode(bytes[i]);
      return btoa(bin);
    } catch (e) { return ''; }
  }
  function clean(value) {
    return String(value || '').replace(/\u00a0/g, ' ').trim();
  }
  function hash(value) {
    var h = 2166136261;
    for (var i = 0; i < value.length; i++) {
      h ^= value.charCodeAt(i);
      h = (h * 16777619) >>> 0;
    }
    return ('00000000' + h.toString(16)).slice(-8);
  }
  function isDeleted(text) {
    var t = clean(text);
    if (!t) return false;
    return /^(mensagem apagada|this message was deleted|message was deleted|deleted message|mensaje eliminado|messaggio eliminato)/i.test(t)
      || (/apagad|deleted/i.test(t) && t.length < 80);
  }
  function hasDeletedIcon(row) {
    try {
      return !!row.querySelector('[data-icon*="deleted"], [data-icon*="revoked"], [data-icon="msg-deleted"]');
    } catch (e) { return false; }
  }
  function pump() {
    if (pumping || !queue.length) return;
    pumping = true;
    var item = queue.shift();
    var payload = MARK + b64(JSON.stringify(Object.assign({ v: 1, kind: item.kind }, item.data)));
    var prev = '';
    try { prev = document.title; document.title = payload; } catch (e) { pumping = false; pump(); return; }
    setTimeout(function () {
      try { if (document.title === payload) document.title = prev; } catch (e) {}
      pumping = false;
      pump();
    }, 220);
  }
  function send(kind, data) {
    try { queue.push({ kind: kind, data: data }); pump(); } catch (e) {}
  }
  function currentChat() {
    var id = '';
    var name = '';
    var m = (location.hash || '').match(/(?:chat|channel|status)[/@]([^/?#]+)/i);
    if (m) { try { id = decodeURIComponent(m[1]); } catch (e) { id = m[1]; } }
    var header = document.querySelector('[data-testid="conversation-header"], #main header, header');
    if (header) name = clean(header.innerText || header.textContent || '').split('\n')[0].slice(0, 120);
    if (!id && name) id = 'name:' + hash(name);
    return { id: id, name: name };
  }
  function rowsIn(root) {
    var rows = [];
    if (!root || root.nodeType !== 1) return rows;
    try {
      if (root.matches && root.matches(ROW_SELECTORS)) rows.push(root);
      if (root.querySelectorAll) Array.prototype.push.apply(rows, root.querySelectorAll(ROW_SELECTORS));
    } catch (e) {}
    return rows.filter(function (row, i, all) { return all.indexOf(row) === i; });
  }
  function captureRow(row) {
    try {
      var textEl = row.querySelector(TEXT_SELECTORS) || row;
      var text = clean(textEl.innerText || textEl.textContent || '').slice(0, 1200);
      if (!text || text.length < 1 || isDeleted(text) || hasDeletedIcon(row)) return;
      var chat = currentChat();
      var outgoing = !!(row.closest && (row.closest('.message-out') || (row.matches && row.matches('.message-out'))));
      var originalId = row.getAttribute('data-message-id') || row.getAttribute('data-id') || '';
      var key = row.getAttribute('data-nexora-key') || originalId;
      if (!key) key = 'k:' + chat.id + '|' + (outgoing ? 'out' : 'in') + '|' + hash(text) + '|' + hash(String(Date.now()));
      row.setAttribute('data-nexora-key', key);
      if (sent['cap:' + key]) return;
      sent['cap:' + key] = Date.now();
      var author = '';
      var authorEl = row.querySelector('[data-testid="message-author"], .message-author');
      if (authorEl) author = clean(authorEl.innerText || authorEl.textContent || '').slice(0, 120);
      var stamp = '';
      var stampEl = row.querySelector('[data-testid="message-timestamp"], time');
      if (stampEl) stamp = clean(stampEl.getAttribute('title') || stampEl.innerText || '').slice(0, 40);
      send('capture', {
        key: key,
        text: text,
        conversationId: chat.id,
        conversationName: chat.name,
        senderName: author || (outgoing ? 'Você' : ''),
        direction: outgoing ? 'outgoing' : 'incoming',
        timestampText: stamp,
        originalMessageId: originalId
      });
    } catch (e) {}
  }
  function checkDeletions() {
    var marked = document.querySelectorAll('[data-nexora-key]');
    for (var i = 0; i < marked.length; i++) {
      var row = marked[i];
      try {
        if (!isDeleted(row.innerText || row.textContent || '') && !hasDeletedIcon(row)) continue;
        var key = row.getAttribute('data-nexora-key');
        if (!key || sent['del:' + key]) continue;
        sent['del:' + key] = Date.now();
        var chat = currentChat();
        send('delete', {
          key: key,
          conversationId: chat.id,
          conversationName: chat.name,
          direction: '',
          originalMessageId: row.getAttribute('data-message-id') || row.getAttribute('data-id') || ''
        });
        decorateDeleted(row);
      } catch (e) {}
    }
  }
  function style() {
    if (document.getElementById('nexora-recovery-style')) return;
    var s = document.createElement('style');
    s.id = 'nexora-recovery-style';
    s.textContent = '.nexora-recover-btn{display:block;width:fit-content;margin:6px auto 0 auto;' +
      'padding:2px 8px;border:1px solid rgba(124,77,255,.35);border-radius:10px;' +
      'background:rgba(124,77,255,.12);color:inherit;font:inherit;font-size:.82em;' +
      'line-height:1.25;white-space:nowrap;cursor:pointer;user-select:none;' +
      'opacity:.92;text-align:center}' +
      '.nexora-recover-btn:hover{background:rgba(124,77,255,.24)}' +
      '.nexora-recover-btn:disabled{opacity:.6;cursor:default}' +
      '.nexora-recovery-panel{display:block;width:100%;flex:0 0 100%;box-sizing:border-box;' +
      'margin:8px 0 2px;padding:8px 10px;border-radius:8px;' +
      'background:rgba(124,77,255,.08);color:inherit;font-size:.93em;line-height:1.4;' +
      'word-break:break-word}' +
      '.nexora-recovery-divider{display:flex;align-items:center;gap:8px;margin-bottom:7px;' +
      'color:#8a94a6;font-size:.78em;letter-spacing:.05em}' +
      '.nexora-recovery-divider:before,.nexora-recovery-divider:after{content:"";' +
      'flex:1;height:1px;background:rgba(134,150,160,.4)}' +
      '.nexora-recovery-meta{margin-bottom:4px;font-size:.82em;opacity:.7}' +
      '.nexora-recovery-content{white-space:pre-wrap;user-select:text}' +
      '.nexora-recovery-panel.unavailable .nexora-recovery-content{opacity:.75;font-style:italic}';
    (document.head || document.documentElement).appendChild(s);
  }
  function findRow(key) {
    if (!key) return null;
    var rows = document.querySelectorAll('[data-nexora-key]');
    for (var i = 0; i < rows.length; i++) {
      if (rows[i].getAttribute('data-nexora-key') === key) return rows[i];
    }
    return null;
  }
  function labelFor(btn, open) {
    btn.innerHTML = open
      ? '<span aria-hidden="true">\u21b4</span> Ocultar mensagem'
      : '<span aria-hidden="true">\u21b3</span> Recuperar mensagem';
  }
  function findPanel(row, bubble) {
    var host = bubble || row;
    if (!host) return null;
    return host.querySelector('.nexora-recovery-panel');
  }
  function renderPanel(row, bubble, p) {
    if (!row) return;
    var host = bubble || deletedBubble(row);
    if (!host) return;
    if (host.querySelector('.nexora-recovery-panel')) return;
    var el = document.createElement('div');
    el.className = 'nexora-recovery-panel' + (p.unavailable ? ' unavailable' : '');
    var div = document.createElement('div');
    div.className = 'nexora-recovery-divider';
    div.textContent = 'Mensagem Apagada';
    el.appendChild(div);
    var content = document.createElement('div');
    content.className = 'nexora-recovery-content';
    if (p.unavailable) {
      content.textContent = 'Sem cópia local desta mensagem.';
    } else {
      var meta = [];
      if (p.senderName) meta.push(p.senderName);
      if (p.timestampText) meta.push(p.timestampText);
      if (meta.length) {
        var m = document.createElement('div');
        m.className = 'nexora-recovery-meta';
        m.textContent = meta.join(' \u00b7 ');
        el.appendChild(m);
      }
      content.textContent = p.text || '';
    }
    el.appendChild(content);
    host.appendChild(el);
    var btn = host.querySelector('.nexora-recover-btn');
    if (btn) { btn.disabled = false; labelFor(btn, true); }
  }
  function inActiveConversation(row) {
    try {
      // Nunca na lista de conversas (pane lateral).
      if (row.closest('#pane-side, [data-testid="chat-list"], [data-testid="chatlist"], [aria-label="Lista de conversas"], [aria-label="Chat list"]')) return false;
      // Apenas dentro do painel da conversa aberta.
      return !!row.closest('#main, [data-testid="conversation-panel-messages"], [data-testid="conversation-panel-wrapper"]');
    } catch (e) { return false; }
  }
  function onRecoverClick(row, key, bubble, btn) {
    var panel = findPanel(row, bubble);
    if (panel) {
      panel.hidden = !panel.hidden;
      labelFor(btn, !panel.hidden);
      return;
    }
    btn.disabled = true;
    btn.textContent = 'Buscando\u2026';
    // Fallback: se o backend não responder, não deixa travado em "Buscando…".
    setTimeout(function () {
      try {
        if (btn.disabled && /Buscando/.test(btn.textContent || '')) {
          btn.disabled = false;
          labelFor(btn, false);
        }
      } catch (e) {}
    }, 4000);
    var chat = currentChat();
    var outgoing = !!(row.closest && (row.closest('.message-out') || (row.matches && row.matches('.message-out'))));
    var stamp = '';
    var stampEl = row.querySelector('[data-testid="message-timestamp"], time');
    if (stampEl) stamp = clean(stampEl.getAttribute('title') || stampEl.innerText || '').slice(0, 40);
    var author = '';
    var authorEl = row.querySelector('[data-testid="message-author"], .message-author');
    if (authorEl) author = clean(authorEl.innerText || authorEl.textContent || '').slice(0, 120);
    var originalMessageId = row.getAttribute('data-message-id') || row.getAttribute('data-id') || '';
    // Guarda referência para o caso de a chave não ser encontrada pelo lookup.
    pending[key] = { key: key, _row: row, _bubble: bubble, _pending: true };
    send('lookup', {
      key: key,
      originalMessageId: originalMessageId,
      conversationId: chat.id,
      conversationName: chat.name,
      direction: outgoing ? 'outgoing' : 'incoming',
      timestampText: stamp,
      senderName: author
    });
  }
  function decorateDeleted(row) {
    try {
      if (!enabled || !showInline) return;
      if (!row || row.nodeType !== 1) return;
      // Só dentro da conversa aberta: nunca na lista de conversas.
      if (!inActiveConversation(row)) return;
      if (!isDeleted(row.innerText || row.textContent || '') && !hasDeletedIcon(row)) return;
      // Só mostra o botão se houver uma captura original (chave preservada no DOM).
      // Sem chave, não há como consultar a cópia local — não exibe botão falso.
      var key = row.getAttribute('data-nexora-key');
      if (!key) return;
      if (row.getAttribute('data-nexora-rec-done')) return;
      row.setAttribute('data-nexora-rec-done', '1');
      var bubble = deletedBubble(row);
      // Um único botão por mensagem: evita duplicar quando o WhatsApp recria o nó.
      if (bubble.querySelector('.nexora-recover-btn')) return;
      var btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'nexora-recover-btn';
      labelFor(btn, false);
      btn.addEventListener('click', function (e) {
        try { e.stopPropagation(); onRecoverClick(row, key, bubble, btn); } catch (err) {}
      });
      bubble.appendChild(btn);
      if (pending[key]) renderPanel(row, bubble, pending[key]);
    } catch (e) {}
  }
  function note(key, p) {
    if (!key) return;
    var prev = pending[key] || {};
    p = Object.assign({}, prev, p || {});
    pending[key] = p;
    pendingKeys.push(key);
    if (pendingKeys.length > 200) delete pending[pendingKeys.shift()];
    var row = findRow(key) || prev._row || null;
    if (!row) return;
    decorateDeleted(row);
    var bubble = prev._bubble || deletedBubble(row);
    renderPanel(row, bubble, p);
  }
  window.__nexoraRecoveryShow = function (p) {
    if (p && p.key) note(p.key, p);
  };
  window.__nexoraRecoveryUnavailable = function (p) {
    if (p && p.key) note(p.key, { key: p.key, unavailable: true });
  };
  function install() {
    if (observer || !document.body) return;
    style();
    observer = new MutationObserver(function (records) {
      if (!enabled) return;
      try { checkDeletions(); } catch (e) {}
      for (var i = 0; i < records.length; i++) {
        var rec = records[i];
        var targets = [];
        if (rec.type === 'childList') {
          Array.prototype.push.apply(targets, rec.addedNodes);
        } else if (rec.target && rec.target.nodeType === 3) {
          targets.push(rec.target.parentElement);
        }
        for (var j = 0; j < targets.length; j++) {
          var rows = rowsIn(targets[j]);
          for (var k = 0; k < rows.length; k++) {
            captureRow(rows[k]);
            decorateDeleted(rows[k]);
          }
        }
      }
    });
    observer.observe(document.body, { childList: true, subtree: true, characterData: true });
    Array.prototype.forEach.call(document.querySelectorAll(ROW_SELECTORS), function (row) {
      captureRow(row);
      decorateDeleted(row);
    });
    checkDeletions();
  }
  function boot() {
    booted = true;
    if (!document.body) { setTimeout(boot, 150); return; }
    if (enabled) install();
  }
  window.__nexoraRecoverySetOptions = function (value, inline) {
    enabled = !!value;
    showInline = inline !== false;
    if (!booted) { boot(); return; }
    if (enabled) install();
    else if (observer) { observer.disconnect(); observer = null; }
  };
  window.__nexoraRecoverySetEnabled = function (value) {
    window.__nexoraRecoverySetOptions(value, showInline);
  };
  boot();
})();
"#;

fn recovery_shim_js(enabled: bool, show_inline: bool) -> String {
    RECOVERY_SHIM_TEMPLATE
        .replace(
            "__NEXORA_RECOVERY_ENABLED__",
            if enabled { "true" } else { "false" },
        )
        .replace(
            "__NEXORA_RECOVERY_INLINE__",
            if show_inline { "true" } else { "false" },
        )
}

/// Injeta JS na conta para capturar a foto do próprio perfil do WhatsApp.
/// O resultado volta como data URL pelo mesmo canal de título (marcador `WA`).
const WA_AVATAR_CAPTURE_JS: &str = r#"
(function () {
  var MARK = '\u2063WA\u2063';
  function b64(str) {
    try {
      var bytes = new TextEncoder().encode(str);
      var bin = '';
      for (var i = 0; i < bytes.length; i++) bin += String.fromCharCode(bytes[i]);
      return btoa(bin);
    } catch (e) { return ''; }
  }
  function send(data) {
    try {
      var payload = MARK + b64(data || '');
      var prev = document.title;
      document.title = payload;
      setTimeout(function () {
        try { if (document.title === payload) document.title = prev; } catch (e) {}
      }, 300);
    } catch (e) {}
  }
  function toDataUrl(img) {
    try {
      var w = img.naturalWidth || img.width || 0;
      var h = img.naturalHeight || img.height || 0;
      if (!w || !h) return '';
      var s = Math.min(w, h);
      // O título da página é truncado pelo WebView2 (Windows, ~4096 chars) e
      // pelo WebKitGTK (Linux, limite menor/imprevisível). O payload é base64,
      // então precisamos de uma imagem bem pequena: WebP em 80px e, se necessário,
      // reduzindo tamanho/qualidade até caber com folga de segurança.
      var sizes = [80, 72, 64, 56];
      var quals = [0.7, 0.55, 0.42, 0.3];
      var last = '';
      var c = document.createElement('canvas');
      var ctx = c.getContext('2d');
      for (var si = 0; si < sizes.length; si++) {
        var size = sizes[si];
        c.width = size; c.height = size;
        try {
          ctx.clearRect(0, 0, size, size);
          ctx.drawImage(img, (w - s) / 2, (h - s) / 2, s, s, 0, 0, size, size);
        } catch (e) { return ''; }
        for (var qi = 0; qi < quals.length; qi++) {
          var d = '';
          try { d = c.toDataURL('image/webp', quals[qi]); } catch (e) {}
          if (!d || d.indexOf('data:image/webp') !== 0) {
            try { d = c.toDataURL('image/jpeg', quals[qi]); } catch (e) { d = ''; }
          }
          if (!d) return '';
          last = d;
          if (d.length <= 2400) return d;
        }
      }
      return last.length <= 2400 ? last : '';
    } catch (e) { return ''; }
  }
  function viaBlob(src, done) {
    try {
      fetch(src, { credentials: 'include', cache: 'force-cache' })
        .then(function (r) { return r.blob(); })
        .then(function (blob) {
          var u = URL.createObjectURL(blob);
          var im = new Image();
          im.onload = function () { var d = toDataUrl(im); URL.revokeObjectURL(u); done(d); };
          im.onerror = function () { URL.revokeObjectURL(u); done(''); };
          im.src = u;
        })
        .catch(function () { done(''); });
    } catch (e) { done(''); }
  }
  function viaCors(src, done) {
    try {
      var im = new Image();
      im.crossOrigin = 'anonymous';
      im.onload = function () { done(toDataUrl(im)); };
      im.onerror = function () { done(''); };
      im.src = src;
    } catch (e) { done(''); }
  }
  function attempt(list, i) {
    if (i >= list.length) { send(''); return; }
    var im = list[i];
    var src = im.currentSrc || im.src || '';
    var direct = toDataUrl(im);
    if (direct) { send(direct); return; }
    viaCors(src, function (d) {
      if (d) { send(d); return; }
      viaBlob(src, function (d2) {
        if (d2) send(d2); else attempt(list, i + 1);
      });
    });
  }
  // 1) avatar do próprio perfil (cabeçalho da barra lateral)
  // 2) seletores por texto alternativo/idioma
  // 3) fallback: qualquer imagem de cabeçalho
  var groups = [
    ['#side header img', '#side img[alt*="Perfil" i]', '#side img[alt*="Profile" i]'],
    ['[data-testid="default-user"] img', 'img[alt*="Foto do perfil" i]', 'img[alt*="Profile photo" i]'],
    ['header img']
  ];
  for (var g = 0; g < groups.length; g++) {
    var list = [];
    for (var k = 0; k < groups[g].length; k++) {
      try {
        document.querySelectorAll(groups[g][k]).forEach(function (im) {
          if (list.indexOf(im) < 0) list.push(im);
        });
      } catch (e) {}
    }
    list = list.filter(function (im) {
      var w = im.naturalWidth || im.width || 0;
      var h = im.naturalHeight || im.height || 0;
      return w >= 24 && h >= 24;
    });
    if (list.length) {
      list.sort(function (a, b) {
        return ((b.naturalWidth || 0) * (b.naturalHeight || 0)) -
               ((a.naturalWidth || 0) * (a.naturalHeight || 0));
      });
      attempt(list, 0);
      return;
    }
  }
  send('');
})();
"#;

/// Injeta JS na conta para capturar a foto do próprio perfil do Telegram.
/// O resultado volta como data URL pelo mesmo canal de título (marcador `TG`).
const TG_AVATAR_CAPTURE_JS: &str = r#"
(function () {
  var MARK = '\u2063TG\u2063';
  function b64(str) {
    try {
      var bytes = new TextEncoder().encode(str);
      var bin = '';
      for (var i = 0; i < bytes.length; i++) bin += String.fromCharCode(bytes[i]);
      return btoa(bin);
    } catch (e) { return ''; }
  }
  function send(data) {
    try {
      var payload = MARK + b64(data || '');
      var prev = document.title;
      document.title = payload;
      setTimeout(function () {
        try { if (document.title === payload) document.title = prev; } catch (e) {}
      }, 300);
    } catch (e) {}
  }
  function toDataUrl(img) {
    try {
      var w = img.naturalWidth || img.width || 0;
      var h = img.naturalHeight || img.height || 0;
      if (!w || !h) return '';
      var s = Math.min(w, h);
      var sizes = [128, 112, 96, 80];
      var quals = [0.8, 0.66, 0.52, 0.4];
      var last = '';
      var c = document.createElement('canvas');
      var ctx = c.getContext('2d');
      for (var si = 0; si < sizes.length; si++) {
        var size = sizes[si];
        c.width = size; c.height = size;
        try {
          ctx.clearRect(0, 0, size, size);
          ctx.drawImage(img, (w - s) / 2, (h - s) / 2, s, s, 0, 0, size, size);
        } catch (e) { return ''; }
        for (var qi = 0; qi < quals.length; qi++) {
          var d = '';
          try { d = c.toDataURL('image/webp', quals[qi]); } catch (e) {}
          if (!d || d.indexOf('data:image/webp') !== 0) {
            try { d = c.toDataURL('image/jpeg', quals[qi]); } catch (e) { d = ''; }
          }
          if (!d) return '';
          last = d;
          if (d.length <= 2900) return d;
        }
      }
      return last.length <= 2900 ? last : '';
    } catch (e) { return ''; }
  }
  function viaBlob(src, done) {
    try {
      fetch(src, { credentials: 'include', cache: 'force-cache' })
        .then(function (r) { return r.blob(); })
        .then(function (blob) {
          var u = URL.createObjectURL(blob);
          var im = new Image();
          im.onload = function () { var d = toDataUrl(im); URL.revokeObjectURL(u); done(d); };
          im.onerror = function () { URL.revokeObjectURL(u); done(''); };
          im.src = u;
        })
        .catch(function () { done(''); });
    } catch (e) { done(''); }
  }
  function viaCors(src, done) {
    try {
      var im = new Image();
      im.crossOrigin = 'anonymous';
      im.onload = function () { done(toDataUrl(im)); };
      im.onerror = function () { done(''); };
      im.src = src;
    } catch (e) { done(''); }
  }
  function attempt(list, i) {
    if (i >= list.length) { send(''); return; }
    var im = list[i];
    var src = im.currentSrc || im.src || '';
    var direct = toDataUrl(im);
    if (direct) { send(direct); return; }
    viaCors(src, function (d) {
      if (d) { send(d); return; }
      viaBlob(src, function (d2) {
        if (d2) send(d2); else attempt(list, i + 1);
      });
    });
  }
  // Seletores de avatar do próprio perfil no Telegram Web:
  // 1) avatar no painel de composição de mensagem
  // 2) avatar no cabeçalho do diálogo / perfil
  // 3) seletores genéricos por alt/texto
  // 4) fallback: qualquer imagem de cabeçalho
  var groups = [
    ['.compose_avatar img', '.compose_avatar_photo img'],
    ['.tgme_avatar img', '.tgme_avatar_photo img'],
    ['img[alt*="profile" i]', 'img[alt*="foto" i]', 'img[alt*="avatar" i]', 'img[alt*="Perfil" i]', 'img[alt*="Foto" i]'],
    ['.dialog-avatar img', '.profile-avatar img', '.peer-avatar img', 'header img']
  ];
  for (var g = 0; g < groups.length; g++) {
    var list = [];
    for (var k = 0; k < groups[g].length; k++) {
      try {
        document.querySelectorAll(groups[g][k]).forEach(function (im) {
          if (list.indexOf(im) < 0) list.push(im);
        });
      } catch (e) {}
    }
    list = list.filter(function (im) {
      var w = im.naturalWidth || im.width || 0;
      var h = im.naturalHeight || im.height || 0;
      return w >= 24 && h >= 24;
    });
    if (list.length) {
      list.sort(function (a, b) {
        return ((b.naturalWidth || 0) * (b.naturalHeight || 0)) -
               ((a.naturalWidth || 0) * (a.naturalHeight || 0));
      });
      attempt(list, 0);
      return;
    }
  }
  send('');
})();
"#;

/// Injeta JS na conta para capturar a foto do próprio perfil do Discord.
/// O resultado volta como data URL pelo mesmo canal de título (marcador `DC`).
/// O Discord usa classes CSS dinâmicas (CSS modules), então os seletores
/// focam em imagens com src contendo caminhos de avatar do Discord
/// (cdn.discordapp.com/avatars/*, discordapp.com/api/avatars/*, etc.).
const DISCORD_AVATAR_CAPTURE_JS: &str = r#"
(function () {
  var MARK = '\u2063DC\u2063';
  function b64(str) {
    try {
      var bytes = new TextEncoder().encode(str);
      var bin = '';
      for (var i = 0; i < bytes.length; i++) bin += String.fromCharCode(bytes[i]);
      return btoa(bin);
    } catch (e) { return ''; }
  }
  function send(data) {
    try {
      var payload = MARK + b64(data || '');
      var prev = document.title;
      document.title = payload;
      setTimeout(function () {
        try { if (document.title === payload) document.title = prev; } catch (e) {}
      }, 300);
    } catch (e) {}
  }
  function toDataUrl(img) {
    try {
      var w = img.naturalWidth || img.width || 0;
      var h = img.naturalHeight || img.height || 0;
      if (!w || !h) return '';
      var s = Math.min(w, h);
      var sizes = [128, 112, 96, 80];
      var quals = [0.8, 0.66, 0.52, 0.4];
      var last = '';
      var c = document.createElement('canvas');
      var ctx = c.getContext('2d');
      for (var si = 0; si < sizes.length; si++) {
        var size = sizes[si];
        c.width = size; c.height = size;
        try {
          ctx.clearRect(0, 0, size, size);
          ctx.drawImage(img, (w - s) / 2, (h - s) / 2, s, s, 0, 0, size, size);
        } catch (e) { return ''; }
        for (var qi = 0; qi < quals.length; qi++) {
          var d = '';
          try { d = c.toDataURL('image/webp', quals[qi]); } catch (e) {}
          if (!d || d.indexOf('data:image/webp') !== 0) {
            try { d = c.toDataURL('image/jpeg', quals[qi]); } catch (e) { d = ''; }
          }
          if (!d) return '';
          last = d;
          if (d.length <= 2900) return d;
        }
      }
      return last.length <= 2900 ? last : '';
    } catch (e) { return ''; }
  }
  function viaBlob(src, done) {
    try {
      fetch(src, { credentials: 'include', cache: 'force-cache' })
        .then(function (r) { return r.blob(); })
        .then(function (blob) {
          var u = URL.createObjectURL(blob);
          var im = new Image();
          im.onload = function () { var d = toDataUrl(im); URL.revokeObjectURL(u); done(d); };
          im.onerror = function () { URL.revokeObjectURL(u); done(''); };
          im.src = u;
        })
        .catch(function () { done(''); });
    } catch (e) { done(''); }
  }
  function viaCors(src, done) {
    try {
      var im = new Image();
      im.crossOrigin = 'anonymous';
      im.onload = function () { done(toDataUrl(im)); };
      im.onerror = function () { done(''); };
      im.src = src;
    } catch (e) { done(''); }
  }
  function attempt(list, i) {
    if (i >= list.length) { send(''); return; }
    var im = list[i];
    var src = im.currentSrc || im.src || '';
    var direct = toDataUrl(im);
    if (direct) { send(direct); return; }
    viaCors(src, function (d) {
      if (d) { send(d); return; }
      viaBlob(src, function (d2) {
        if (d2) send(d2); else attempt(list, i + 1);
      });
    });
  }
  // O Discord usa classes CSS dinamicas (CSS modules), entao os seletores
  // focam em imagens com src contendo caminhos de avatar do Discord.
  var groups = [
    ['img[src*="/avatars/"]', 'img[src*="/api/avatars/"]'],
    ['img[src*="discordapp.com/api/users/*/avatars/*"]'],
    ['[class*="avatar"] img', '[class*="Avatar"] img'],
    ['img[alt*="avatar" i]', 'img[alt*="perfil" i]', 'img[alt*="profile" i]'],
    ['sidebar img', 'header img', 'img']
  ];
  for (var g = 0; g < groups.length; g++) {
    var list = [];
    for (var k = 0; k < groups[g].length; k++) {
      try {
        document.querySelectorAll(groups[g][k]).forEach(function (im) {
          if (list.indexOf(im) < 0) list.push(im);
        });
      } catch (e) {}
    }
    list = list.filter(function (im) {
      var src = im.currentSrc || im.src || '';
      var isDiscordAvatar = /discordapp\.com|discord\.com|discordapp\.net|discordapp\.net/.test(src) &&
        (/avatars\/|api\/avatars\/|users\/.*\/avatars\//.test(src));
      var w = im.naturalWidth || im.width || 0;
      var h = im.naturalHeight || im.height || 0;
      // Prioriza imagens de avatar do Discord; fallback para qualquer imagem >= 24px
      return (isDiscordAvatar && w >= 24 && h >= 24) || (!isDiscordAvatar && w >= 48 && h >= 48);
    });
    // Ordena: avatars do Discord primeiro, depois por tamanho
    list.sort(function (a, b) {
      var aIsDisc = /discordapp\.com|discord\.com|discordapp\.net|discordapp\.net/.test(a.currentSrc || a.src || '');
      var bIsDisc = /discordapp\.com|discord\.com|discordapp\.net|discordapp\.net/.test(b.currentSrc || b.src || '');
      if (aIsDisc && !bIsDisc) return -1;
      if (!aIsDisc && bIsDisc) return 1;
      return ((b.naturalWidth || 0) * (b.naturalHeight || 0)) -
             ((a.naturalWidth || 0) * (a.naturalHeight || 0));
    });
    if (list.length) {
      attempt(list, 0);
      return;
    }
  }
  send('');
})();
"#;

/// Captura sob demanda a foto do próprio perfil no Instagram Direct.
/// Só é avaliado quando o usuário clica em "Usar foto do Instagram" e a webview
/// já está em uma página autenticada do Instagram — nunca na tela de login/2FA.
/// O resultado volta como data URL pelo canal de título (marcador `IG`), igual
/// ao padrão do Discord/WhatsApp/Telegram, sem API privada nem scraping.
const INSTAGRAM_AVATAR_CAPTURE_JS: &str = r#"
(function () {
  var MARK = '\u2063IG\u2063';
  function b64(str) {
    try {
      var bytes = new TextEncoder().encode(str);
      var bin = '';
      for (var i = 0; i < bytes.length; i++) bin += String.fromCharCode(bytes[i]);
      return btoa(bin);
    } catch (e) { return ''; }
  }
  function send(data) {
    try {
      var payload = MARK + b64(data || '');
      var prev = document.title;
      document.title = payload;
      setTimeout(function () {
        try { if (document.title === payload) document.title = prev; } catch (e) {}
      }, 300);
    } catch (e) {}
  }
  function toDataUrl(img) {
    try {
      var w = img.naturalWidth || img.width || 0;
      var h = img.naturalHeight || img.height || 0;
      if (!w || !h) return '';
      var s = Math.min(w, h);
      var sizes = [128, 112, 96, 80];
      var quals = [0.8, 0.66, 0.52, 0.4];
      var last = '';
      var c = document.createElement('canvas');
      var ctx = c.getContext('2d');
      for (var si = 0; si < sizes.length; si++) {
        var size = sizes[si];
        c.width = size; c.height = size;
        try {
          ctx.clearRect(0, 0, size, size);
          ctx.drawImage(img, (w - s) / 2, (h - s) / 2, s, s, 0, 0, size, size);
        } catch (e) { return ''; }
        for (var qi = 0; qi < quals.length; qi++) {
          var d = '';
          try { d = c.toDataURL('image/webp', quals[qi]); } catch (e) {}
          if (!d || d.indexOf('data:image/webp') !== 0) {
            try { d = c.toDataURL('image/jpeg', quals[qi]); } catch (e) { d = ''; }
          }
          if (!d) return '';
          last = d;
          if (d.length <= 2900) return d;
        }
      }
      return last.length <= 2900 ? last : '';
    } catch (e) { return ''; }
  }
  function viaBlob(src, done) {
    try {
      fetch(src, { credentials: 'include', cache: 'force-cache' })
        .then(function (r) { return r.blob(); })
        .then(function (blob) {
          var u = URL.createObjectURL(blob);
          var im = new Image();
          im.onload = function () { var d = toDataUrl(im); URL.revokeObjectURL(u); done(d); };
          im.onerror = function () { URL.revokeObjectURL(u); done(''); };
          im.src = u;
        })
        .catch(function () { done(''); });
    } catch (e) { done(''); }
  }
  function viaCors(src, done) {
    try {
      var im = new Image();
      im.crossOrigin = 'anonymous';
      im.onload = function () { done(toDataUrl(im)); };
      im.onerror = function () { done(''); };
      im.src = src;
    } catch (e) { done(''); }
  }
  function attempt(list, i) {
    if (i >= list.length) { send(''); return; }
    var im = list[i];
    var src = im.currentSrc || im.src || '';
    var direct = toDataUrl(im);
    if (direct) { send(direct); return; }
    viaCors(src, function (d) {
      if (d) { send(d); return; }
      viaBlob(src, function (d2) {
        if (d2) send(d2); else attempt(list, i + 1);
      });
    });
  }
  // Nunca roda em login, 2FA, onetap, challenge ou checkpoint.
  if (!/^https:\/\/(www\.)?instagram\.com\//.test(location.href) ||
      /\/accounts\/(login|onetap)|checkpoint|challenge/.test(location.pathname)) {
    send('');
    return;
  }
  // Seletores para a foto do PRÓPRIO perfil do Instagram.
  // Evita seletores genéricos ([class*="avatar"], cdninstagram, fbcdn) que,
  // no Direct, capturam a foto de um contato em vez da do usuário logado.
  // Prioridade: página de edição de perfil (/accounts/edit/), depois o header global.
  var groups = [
    // Página de edição de perfil: foto do próprio perfil, claramente identificada.
    ['img[alt*="Foto de perfil" i]', 'img[alt*="profile picture" i]',
     'img[alt*="foto do perfil" i]', 'img[alt*="Foto de perfil de" i]',
     'img[alt*="profile photo of" i]'],
    // Header/global do Instagram: ícone circular do próprio perfil (não o dos contatos do Direct).
    ['header img', 'nav img'],
    ['main img', '[role="main"] img']
  ];
  function score(im) {
    var src = im.currentSrc || im.src || '';
    var alt = im.alt || '';
    var n = 0;
    if (/foto de perfil de|profile photo of/i.test(alt)) n += 4;
    if (/t51\.2885-19|t51\.2885-15|profile_pic/i.test(src)) n += 3;
    if (/foto de perfil|profile photo|profile picture/i.test(alt)) n += 2;
    // No Direct, fotos de contatos aparecem em artigo/section da conversa;
    // a foto do próprio perfil está no header/nav global.
    if (im.closest && im.closest('header, nav')) n += 3;
    if (im.closest && im.closest('main, [role="main"], section, article')) n -= 2;
    return n;
  }
  for (var g = 0; g < groups.length; g++) {
    var list = [];
    for (var k = 0; k < groups[g].length; k++) {
      try {
        document.querySelectorAll(groups[g][k]).forEach(function (im) {
          if (list.indexOf(im) < 0) list.push(im);
        });
      } catch (e) {}
    }
    list = list.filter(function (im) {
      var src = im.currentSrc || im.src || '';
      var w = im.naturalWidth || im.width || 0;
      var h = im.naturalHeight || im.height || 0;
      return (w >= 24 && h >= 24) &&
        /instagram\.com|cdninstagram\.com|fbcdn\.net/.test(src);
    });
    list.sort(function (a, b) {
      var d = score(b) - score(a);
      if (d) return d;
      return ((b.naturalWidth || 0) * (b.naturalHeight || 0)) -
             ((a.naturalWidth || 0) * (a.naturalHeight || 0));
    });
    if (list.length) {
      attempt(list, 0);
      return;
    }
  }
  send('');
})();
"#;

// Shim que força o User-Agent a ser interpretado como Chrome no Linux, para que
// serviços web (ex.: WhatsApp Web) exibam a opção "Continuar conectado / Manter sessão".
// O WebKitGTK padrão expõe um UA que o WhatsApp não reconhece como navegador capaz
// de manter sessão, então a caixinha de "Continuar conectado" nunca aparece.
const USER_AGENT_SHIM_JS: &str = r#"
(function () {
  try {
    var ua = 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36';
    Object.defineProperty(navigator, 'userAgent', { get: function () { return ua; }, configurable: true });
    Object.defineProperty(navigator, 'platform', { get: function () { return 'Linux x86_64'; }, configurable: true });
  } catch (e) {}
})();
"#;

/// Fallback de colagem de imagem no Linux (WebKitGTK < 2.54.1).
///
/// O WebKitGTK esconde imagens do clipboard no `clipboardData` do evento `paste`
/// (WebKit 303434 / 325114): um screenshot vira `types: []` e "Copiar imagem" de
/// um navegador vira só `["text/html"]` com a tag `<img>`. O Rust lê o PNG direto
/// do clipboard GTK e este script entrega a imagem ao serviço como um
/// `ClipboardEvent('paste')` com `DataTransfer`/`File`, que o WebKitGTK aceita.
/// Texto normal segue o caminho nativo sem alteração. Não é injetado no Instagram
/// (que não recebe nenhum shim do Nexora).
#[cfg(target_os = "linux")]
const LINUX_CLIPBOARD_PASTE_JS: &str = r#"
(function () {
  if (window.__nexoraLinuxPaste) return;
  window.__nexoraLinuxPaste = true;
  var busy = false;

  function log(msg) {
    try {
      if (window.__TAURI_INTERNALS__) {
        window.__TAURI_INTERNALS__.invoke('nexora_paste_log', { message: String(msg) });
      }
    } catch (_) {}
  }

  function pasteTarget() {
    var el = document.activeElement || document.body;
    while (el && el.shadowRoot && el.shadowRoot.activeElement) {
      el = el.shadowRoot.activeElement;
    }
    return el || document.body;
  }

  function dispatchPaste(transfer, dataUrl) {
    var ev = new ClipboardEvent('paste', {
      bubbles: true,
      cancelable: true,
      clipboardData: transfer
    });
    var handled = (pasteTarget()).dispatchEvent(ev);
    log('paste sintético consumido=' + ev.defaultPrevented + ' alvo=' + handled);
    if (!ev.defaultPrevented && dataUrl) {
      // Nenhum ouvinte do serviço aceitou o evento sintético: tenta a inserção
      // direta no editor (contenteditable) como último recurso.
      try {
        var el = pasteTarget();
        if (el.focus) el.focus();
        document.execCommand('insertImage', false, dataUrl);
        log('insertImage fallback executado');
      } catch (_) {}
    }
  }

  document.addEventListener('paste', async function (e) {
    if (!e.isTrusted || busy || !window.__TAURI_INTERNALS__) return;
    var dt = e.clipboardData;
    var types = dt && dt.types ? Array.from(dt.types) : [];
    // WebKitGTK >= 2.54.1 (ou qualquer outro motor) já entrega a imagem no evento.
    for (var i = 0; i < types.length; i++) {
      if (types[i].indexOf('image/') === 0) return;
    }
    // Colagem de texto comum: deixa o navegador/serviço tratar normalmente.
    if (types.indexOf('text/plain') !== -1) return;

    log('paste sem imagem: types=[' + types.join(',') + ']');
    e.preventDefault();
    busy = true;
    try {
      var data = await window.__TAURI_INTERNALS__.invoke('read_clipboard_image');
      if (typeof data === 'string' && data.indexOf('data:image/') === 0) {
        log('imagem do clipboard recebida: ' + data.length + ' chars');
        var comma = data.indexOf(',');
        var mime = (data.slice(5, comma).match(/^image\/[a-z0-9.+-]+/i) || ['image/png'])[0];
        var bin = atob(data.slice(comma + 1));
        var bytes = new Uint8Array(bin.length);
        for (var j = 0; j < bin.length; j++) bytes[j] = bin.charCodeAt(j);
        var file = new File([bytes], 'image.png', { type: mime });
        var transfer = new DataTransfer();
        transfer.items.add(file);
        dispatchPaste(transfer, data);
      } else if (dt && types.length) {
        // Clipboard sem imagem: preserva o conteúdo original (ex.: HTML sem <img>).
        var fallback = new DataTransfer();
        for (var k = 0; k < types.length; k++) {
          try { fallback.setData(types[k], dt.getData(types[k])); } catch (_) {}
        }
        dispatchPaste(fallback, null);
      } else {
        log('clipboard GTK sem imagem');
      }
    } catch (err) {
      log('erro no fallback: ' + err);
      console.warn('[nexora] fallback de imagem do clipboard:', err);
    } finally {
      busy = false;
    }
  }, true);
})();
"#;

/// Campo `autoaudiosink` do GStreamer disponível no sistema (Linux).
///
/// No Linux, `WebCore::MediaPlayerPrivateGStreamer::createAudioSink()` chama
/// `abort()` (WTFCrash) quando um `<audio>`/`<video>` dispara o carregamento de
/// mídia e o elemento `autoaudiosink` (plugin `autodetect`, `gst-plugins-good`)
/// não está instalado. Isso derruba o `WebKitWebProcess` da conta, deixa a
/// webview presa no splash/carregamento e só recupera reiniciando o Nexora.
#[cfg(target_os = "linux")]
static LINUX_GST_AUDIO_OK: OnceLock<bool> = OnceLock::new();

#[cfg(target_os = "linux")]
fn linux_gst_audio_ok() -> bool {
    *LINUX_GST_AUDIO_OK.get_or_init(|| {
        if let Ok(status) = std::process::Command::new("gst-inspect-1.0")
            .arg("autoaudiosink")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
        {
            if status.success() {
                return true;
            }
        }
        // Sem `gst-inspect-1.0` (ou sem resultado): procura o .so do plugin.
        let mut dirs: Vec<PathBuf> = Vec::new();
        if let Ok(extra) = std::env::var("GST_PLUGIN_PATH") {
            dirs.extend(std::env::split_paths(&extra));
        }
        for base in [
            "/usr/lib/gstreamer-1.0",
            "/usr/lib64/gstreamer-1.0",
            "/usr/lib/x86_64-linux-gnu/gstreamer-1.0",
            "/usr/lib/aarch64-linux-gnu/gstreamer-1.0",
        ] {
            dirs.push(PathBuf::from(base));
        }
        dirs.iter().any(|dir| {
            ["libgstautodetect.so", "libgstautoaudiosink.so"]
                .iter()
                .any(|so| dir.join(so).is_file())
        })
    })
}

/// Última linha de defesa para sistemas Linux sem `gst-plugins-good`: impede que
/// `<audio>`/`<video>` carreguem mídia e abortem o WebKitWebProcess. Só é
/// injetado quando `autoaudiosink` está ausente; com o plugin instalado, o áudio
/// e o vídeo dos serviços continuam funcionando normalmente.
#[cfg(target_os = "linux")]
const LINUX_NO_GST_AUDIO_SINK_JS: &str = r#"
(function () {
  if (window.__nexoraNoGstAudioSink) return;
  window.__nexoraNoGstAudioSink = true;
  var P = HTMLMediaElement.prototype;
  var src = Object.getOwnPropertyDescriptor(P, 'src');
  if (src && src.set) {
    Object.defineProperty(P, 'src', {
      configurable: true,
      enumerable: src.enumerable,
      get: src.get,
      set: function () {}
    });
  }
  P.setAttribute = function (name) {
    if (String(name).toLowerCase() === 'src') return;
    return Element.prototype.setAttribute.apply(this, arguments);
  };
  ['appendChild', 'insertBefore', 'replaceChild'].forEach(function (fn) {
    var orig = Node.prototype[fn];
    P[fn] = function (node) {
      if (node && node.nodeType === 1 && node.tagName === 'SOURCE') return node;
      return orig.apply(this, arguments);
    };
  });
  P.load = function () {};
  P.play = function () { return Promise.resolve(); };
  P.pause = function () {};
})();
"#;

/// Shim de notificação do Discord: intercepta a Notification API da página antes
/// dos scripts do Discord e envia o payload pelo título (marcador DI). Mesmo
/// padrão do shim do WhatsApp/Telegram, sem depender de seletores DOM instáveis.
const DISCORD_NOTIFY_SHIM_TEMPLATE: &str = r#"
(function () {
  if (window.__nexoraDiscordNotifyShim) return;
  window.__nexoraDiscordNotifyShim = true;
  var MARK = '\u2063DI\u2063';
  var notifSeq = 0;
  var notifMap = Object.create(null);
  function b64(str) {
    try {
      var bytes = new TextEncoder().encode(str);
      var bin = '';
      for (var i = 0; i < bytes.length; i++) bin += String.fromCharCode(bytes[i]);
      return btoa(bin);
    } catch (e) { return ''; }
  }
  function chatRef(opts) {
    try {
      var cand = [];
      if (opts) {
        cand.push(String(opts.tag || ''));
        if (typeof opts.data === 'string' || typeof opts.data === 'number') {
          cand.push(String(opts.data));
        } else if (opts.data && typeof opts.data === 'object') {
          ['channelId', 'channelid', 'guildId', 'guildid', 'chatId', 'chatid', 'jid', 'peer', 'id', 'chat'].forEach(function (k) {
            if (opts.data[k]) cand.push(String(opts.data[k]));
          });
        }
      }
      for (var i = 0; i < cand.length; i++) {
        var v = cand[i];
        if (v && v.length <= 160) return v;
      }
    } catch (e) {}
    return '';
  }
  function send(title, opts, nid) {
    try {
      var body = String((opts && opts.body) || '');
      var payload = MARK + b64(JSON.stringify({
        t: String(title || ''), b: body, id: String(nid || ''), g: chatRef(opts), n: Date.now()
      }));
      var prev = document.title;
      document.title = payload;
      setTimeout(function () {
        try { if (document.title === payload) document.title = prev; } catch (e) {}
      }, 200);
    } catch (e) {}
  }
  function NexoraNotification(title, opts) {
    opts = opts || {};
    var self = this;
    var nid = String(++notifSeq) + '-' + String(Date.now());
    this.__nexoraId = nid;
    this.title = title;
    this.body = String(opts.body || '');
    this.tag = opts.tag || '';
    this.data = opts.data;
    this.icon = opts.icon || '';
    this.dir = opts.dir || 'auto';
    this.lang = opts.lang || '';
    this.renotify = !!opts.renotify;
    this.requireInteraction = !!opts.requireInteraction;
    this.silent = !!opts.silent;
    this.onclick = null;
    this.onclose = null;
    this.onerror = null;
    this.onshow = null;
    this.__listeners = Object.create(null);
    this.close = function () {
      try {
        if (typeof self.onclose === 'function') self.onclose.call(self, { type: 'close' });
      } catch (e) {}
      try { delete notifMap[nid]; } catch (e) {}
    };
    this.addEventListener = function (type, fn) {
      if (!type || typeof fn !== 'function') return;
      var arr = self.__listeners[type] || (self.__listeners[type] = []);
      if (arr.indexOf(fn) < 0) arr.push(fn);
    };
    this.removeEventListener = function (type, fn) {
      var arr = self.__listeners[type];
      if (!arr) return;
      var i = arr.indexOf(fn);
      if (i >= 0) arr.splice(i, 1);
    };
    notifMap[nid] = this;
    var keys = Object.keys(notifMap);
    while (keys.length > 50) { delete notifMap[keys.shift()]; }
    send(title, opts, nid);
    setTimeout(function () {
      try {
        if (typeof self.onshow === 'function') self.onshow.call(self, { type: 'show' });
      } catch (e) {}
    }, 0);
  }
  NexoraNotification.permission = 'granted';
  NexoraNotification.maxActions = 2;
  NexoraNotification.requestPermission = function (cb) {
    if (typeof cb === 'function') { try { cb('granted'); } catch (e) {} }
    return Promise.resolve('granted');
  };
  try {
    Object.defineProperty(window, 'Notification', {
      configurable: true, writable: true, value: NexoraNotification
    });
  } catch (e) {
    try { window.Notification = NexoraNotification; } catch (e2) {}
  }

  // -------------------------------------------------------------------------
  // Clique no toast do Windows → reabre a conversa que gerou a notificação.
  // -------------------------------------------------------------------------
  function openChatRef(ref) {
    if (!ref) return false;
    try {
      if (window.__nexoraDiscordOpenChat && typeof window.__nexoraDiscordOpenChat === 'function') {
        window.__nexoraDiscordOpenChat(ref);
        return true;
      }
    } catch (e) {}
    return false;
  }
  // Quando o Rust avisa que o toast foi clicado, reexecutamos o onclick da página.
  window.__nexoraDiscordNotifyOnClick = function (nid, ref) {
    try {
      var inst = notifMap[nid];
      if (inst && typeof inst.onclick === 'function') {
        inst.onclick({ type: 'click' });
        return true;
      }
      if (ref && openChatRef(ref)) return true;
    } catch (e) {}
    return false;
  };
})();
"#;

/// Prefixo/sufixo invisível usado pelo shim JS para transportar o payload no título.
const NOTIFY_MARK: &str = "\u{2063}WN\u{2063}";
/// Canal do clique esquerdo em link (shim JS → Rust).
const LINK_MARK: &str = "\u{2063}WL\u{2063}";
/// Canal da foto de perfil capturada da página do WhatsApp.
const AVATAR_MARK: &str = "\u{2063}WA\u{2063}";
/// Canal da foto de perfil capturada da página do Telegram.
const TG_AVATAR_MARK: &str = "\u{2063}TG\u{2063}";
/// Canal do módulo Deleted Message Recovery (shim JS → Rust).
const RECOVERY_MARK: &str = "\u{2063}WR\u{2063}";
/// Canal de notificação nativa do Discord (shim JS → Rust).
const DISCORD_NOTIFY_MARK: &str = "\u{2063}DI\u{2063}";
/// Canal da foto de perfil capturada da página do Discord.
const DISCORD_AVATAR_MARK: &str = "\u{2063}DC\u{2063}";
/// Canal da foto de perfil capturada da página do Instagram.
const INSTAGRAM_AVATAR_MARK: &str = "\u{2063}IG\u{2063}";

fn decode_marked(title: &str, mark: &str) -> Option<String> {
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    let rest = title.trim().strip_prefix(mark)?;
    let bytes = STANDARD.decode(rest.trim()).ok()?;
    String::from_utf8(bytes).ok()
}

/// Decodifica o clique do shim JS → URL.
fn parse_link_title(title: &str) -> Option<String> {
    decode_marked(title, LINK_MARK)
}

/// Decodifica a foto capturada (data URL). Vazio = não encontrada na página.
fn parse_avatar_title(title: &str) -> Option<String> {
    decode_marked(title, AVATAR_MARK)
}

/// Decodifica um evento do módulo de recuperação transportado no título.
fn parse_recovery_title(title: &str) -> Option<RecoveryPageEvent> {
    let text = decode_marked(title, RECOVERY_MARK)?;
    serde_json::from_str(&text).ok()
}

/// Confere se o data URL contém mesmo uma imagem completa (evita salvar um JPEG
/// truncado se o canal do título cortar o payload).
fn valid_image_data_url(data: &str) -> bool {
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    let Some((meta, payload)) = data.split_once(',') else {
        return false;
    };
    if !meta.starts_with("data:image/") || meta.contains(";base64") == false {
        return false;
    }
    let Ok(bytes) = STANDARD.decode(payload.trim()) else {
        return false;
    };
    if bytes.len() < 32 {
        return false;
    }
    if bytes.starts_with(&[0xFF, 0xD8]) {
        // JPEG: precisa terminar com EOI (FF D9)
        return bytes.ends_with(&[0xFF, 0xD9]);
    }
    if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        // WebP: tamanho RIFF deve bater com o arquivo completo
        let riff = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
        return riff.saturating_add(8) == bytes.len();
    }
    // PNG: assinatura + chunk IEND no final
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        return bytes.windows(4).any(|w| w == b"IEND");
    }
    false
}

/// Persiste a foto personalizada de uma conta e avisa a UI.
fn store_account_avatar(app: &AppHandle, id: &str, data: &str) {
    let st = app.state::<AppState>();
    {
        let mut accounts = st.accounts.lock().unwrap();
        if let Some(acc) = accounts.iter_mut().find(|a| a.id == id) {
            acc.avatar = data.to_string();
            save_accounts(app, &accounts);
        } else {
            return;
        }
    }
    let _ = app.emit("accounts-changed", ());
    let _ = app.emit("avatar-updated", id.to_string());
}

/// Trata um data URL de avatar capturado (WhatsApp ou Telegram): valida, persiste e loga.
fn handle_captured_avatar(app: &AppHandle, id: &str, data: &str, service: Service) {
    if data.starts_with("data:image/") && valid_image_data_url(data) {
        store_account_avatar(app, id, data);
        log_line(
            app,
            &format!(
                "avatar capturado do {} conta={id} ({} bytes)",
                service.display_name(),
                data.len()
            ),
        );
    } else {
        let reason = if data.starts_with("data:image/") {
            "avatar capturado invalido/truncado"
        } else {
            "avatar do servico nao encontrado"
        };
        log_line(
            app,
            &format!(
                "{reason} conta={id} service={} len={} head={:?}",
                service.display_name(),
                data.len(),
                &data[..data.len().min(120)]
            ),
        );
        let _ = app.emit("avatar-capture-failed", ());
    }
}

/// Dados que o shim JS manda junto com a notificação: id da instância (para
/// reexecutar o `onclick` da página) + JID da conversa, quando o serviço informa.
struct PageNotification {
    id: Option<String>,
    contact: String,
    message: String,
    chat: Option<String>,
}

/// Decodifica o título especial do shim → (contato/grupo, mensagem, id, JID).
fn parse_notify_title(title: &str) -> Option<PageNotification> {
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    let rest = title.trim().strip_prefix(NOTIFY_MARK)?;
    let bytes = STANDARD.decode(rest.trim()).ok()?;
    let v: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    let text = |key: &str| {
        v.get(key)
            .and_then(|x| x.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    Some(PageNotification {
        id: text("id"),
        contact: text("t")?,
        message: text("b").unwrap_or_default(),
        chat: text("g"),
    })
}

/// Decodifica o título especial do shim do Discord → PageNotification.
/// Mesmo formato do shim do WhatsApp/Telegram, com marcador DI.
fn parse_discord_title(title: &str) -> Option<PageNotification> {
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    let rest = title.trim().strip_prefix(DISCORD_NOTIFY_MARK)?;
    let bytes = STANDARD.decode(rest.trim()).ok()?;
    let v: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    let text = |key: &str| {
        v.get(key)
            .and_then(|x| x.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    Some(PageNotification {
        id: text("id"),
        contact: text("t")?,
        message: text("b").unwrap_or_default(),
        chat: text("g"),
    })
}

fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// Toast "rico" a partir da Notification API do WhatsApp: título = nome do perfil,
/// corpo = "Contato: mensagem". Clicar no toast reabre a conta e a conversa.
fn notify_from_page(app: &AppHandle, account_id: &str, notification: &PageNotification) {
    let st = app.state::<AppState>();
    let (enabled, muted, show_contact, show_msg) = {
        let s = st.settings.lock().unwrap();
        (
            s.notifications_enabled,
            s.mute_all,
            s.notifications_show_title,
            s.notifications_show_message,
        )
    };
    if !enabled || muted {
        return;
    }
    let (name, acc_notif) = {
        let accs = st.accounts.lock().unwrap();
        match accs.iter().find(|a| a.id == account_id) {
            Some(a) => (a.name.clone(), a.notifications),
            None => return,
        }
    };
    if !acc_notif {
        return;
    }
    {
        let mut last = st.last_notify_ms.lock().unwrap();
        let now = now_ms();
        // dois eventos muito próximos = mesmo toast (shim + título do WhatsApp)
        if now.saturating_sub(*last.get(account_id).unwrap_or(&0)) < 1200 {
            return;
        }
        last.insert(account_id.to_string(), now);
    }
    let contact = notification.contact.trim();
    let message = notification.message.trim();
    let body = if !show_msg {
        "Nova mensagem…".to_string()
    } else if show_contact && !contact.is_empty() {
        format!("{contact}: {message}")
    } else {
        message.to_string()
    };
    let body = truncate_chars(&body, 240);
    // clique no toast: mesmo se o corpo estiver oculto, usamos o contato p/ busca
    let on_click = {
        let app = app.clone();
        let account_id = account_id.to_string();
        let notify_id = notification.id.clone();
        let chat = notification.chat.clone();
        let contact = contact.to_string();
        Some(Box::new(move || {
            focus_notification_target(
                &app,
                &account_id,
                notify_id.as_deref(),
                chat.as_deref(),
                Some(&contact),
            );
        }) as Box<dyn FnOnce() + Send>)
    };
    // título = nome do perfil (sempre); o contato aparece como prefixo no corpo
    match show_toast(app, &name, &body, on_click) {
        Ok(()) => log_line(app, &format!("toast conta={account_id} contato={contact}")),
        Err(e) => log_line(app, &format!("toast erro: {e}")),
    }
}

/// Injeta CSS customizado + JS + zoom + mute numa janela de conta do serviço.
fn apply_account_customizations(
    app: &AppHandle,
    win: &tauri::webview::Webview,
    account_id: &str,
    service: Service,
    zoom: f64,
    mute: bool,
    acc_custom_js: &str,
) {
    let css = wa_customizations_css(app, account_id);
    if let Ok(css_json) = serde_json::to_string(&css) {
        let _ = win.eval(format!(
            "(function(){{var s=document.getElementById('nexora-custom-css');\
             if(!s){{s=document.createElement('style');s.id='nexora-custom-css';document.head.appendChild(s);}}\
             s.textContent={css_json};}})();"
        ));
    }
    let _ = win.eval(format!("document.body.style.zoom='{zoom}';"));
    // notificações nativas do Windows (toast com remetente/mensagem reais)
    // O Discord usa seu próprio shim (marcador DI); WA/TG usam o shim WN.
    // Instagram não recebe bridge/shim algum (webview oficial, inclusive no login).
    if service != Service::Instagram {
        let _ = win.eval(if service == Service::Discord {
            discord_shim_js(service)
        } else {
            notify_shim_js(service)
        });
    }
    if mute {
        let _ = win
            .eval("document.querySelectorAll('audio,video').forEach(function(m){m.muted=true;});");
    }
    // JS global + por conta (rodado depois do CSS)
    let (global_js, _acc_js) = {
        let st = app.state::<AppState>();
        let s = st.settings.lock().unwrap().clone();
        (s.global_js.clone(), String::new())
    };
    if !global_js.trim().is_empty() {
        let _ = win.eval(global_js.clone());
    }
    if !acc_custom_js.trim().is_empty() {
        let _ = win.eval(acc_custom_js.to_string());
    }
}

// ---------------------------------------------------------------------- TRAY
fn now_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

/// Mostra/restaura a janela principal. Usado pela bandeja e pela segunda instância
/// (quando o usuário "abre o app de novo" com ele escondido na bandeja).
///
/// IMPORTANTE: usa `get_window` (Window) e NÃO `get_webview_window`. O Tauri só
/// considera "webview window" uma janela cujo webview tem o mesmo label da janela;
/// como as contas são webviews filhas (`wa-*`) na janela `main`, `get_webview_window("main")`
/// passa a retornar **None** depois que a primeira conta abre — era exatamente por isso
/// que a bandeja não trazia a janela de volta.
fn show_main_window(app: &AppHandle) {
    match main_window(app) {
        Some(win) => {
            let before = win.is_visible().unwrap_or(false);
            let r_show = win.show();
            let r_unmin = win.unminimize();
            let r_focus = win.set_focus();
            let after = win.is_visible().unwrap_or(false);
            log_line(
                app,
                &format!(
                    "show_main_window: antes={before} show={r_show:?} unmin={r_unmin:?} focus={r_focus:?} depois={after}"
                ),
            );
        }
        None => log_line(app, "show_main_window: janela main não encontrada"),
    }
    let visible = app
        .state::<AppState>()
        .webviews_visible
        .lock()
        .map(|v| *v)
        .unwrap_or(true);
    if visible {
        // reposiciona/reexibe os webviews das contas (não bloqueia a main thread)
        schedule_layout(app);
    }
}

/// Agenda `show_main_window` fora da thread que chamou. Necessário porque o
/// callback do plugin de instância única roda dentro de um `WM_COPYDATA`: chamar
/// `show()` ali pode ser engolido (ou travar esperando o event loop).
fn schedule_show_main_window(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(100));
        show_main_window(&app);
    });
}

/// Notificação de fallback: o título do WhatsApp (`(N) WhatsApp`) sobe quando chega
/// mensagem. Como o WebView2 pode bloquear a Notification API da página, usamos o
/// título como gatilho confiável. O shim JS (com título/mensagem reais) tem
/// prioridade: se ele notificou há menos de 6s, não duplicamos.
fn maybe_notify_unread(app: &AppHandle, account_id: &str, unread: u32) {
    // ignora os primeiros 12s: a página pode restaurar mensagens antigas ao abrir
    if let Some(start) = START_MS.get() {
        if now_ms().saturating_sub(*start) < 12_000 {
            return;
        }
    }
    // não incomodar se a janela está visível e em foco (o usuário está vendo)
    if let Some(win) = main_window(app) {
        if win.is_visible().unwrap_or(false) && win.is_focused().unwrap_or(false) {
            return;
        }
    }
    let st = app.state::<AppState>();
    {
        let s = st.settings.lock().unwrap();
        if !s.notifications_enabled || s.mute_all {
            return;
        }
    }
    let name = {
        let accs = st.accounts.lock().unwrap();
        match accs.iter().find(|a| a.id == account_id) {
            Some(a) if a.notifications => Some(a.name.clone()),
            _ => None,
        }
    };
    let Some(name) = name else { return };
    {
        let mut last = st.last_notify_ms.lock().unwrap();
        let now = now_ms();
        if now.saturating_sub(*last.get(account_id).unwrap_or(&0)) < 6000 {
            return;
        }
        last.insert(account_id.to_string(), now);
    }
    let body = if unread == 1 {
        "1 nova mensagem".to_string()
    } else {
        format!("{unread} novas mensagens")
    };
    let on_click = {
        let app = app.clone();
        let account_id = account_id.to_string();
        Some(Box::new(move || {
            focus_notification_target(&app, &account_id, None, None, None);
        }) as Box<dyn FnOnce() + Send>)
    };
    match show_toast(app, &name, &body, on_click) {
        Ok(()) => log_line(app, &format!("toast unread={unread} conta={account_id}")),
        Err(e) => log_line(app, &format!("toast erro: {e}")),
    }
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Abrir Nexora", true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "Configurações", true, None::<&str>)?;
    let mute = MenuItem::with_id(app, "mute", "Silenciar tudo", true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "Sair", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&open, &settings, &mute, &sep, &quit])?;

    // ícone da bandeja: usa o ícone padrão do app; se indisponível, embute o PNG
    // (garante que a bandeja SEMPRE exista — sem ela o app ficaria inacessível).
    let icon = match app.default_window_icon().cloned() {
        Some(icon) => icon,
        None => tauri::image::Image::from_bytes(include_bytes!("../icons/32x32.png"))?,
    };

    let _tray = TrayIconBuilder::with_id("main")
        .icon(icon)
        .tooltip(APP_NAME)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "open" => show_main_window(app),
            "settings" => {
                let _ = app.emit("open-settings", ());
                show_main_window(app);
            }
            "mute" => {
                let st = app.state::<AppState>();
                let mut s = st.settings.lock().unwrap();
                s.mute_all = !s.mute_all;
                let muted = s.mute_all;
                drop(s);
                let _ = app.emit("mute-changed", muted);
            }
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(move |tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                show_main_window(app);
            }
        })
        .build(app)?;

    Ok(())
}

// ===================================================================== TAURI COMMANDS
#[tauri::command]
fn app_version() -> String {
    APP_VERSION.to_string()
}

// ------------------------------------------------------------------ atualizações
/// Resultado de uma verificação de atualização (OTA via GitHub Releases).
#[derive(Debug, Clone, Serialize)]
pub struct UpdateInfo {
    pub current: String,
    pub available: bool,
    pub version: String,
    pub notes: String,
    pub date: String,
}

async fn query_update(app: &AppHandle) -> Result<UpdateInfo, String> {
    let updater = app
        .updater()
        .map_err(|e| format!("atualizador indisponível: {e}"))?;
    let current = app.package_info().version.to_string();
    match updater.check().await {
        Ok(Some(update)) => Ok(UpdateInfo {
            current,
            available: true,
            version: update.version.clone(),
            notes: update.body.clone().unwrap_or_default(),
            date: update
                .date
                .as_ref()
                .map(|d| d.to_string())
                .unwrap_or_default(),
        }),
        Ok(None) => Ok(UpdateInfo {
            current,
            available: false,
            version: String::new(),
            notes: String::new(),
            date: String::new(),
        }),
        Err(e) => Err(e.to_string()),
    }
}

/// Verificação manual disparada pela aba **Versão** das configurações.
#[tauri::command]
async fn check_update(app: AppHandle) -> Result<UpdateInfo, String> {
    let info = query_update(&app).await?;
    log_line(
        &app,
        &format!(
            "update check manual: current={} available={} version={}",
            info.current, info.available, info.version
        ),
    );
    Ok(info)
}

/// Baixa a atualização assinada e a instala. No Windows (NSIS) o instalador é
/// executado pelo plugin; ao terminar, o app reinicia. No Linux não há suporte
/// à instalação automática de .deb/.rpm pelo plugin, então abre a página de
/// releases para o usuário baixar manualmente.
/// Baixa a atualização assinada e a instala. No Windows (NSIS) o instalador é
/// executado pelo plugin; ao terminar, o app reinicia. No Linux, lê o
/// `latest.json` do GitHub Releases, extrai a URL do .deb (Debian/Ubuntu) ou
/// .rpm (Fedora/RHEL) apropriado para a distro, baixa com `curl`, instala com
/// privilégios elevados via `pkexec` e reinicia o app.
#[tauri::command]
async fn install_update(app: AppHandle) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        use serde::Deserialize;

        #[derive(Deserialize)]
        struct LatestJson {
            version: String,
            platforms: serde_json::Map<String, serde_json::Value>,
        }

        let current = app.package_info().version.to_string();
        let latest_url = "https://github.com/seerjo0/nexora/releases/latest/download/latest.json";

        // Lê o latest.json diretamente via HTTP (sem validação de minisign no Linux).
        let tmp_dir = std::env::temp_dir();
        let latest_path = tmp_dir.join("nexora-latest.json");
        let status = std::process::Command::new("curl")
            .args(["-L", "--fail", "--silent", "--show-error", "--output"])
            .arg(&latest_path)
            .arg(latest_url)
            .status()
            .map_err(|e| format!("não foi possível executar curl: {e}"))?;
        if !status.success() {
            return Err("falha ao baixar latest.json (HTTP status não-sucesso).".into());
        }
        let latest_text = std::fs::read_to_string(&latest_path)
            .map_err(|e| format!("não foi possível ler latest.json: {e}"))?;
        let _ = std::fs::remove_file(&latest_path);
        let latest: LatestJson = serde_json::from_str(&latest_text)
            .map_err(|e| format!("não foi possível interpretar latest.json: {e}"))?;

        if latest.version == current {
            return Err("Nenhuma atualização disponível.".into());
        }

        log_line(
            &app,
            &format!(
                "atualização disponível no Linux: {} -> {}",
                current, latest.version
            ),
        );

        // Detecta o gerenciador de pacotes e escolhe o asset Linux correspondente.
        let (pkg_key, pkg_name, install_cmd) =
            if std::process::Command::new("dpkg")
                .arg("--version")
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
            {
                ("linux-x86_64-deb", format!("Nexora_{}_amd64.deb", latest.version), "pkexec dpkg -i")
            } else if std::process::Command::new("rpm")
                .arg("--version")
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
            {
                ("linux-x86_64-rpm", format!("Nexora-{}-1.x86_64.rpm", latest.version), "pkexec rpm -i")
            } else if std::process::Command::new("pacman")
                .arg("--version")
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
            {
                ("linux-x86_64-arch", format!("nexora-{}-1-x86_64.pkg.tar.zst", latest.version), "pkexec pacman -U --noconfirm")
            } else {
                return Err(
                    "Nenhum gerenciador de pacotes (dpkg/rpm/pacman) encontrado no sistema."
                        .into(),
                );
            };

        let Some(platform) = latest.platforms.get(pkg_key) else {
            return Err(format!(
                "Nenhum asset Linux para '{}' publicado nesta release. Atualize manualmente na página de releases.",
                pkg_key
            ));
        };

        let url = platform
            .get("url")
            .and_then(|v| v.as_str())
            .ok_or_else(|| format!("Asset '{}' sem URL no latest.json", pkg_key))?;

        let pkg_path = tmp_dir.join(&pkg_name);

        log_line(&app, &format!("baixando atualização Linux: {}", url));

        // Baixa o pacote com curl (presente em praticamente toda distro Linux).
        let status = std::process::Command::new("curl")
            .args(["-L", "--fail", "--silent", "--show-error", "--output"])
            .arg(&pkg_path)
            .arg(url)
            .status()
            .map_err(|e| format!("não foi possível executar curl: {e}"))?;
        if !status.success() {
            return Err("falha ao baixar o pacote (HTTP status não-sucesso).".into());
        }

        let size = std::fs::metadata(&pkg_path)
            .map(|m| m.len())
            .unwrap_or(0);
        log_line(
            &app,
            &format!("pacote baixado: {} ({} bytes)", pkg_name, size),
        );

        // Instala com privilégios elevados via pkexec.
        let parts: Vec<&str> = install_cmd.split_whitespace().collect();
        let status = std::process::Command::new(parts[0])
            .args(&parts[1..])
            .arg(&pkg_path)
            .status()
            .map_err(|e| format!("não foi possível executar {}: {e}", install_cmd))?;
        if !status.success() {
            return Err(format!(
                "falha ao instalar o pacote {} (código de saída não-zero)",
                pkg_name
            ));
        }

        // Remove o pacote baixado e reinicia o app.
        let _ = std::fs::remove_file(&pkg_path);
        log_line(&app, "atualização Linux instalada; reiniciando");
        app.restart();
        Ok(())
    }
    #[cfg(not(target_os = "linux"))]
    {
        let updater = app
            .updater()
            .map_err(|e| format!("atualizador indisponível: {e}"))?;
        let Some(update) = updater.check().await.map_err(|e| e.to_string())? else {
            return Err("Nenhuma atualização disponível.".into());
        };
        log_line(&app, &format!("baixando atualização {}", update.version));

        let downloaded = Arc::new(AtomicU64::new(0));
        let total = Arc::new(AtomicU64::new(0));
        let emit_app = app.clone();
        let dl = downloaded.clone();
        let tot = total.clone();

        update
            .download_and_install(
                move |chunk: usize, content_length: Option<u64>| {
                    let done = dl.fetch_add(chunk as u64, Ordering::Relaxed) + chunk as u64;
                    if let Some(len) = content_length {
                        tot.store(len, Ordering::Relaxed);
                    }
                    let _ = emit_app.emit(
                        "update-progress",
                        serde_json::json!({
                            "downloaded": done,
                            "total": tot.load(Ordering::Relaxed),
                        }),
                    );
                },
                || {},
            )
            .await
            .map_err(|e| e.to_string())?;

        log_line(&app, "atualização instalada; reiniciar");
        app.restart();
    }
}

/// Reinicia o aplicativo (usado após aplicar tema/mods, a pedido do usuário).
#[tauri::command]
#[allow(unreachable_code)]
fn restart_app(app: AppHandle) -> Result<(), String> {
    log_line(
        &app,
        "reiniciando aplicacao por comando do usuario (aplicacao de tema)",
    );
    match app.restart() {
        () => unreachable!("app.restart() never returns"),
    }
}

/// Verifica uma vez por inicialização, sem travar o startup. O frontend recebe
/// `update-available` e mostra o aviso na aba **Versão** e no ícone de ajustes.
fn schedule_update_check(app: &AppHandle) {
    if std::env::var("NEXORA_NO_UPDATE_CHECK").ok().as_deref() == Some("1") {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(12));
        match tauri::async_runtime::block_on(query_update(&app)) {
            Ok(info) => {
                log_line(
                    &app,
                    &format!(
                        "update check auto: current={} available={} version={}",
                        info.current, info.available, info.version
                    ),
                );
                if info.available {
                    let _ = app.emit("update-available", info);
                }
            }
            Err(e) => log_line(&app, &format!("update check auto falhou: {e}")),
        }
    });
}

#[tauri::command]
fn list_accounts(state: State<'_, AppState>) -> Vec<Account> {
    state.accounts.lock().unwrap().clone()
}

#[tauri::command]
fn add_account(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
    color: Option<String>,
    service: Option<String>,
) -> Result<Account, String> {
    let mut accounts = state.accounts.lock().unwrap();
    if accounts.len() >= MAX_ACCOUNTS {
        return Err(format!("Limite de {MAX_ACCOUNTS} contas atingido."));
    }
    let service = service
        .as_deref()
        .and_then(Service::from_id)
        .unwrap_or_default();
    let used: Vec<String> = accounts.iter().map(|a| a.color.clone()).collect();
    let chosen = color.unwrap_or_else(|| {
        ACCOUNT_COLORS
            .iter()
            .find(|c| !used.iter().any(|u| u == *c))
            .unwrap_or(&ACCOUNT_COLORS[0])
            .to_string()
    });
    let account = Account {
        id: uuid::Uuid::new_v4().simple().to_string()[..8].to_string(),
        name: if name.trim().is_empty() {
            format!("{} {}", service.display_name(), accounts.len() + 1)
        } else {
            name.trim().to_string()
        },
        color: chosen,
        service,
        enabled: true,
        notifications: true,
        unread: 0,
        zoom: 1.0,
        custom_css: String::new(),
        custom_js: String::new(),
        avatar: String::new(),
    };
    accounts.push(account.clone());
    save_accounts(&app, &accounts);
    drop(accounts);
    let _ = app.emit("accounts-changed", ());
    Ok(account)
}

#[tauri::command]
fn remove_account(app: AppHandle, state: State<'_, AppState>, id: String) -> Result<(), String> {
    // fecha a janela WebView da conta
    let label = window_label_for_id(&app, &id);
    if let Some(win) = app.get_webview(&label) {
        let _ = win.close();
    }
    let mut accounts = state.accounts.lock().unwrap();
    let svc = accounts
        .iter()
        .find(|a| a.id == id)
        .map(|a| a.service)
        .unwrap_or_default();
    accounts.retain(|a| a.id != id);
    save_accounts(&app, &accounts);
    // remove perfil isolado: pasta de dados E o perfil nomeado do WebView2 (hex do id)
    let profile = account_profile_dir(&app, svc, &id);
    let _ = fs::remove_dir_all(&profile);
    let hex: String = account_profile_ident(svc, &id)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    for base in profile_lookup_roots(&app) {
        let _ = fs::remove_dir_all(base.join("EBWebView").join(format!("WV2Profile_{hex}")));
    }
    drop(accounts);
    let _ = app.emit("accounts-changed", ());
    Ok(())
}

/// Exclui apenas o perfil de dados da conta (cookies, IndexedDB, storage), mantendo
/// a conta cadastrada. Útil quando a sessão está corrompida ou o usuário quer fazer
/// login novamente do zero. A conta continua listada, mas precisa ser reautenticada.
#[tauri::command]
fn delete_account_profile(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<(), String> {
    // fecha a janela WebView da conta se estiver aberta (libera locks de arquivo)
    let label = window_label_for_id(&app, &id);
    if let Some(win) = app.get_webview(&label) {
        let _ = win.close();
    }
    // d? tempo do webview soltar os arquivos
    std::thread::sleep(std::time::Duration::from_millis(500));

    let svc = state
        .accounts
        .lock()
        .unwrap()
        .iter()
        .find(|a| a.id == id)
        .map(|a| a.service)
        .unwrap_or_default();

    // remove pasta de dados isolada da conta
    let profile = account_profile_dir(&app, svc, &id);
    let r1 = remove_dir_all_retry(&profile, 6);
    if let Err(e) = &r1 {
        log_line(
            &app,
            &format!("aviso: não foi possível remover perfil da conta={id}: {e}"),
        );
    }

    // remove perfil nomeado do WebView2 (Windows)
    let hex: String = account_profile_ident(svc, &id)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    for base in profile_lookup_roots(&app) {
        let p = base.join("EBWebView").join(format!("WV2Profile_{hex}"));
        let r2 = remove_dir_all_retry(&p, 6);
        if let Err(e) = &r2 {
            log_line(
                &app,
                &format!("aviso: não foi possível remover WV2Profile {hex}: {e}"),
            );
        }
    }

    // no Linux, o WebKitGTK/WPE tamb?m grava cache/cookies em caminhos globais
    #[cfg(target_os = "linux")]
    {
        if let Some(home) = std::env::home_dir() {
            let extra = [
                home.join(".cache").join("WebKitGTK").join(id.as_str()),
                home.join(".cache").join("webkitgtk").join(id.as_str()),
                home.join(".config").join("webkitgtk").join(id.as_str()),
                home.join(".local")
                    .join("share")
                    .join("webkitgtk")
                    .join(id.as_str()),
                home.join(".local")
                    .join("share")
                    .join("WebKit2GTK")
                    .join(id.as_str()),
                home.join(".local")
                    .join("share")
                    .join("Nexora")
                    .join("profiles")
                    .join(id.as_str()),
            ];
            for p in extra {
                let r3 = remove_dir_all_retry(&p, 4);
                if let Err(e) = &r3 {
                    log_line(&app, &format!("aviso: não foi possível remover {p:?}: {e}"));
                }
            }
        }
    }

    // se o diret?rio principal ainda existe, reporta erro (para a UI mostrar)
    if profile.exists() {
        return Err(format!(
            "Não foi possível remover completamente o perfil em {}. Feche o app e tente novamente.",
            profile.display()
        ));
    }

    log_line(&app, &format!("perfil excluído conta={id}"));
    let _ = app.emit("accounts-changed", ());
    Ok(())
}

/// Remove um diretório tentando várias vezes (arquivos podem ficar travados pelo
/// webview mesmo após fechar).
fn remove_dir_all_retry(path: &Path, attempts: u32) -> std::io::Result<()> {
    let mut last_err = None;
    for i in 0..attempts {
        match fs::remove_dir_all(path) {
            Ok(()) => return Ok(()),
            Err(e) => {
                last_err = Some(e);
                if i + 1 < attempts {
                    std::thread::sleep(std::time::Duration::from_millis(300 * (i + 1) as u64));
                }
            }
        }
    }
    Err(last_err
        .unwrap_or_else(|| std::io::Error::new(std::io::ErrorKind::Other, "falha desconhecida")))
}

#[tauri::command]
fn rename_account(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    name: String,
) -> Result<(), String> {
    let mut accounts = state.accounts.lock().unwrap();
    if let Some(acc) = accounts.iter_mut().find(|a| a.id == id) {
        acc.name = name;
        save_accounts(&app, &accounts);
    }
    let _ = app.emit("accounts-changed", ());
    Ok(())
}

#[tauri::command]
fn set_account_color(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    color: String,
) -> Result<(), String> {
    let mut accounts = state.accounts.lock().unwrap();
    if let Some(acc) = accounts.iter_mut().find(|a| a.id == id) {
        acc.color = color;
        save_accounts(&app, &accounts);
    }
    drop(accounts);
    apply_profile_tint(&app, &id);
    let _ = app.emit("accounts-changed", ());
    Ok(())
}

/// Reordena os perfis na ordem informada pelo frontend. A ordem é a mesma usada
/// pela sidebar, por `Ctrl+1..9` e por `Ctrl+PgUp/PgDn` (todos leem `AppState.accounts`).
#[tauri::command]
fn reorder_accounts(
    app: AppHandle,
    state: State<'_, AppState>,
    ids: Vec<String>,
) -> Result<Vec<Account>, String> {
    let mut accounts = state.accounts.lock().unwrap();
    let mut by_id = std::collections::HashMap::new();
    for acc in accounts.drain(..) {
        by_id.insert(acc.id.clone(), acc);
    }
    let mut ordered = Vec::with_capacity(by_id.len());
    for id in &ids {
        if let Some(acc) = by_id.remove(id) {
            ordered.push(acc);
        }
    }
    // contas não listadas (ex.: criadas entre a leitura e o drop) ficam no fim
    let mut rest: Vec<_> = by_id.into_values().collect();
    rest.sort_by(|a, b| a.name.cmp(&b.name));
    ordered.extend(rest);
    save_accounts(&app, &ordered);
    let snapshot = ordered.clone();
    drop(ordered);
    let _ = app.emit("accounts-changed", ());
    Ok(snapshot)
}

/// Registra diagnóstico do fallback de colagem do clipboard no Linux em
/// `%APPDATA%/com.nexora.app/logs/nexora.log` (no Linux, `~/.config/com.nexora.app/logs`).
#[tauri::command]
fn nexora_paste_log(app: AppHandle, message: String) -> Result<(), String> {
    let clean: String = message.chars().take(400).collect();
    log_line(&app, &format!("linux_paste: {clean}"));
    Ok(())
}

/// Lê uma imagem do clipboard do sistema (Linux/GTK) como data URL PNG.
///
/// Necessário porque o WebKitGTK < 2.54.1 omite imagens do `clipboardData` no
/// evento `paste` (WebKit 303434 / 325114): screenshots chegam com `types: []`
/// e "Copiar imagem" de navegador chega só com `text/html`. Nos demais sistemas
/// o próprio motor entrega o arquivo no paste, então retornamos `None`.
#[tauri::command]
async fn read_clipboard_image(app: AppHandle) -> Result<Option<String>, String> {
    #[cfg(target_os = "linux")]
    {
        use base64::{engine::general_purpose::STANDARD, Engine as _};
        use gtk::gdk::Atom;
        use gtk::gdk_pixbuf::Pixbuf;
        use std::time::Duration;
        use url::Url;

        fn png_data_url(p: &Pixbuf) -> Option<(usize, String)> {
            let bytes = p.save_to_bufferv("png", &[]).ok()?;
            let len = bytes.len();
            Some((
                len,
                format!("data:image/png;base64,{}", STANDARD.encode(bytes)),
            ))
        }

        let (tx, rx) = std::sync::mpsc::channel();
        // GtkClipboard exige a main thread do GTK; as requisições respondem de
        // forma assíncrona, sem bloquear o loop de eventos nem o clipboard owner.
        // Ordem de tentativas: imagem binária (screenshots, GIMP, navegadores),
        // arquivo de imagem copiado no gerenciador (`text/uri-list`) e, por fim,
        // `<img src="data:image/...">` em HTML (alguns navegadores só expõem HTML).
        gtk::glib::idle_add_once(move || {
            let clipboard = gtk::Clipboard::get(&Atom::intern("CLIPBOARD"));
            let cb_image = clipboard.clone();
            cb_image.request_image(move |_, pixbuf| {
                if let Some(data) = pixbuf.and_then(png_data_url) {
                    let _ = tx.send(Some(data));
                    return;
                }
                let tx_uri = tx.clone();
                let cb_uri = clipboard.clone();
                let cb_uri_inner = clipboard.clone();
                cb_uri.request_contents(&Atom::intern("text/uri-list"), move |_, sel| {
                    let uri = String::from_utf8_lossy(&sel.data()).into_owned();
                    // `text/uri-list` pode vir com várias linhas e comentários `#`.
                    let first = uri
                        .lines()
                        .map(str::trim)
                        .find(|l| !l.is_empty() && !l.starts_with('#'))
                        .unwrap_or("");
                    if let Ok(url) = Url::parse(first) {
                        if url.scheme() == "file" {
                            if let Ok(path) = url.to_file_path() {
                                if let Ok(p) = Pixbuf::from_file(&path) {
                                    if let Some(data) = png_data_url(&p) {
                                        let _ = tx_uri.send(Some(data));
                                        return;
                                    }
                                }
                            }
                        }
                    }
                    let tx_html = tx_uri.clone();
                    let cb_html = cb_uri_inner.clone();
                    cb_html.request_contents(&Atom::intern("text/html"), move |_, sel| {
                        let html_data = sel.data();
                        let html = String::from_utf8_lossy(&html_data);
                        // Aceita apenas data URL de imagem embutida no HTML;
                        // texto/HTML comum não é convertido em imagem.
                        let out = html.split("data:image/").nth(1).and_then(|rest| {
                            let comma = rest.find(',')?;
                            let mime = rest[..comma]
                                .chars()
                                .take_while(|c| {
                                    c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '+' | '-')
                                })
                                .collect::<String>();
                            let end = rest[comma + 1..]
                                .find(|c: char| {
                                    !(c.is_ascii_alphanumeric() || c == '+' || c == '/' || c == '=')
                                })
                                .map(|i| comma + 1 + i)
                                .unwrap_or(rest.len());
                            if !mime.starts_with("image/") || end <= comma + 1 {
                                return None;
                            }
                            Some((
                                end - comma - 1,
                                format!("data:image/{mime},{}", &rest[comma + 1..end]),
                            ))
                        });
                        let _ = tx_html.send(out);
                    });
                });
            });
        });
        match rx.recv_timeout(Duration::from_secs(3)) {
            Ok(Some((len, data))) => {
                log_line(&app, &format!("clipboard_image: PNG {len} bytes"));
                Ok(Some(data))
            }
            Ok(None) => {
                log_line(&app, "clipboard_image: nenhuma imagem no clipboard GTK");
                Ok(None)
            }
            Err(_) => {
                log_line(&app, "clipboard_image: timeout consultando clipboard GTK");
                Ok(None)
            }
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = app;
        Ok(None)
    }
}

#[tauri::command]
fn set_account_avatar(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    avatar: Option<String>,
) -> Result<(), String> {
    let data = avatar.unwrap_or_default();
    if !data.is_empty() {
        if !data.starts_with("data:image/") {
            return Err("Formato de imagem inválido.".into());
        }
        if data.len() > 4_000_000 {
            return Err("Imagem muito grande (máx. ~3 MB).".into());
        }
        if !valid_image_data_url(&data) {
            return Err("A imagem enviada está corrompida ou incompleta.".into());
        }
    }
    {
        let mut accounts = state.accounts.lock().unwrap();
        match accounts.iter_mut().find(|a| a.id == id) {
            Some(acc) => {
                acc.avatar = data;
                save_accounts(&app, &accounts);
            }
            None => return Err("Conta não encontrada.".into()),
        }
    }
    let _ = app.emit("accounts-changed", ());
    Ok(())
}

/// Lê a foto do próprio perfil na página do serviço da conta. O resultado chega de forma
/// assíncrona pelo título da página (shim JS `WA_AVATAR_CAPTURE_JS`, `TG_AVATAR_CAPTURE_JS`,
/// `DISCORD_AVATAR_CAPTURE_JS` ou `INSTAGRAM_AVATAR_CAPTURE_JS`) e é persistido em
/// `Account.avatar`; a UI é avisada por `accounts-changed`/`avatar-updated`.
#[tauri::command]
fn capture_account_avatar(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<(), String> {
    let account = state
        .accounts
        .lock()
        .unwrap()
        .iter()
        .find(|a| a.id == id)
        .cloned()
        .ok_or_else(|| "Conta não encontrada.".to_string())?;
    let service = account.service;
    if !account.enabled {
        return Err(
            "Esta conta está hibernada. Clique em Habilitar antes de capturar a foto.".into(),
        );
    }
    if !service.supports_avatar_capture() {
        return Err(format!(
            "A captura automática não está disponível para {}. Envie uma imagem do computador para esta conta.",
            service.display_name()
        ));
    }
    let win = app
        .get_webview(&window_label_for_id(&app, &id))
        .ok_or_else(|| {
            format!(
                "A conta ainda não está aberta. Abra o {} dela e tente de novo.",
                service.display_name()
            )
        })?;
    if service == Service::Instagram {
        // Nenhum script na página de login/2FA/onetap/challenge/checkpoint:
        // a captura do Instagram só roda sob demanda em página autenticada.
        let current = win
            .url()
            .map(|u| u.to_string())
            .unwrap_or_default()
            .to_ascii_lowercase();
        if !current.starts_with("https://www.instagram.com/")
            && !current.starts_with("https://instagram.com/")
        {
            return Err("Abra o Instagram e entre na sua conta antes de puxar a foto.".into());
        }
        if current.contains("/accounts/login")
            || current.contains("/accounts/onetap")
            || current.contains("/challenge")
            || current.contains("/checkpoint")
        {
            return Err("Conclua o login/verificação do Instagram antes de puxar a foto.".into());
        }
        // No Direct do Instagram a foto do próprio perfil não está visível (são mostradas
        // apenas as fotos dos contatos da conversa). Navega para a página de edição de
        // perfil, onde a foto do usuário logado está claramente identificada, e só então
        // injeta o script de captura.
        if current.contains("/direct/") {
            let edit_url = "https://www.instagram.com/accounts/edit/";
            let _ = win.eval(format!("window.location.href = {edit_url:?};"));
            // Aguarda a navegação carregar (máximo ~5 s) antes de injetar o JS.
            let mut waited = 0u32;
            loop {
                std::thread::sleep(std::time::Duration::from_millis(200));
                waited += 200;
                let u = win.url().map(|u| u.to_string()).unwrap_or_default();
                if u.contains("/accounts/edit/") {
                    break;
                }
                if waited >= 5000 {
                    return Err("O Instagram não carregou a página de edição de perfil a tempo. Tente novamente.".into());
                }
            }
        }
    }
    let js = match service {
        Service::Telegram => TG_AVATAR_CAPTURE_JS,
        Service::Whatsapp => WA_AVATAR_CAPTURE_JS,
        Service::Discord => DISCORD_AVATAR_CAPTURE_JS,
        Service::Instagram => INSTAGRAM_AVATAR_CAPTURE_JS,
    };
    win.eval(js)
        .map_err(|e| format!("Não foi possível ler a página: {e}"))?;
    log_line(
        &app,
        &format!(
            "captura de avatar solicitada conta={id} service={:?}",
            service
        ),
    );
    Ok(())
}

#[tauri::command]
fn set_account_notifications(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    enabled: bool,
) -> Result<(), String> {
    let mut accounts = state.accounts.lock().unwrap();
    if let Some(acc) = accounts.iter_mut().find(|a| a.id == id) {
        acc.notifications = enabled;
        save_accounts(&app, &accounts);
    }
    Ok(())
}

/// Fecha o webview filho de uma conta **sem tocar** no perfil WebView2 em disco.
/// Usado pela hibernação: libera os processos/RAM do serviço mantendo cookies/sessão.
fn close_account_webview(app: &AppHandle, id: &str) {
    let label = window_label_for_id(app, id);
    if let Some(view) = app.get_webview(&label) {
        if let Err(e) = view.close() {
            log_line(
                app,
                &format!("aviso: não foi possível fechar webview {label}: {e}"),
            );
        }
    }
}

/// Hiberna (`enabled = false`) ou reativa (`enabled = true`) um perfil.
///
/// Desabilitar **fecha o webview** da conta (libera RAM/CPU do serviço) e zera o
/// contador de não lidas, mas **não apaga** `data_directory` nem o
/// `profile_identifier` do WebView2: cookies, localStorage e sessão ficam intactos.
/// Reabilitar recria o webview com o mesmo perfil, retomando a sessão sem novo login.
#[tauri::command]
fn set_account_enabled(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    enabled: bool,
) -> Result<(), String> {
    // mesma ordem de locks de `activate_account` (active_account → accounts)
    let active_before = state.active_account.lock().unwrap().clone();
    let (next_active, total_unread) = {
        let mut accounts = state.accounts.lock().unwrap();
        if !accounts.iter().any(|a| a.id == id) {
            return Err("Conta não encontrada.".into());
        }
        {
            let acc = accounts.iter_mut().find(|a| a.id == id).unwrap();
            if acc.enabled == enabled {
                return Ok(());
            }
            acc.enabled = enabled;
            if !enabled {
                acc.unread = 0;
            }
        }
        let next_active = if !enabled && active_before == id {
            accounts.iter().find(|a| a.enabled).map(|a| a.id.clone())
        } else {
            None
        };
        let total_unread = accounts.iter().map(|a| a.unread).sum::<u32>();
        save_accounts(&app, &accounts);
        (next_active, total_unread)
    };

    if !enabled {
        close_account_webview(&app, &id);
        log_line(
            &app,
            &format!("hibernar perfil conta={id} (sessão preservada)"),
        );
        update_tray_badge(&app, total_unread);
        let _ = app.emit("unread-changed", total_unread);
        let _ = app.emit("accounts-changed", ());
        if let Some(next_id) = next_active {
            activate_account(&app, &next_id);
        } else {
            *state.active_account.lock().unwrap() = String::new();
            let _ = app.emit("active-account", "");
            schedule_layout(&app);
        }
    } else {
        log_line(&app, &format!("reabilitar perfil conta={id}"));
        let _ = app.emit("accounts-changed", ());
        activate_account(&app, &id);
    }
    Ok(())
}

#[tauri::command]
fn set_account_custom(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    css: Option<String>,
    js: Option<String>,
) -> Result<(), String> {
    let mut accounts = state.accounts.lock().unwrap();
    if let Some(acc) = accounts.iter_mut().find(|a| a.id == id) {
        if let Some(c) = css {
            acc.custom_css = c;
        }
        if let Some(j) = js {
            acc.custom_js = j;
        }
        save_accounts(&app, &accounts);
    }
    drop(accounts);
    let _ = app.emit("accounts-changed", ());
    Ok(())
}

#[tauri::command]
fn set_account_zoom(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    zoom: f64,
) -> Result<(), String> {
    let zoom = zoom.clamp(0.6, 1.8);
    {
        let mut accounts = state.accounts.lock().unwrap();
        if let Some(acc) = accounts.iter_mut().find(|a| a.id == id) {
            acc.zoom = zoom;
            save_accounts(&app, &accounts);
        }
    }
    if let Some(win) = app.get_webview(&window_label_for_id(&app, &id)) {
        let _ = win.eval(format!("document.body.style.zoom = '{}';", zoom));
    }
    Ok(())
}

#[tauri::command]
fn switch_account(app: AppHandle, id: String) -> Result<(), String> {
    activate_account(&app, &id);
    Ok(())
}

#[tauri::command]
fn reload_account(app: AppHandle, id: String) -> Result<(), String> {
    if let Some(win) = app.get_webview(&window_label_for_id(&app, &id)) {
        let _ = win.eval("location.reload();");
    }
    Ok(())
}

/// Abre/fecha o inspetor (DevTools) da conta ativa. A preferência "Habilitar DevTools"
/// controla o atalho `Ctrl+Shift+I`; o recurso `devtools` do Tauri precisa estar compilado
/// no release para o inspetor existir fora de builds de desenvolvimento.
#[tauri::command]
fn open_devtools(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    if !state.settings.lock().unwrap().devtools {
        return Err("Habilite DevTools em Configurações → Avançado.".into());
    }
    let active = state.active_account.lock().unwrap().clone();
    let label = if active.is_empty() {
        "main".to_string()
    } else {
        window_label_for_id(&app, &active)
    };
    let webview = app
        .get_webview(&label)
        .or_else(|| app.get_webview("main"))
        .ok_or_else(|| "WebView não encontrado.".to_string())?;
    if webview.is_devtools_open() {
        webview.close_devtools();
    } else {
        webview.open_devtools();
    }
    Ok(())
}

#[tauri::command]
fn set_mute(app: AppHandle, state: State<'_, AppState>, muted: bool) -> Result<(), String> {
    {
        let mut s = state.settings.lock().unwrap();
        s.mute_all = muted;
        save_settings(&app, &s);
    }
    // aplica imediatamente a TODAS as contas (webviews `wa-*` / `tg-*`)
    let js = format!(
        "document.querySelectorAll('audio,video').forEach(function(m){{m.muted={muted};}});"
    );
    for (label, webview) in app.webviews() {
        if is_account_window_label(&label) {
            let _ = webview.eval(js.clone());
        }
    }
    let _ = app.emit("mute-changed", muted);
    Ok(())
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> Settings {
    state.settings.lock().unwrap().clone()
}

/// Retorna o HTML personalizado do app (para injeção no frontend).
#[tauri::command]
fn get_custom_html(app: AppHandle) -> Result<String, String> {
    let s = load_settings(&app);
    Ok(s.custom_html_app)
}

/// Salva HTML personalizado do app.
#[tauri::command]
fn set_custom_html(app: AppHandle, html: String) -> Result<(), String> {
    let mut s = load_settings(&app);
    s.custom_html_app = html;
    save_settings(&app, &s);
    Ok(())
}

#[tauri::command]
fn set_setting(
    app: AppHandle,
    state: State<'_, AppState>,
    key: String,
    value: serde_json::Value,
) -> Result<Settings, String> {
    {
        let mut s = state.settings.lock().unwrap();
        apply_setting(&mut s, &key, &value);
        save_settings(&app, &s);
    }
    let snapshot = state.settings.lock().unwrap().clone();

    // efeitos imediatos
    match key.as_str() {
        "autostart" => apply_autostart(&app, snapshot.autostart),
        "tray_enabled" => apply_tray_visibility(&app, snapshot.tray_enabled),
        "sidebar_collapsed" => {
            *state.sidebar_px.lock().unwrap() = if snapshot.sidebar_collapsed {
                SIDEBAR_COLLAPSED
            } else {
                SIDEBAR_EXPANDED
            };
            schedule_layout(&app);
        }
        "deleted_recovery_enabled" | "deleted_recovery_show_inline" => {
            set_recovery_enabled_in_webviews(
                &app,
                snapshot.deleted_recovery_enabled,
                snapshot.deleted_recovery_show_inline,
            );
        }
        "per_profile_tint" | "global_css" | "force_wa_dark" | "theme_preset" => {
            let _ = refresh_account_styles(app.clone());
        }
        _ => {}
    }
    let _ = app.emit("settings-changed", &snapshot);
    Ok(snapshot)
}

/// Aplica várias configurações de uma vez, evitando corridas de `set_setting` em
/// paralelo (o frontend usava Promise.all e podia sobrescrever snapshots).
#[tauri::command]
fn set_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    values: serde_json::Value,
) -> Result<Settings, String> {
    let mut s = state.settings.lock().unwrap().clone();
    if let Some(map) = values.as_object() {
        for (key, value) in map {
            apply_setting(&mut s, key, value);
        }
    }
    save_settings(&app, &s);
    {
        let mut current = state.settings.lock().unwrap();
        *current = s.clone();
    }
    *state.sidebar_px.lock().unwrap() = if s.sidebar_collapsed {
        SIDEBAR_COLLAPSED
    } else {
        SIDEBAR_EXPANDED
    };
    schedule_layout(&app);
    set_recovery_enabled_in_webviews(
        &app,
        s.deleted_recovery_enabled,
        s.deleted_recovery_show_inline,
    );
    apply_tray_visibility(&app, s.tray_enabled);
    let _ = refresh_account_styles(app.clone());
    let _ = app.emit("settings-changed", &s);
    Ok(s)
}

/// Liga/desliga o observador e a setinha de recuperação nos webviews já abertos,
/// sem exigir recarregamento.
fn set_recovery_enabled_in_webviews(app: &AppHandle, enabled: bool, show_inline: bool) {
    let js = format!(
        "if (window.__nexoraRecoverySetOptions) {{ window.__nexoraRecoverySetOptions({}, {}); }}",
        enabled, show_inline
    );
    for (label, view) in app.webviews() {
        // Só WhatsApp usa o shim de recuperação; não injeta nada em Instagram.
        if !is_account_window_label(&label) || !label.starts_with("wa-") {
            continue;
        }
        let _ = view.eval(js.clone());
    }
}

fn apply_setting(s: &mut Settings, key: &str, value: &serde_json::Value) {
    match key {
        "autostart" => s.autostart = value.as_bool().unwrap_or(s.autostart),
        "start_minimized" => s.start_minimized = value.as_bool().unwrap_or(s.start_minimized),
        "close_to_tray" => s.close_to_tray = value.as_bool().unwrap_or(s.close_to_tray),
        "tray_enabled" => s.tray_enabled = value.as_bool().unwrap_or(s.tray_enabled),
        "mute_all" => s.mute_all = value.as_bool().unwrap_or(s.mute_all),
        "theme" => s.theme = value.as_str().unwrap_or(&s.theme).to_string(),
        "accent_color" => s.accent_color = value.as_str().unwrap_or(&s.accent_color).to_string(),
        "compact" => s.compact = value.as_bool().unwrap_or(s.compact),
        "font_size" => s.font_size = value.as_u64().unwrap_or(s.font_size as u64) as u32,
        "font_family" => s.font_family = value.as_str().unwrap_or(&s.font_family).to_string(),
        "custom_css_app" => {
            s.custom_css_app = value.as_str().unwrap_or(&s.custom_css_app).to_string()
        }
        "custom_html_app" => {
            s.custom_html_app = value.as_str().unwrap_or(&s.custom_html_app).to_string()
        }
        "force_wa_dark" => s.force_wa_dark = value.as_bool().unwrap_or(s.force_wa_dark),
        "global_css" => s.global_css = value.as_str().unwrap_or(&s.global_css).to_string(),
        "global_js" => s.global_js = value.as_str().unwrap_or(&s.global_js).to_string(),
        "notifications_enabled" => {
            s.notifications_enabled = value.as_bool().unwrap_or(s.notifications_enabled)
        }
        "notifications_show_title" => {
            s.notifications_show_title = value.as_bool().unwrap_or(s.notifications_show_title)
        }
        "notifications_show_message" => {
            s.notifications_show_message = value.as_bool().unwrap_or(s.notifications_show_message)
        }
        "downloads_path" => {
            s.downloads_path = value.as_str().unwrap_or(&s.downloads_path).to_string()
        }
        "downloads_ask" => s.downloads_ask = value.as_bool().unwrap_or(s.downloads_ask),
        "downloads_open_folder" => {
            s.downloads_open_folder = value.as_bool().unwrap_or(s.downloads_open_folder)
        }
        "devtools" => s.devtools = value.as_bool().unwrap_or(s.devtools),
        "links_whatsapp" => s.links_whatsapp = value.as_bool().unwrap_or(s.links_whatsapp),
        "links_telegram" => s.links_telegram = value.as_bool().unwrap_or(s.links_telegram),
        "links_discord" => s.links_discord = value.as_bool().unwrap_or(s.links_discord),
        "sidebar_collapsed" => s.sidebar_collapsed = value.as_bool().unwrap_or(s.sidebar_collapsed),
        "active_mods" => s.active_mods = value.as_str().unwrap_or(&s.active_mods).to_string(),
        "theme_preset" => s.theme_preset = value.as_str().unwrap_or(&s.theme_preset).to_string(),
        "ui_radius" => {
            s.ui_radius = value.as_i64().unwrap_or(s.ui_radius as i64).clamp(0, 24) as i32
        }
        "ui_density" => {
            s.ui_density = value.as_i64().unwrap_or(s.ui_density as i64).clamp(3, 14) as i32
        }
        "ui_glow" => s.ui_glow = value.as_i64().unwrap_or(s.ui_glow as i64).clamp(0, 100) as i32,
        "ui_font_preset" => {
            s.ui_font_preset = value.as_str().unwrap_or(&s.ui_font_preset).to_string()
        }
        "per_profile_tint" => s.per_profile_tint = value.as_bool().unwrap_or(s.per_profile_tint),
        "deleted_recovery_enabled" => {
            s.deleted_recovery_enabled = value.as_bool().unwrap_or(s.deleted_recovery_enabled)
        }
        "deleted_recovery_capture_text" => {
            s.deleted_recovery_capture_text =
                value.as_bool().unwrap_or(s.deleted_recovery_capture_text)
        }
        "deleted_recovery_show_inline" => {
            s.deleted_recovery_show_inline =
                value.as_bool().unwrap_or(s.deleted_recovery_show_inline)
        }
        "deleted_recovery_retention_days" => {
            s.deleted_recovery_retention_days = value
                .as_u64()
                .unwrap_or(s.deleted_recovery_retention_days as u64)
                .clamp(1, 365) as u32
        }
        "deleted_recovery_max_mb" => {
            s.deleted_recovery_max_mb = value
                .as_u64()
                .unwrap_or(s.deleted_recovery_max_mb as u64)
                .clamp(1, 1024) as u32
        }
        // ---------- v7.0.0: Modo Foco ----------
        "focus_mode" => s.focus_mode = value.as_bool().unwrap_or(s.focus_mode),
        "focus_start" => s.focus_start = value.as_str().unwrap_or(&s.focus_start).to_string(),
        "focus_end" => s.focus_end = value.as_str().unwrap_or(&s.focus_end).to_string(),
        "focus_exceptions" => {
            s.focus_exceptions = value.as_str().unwrap_or(&s.focus_exceptions).to_string()
        }
        // ---------- v7.0.0: Respostas rápidas ----------
        "quick_replies" => s.quick_replies = value.as_str().unwrap_or(&s.quick_replies).to_string(),
        // ---------- v7.0.0: Sons por serviço ----------
        "sound_whatsapp" => s.sound_whatsapp = value.as_bool().unwrap_or(s.sound_whatsapp),
        "sound_telegram" => s.sound_telegram = value.as_bool().unwrap_or(s.sound_telegram),
        "sound_discord" => s.sound_discord = value.as_bool().unwrap_or(s.sound_discord),
        "sound_instagram" => s.sound_instagram = value.as_bool().unwrap_or(s.sound_instagram),
        // ---------- v7.0.0: Backup agendado ----------
        "scheduled_backup" => s.scheduled_backup = value.as_bool().unwrap_or(s.scheduled_backup),
        "scheduled_backup_interval" => {
            s.scheduled_backup_interval = value
                .as_u64()
                .unwrap_or(s.scheduled_backup_interval as u64)
                .clamp(1, 8760) as u32
        }
        _ => {}
    }
}

fn apply_autostart(app: &AppHandle, enable: bool) {
    use tauri_plugin_autostart::ManagerExt;
    let mgr = app.autolaunch();
    let _ = if enable { mgr.enable() } else { mgr.disable() };
}

#[tauri::command]
fn set_autostart(app: AppHandle, enable: bool) -> Result<bool, String> {
    apply_autostart(&app, enable);
    let st = app.state::<AppState>();
    st.settings.lock().unwrap().autostart = enable;
    save_settings(&app, &st.settings.lock().unwrap());
    Ok(enable)
}

#[tauri::command]
fn is_autostart(app: AppHandle) -> bool {
    use tauri_plugin_autostart::ManagerExt;
    app.autolaunch().is_enabled().unwrap_or(false)
}

// ---------- v7.0.0: Respostas rápidas ----------
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickReply {
    pub id: String,
    pub nome: String,
    pub texto: String,
}

#[tauri::command]
fn list_quick_replies(state: State<'_, AppState>) -> Vec<QuickReply> {
    let s = state.settings.lock().unwrap();
    serde_json::from_str::<Vec<QuickReply>>(&s.quick_replies).unwrap_or_default()
}

#[tauri::command]
fn add_quick_reply(
    app: AppHandle,
    state: State<'_, AppState>,
    reply: QuickReply,
) -> Result<Vec<QuickReply>, String> {
    let mut s = state.settings.lock().unwrap();
    let mut replies: Vec<QuickReply> = serde_json::from_str(&s.quick_replies).unwrap_or_default();
    let id = if reply.id.is_empty() {
        uuid::Uuid::new_v4().simple().to_string()[..8].to_string()
    } else {
        reply.id
    };
    replies.retain(|r| r.id != id);
    replies.push(QuickReply { id, ..reply });
    s.quick_replies = serde_json::to_string(&replies).map_err(|e| e.to_string())?;
    save_settings(&app, &s);
    Ok(replies)
}

#[tauri::command]
fn remove_quick_reply(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<Vec<QuickReply>, String> {
    let mut s = state.settings.lock().unwrap();
    let mut replies: Vec<QuickReply> = serde_json::from_str(&s.quick_replies).unwrap_or_default();
    replies.retain(|r| r.id != id);
    s.quick_replies = serde_json::to_string(&replies).map_err(|e| e.to_string())?;
    save_settings(&app, &s);
    Ok(replies)
}

#[tauri::command]
fn open_data_folder(app: AppHandle, which: String) -> Result<(), String> {
    let path = match which.as_str() {
        "profiles" => profiles_dir(&app),
        "local" => local_data_dir(&app),
        _ => app_data_dir(&app),
    };
    let _ = fs::create_dir_all(&path);
    // abre no gerenciador de arquivos do sistema
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("explorer").arg(path).spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = path;
    }
    Ok(())
}

// ------------------------------------------------------------------- gerenciador de temas (ZIP)
// Temas instalados pelo usuário ficam em: local_data_dir()/themes/<nome>/
// Cada tema pode conter: app.css (UI do Nexora), services.css (WhatsApp/Telegram),
// services.js (injeção JS nos serviços).
fn themes_dir(app: &AppHandle) -> PathBuf {
    local_data_dir(app).join("themes")
}
fn theme_dir(app: &AppHandle, name: &str) -> PathBuf {
    themes_dir(app).join(name)
}

/// Lista os temas instalados (nome dos subdiretórios de themes/).
#[tauri::command]
fn list_themes(app: AppHandle) -> Result<Vec<String>, String> {
    let dir = themes_dir(&app);
    let _ = fs::create_dir_all(&dir);
    let mut names = Vec::new();
    for entry in fs::read_dir(&dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        if entry.file_type().map_err(|e| e.to_string())?.is_dir() {
            if let Some(n) = entry.file_name().to_str() {
                names.push(n.to_string());
            }
        }
    }
    names.sort();
    Ok(names)
}

/// Instala um tema a partir de um ZIP enviado como base64.
#[tauri::command]
fn install_theme(app: AppHandle, name: String, zip_base64: String) -> Result<(), String> {
    if name.is_empty() || name.contains(|c| matches!(c, '/' | '\\' | '\0')) {
        return Err("Nome de tema inválido.".into());
    }
    let dir = theme_dir(&app, &name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    use base64::{engine::general_purpose::STANDARD, Engine as _};
    // o frontend pode enviar com ou without o prefixo "data:application/zip;base64,"
    let b64 = if let Some(idx) = zip_base64.find(',') {
        &zip_base64[idx + 1..]
    } else {
        zip_base64.as_str()
    };
    let data = STANDARD.decode(b64).map_err(|e| e.to_string())?;
    let cursor = std::io::Cursor::new(data);
    let mut archive = zip::ZipArchive::new(cursor).map_err(|e| e.to_string())?;
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).map_err(|e| e.to_string())?;
        let outpath = match file.enclosed_name() {
            Some(p) => dir.join(p),
            None => continue,
        };
        // segura contra path traversal
        if !outpath.starts_with(&dir) {
            continue;
        }
        if (&*file.name()).ends_with('/') {
            fs::create_dir_all(&outpath).map_err(|e| e.to_string())?;
        } else {
            if let Some(parent) = outpath.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let mut out = fs::File::create(&outpath).map_err(|e| e.to_string())?;
            std::io::copy(&mut file, &mut out).map_err(|e| e.to_string())?;
        }
    }
    log_line(&app, &format!("tema instalado: {name}"));
    Ok(())
}

/// Remove um tema instalado.
#[tauri::command]
fn remove_theme(app: AppHandle, name: String) -> Result<(), String> {
    let dir = theme_dir(&app, &name);
    fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    log_line(&app, &format!("tema removido: {name}"));
    Ok(())
}

/// Limpa todo CSS/JS/tema personalizado, voltando ao visual padrão do app.
/// Também remove o active_theme para que nenhum tema ZIP fique aplicado.
#[tauri::command]
fn clear_custom_css(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let s = {
        let mut s = state.settings.lock().unwrap();
        s.custom_css_app = String::new();
        s.global_css = String::new();
        s.global_js = String::new();
        s.custom_html_app = String::new();
        s.active_theme = String::new();
        s.active_mods = default_active_mods();
        s.theme_preset = String::new();
        s.ui_radius = default_ui_radius();
        s.ui_density = default_ui_density();
        s.ui_glow = default_ui_glow();
        s.ui_font_preset = String::new();
        s.per_profile_tint = true;
        let snapshot = s.clone();
        save_settings(&app, &s);
        snapshot
    };
    let _ = refresh_account_styles(app.clone());
    let _ = app.emit("settings-changed", &s);
    log_line(&app, "css/tema personalizado limpo");
    Ok(())
}

/// Lê um arquivo de texto do tema, se existir.
fn read_theme_file(app: &AppHandle, name: &str, file: &str) -> Result<String, String> {
    let dir = theme_dir(app, name);
    // 1) nome exato na raiz
    let exact = dir.join(file);
    if let Ok(v) = fs::read_to_string(&exact) {
        if !v.trim().is_empty() {
            return Ok(v);
        }
    }
    // 2) procura por nome correspondente (raiz e 1 nível abaixo)
    let want = file.to_lowercase();
    let mut candidates: Vec<PathBuf> = Vec::new();
    let mut stack: Vec<PathBuf> = vec![dir.clone()];
    while let Some(cur) = stack.pop() {
        if let Ok(entries) = fs::read_dir(&cur) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    if cur == dir {
                        stack.push(path);
                    }
                    continue;
                }
                if let Some(fname) = path.file_name().and_then(|n| n.to_str()) {
                    let fl = fname.to_lowercase();
                    let matches = if want == "app.css" {
                        fl == "app.css" || fl.ends_with("-app.css") || fl.ends_with("_app.css")
                    } else if want == "services.css" {
                        fl == "services.css"
                            || fl.ends_with("-services.css")
                            || fl.ends_with("_services.css")
                    } else if want == "services.js" {
                        fl == "services.js"
                            || fl.ends_with("-services.js")
                            || fl.ends_with("_services.js")
                    } else {
                        fl == want
                    };
                    // evita confundir app.css com services.css
                    let bad = (want == "services.css") && fl.ends_with("app.css");
                    if matches && !bad {
                        candidates.push(path);
                    }
                }
            }
        }
    }
    // preferir o caminho mais curto (raiz primeiro)
    candidates.sort_by_key(|p| p.components().count());
    for p in candidates {
        if let Ok(v) = fs::read_to_string(&p) {
            if !v.trim().is_empty() {
                return Ok(v);
            }
        }
    }
    Err(format!("arquivo {file} não encontrado no tema {name}"))
}

/// Aplica um tema instalado: carrega app.css → custom_css_app, services.css → global_css,
/// services.js → global_js e app.html → custom_html_app (personalização profunda da UI),
/// e grava active_theme nas settings.
#[tauri::command]
fn apply_theme_zip(app: AppHandle, state: State<'_, AppState>, name: String) -> Result<(), String> {
    let dir = theme_dir(&app, &name);
    if !dir.is_dir() {
        return Err(format!("tema '{name}' não encontrado"));
    }
    let app_css = read_theme_file(&app, &name, "app.css").unwrap_or_default();
    let svc_css = read_theme_file(&app, &name, "services.css").unwrap_or_default();
    let svc_js = read_theme_file(&app, &name, "services.js").unwrap_or_default();
    let app_html = read_theme_file(&app, &name, "app.html").unwrap_or_default();

    let s = {
        let mut s = state.settings.lock().unwrap();
        s.active_theme = name.clone();
        s.custom_css_app = app_css;
        s.global_css = svc_css;
        s.global_js = svc_js;
        // O HTML da interface vem somente do tema importado; trocar para um tema
        // sem app.html volta ao HTML padrão do app.
        s.custom_html_app = app_html;
        // Um tema ZIP assume o controle do visual; presets e mods não competem com ele.
        s.theme_preset = String::new();
        s.active_mods = default_active_mods();
        let snapshot = s.clone();
        save_settings(&app, &s);
        snapshot
    };
    let _ = refresh_account_styles(app.clone());
    let _ = app.emit("settings-changed", &s);

    log_line(&app, &format!("tema aplicado: {name}"));
    Ok(())
}

/// Renomeia um tema instalado (pasta em themes/) e atualiza `active_theme` se necessário.
#[tauri::command]
fn rename_theme(app: AppHandle, old_name: String, new_name: String) -> Result<(), String> {
    let new_name = new_name.trim().to_string();
    if new_name.is_empty()
        || new_name.contains(|c: char| matches!(c, '/' | '\\' | '\0'))
        || new_name == "."
        || new_name == ".."
    {
        return Err("Nome de tema inválido.".into());
    }
    if old_name == new_name {
        return Ok(());
    }
    let from = theme_dir(&app, &old_name);
    let to = theme_dir(&app, &new_name);
    if !from.is_dir() {
        return Err(format!("tema '{old_name}' não encontrado"));
    }
    if to.exists() {
        return Err(format!("já existe um tema chamado '{new_name}'"));
    }
    fs::rename(&from, &to).map_err(|e| format!("não foi possível renomear o tema: {e}"))?;
    let mut s = load_settings(&app);
    if s.active_theme == old_name {
        s.active_theme = new_name.clone();
        save_settings(&app, &s);
    }
    log_line(&app, &format!("tema renomeado: {old_name} -> {new_name}"));
    Ok(())
}

/// Resumo retornado ao frontend após exportar/importar um backup.
#[derive(Debug, Clone, Serialize)]
pub struct BackupInfo {
    pub path: String,
    pub accounts: usize,
    pub avatars: usize,
    pub themes: usize,
}

fn count_themes(app: &AppHandle) -> usize {
    fs::read_dir(themes_dir(app))
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
                .count()
        })
        .unwrap_or(0)
}

/// Adiciona recursivamente todos os arquivos de `dir` ao ZIP, sob `prefix/`.
fn add_dir_to_zip(
    dir: &Path,
    prefix: &str,
    zip: &mut zip::ZipWriter<fs::File>,
    options: zip::write::SimpleFileOptions,
) -> Result<usize, String> {
    let mut count = 0usize;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(cur) = stack.pop() {
        for entry in fs::read_dir(&cur).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let rel = path.strip_prefix(dir).map_err(|e| e.to_string())?;
            let name = format!("{}/{}", prefix, rel.to_string_lossy().replace('\\', "/"));
            zip.start_file(name.as_str(), options)
                .map_err(|e| e.to_string())?;
            let bytes = fs::read(&path).map_err(|e| e.to_string())?;
            zip.write_all(&bytes).map_err(|e| e.to_string())?;
            count += 1;
        }
    }
    Ok(count)
}

/// Exporta um backup `.zip` com configurações, metadados das contas (nome, cor,
/// foto de perfil, CSS/JS) e temas instalados. NUNCA inclui perfis WebView2,
/// cookies, sessões, tokens nem dados de conversas.
#[tauri::command]
fn export_backup(app: AppHandle, path: String) -> Result<BackupInfo, String> {
    let mut out = PathBuf::from(path.trim());
    if out.as_os_str().is_empty() {
        return Err("Caminho de backup inválido.".into());
    }
    if out.extension().and_then(|e| e.to_str()) != Some("zip") {
        out.set_extension("zip");
    }
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }

    let accounts = load_accounts(&app);
    let account_count = accounts.len();
    let avatars = accounts
        .iter()
        .filter(|a| !a.avatar.trim().is_empty())
        .count();
    let themes = count_themes(&app);
    let mut safe_accounts = accounts;
    for acc in &mut safe_accounts {
        acc.unread = 0; // contador não faz parte da configuração
    }

    let file =
        fs::File::create(&out).map_err(|e| format!("não foi possível criar o backup: {e}"))?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    let manifest = serde_json::json!({
        "format": "nexora-backup",
        "version": 1,
        "app_version": app_version(),
        "exported_at_ms": now_ms() as u64,
        "includes": ["settings", "accounts-meta", "avatars", "themes"],
        "note": "Contas logadas, cookies, sessões e dados de conversas não são incluídos."
    });
    zip.start_file("manifest.json", options)
        .map_err(|e| e.to_string())?;
    zip.write_all(
        serde_json::to_string_pretty(&manifest)
            .map_err(|e| e.to_string())?
            .as_bytes(),
    )
    .map_err(|e| e.to_string())?;

    let settings = load_settings(&app);
    zip.start_file("settings.json", options)
        .map_err(|e| e.to_string())?;
    zip.write_all(
        serde_json::to_string_pretty(&settings)
            .map_err(|e| e.to_string())?
            .as_bytes(),
    )
    .map_err(|e| e.to_string())?;

    let accounts_file = AccountsFile {
        version: 1,
        accounts: safe_accounts,
    };
    zip.start_file("accounts-meta.json", options)
        .map_err(|e| e.to_string())?;
    zip.write_all(
        serde_json::to_string_pretty(&accounts_file)
            .map_err(|e| e.to_string())?
            .as_bytes(),
    )
    .map_err(|e| e.to_string())?;

    let themes_root = themes_dir(&app);
    if themes_root.is_dir() {
        add_dir_to_zip(&themes_root, "themes", &mut zip, options)?;
    }
    zip.finish().map_err(|e| e.to_string())?;

    log_line(&app, &format!("backup exportado: {}", out.display()));
    Ok(BackupInfo {
        path: out.to_string_lossy().to_string(),
        accounts: account_count,
        avatars,
        themes,
    })
}

/// Lê um arquivo de texto do ZIP pelo nome (raiz ou 1 subpasta).
fn read_backup_entry<R: std::io::Read + std::io::Seek>(
    archive: &mut zip::ZipArchive<R>,
    wanted: &str,
) -> Option<String> {
    use std::io::Read as _;
    for i in 0..archive.len() {
        let mut file = match archive.by_index(i) {
            Ok(f) => f,
            Err(_) => continue,
        };
        let name = file.name().to_string();
        let base = name.rsplit('/').next().unwrap_or(&name).to_lowercase();
        if base == wanted && name.matches('/').count() <= 1 {
            let mut text = String::new();
            if file.read_to_string(&mut text).is_ok() {
                return Some(text);
            }
        }
    }
    None
}

/// Importa um backup `.zip`: restaura configurações, fotos/metadados das contas
/// e temas. Contas voltam sem sessão — o usuário precisa fazer login novamente.
#[tauri::command]
fn import_backup(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<BackupInfo, String> {
    use std::io::Read as _;
    let path = PathBuf::from(path.trim());
    let bytes = fs::read(&path).map_err(|e| format!("não foi possível ler o backup: {e}"))?;
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes))
        .map_err(|e| format!("backup inválido: {e}"))?;

    // Valida o manifesto quando presente (backups manuais mais antigos são aceitos).
    if let Some(text) = read_backup_entry(&mut archive, "manifest.json") {
        if let Ok(manifest) = serde_json::from_str::<serde_json::Value>(&text) {
            let format = manifest
                .get("format")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            if !format.is_empty() && format != "nexora-backup" {
                return Err("Este arquivo não é um backup do Nexora.".into());
            }
            let version = manifest
                .get("version")
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
            if version > 1 {
                return Err("Versão de backup não suportada.".into());
            }
        }
    }

    let settings_text = read_backup_entry(&mut archive, "settings.json")
        .or_else(|| read_backup_entry(&mut archive, "nexora-settings.json"))
        .ok_or_else(|| "Backup sem configurações (settings.json).".to_string())?;
    let settings: Settings = serde_json::from_str(&settings_text)
        .map_err(|e| format!("configurações inválidas no backup: {e}"))?;

    let accounts_text = read_backup_entry(&mut archive, "accounts-meta.json")
        .or_else(|| read_backup_entry(&mut archive, "accounts.json"))
        .ok_or_else(|| "Backup sem metadados de contas (accounts-meta.json).".to_string())?;
    let accounts_file: AccountsFile = serde_json::from_str(&accounts_text)
        .map_err(|e| format!("contas inválidas no backup: {e}"))?;

    // Nunca restaura contadores de não-lidas nem IDs inválidos/duplicados.
    let mut accounts: Vec<Account> = accounts_file
        .accounts
        .into_iter()
        .map(|mut acc| {
            acc.unread = 0;
            acc
        })
        .collect();
    let mut seen = std::collections::HashSet::new();
    accounts.retain(|acc| !acc.id.trim().is_empty() && seen.insert(acc.id.clone()));
    let account_count = accounts.len();
    let avatars = accounts
        .iter()
        .filter(|a| !a.avatar.trim().is_empty())
        .count();

    // Coleta os arquivos de tema antes de modificar qualquer estado.
    let mut theme_files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut total_bytes: usize = 0;
    for i in 0..archive.len() {
        let mut file = match archive.by_index(i) {
            Ok(f) => f,
            Err(_) => continue,
        };
        let safe = match file.enclosed_name() {
            Some(p) => p,
            None => continue,
        };
        let comps: Vec<String> = safe
            .components()
            .filter_map(|c| match c {
                std::path::Component::Normal(s) => Some(s.to_string_lossy().to_string()),
                _ => None,
            })
            .collect();
        let pos = match comps.iter().position(|c| c.eq_ignore_ascii_case("themes")) {
            Some(p) => p,
            None => continue,
        };
        if comps.len() < pos + 3 {
            continue; // precisa de themes/<nome>/<arquivo>
        }
        let rel = comps[pos + 1..].join("/");
        let mut buf = Vec::new();
        if file.read_to_end(&mut buf).is_ok() {
            total_bytes = total_bytes.saturating_add(buf.len());
            if total_bytes > 200 * 1024 * 1024 {
                return Err("Backup muito grande (limite de 200 MB para temas).".into());
            }
            theme_files.push((rel, buf));
        }
    }
    let mut theme_names = std::collections::HashSet::new();
    for (rel, _) in &theme_files {
        if let Some(name) = rel.split('/').next() {
            theme_names.insert(name.to_string());
        }
    }
    let themes = theme_names.len();

    // Tudo validado: aplica configurações, contas e temas.
    save_settings(&app, &settings);
    {
        let mut current = state.settings.lock().map_err(|e| e.to_string())?;
        *current = settings.clone();
    }
    save_accounts(&app, &accounts);
    {
        let mut current = state.accounts.lock().map_err(|e| e.to_string())?;
        *current = accounts.clone();
    }
    let themes_root = themes_dir(&app);
    fs::create_dir_all(&themes_root).map_err(|e| e.to_string())?;
    for (rel, buf) in &theme_files {
        let out = themes_root.join(rel);
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::write(&out, buf).map_err(|e| e.to_string())?;
    }

    *state.sidebar_px.lock().unwrap() = if settings.sidebar_collapsed {
        SIDEBAR_COLLAPSED
    } else {
        SIDEBAR_EXPANDED
    };
    schedule_layout(&app);
    apply_tray_visibility(&app, settings.tray_enabled);
    apply_autostart(&app, settings.autostart);
    let _ = app.emit("settings-changed", &settings);
    let _ = app.emit("accounts-changed", ());
    let _ = app.emit("theme-changed", ());

    log_line(&app, &format!("backup importado: {}", path.display()));
    Ok(BackupInfo {
        path: path.to_string_lossy().to_string(),
        accounts: account_count,
        avatars,
        themes,
    })
}

/// Recarrega todos os webviews de conta para aplicar o tema nos serviços.
#[tauri::command]
fn reload_all_accounts(app: AppHandle) -> Result<(), String> {
    let st = app.state::<AppState>();
    let accounts = st.accounts.lock().map_err(|e| e.to_string())?;
    let ids: Vec<String> = accounts.iter().map(|a| a.id.clone()).collect();
    drop(accounts);
    for id in ids {
        let _ = reload_account(app.clone(), id);
    }
    Ok(())
}

#[tauri::command]
fn open_external_url(app: AppHandle, target: String) -> Result<(), String> {
    // roteia links de mensageiros para a conta certa; o resto vai ao navegador
    if target.starts_with("http://")
        || target.starts_with("https://")
        || target.starts_with("tg://")
        || target.starts_with("whatsapp://")
    {
        handle_external_message(&app, &target);
    }
    Ok(())
}

/// Tipo do callback disparado quando o usuário clica no toast.
type ToastClick = Box<dyn FnOnce() + Send + 'static>;

/// Ativa uma conta (usado pela UI, atalhos e pelo clique no toast).
/// Se o perfil estava hibernado, ele é reabilitado automaticamente (a sessão em
/// disco é preservada) para que clicar na conta ou usar `Ctrl+1..9` sempre funcione.
fn activate_account(app: &AppHandle, id: &str) {
    let st = app.state::<AppState>();
    *st.active_account.lock().unwrap() = id.to_string();
    let account = {
        let mut accounts = st.accounts.lock().unwrap();
        let acc = accounts.iter().find(|a| a.id == id).cloned();
        if let Some(current) = acc.as_ref() {
            if !current.enabled {
                if let Some(entry) = accounts.iter_mut().find(|a| a.id == id) {
                    entry.enabled = true;
                }
                save_accounts(app, &accounts);
                let _ = app.emit("accounts-changed", ());
                log_line(
                    app,
                    &format!("reativar perfil hibernado ao abrir conta={id}"),
                );
            }
        }
        acc
    };
    if let Some(acc) = account {
        let acc = Account {
            enabled: true,
            ..acc
        };
        // add_child BLOQUEIA esperando a main thread → nunca chamar da main thread.
        let a = app.clone();
        std::thread::spawn(move || {
            if let Err(e) = create_or_focus_account_window(&a, &acc) {
                log_line(&a, &format!("activate_account webview: {}", e));
            }
        });
    }
    let _ = app.emit("active-account", id.to_string());
}

/// Clique no toast: traz a janela, troca para a conta e pede à página que reabra
/// a conversa (reaplicando o `onclick` da notificação; senão, pelo JID/nome).
fn focus_notification_target(
    app: &AppHandle,
    account_id: &str,
    notify_id: Option<&str>,
    chat_ref: Option<&str>,
    contact: Option<&str>,
) {
    log_line(
        app,
        &format!(
            "notificacao clicada conta={account_id} id={} chat={}",
            notify_id.unwrap_or("-"),
            chat_ref.unwrap_or("-")
        ),
    );
    // configurações/novo contato escondem os webviews das contas; reexibe
    if let Ok(mut visible) = app.state::<AppState>().webviews_visible.lock() {
        *visible = true;
    }
    let _ = app.emit("notification-clicked", ());
    show_main_window(app);
    activate_account(app, account_id);

    let js = format!(
        "(function(){{try{{return window.__nexoraNotifyActivate({}, {}, {});}}catch(e){{return false;}}}})()",
        serde_json::to_string(&notify_id).unwrap_or_else(|_| "null".into()),
        serde_json::to_string(&chat_ref).unwrap_or_else(|_| "null".into()),
        serde_json::to_string(&contact).unwrap_or_else(|_| "null".into()),
    );
    let app = app.clone();
    let account_id = account_id.to_string();
    std::thread::spawn(move || {
        for attempt in 0..12 {
            std::thread::sleep(std::time::Duration::from_millis(250));
            let label = window_label_for_id(&app, &account_id);
            if let Some(view) = app.get_webview(&label) {
                match view.eval(&js) {
                    Ok(()) => {
                        log_line(
                            &app,
                            &format!(
                                "notificacao clique: conversa ativada conta={account_id} tentativa={attempt}"
                            ),
                        );
                        return;
                    }
                    Err(e) => {
                        log_line(&app, &format!("notificacao clique: eval falhou: {e}"));
                    }
                }
            }
        }
        log_line(
            &app,
            &format!("notificacao clique: webview da conta {account_id} indisponivel"),
        );
    });
}

/// Mostra um toast nativo. Usa `notify-rust` no Windows (erros de verdade em vez
/// de serem engolidos pelo plugin, com fallback para o AUMID do PowerShell se o
/// AppUserModelID do app não estiver registrado) e no Linux (zbus). Se o
/// `notify-rust` falhar, cai para o plugin de notificações do Tauri.
fn show_toast(
    app: &AppHandle,
    title: &str,
    body: &str,
    on_click: Option<ToastClick>,
) -> Result<(), String> {
    #[cfg(windows)]
    {
        let mut on_click = on_click;
        let mut n = notify_rust::Notification::new();
        n.summary(title)
            .body(body)
            .app_id(APP_ID)
            .timeout(notify_rust::Timeout::Never);
        match n.show() {
            Ok(handle) => {
                spawn_toast_click_waiter(handle, on_click.take());
                Ok(())
            }
            Err(e1) => {
                let mut fb = notify_rust::Notification::new();
                fb.summary(title)
                    .body(body)
                    .timeout(notify_rust::Timeout::Never);
                match fb.show() {
                    Ok(handle) => {
                        log_line(app, &format!("toast fallback PowerShell: {e1}"));
                        spawn_toast_click_waiter(handle, on_click.take());
                        Ok(())
                    }
                    Err(e2) => {
                        log_line(app, &format!("toast falhou: {e1} / {e2}"));
                        Err(format!("{e1} / {e2}"))
                    }
                }
            }
        }
    }
    #[cfg(target_os = "linux")]
    {
        let mut on_click = on_click;
        let mut n = notify_rust::Notification::new();
        n.summary(title)
            .body(body)
            .appname(APP_NAME)
            .timeout(notify_rust::Timeout::Default);
        match n.show() {
            Ok(handle) => {
                spawn_toast_click_waiter(handle, on_click.take());
                Ok(())
            }
            Err(e) => {
                log_line(app, &format!("toast notify-rust falhou: {e}"));
                let _ = on_click;
                app.notification()
                    .builder()
                    .title(title)
                    .body(body)
                    .show()
                    .map_err(|e| e.to_string())
            }
        }
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = on_click; // o plugin não expõe clique no desktop
        app.notification()
            .builder()
            .title(title)
            .body(body)
            .show()
            .map_err(|e| e.to_string())
    }
}

/// Mantém o handle do toast vivo (senão o Windows/Linux não entrega o clique) e
/// chama `on_click` quando o usuário ativa a notificação.
#[cfg(any(windows, target_os = "linux"))]
fn spawn_toast_click_waiter(handle: notify_rust::NotificationHandle, on_click: Option<ToastClick>) {
    let Some(on_click) = on_click else { return };
    std::thread::spawn(move || {
        use notify_rust::NotificationResponse;
        let _ = handle.wait_for_response(|response: &NotificationResponse| {
            if matches!(response, NotificationResponse::Default) {
                on_click();
            }
        });
    });
}

#[tauri::command]
fn notify(app: AppHandle, title: String, body: String) -> Result<(), String> {
    let st = app.state::<AppState>();
    let (enabled, show_title, show_msg, muted) = {
        let s = st.settings.lock().unwrap();
        (
            s.notifications_enabled,
            s.notifications_show_title,
            s.notifications_show_message,
            s.mute_all,
        )
    };
    if !enabled || muted {
        return Ok(());
    }
    let title = if show_title {
        title
    } else {
        APP_NAME.to_string()
    };
    let body = if show_msg {
        body
    } else {
        "Nova mensagem…".into()
    };
    // marca para o fallback por título não duplicar o toast
    st.last_notify_ms
        .lock()
        .unwrap()
        .insert("__app__".to_string(), now_ms());
    let on_click = {
        let app = app.clone();
        Some(Box::new(move || show_main_window(&app)) as ToastClick)
    };
    show_toast(&app, &title, &body, on_click)
}

/// Esconde/mostra os webviews das contas. Chamado quando um diálogo HTML (configurações /
/// nova conta) abre — senão o webview NATIVO do WhatsApp fica por CIMA do diálogo.
#[tauri::command]
fn set_webviews_visible(
    app: AppHandle,
    state: State<'_, AppState>,
    visible: bool,
) -> Result<(), String> {
    *state.webviews_visible.lock().unwrap() = visible;
    layout_account_webviews(&app);
    Ok(())
}

/// Colapsa/expande a sidebar do Nexora. Ajusta a largura usada no layout dos webviews
/// (a área do WhatsApp passa a ocupar o espaço liberado).
#[tauri::command]
fn set_sidebar_collapsed(
    app: AppHandle,
    state: State<'_, AppState>,
    collapsed: bool,
) -> Result<(), String> {
    let width = if collapsed {
        SIDEBAR_COLLAPSED
    } else {
        SIDEBAR_EXPANDED
    };
    *state.sidebar_px.lock().unwrap() = width;
    state.settings.lock().unwrap().sidebar_collapsed = collapsed;
    save_settings(&app, &state.settings.lock().unwrap());
    schedule_layout(&app);
    Ok(())
}

// =========================================================================== run
#[cfg_attr(mobile, tauri::mobile_entry_point)]
/// Caminho de log (definido no `setup`), usado pelo panic hook antes de haver AppHandle.
static LOG_DIR: OnceLock<PathBuf> = OnceLock::new();
/// Instante de início do processo — usado para não notificar mensagens antigas no boot.
static START_MS: OnceLock<u128> = OnceLock::new();

pub fn run() {
    let _ = START_MS.set(now_ms());
    // Panics viram registro em disco em vez de só fechar a janela.
    std::panic::set_hook(Box::new(|info| {
        if let Some(dir) = LOG_DIR.get() {
            let _ = fs::create_dir_all(dir);
            if let Ok(mut f) = fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(dir.join("panic.log"))
            {
                let _ = writeln!(f, "PANIC: {}", info);
            }
        }
    }));

    // ── Instância única ──
    // O `tauri-plugin-single-instance` já usa um mutex nomeado + janela de mensagens
    // no Windows. Não usamos lock por arquivo (expirava e deixava abrir 2 instâncias →
    // 2 ícones na bandeja). O callback abaixo traz a janela existente para frente.

    let mut builder = tauri::Builder::default();

    // Instância única + repasse de argumentos/deep-links (Windows named pipes).
    builder = builder.plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
        // usuário tentou abrir o app de novo (atalho/menu iniciar) com ele na bandeja:
        // restaura a janela em vez de simplesmente sair. Defere para fora do
        // WM_COPYDATA, senão o show() pode ser engolido.
        log_line(app, &format!("single-instance callback args={argv:?}"));
        schedule_show_main_window(app);
        for arg in argv.iter().skip(1) {
            if !arg.starts_with('-') {
                handle_external_message(app, arg);
            }
        }
    }));

    builder = builder
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(
            tauri_plugin_window_state::Builder::new()
                // NÃO salvar/restaurar visibilidade: fechar para a bandeja deixa a janela
                // escondida e o estado antigo podia reabrir o app invisível.
                .with_state_flags(
                    tauri_plugin_window_state::StateFlags::SIZE
                        | tauri_plugin_window_state::StateFlags::POSITION
                        | tauri_plugin_window_state::StateFlags::MAXIMIZED,
                )
                .build(),
        )
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--hideStart"]),
        ));

    builder
        .manage(AppState::default())
        .setup(|app| {
            let app_handle = app.handle().clone();

            // registra o diretório de log p/ panic hook + diagnósticos
            let _ = LOG_DIR.set(app_data_dir(&app_handle).join("logs"));
            log_line(
                &app_handle,
                &format!("setup start v{} (tauri), accounts dir={}", APP_VERSION, accounts_file(&app_handle).display()),
            );
            // Diagnóstico do GStreamer no Linux (ver `linux_gst_audio_ok`).
            #[cfg(target_os = "linux")]
            {
                if !linux_gst_audio_ok() {
                    log_line(
                        &app_handle,
                        "AVISO Linux: GStreamer 'autoaudiosink' ausente (instale gst-plugins-good); mídia de <audio>/<video> desativada para evitar abort do WebKitWebProcess",
                    );
                }
            }

            // AppUserModelID nativo (Windows) — Tauri usa `identifier`, reforçamos.
            #[cfg(windows)]
            {
                set_app_user_model_id(APP_ID);
                // registra no HKCU para os toasts nativos funcionarem (app não empacotado)
                register_app_user_model_id();
                // diagnóstico opcional: NEXORA_TEST_NOTIFY=1 mostra um toast 3s após abrir
                if std::env::var("NEXORA_TEST_NOTIFY").ok().as_deref() == Some("1") {
                    let test_app = app_handle.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_secs(3));
                        match show_toast(&test_app, "Nexora", "Teste de notificação do Windows", None) {
                            Ok(()) => log_line(&test_app, "test toast ok"),
                            Err(e) => log_line(&test_app, &format!("test toast erro: {e}")),
                        }
                    });
                }
                // diagnóstico opcional: NEXORA_TEST_LINK=1 abre um link assim que a
                // janela estiver em foco (valida ShellExecuteW + primeiro plano).
                if std::env::var("NEXORA_TEST_LINK").ok().as_deref() == Some("1") {
                    let test_app = app_handle.clone();
                    std::thread::spawn(move || {
                        for _ in 0..300 {
                            if let Some(w) = main_window(&test_app) {
                                if w.is_focused().unwrap_or(false) {
                                    break;
                                }
                            }
                            std::thread::sleep(std::time::Duration::from_millis(100));
                        }
                        std::thread::sleep(std::time::Duration::from_millis(800));
                        log_line(&test_app, "test link: disparando ShellExecuteW");
                        let _ = tauri::async_runtime::block_on(open_external(
                            &test_app,
                            "https://example.com/nexora-test?a=1&b=2",
                        ));
                    });
                }
                // diagnóstico opcional: NEXORA_TEST_CLICK=1 injeta um clique sintético
                // num link externo dentro do WhatsApp e valida o canal shim → Rust.
                if std::env::var("NEXORA_TEST_CLICK").ok().as_deref() == Some("1") {
                    let test_app = app_handle.clone();
                    std::thread::spawn(move || {
                        let mut id = String::new();
                        for _ in 0..300 {
                            id = test_app
                                .state::<AppState>()
                                .active_account
                                .lock()
                                .unwrap()
                                .clone();
                            if !id.is_empty()
                                && test_app.get_webview(&window_label_for_id(&test_app, &id)).is_some()
                            {
                                break;
                            }
                            std::thread::sleep(std::time::Duration::from_millis(200));
                        }
                        if id.is_empty() {
                            log_line(&test_app, "test click: conta ativa nao encontrada");
                            return;
                        }
                        std::thread::sleep(std::time::Duration::from_secs(12));
                        let js = r#"(function(){
  var a = document.createElement('a');
  a.href = 'https://example.com/nexora-click?a=1&b=2';
  a.textContent = 'nexora-test-click';
  a.style.position = 'fixed'; a.style.left = '8px'; a.style.top = '8px';
  a.style.zIndex = '2147483647'; a.style.background = '#21c063'; a.style.color = '#fff';
  a.style.padding = '6px'; a.style.fontSize = '14px';
  document.body.appendChild(a);
  a.click();
  setTimeout(function(){ try { a.remove(); } catch (e) {} }, 1500);
})();"#;
                        if let Some(win) = test_app.get_webview(&window_label_for_id(&test_app, &id)) {
                            match win.eval(js) {
                                Ok(()) => log_line(&test_app, "test click: clique sintetico disparado"),
                                Err(e) => log_line(&test_app, &format!("test click: eval falhou: {e}")),
                            }
                        }
                    });
                }
                // diagnóstico opcional: NEXORA_TEST_AVATAR=1 pede a foto do perfil
                // do WhatsApp da conta ativa e valida captura + persistência.
                if std::env::var("NEXORA_TEST_AVATAR").ok().as_deref() == Some("1") {
                    let test_app = app_handle.clone();
                    std::thread::spawn(move || {
                        let mut id = String::new();
                        for _ in 0..300 {
                            id = test_app
                                .state::<AppState>()
                                .active_account
                                .lock()
                                .unwrap()
                                .clone();
                            if !id.is_empty()
                                && test_app.get_webview(&window_label_for_id(&test_app, &id)).is_some()
                            {
                                break;
                            }
                            std::thread::sleep(std::time::Duration::from_millis(200));
                        }
                        if id.is_empty() {
                            log_line(&test_app, "test avatar: conta ativa nao encontrada");
                            return;
                        }
                        std::thread::sleep(std::time::Duration::from_secs(15));
                        log_line(&test_app, "test avatar: solicitando captura");
                        if let Err(e) = capture_account_avatar(
                            test_app.clone(),
                            test_app.state::<AppState>(),
                            id.clone(),
                        ) {
                            log_line(&test_app, &format!("test avatar: {e}"));
                        }
                    });
                }
            }

            // carrega persistência
            let accounts = load_accounts(&app_handle);
            let settings = load_settings(&app_handle);
            {
                let st = app_handle.state::<AppState>();
                *st.accounts.lock().unwrap() = accounts.clone();
                *st.settings.lock().unwrap() = settings.clone();
                *st.sidebar_px.lock().unwrap() = if settings.sidebar_collapsed {
                    SIDEBAR_COLLAPSED
                } else {
                    SIDEBAR_EXPANDED
                };
            }

            // semeia conta inicial no primeiro acesso (como upstream/Nexora 1.x)
            if accounts.is_empty() {
                let st = app_handle.state::<AppState>();
                let acc = Account {
                    id: uuid::Uuid::new_v4().simple().to_string()[..8].to_string(),
                    name: "Pessoal".into(),
                    color: ACCOUNT_COLORS[0].into(),
                    service: Service::Whatsapp,
                    enabled: true,
                    notifications: true,
                    unread: 0,
                    zoom: 1.0,
                    custom_css: String::new(),
                    custom_js: String::new(),
                    avatar: String::new(),
                };
                let mut accs = st.accounts.lock().unwrap();
                accs.push(acc.clone());
                save_accounts(&app_handle, &accs);
                *st.active_account.lock().unwrap() = acc.id.clone();
            }

            // ── Atalhos globais Ctrl+1..Ctrl+9 (trocar de perfil) ──
            // Atalhos somente no frontend só funcionavam quando o foco estava na
            // UI do Nexora. Dentro dos webviews filhos (WhatsApp/Telegram/Discord)
            // o teclado vai para a página, então registramos no sistema operacional.
            // Só agimos quando a janela do Nexora está em primeiro plano para não
            // roubar Ctrl+Número de outros aplicativos (ex.: abas do navegador).
            #[cfg(desktop)]
            {
                use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
                for n in 1..=9usize {
                    let combo = format!("Ctrl+{n}");
                    let index = n - 1;
                    match app_handle.global_shortcut().on_shortcut(
                        combo.as_str(),
                        move |app, _shortcut, event| {
                            if event.state != ShortcutState::Pressed {
                                return;
                            }
                            // ATENÇÃO: usar `main_window` (get_window), NÃO
                            // `get_webview_window("main")` — este passa a retornar None
                            // assim que a primeira conta abre como webview filho.
                            let focused = main_window(app)
                                .and_then(|w| w.is_focused().ok())
                                .unwrap_or(false);
                            if !focused {
                                return;
                            }
                            let id = {
                                let st = app.state::<AppState>();
                                let accounts = st.accounts.lock().unwrap();
                                accounts.get(index).map(|a| a.id.clone())
                            };
                            if let Some(id) = id {
                                activate_account(app, &id);
                                log_line(app, &format!("atalho Ctrl+{n} → conta {id}"));
                            }
                        },
                    ) {
                        Ok(()) => log_line(&app_handle, &format!("atalho registrado: {combo}")),
                        Err(e) => log_line(
                            &app_handle,
                            &format!("falha ao registrar atalho {combo}: {e}"),
                        ),
                    }
                }

                // ── v7.0.0: Ctrl+Tab / Ctrl+Shift+Tab (ciclar perfis na ordem da barra lateral) ──
                let tab_combos = [("Ctrl+Tab", 1isize), ("Ctrl+Shift+Tab", -1isize)];
                for (combo, direction) in tab_combos {
                    match app_handle.global_shortcut().on_shortcut(
                        combo,
                        move |app, _shortcut, event| {
                            if event.state != ShortcutState::Pressed {
                                return;
                            }
                            let focused = main_window(app)
                                .and_then(|w| w.is_focused().ok())
                                .unwrap_or(false);
                            if !focused {
                                return;
                            }
                            let (_active_id, next_id) = {
                                let st = app.state::<AppState>();
                                let accounts = st.accounts.lock().unwrap();
                                let active = st.active_account.lock().unwrap().clone();
                                let idx = accounts.iter().position(|a| a.id == active);
                                let n = accounts.len();
                                if n == 0 {
                                    (active, None)
                                } else {
                                    let cur = idx.unwrap_or(0);
                                    let next = ((cur as isize + direction).rem_euclid(n as isize))
                                        as usize;
                                    let next_id = accounts.get(next).map(|a| a.id.clone());
                                    (active, next_id)
                                }
                            };
                            if let Some(id) = next_id {
                                activate_account(app, &id);
                                let _ = app.emit("profile-cycled", id.clone());
                                log_line(app, &format!("atalho {combo} → conta {id}"));
                            }
                        },
                    ) {
                        Ok(()) => log_line(&app_handle, &format!("atalho registrado: {combo}")),
                        Err(e) => log_line(
                            &app_handle,
                            &format!("falha ao registrar atalho {combo}: {e}"),
                        ),
                    }
                }
            }

            // bandeja (criada sempre; a visibilidade segue a preferência)
            if let Err(e) = build_tray(&app_handle) {
                log_line(&app_handle, &format!("build_tray erro: {e}"));
            }
            apply_tray_visibility(&app_handle, settings.tray_enabled);

            // tema escuro automático / claro / escuro
            apply_theme(&app_handle, &settings.theme);

            // janela principal
            if let Some(win) = main_window(&app_handle) {
                let _ = win.set_title(APP_NAME);
                // ícone NOVO em tudo: janela, taskbar (AppUserModelID já definido)
                if let Some(icon) = app_handle.default_window_icon() {
                    let _ = win.set_icon(icon.clone());
                }
                // inicia minimizado na bandeja se pedido (só faz sentido com bandeja ativa)
                let hidden = settings.tray_enabled
                    && (settings.start_minimized
                        || std::env::args().any(|a| a == "--hideStart"));
                if hidden {
                    let _ = win.hide();
                } else {
                    let _ = win.show();
                }
            }

            // registra schemes deep-link em runtime (Windows; no-op se indisponível)
            #[cfg(any(windows, target_os = "linux"))]
            {
                use tauri_plugin_deep_link::DeepLinkExt;
                let _ = app_handle.deep_link().register("nexora");
                let _ = app_handle.deep_link().register("whatsapp");
                let _ = app_handle.deep_link().register("tg");
            }

            // deep-links recebidos em runtime
            {
                use tauri_plugin_deep_link::DeepLinkExt;
                let app2 = app_handle.clone();
                app_handle.deep_link().on_open_url(move |event| {
                    for url in event.urls() {
                        handle_external_message(&app2, url.as_str());
                    }
                });
            }

            // abre contas habilitadas como webviews isolados — SEMPRE fora da main thread:
            // `add_child` faz `send_user_message(...) + rx.recv()`. Dentro do `setup`
            // estamos na main thread, e o `rx.recv()` nunca é atendido → o app TRAVA ao
            // iniciar. `std::thread::spawn` roda fora da main → o event loop atende.
            let opener = app_handle.clone();
            std::thread::spawn(move || {
                let st = opener.state::<AppState>();
                let to_open = st.accounts.lock().unwrap().clone();
                for acc in to_open.iter().filter(|a| a.enabled) {
                    if let Err(e) = create_or_focus_account_window(&opener, acc) {
                        log_line(&opener, &format!("create webview erro: {}", e));
                    }
                }
                if let Some(first) = to_open.iter().find(|a| a.enabled) {
                    *st.active_account.lock().unwrap() = first.id.clone();
                }
                log_line(&opener, "webviews iniciais criados");
                layout_account_webviews(&opener);

                // diagnóstico: NEXORA_TEST_NOTIFY=1 injeta uma notificação "real" na
                // página 10s após abrir, exercitando o canal shim → título → Rust.
                if std::env::var("NEXORA_TEST_NOTIFY").ok().as_deref() == Some("1") {
                    let t = opener.clone();
                    let ids: Vec<String> = to_open
                        .iter()
                        .filter(|a| a.enabled)
                        .map(|a| a.id.clone())
                        .collect();
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_secs(10));
                        for id in ids {
                            if let Some(win) = t.get_webview(&window_label_for_id(&t, &id)) {
                                let _ = win.eval(
                                    "try{new Notification('Contato Teste',{body:'Estou bem sim, e você?'});}catch(e){}",
                                );
                                log_line(&t, &format!("test notify (pagina) conta={id}"));
                            }
                        }
                    });
                }
            });

            // OTA: uma verificação por inicialização (não bloqueia o startup).
            schedule_update_check(&app_handle);

            Ok(())
        })
        .on_window_event(|window, event| {
            match event {
                // fechar→bandeja
                WindowEvent::CloseRequested { api, .. } => {
                    if window.label() == "main" {
                        let st = window.app_handle().state::<AppState>();
                        let (close_to_tray, tray) = {
                            let s = st.settings.lock().unwrap();
                            (s.close_to_tray, s.tray_enabled)
                        };
                        if close_to_tray && tray {
                            api.prevent_close();
                            let _ = window.hide();
                        }
                    }
                }
                // reposiciona os webviews de conta na mesma janela ao redimensionar
                WindowEvent::Resized(_) => {
                    if window.label() == "main" {
                        layout_account_webviews(window.app_handle());
                    }
                }
                // reposiciona os webviews de conta na mesma janela ao mudar DPI
                WindowEvent::ScaleFactorChanged { .. } => {
                    if window.label() == "main" {
                        layout_account_webviews(window.app_handle());
                    }
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            app_version,
            check_update,
            install_update,
            restart_app,
            list_accounts,
            add_account,
            remove_account,
            delete_account_profile,
            rename_account,
            reorder_accounts,
            set_account_color,
            set_account_avatar,
            read_clipboard_image,
            nexora_paste_log,
            capture_account_avatar,
            set_account_notifications,
            set_account_enabled,
            set_account_custom,
            set_account_zoom,
            switch_account,
            reload_account,
            open_devtools,
            set_mute,
            get_settings,
            set_setting,
            set_settings,
            recovery_stats,
            recovery_list,
            recovery_export,
            recovery_clear,
            recovery_cleanup,
            set_autostart,
            is_autostart,
            open_data_folder,
            open_external_url,
            notify,
            set_webviews_visible,
            set_sidebar_collapsed,
            list_themes,
            install_theme,
            apply_theme_zip,
            remove_theme,
            rename_theme,
            clear_custom_css,
            export_backup,
            import_backup,
            get_custom_html,
            set_custom_html,
            reload_all_accounts,
            refresh_account_styles,
            list_quick_replies,
            add_quick_reply,
            remove_quick_reply,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Nexora");
}

// ---------------------------------------------------------------- tema
fn apply_theme(app: &AppHandle, theme: &str) {
    use tauri::Theme;
    let t = match theme {
        "dark" => Some(Theme::Dark),
        "light" => Some(Theme::Light),
        _ => None, // auto: deixa o sistema decidir
    };
    if let Some(win) = main_window(app) {
        let _ = win.set_theme(t);
    }
    // barra de título escura no Windows acompanha o tema automaticamente.
    let _ = app.emit("theme-changed", theme);
}

// ---------------------------------------------------------------- Windows nativo
#[cfg(windows)]
fn set_app_user_model_id(app_id: &str) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    // chamada via windows-sys não necessária: Tauri já define o identifier;
    // reforçamos explicitamente para toasts/agrupamento da taskbar.
    let wide: Vec<u16> = OsStr::new(app_id)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    // SAFETY: ponteiro válido para string wide terminada em NUL; só no Windows.
    #[link(name = "shell32")]
    extern "system" {
        fn SetCurrentProcessExplicitAppUserModelID(app_id: *const u16) -> i32;
    }
    unsafe {
        let _ = SetCurrentProcessExplicitAppUserModelID(wide.as_ptr());
    }
}

/// Registra o AppUserModelID no HKCU. Um app Win32 **não empacotado** (MSIX) só
/// consegue mostrar toasts se o AUMID estiver registrado; sem isso o
/// `CreateToastNotifierWithId` falha silenciosamente e nenhum toast aparece.
#[cfg(windows)]
fn register_app_user_model_id() {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let path = format!(r"Software\Classes\AppUserModelId\{APP_ID}");
    if let Ok((key, _)) = hkcu.create_subkey(&path) {
        let _ = key.set_value("DisplayName", &APP_NAME);
        let _ = key.set_value("IconBackgroundColor", &"0");
    }
}
