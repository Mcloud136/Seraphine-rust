#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod automation;
mod window_fix;

use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, LogicalSize, Manager, State};

use seraphine_core::aram::AramData;
use seraphine_core::catalog::{asset_data_url, Catalog};
use seraphine_core::live::LiveClient;
use seraphine_core::opgg::OpggService;
use seraphine_core::writes::WriteService;
use seraphine_core::{
    career, AppConfig, AppPaths, ConfigStore, CoreError, SessionManager, SessionStatus,
};
use seraphine_platform::{list_league_client_pids, read_process_command_line};

pub(crate) struct AppState {
    paths: AppPaths,
    pub(crate) config: ConfigStore,
    pub(crate) session: Arc<SessionManager>,
    catalog: tokio::sync::RwLock<Catalog>,
    aram: tokio::sync::RwLock<AramData>,
    opgg: tokio::sync::RwLock<OpggService>,
    live: LiveClient,
    pub(crate) writes: WriteService,
    pub(crate) automation: Mutex<automation::AutomationState>,
    pub(crate) automation_lock: tokio::sync::Mutex<()>,
    assets: tokio::sync::Mutex<HashMap<String, String>>,
    asset_failures: tokio::sync::Mutex<HashMap<String, Instant>>,
    close_to_tray: AtomicBool,
    /// Coordinates the "flush the settings before closing" handshake.
    close_flush: CloseFlush,
    reconnect_running: AtomicBool,
    ready_check_running: AtomicBool,
    ready_check_handled: AtomicBool,
    play_again_running: AtomicBool,
    play_again_handled: AtomicBool,
    pre_end_running: AtomicBool,
    catalog_refreshing: AtomicBool,
}

/// Two-pass close handshake. The first `CloseRequested` asks the web view to
/// write its pending settings; the second one (after the acknowledgement or the
/// timeout) performs the real close or tray hide.
#[derive(Default)]
struct CloseFlush {
    /// A handshake is running.
    waiting: AtomicBool,
    /// The frontend acknowledged, or the timeout fired.
    flushed: AtomicBool,
    /// Invalidates timeouts that belong to an older handshake.
    generation: std::sync::atomic::AtomicU64,
}

fn detail(error: impl std::fmt::Display) -> String {
    error.to_string()
}

struct FileLogger {
    file: Mutex<std::fs::File>,
}

/// Set only while the panic hook logs, so that path can use `try_lock`.
static PANIC_LOGGING: AtomicBool = AtomicBool::new(false);

impl log::Log for FileLogger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= log::max_level()
    }

    fn log(&self, record: &log::Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        // Normal operation takes the blocking lock, so concurrent lines are
        // never dropped. The panic hook uses `try_lock`: a panic raised while
        // the file mutex is held would otherwise deadlock, and losing one line
        // is far better than a frozen process.
        let mut file = if PANIC_LOGGING.load(Ordering::SeqCst) {
            match self.file.try_lock() {
                Ok(file) => file,
                Err(_) => return,
            }
        } else {
            match self.file.lock() {
                Ok(file) => file,
                Err(_) => return,
            }
        };
        let _ = writeln!(
            file,
            "{} [{}] {}: {}",
            humantime::format_rfc3339(std::time::SystemTime::now()),
            record.level(),
            record.target(),
            record.args()
        );
        let _ = file.flush();
    }

    fn flush(&self) {}
}

fn log_level_filter(level: i64) -> log::LevelFilter {
    if level <= 10 {
        log::LevelFilter::Debug
    } else if level <= 20 {
        log::LevelFilter::Info
    } else {
        log::LevelFilter::Warn
    }
}

/// Startup diagnostics are written at warn level on purpose: the shipped
/// default log level is 40 (warn), so info-level notes would never reach the
/// log file on the very machine that needs them.
fn startup_log(message: impl AsRef<str>) {
    log::warn!("[startup] {}", message.as_ref());
}

/// Last-resort feedback when the application cannot open a window: a process
/// that stays alive without a window tells the user nothing at all.
#[cfg(windows)]
fn show_native_message(message: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
    let text: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
    let title: Vec<u16> = "Seraphine 启动失败"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    // SAFETY: both buffers are NUL terminated and outlive the call.
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_ICONERROR | MB_OK,
        );
    }
}

#[cfg(not(windows))]
fn show_native_message(message: &str) {
    eprintln!("{message}");
}

/// Yes/No dialog; `true` when the user picked "是".
#[cfg(windows)]
fn show_native_question(message: &str) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        MessageBoxW, IDYES, MB_ICONWARNING, MB_YESNO,
    };
    let text: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
    let title: Vec<u16> = "Seraphine"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    // SAFETY: both buffers are NUL terminated and outlive the call.
    let answer = unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_ICONWARNING | MB_YESNO,
        )
    };
    answer == IDYES
}

#[cfg(not(windows))]
fn show_native_question(message: &str) -> bool {
    eprintln!("{message}");
    false
}

/// Opens a URL in the default browser; failures are ignored on purpose.
#[cfg(windows)]
fn open_url(url: &str) {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let file: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();
    let verb: Vec<u16> = "open".encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: both buffers are NUL terminated; the remaining arguments are
    // optional and may be null.
    unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL as i32,
        );
    }
}

#[cfg(not(windows))]
fn open_url(url: &str) {
    eprintln!("{url}");
}

/// Official download page for the WebView2 runtime (the Evergreen standalone
/// installer is offered there for x86/x64/ARM64).
const WEBVIEW2_DOWNLOAD_URL: &str = "https://developer.microsoft.com/microsoft-edge/webview2/";

/// What one detection path found.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Webview2Probe {
    /// A version string was reported.
    Version(String),
    /// The path ran and reported that nothing is installed.
    NotInstalled,
    /// The path could not answer (error, timeout, missing loader).
    Unavailable,
}

/// The combined verdict. `Unknown` must never block start-up: a fixed runtime,
/// a policy-stripped registry or a transient loader failure would otherwise
/// kick out users who do have a runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Webview2State {
    Present(String),
    Missing,
    Unknown,
}

fn usable_version(version: &str) -> Option<&str> {
    let version = version.trim();
    (!version.is_empty() && version != "0.0.0.0").then_some(version)
}

/// Combines the two detection paths. A usable version from either wins; an
/// explicit "not installed" or a blank / `0.0.0.0` version means the runtime
/// is missing; anything else is unknown and must not stop the application.
fn webview2_state(api: Webview2Probe, registry: Webview2Probe) -> Webview2State {
    for probe in [&api, &registry] {
        if let Webview2Probe::Version(version) = probe {
            if let Some(version) = usable_version(version) {
                return Webview2State::Present(version.to_string());
            }
        }
    }
    if matches!(api, Webview2Probe::NotInstalled) || matches!(registry, Webview2Probe::NotInstalled)
    {
        return Webview2State::Missing;
    }
    for probe in [&api, &registry] {
        if let Webview2Probe::Version(version) = probe {
            if usable_version(version).is_none() {
                return Webview2State::Missing;
            }
        }
    }
    Webview2State::Unknown
}

/// The authoritative loader API, run on its own thread so a hung loader can
/// never block start-up. Two seconds is far longer than a healthy call needs.
#[cfg(windows)]
fn webview2_probe_from_api() -> Webview2Probe {
    use webview2_com::Microsoft::Web::WebView2::Win32::GetAvailableCoreWebView2BrowserVersionString;
    use windows_core::{PCWSTR, PWSTR};

    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut version = PWSTR::null();
        // SAFETY: both arguments are valid for the call; the returned buffer
        // is owned by the thread and released below.
        let outcome =
            unsafe { GetAvailableCoreWebView2BrowserVersionString(PCWSTR::null(), &mut version) };
        if outcome.is_err() {
            let _ = sender.send(Webview2Probe::Unavailable);
            return;
        }
        if version.is_null() {
            // The API ran and reported that nothing is installed.
            let _ = sender.send(Webview2Probe::NotInstalled);
            return;
        }
        let pointer = version.as_ptr();
        let mut length = 0usize;
        // SAFETY: the API returns a NUL terminated wide string.
        while unsafe { *pointer.add(length) } != 0 {
            length += 1;
        }
        let text = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(pointer, length) });
        // SAFETY: the buffer came from the loader API, which allocates it with
        // CoTaskMemAlloc.
        unsafe {
            windows_sys::Win32::System::Com::CoTaskMemFree(pointer as *const _);
        }
        let _ = sender.send(Webview2Probe::Version(text.trim().to_string()));
    });
    receiver
        .recv_timeout(std::time::Duration::from_secs(2))
        .unwrap_or(Webview2Probe::Unavailable)
}

#[cfg(not(windows))]
fn webview2_probe_from_api() -> Webview2Probe {
    Webview2Probe::Version("not applicable".to_string())
}

/// `pv` of one EdgeUpdate client key: absent key means "not installed", a
/// read error means the path could not answer.
#[cfg(windows)]
fn webview2_registry_pv(
    root: windows_sys::Win32::System::Registry::HKEY,
    subkey: &str,
) -> Webview2Probe {
    use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, KEY_READ,
    };

    let subkey: Vec<u16> = subkey.encode_utf16().chain(std::iter::once(0)).collect();
    let value: Vec<u16> = "pv".encode_utf16().chain(std::iter::once(0)).collect();
    let mut key: windows_sys::Win32::System::Registry::HKEY = std::ptr::null_mut();
    // SAFETY: the buffers are NUL terminated and outlive the calls.
    let opened = unsafe { RegOpenKeyExW(root, subkey.as_ptr(), 0, KEY_READ, &mut key) };
    if opened == ERROR_FILE_NOT_FOUND {
        // Microsoft documents a missing key as "runtime not installed".
        return Webview2Probe::NotInstalled;
    }
    if opened != ERROR_SUCCESS {
        return Webview2Probe::Unavailable;
    }
    let mut buffer = [0u16; 64];
    let mut size = (buffer.len() * 2) as u32;
    let mut kind: u32 = 0;
    // SAFETY: `size` describes `buffer`, which is valid for the call.
    let queried = unsafe {
        RegQueryValueExW(
            key,
            value.as_ptr(),
            std::ptr::null_mut(),
            &mut kind,
            buffer.as_mut_ptr() as *mut u8,
            &mut size,
        )
    };
    unsafe { RegCloseKey(key) };
    if queried == ERROR_FILE_NOT_FOUND {
        return Webview2Probe::NotInstalled;
    }
    if queried != ERROR_SUCCESS {
        return Webview2Probe::Unavailable;
    }
    let length = (size as usize / 2).saturating_sub(1).min(buffer.len());
    Webview2Probe::Version(
        String::from_utf16_lossy(&buffer[..length])
            .trim()
            .to_string(),
    )
}

/// Registry fallback, using the locations Microsoft documents for 64-bit
/// Windows (plus the 32-bit HKLM path for completeness). A usable version
/// anywhere wins; otherwise the most definite answer is kept.
#[cfg(windows)]
fn webview2_probe_from_registry() -> Webview2Probe {
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

    const GUID: &str = "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
    let candidates = [
        (
            HKEY_LOCAL_MACHINE,
            format!("SOFTWARE\\WOW6432Node\\Microsoft\\EdgeUpdate\\Clients\\{GUID}"),
        ),
        (
            HKEY_LOCAL_MACHINE,
            format!("SOFTWARE\\Microsoft\\EdgeUpdate\\Clients\\{GUID}"),
        ),
        (
            HKEY_CURRENT_USER,
            format!("Software\\Microsoft\\EdgeUpdate\\Clients\\{GUID}"),
        ),
    ];
    let mut best = Webview2Probe::Unavailable;
    for (root, subkey) in candidates {
        match webview2_registry_pv(root, &subkey) {
            Webview2Probe::Version(version) if usable_version(&version).is_some() => {
                return Webview2Probe::Version(version);
            }
            Webview2Probe::NotInstalled => best = Webview2Probe::NotInstalled,
            _ => {}
        }
    }
    best
}

#[cfg(not(windows))]
fn webview2_probe_from_registry() -> Webview2Probe {
    Webview2Probe::Unavailable
}

/// The combined detection verdict.
fn webview2_runtime_state() -> Webview2State {
    webview2_state(webview2_probe_from_api(), webview2_probe_from_registry())
}

/// Tells the user the runtime is missing, optionally opens the download page,
/// and exits non-zero — never a silent start without a window.
fn prompt_missing_webview2() -> ! {
    startup_log(format!(
        "webview2 runtime missing and the window could not be created (download page: {WEBVIEW2_DOWNLOAD_URL})"
    ));
    let message = format!(
        "未检测到 Microsoft Edge WebView2 运行时。\n\n本应用需要它才能显示界面。\n\n点击“是”打开下载页面，或手动前往：\n{WEBVIEW2_DOWNLOAD_URL}\n\n日志：{}",
        log_path()
    );
    if show_native_question(&message) {
        open_url(WEBVIEW2_DOWNLOAD_URL);
    }
    log::error!("[startup] webview2 runtime missing; exiting");
    std::process::exit(2);
}

/// Reports an unrecoverable start-up failure visibly and exits non-zero.
fn fatal(message: impl AsRef<str>) -> ! {
    let message = message.as_ref();
    log::error!("[startup] fatal: {message}");
    show_native_message(&format!(
        "{message}\n\n详细信息请查看日志：%LOCALAPPDATA%\\Seraphine\\app\\log\\seraphine.log"
    ));
    std::process::exit(1);
}

/// Log file path, published for the panic hook and the failure message box.
static LOG_PATH: std::sync::OnceLock<String> = std::sync::OnceLock::new();

fn log_path() -> &'static str {
    LOG_PATH
        .get()
        .map(String::as_str)
        .unwrap_or("seraphine.log")
}

fn init_logger(paths: &AppPaths, level: i64) {
    let _ = paths.ensure();
    let path = paths.log_dir().join("seraphine.log");
    let _ = LOG_PATH.set(path.display().to_string());
    if std::fs::metadata(&path).is_ok_and(|metadata| metadata.len() > 5 * 1024 * 1024) {
        let _ = std::fs::rename(&path, paths.log_dir().join("seraphine.log.1"));
    }
    let Ok(file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    else {
        return;
    };
    let logger = FileLogger {
        file: Mutex::new(file),
    };
    let logger: &'static FileLogger = Box::leak(Box::new(logger));
    if log::set_logger(logger).is_ok() {
        log::set_max_level(log_level_filter(level));
    }
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        // The logger never blocks (see `FileLogger`), so a panic raised while
        // the file mutex is held cannot deadlock the hook; the line is flushed
        // before the dialog opens.
        PANIC_LOGGING.store(true, Ordering::SeqCst);
        log::error!("panic: {info}");
        PANIC_LOGGING.store(false, Ordering::SeqCst);
        default_hook(info);
        // A panic on another machine must not be invisible: say what happened
        // and where the log is.
        show_native_message(&format!(
            "Seraphine 启动失败（内部错误）。

日志：{}

请把该日志文件发回以定位问题。",
            log_path()
        ));
    }));
}

fn parse_window_size(value: &str) -> Option<(f64, f64)> {
    let (width, height) = value.split_once(',')?;
    let width = width.trim().parse::<f64>().ok()?;
    let height = height.trim().parse::<f64>().ok()?;
    (width >= 640.0 && height >= 480.0).then_some((width, height))
}

fn window_size_value(scale: f64, width: u32, height: u32) -> Value {
    let width = (width as f64 / scale).round() as u32;
    let height = (height as f64 / scale).round() as u32;
    json!({ "personalization": { "windowSize": format!("{width}, {height}") } })
}

fn persist_window_size(handle: tauri::AppHandle, scale: f64, width: u32, height: u32) {
    let patch = window_size_value(scale, width, height);
    tauri::async_runtime::spawn(async move {
        let state = handle.state::<AppState>();
        let _ = state.config.patch(patch).await;
    });
}

/// True when the current process carries an elevated (administrator) token.
///
/// The PE manifest requests `requireAdministrator`, so Windows elevates the
/// process before any of this runs; the probe only feeds the startup log so a
/// field report can tell an elevated launch from a standard one.
#[cfg(windows)]
fn is_elevated() -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::Security::{
        GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    // SAFETY: the token handle is closed on every path after a successful
    // OpenProcessToken; the struct and its size describe the same buffer.
    unsafe {
        let mut token = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION {
            TokenIsElevated: 0,
        };
        let mut size = std::mem::size_of::<TOKEN_ELEVATION>() as u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            &mut elevation as *mut _ as *mut core::ffi::c_void,
            size,
            &mut size,
        );
        CloseHandle(token);
        ok != 0 && elevation.TokenIsElevated != 0
    }
}

#[cfg(not(windows))]
fn is_elevated() -> bool {
    false
}

/// Last-resort elevation: when the PE manifest was rewritten or stripped (seen
/// in the field on a build whose embedded manifest was rejected by Windows),
/// a standard-user process still re-launches itself through the `runas` verb.
/// The elevated child inherits the full command line, so the single-instance
/// plugin keeps one window and the original standard process exits.
#[cfg(windows)]
fn relaunch_elevated() -> bool {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let operation: Vec<u16> = "runas".encode_utf16().chain(std::iter::once(0)).collect();
    let file: Vec<u16> = exe
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    // SAFETY: both buffers are NUL terminated and outlive the call; the
    // working directory and show-state arguments are optional.
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            operation.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    result as isize > 32
}

#[cfg(not(windows))]
fn relaunch_elevated() -> bool {
    false
}

/// Canvas colour of the active skin, used as the window/webview background so
/// the window is not white between creation and the first page paint.
/// `None` keeps the transparent/Mica path for the future "no skin" mode.
fn skin_window_color(config: &AppConfig) -> Option<tauri::window::Color> {
    if config.theme.skin.eq_ignore_ascii_case("none") {
        return None;
    }
    let (r, g, b) = match config.theme.skin.to_ascii_lowercase().as_str() {
        "grok" => (0xF6, 0xF2, 0xEA),
        "bat" => (0x14, 0x11, 0x1F),
        // An unknown value falls back to the default skin (bat).
        _ => (0x14, 0x11, 0x1F),
    };
    Some(tauri::window::Color(r, g, b, 0xFF))
}

/// Canvas colour for a window created at start-up.
///
/// `config` is the snapshot taken before the builder exists, so the window
/// never depends on a lock another thread may hold: `ConfigStore::peek` is a
/// `try_read` and silently yields `None` while a writer holds the lock, which
/// would leave the window white for the whole cold start.
///
/// A configuration that could not be read falls back to the default bat
/// canvas colour — a window that cannot know its skin must still not start
/// white. `skin == "none"` still returns `None`, keeping the transparent path.
fn startup_window_color(config: Option<&AppConfig>) -> Option<tauri::window::Color> {
    match config {
        Some(config) => skin_window_color(config),
        None => Some(tauri::window::Color(0x14, 0x11, 0x1F, 0xFF)),
    }
}

/// Copies the bundled theme artwork into the state directory when the local
/// cache does not have it yet.
///
/// A fresh install has no cache, so without this the sidebar and the home page
/// would fall back to the procedural placeholder. A file already in the cache
/// is replaced when the bundled copy differs in size or is newer, so an upgrade
/// ships its re-encoded artwork without a manual cache wipe; identical files
/// are left alone and running it again is a no-op. The caller must only invoke this while
/// 「主题立绘」 is on: a disabled theme must not touch the resource directory.
///
/// Every step is best effort: a missing resource directory, a read-only target,
/// an over-long path or a full disk only produces a log line, never a panic and
/// never a blocked start-up.
fn seed_theme_assets(app: &tauri::AppHandle, state_root: &std::path::Path) {
    let source = match app
        .path()
        .resolve("theme-assets", tauri::path::BaseDirectory::Resource)
    {
        Ok(path) => path,
        Err(error) => {
            startup_log(format!(
                "bundled artwork: resource path unresolved ({error})"
            ));
            return;
        }
    };
    startup_log(format!("bundled artwork: {}", source.display()));
    if !source.is_dir() {
        startup_log("bundled artwork: resource directory missing, nothing to seed");
        return;
    }
    let target = state_root.join("theme-assets");
    let mut report = SeedReport::default();
    copy_missing(&source, &target, &mut report);
    prune_stale(&source, &target, &mut report);
    startup_log(format!(
        "artwork seeding: {} copied, {} present, {} pruned, {} failed{}",
        report.copied,
        report.skipped,
        report.pruned,
        report.failed,
        if report.first_error.is_empty() {
            String::new()
        } else {
            format!(" (first error: {})", report.first_error)
        }
    ));
}

#[derive(Default)]
struct SeedReport {
    copied: usize,
    skipped: usize,
    pruned: usize,
    failed: usize,
    first_error: String,
}

/// Removes cached files the bundle no longer ships, so an upgrade that drops a
/// skin or re-encodes the artwork does not keep the superseded payload around.
///
/// Guarded: nothing is removed unless the bundle carries at least one curated
/// skin, because an incomplete bundle (a checkout with only `.gitkeep`) must
/// never wipe the artwork a user already has.
fn prune_stale(
    bundle: &std::path::Path,
    cache: &std::path::Path,
    report: &mut SeedReport,
) {
    let has_skin = std::fs::read_dir(bundle.join("skins"))
        .map(|entries| {
            entries
                .flatten()
                .any(|entry| entry.path().join("manifest.json").is_file())
        })
        .unwrap_or(false);
    if !has_skin {
        return;
    }
    prune_walk(bundle, cache, cache, report);
}

fn prune_walk(
    bundle: &std::path::Path,
    cache: &std::path::Path,
    dir: &std::path::Path,
    report: &mut SeedReport,
) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        // `symlink_metadata` never follows a link, so a planted symlink is
        // treated as a plain entry and the file is unlinked, not its target.
        let Ok(kind) = std::fs::symlink_metadata(entry.path()).map(|meta| meta.file_type())
        else {
            continue;
        };
        let path = entry.path();
        let Ok(rel) = path.strip_prefix(cache) else {
            continue;
        };
        let bundled = bundle.join(rel);
        if kind.is_dir() {
            prune_walk(bundle, cache, &path, report);
            if !bundled.exists() && std::fs::remove_dir(&path).is_ok() {
                report.pruned += 1;
            }
        } else if kind.is_file() && !bundled.exists() && std::fs::remove_file(&path).is_ok() {
            report.pruned += 1;
        }
    }
}

fn copy_missing(source: &std::path::Path, target: &std::path::Path, report: &mut SeedReport) {
    let Ok(entries) = std::fs::read_dir(source) else {
        report.failed += 1;
        if report.first_error.is_empty() {
            report.first_error = format!("cannot read {}", source.display());
        }
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        // `symlink_metadata` never follows a link, so a dangling symlink in the
        // bundle cannot make us write through it.
        let Ok(kind) = std::fs::symlink_metadata(entry.path()).map(|meta| meta.file_type()) else {
            continue;
        };
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let destination = target.join(&name);
        if kind.is_dir() {
            copy_missing(&entry.path(), &destination, report);
        } else if kind.is_file() {
            let source_meta = std::fs::metadata(entry.path()).ok();
            if let Ok(existing) = std::fs::metadata(&destination) {
                let same_size = source_meta
                    .as_ref()
                    .map(|meta| meta.len() == existing.len())
                    .unwrap_or(false);
                let not_older = match (
                    existing.modified(),
                    source_meta.as_ref().and_then(|meta| meta.modified().ok()),
                ) {
                    (Ok(cached), Some(bundled)) => cached >= bundled,
                    // Without comparable timestamps keep the cached copy.
                    _ => true,
                };
                if same_size && not_older {
                    report.skipped += 1;
                    continue;
                }
            }
            if let Some(parent) = destination.parent() {
                if let Err(error) = std::fs::create_dir_all(parent) {
                    report.failed += 1;
                    if report.first_error.is_empty() {
                        report.first_error = format!("{}: {error}", parent.display());
                    }
                    continue;
                }
            }
            match std::fs::copy(entry.path(), &destination) {
                Ok(_) => report.copied += 1,
                Err(error) => {
                    report.failed += 1;
                    if report.first_error.is_empty() {
                        report.first_error = format!("{}: {error}", destination.display());
                    }
                }
            }
        }
    }
}

/// Applies the skin background to every webview window that already exists.
fn apply_skin_window_color(app: &tauri::AppHandle, config: &AppConfig) {
    let color = skin_window_color(config);
    for label in ["main", "opgg"] {
        if let Some(window) = app.get_webview_window(label) {
            let _ = window.set_background_color(color);
        }
    }
}

fn show_opgg_window(app: &tauri::AppHandle, always_on_top: bool) {
    if let Some(window) = app.get_webview_window("opgg") {
        let _ = window.set_always_on_top(always_on_top);
        let _ = window.show();
        return;
    }
    let color = {
        let snapshot = app
            .try_state::<AppState>()
            .and_then(|state| state.config.peek());
        startup_window_color(snapshot.as_ref())
    };
    let mut builder =
        tauri::WebviewWindowBuilder::new(app, "opgg", tauri::WebviewUrl::App("index.html".into()))
            .title("Seraphine · OP.GG")
            .inner_size(560.0, 800.0)
            .min_inner_size(360.0, 480.0)
            // Frameless like the main window: the popup paints its own 36px
            // drag strip, so the native titlebar does not break the skin.
            .decorations(false)
            .shadow(true)
            .always_on_top(always_on_top);
    if let Some(color) = color {
        builder = builder.background_color(color);
    }
    match builder.build() {
        Ok(window) => {
            let _ = window.show();
            let _ = window.set_focus();
        }
        Err(error) => log::warn!("failed to open OP.GG window: {error}"),
    }
}

fn hide_opgg_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("opgg") {
        let _ = window.hide();
    }
}

fn unix_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0)
}

fn unix_seconds() -> u64 {
    (unix_millis() / 1000) as u64
}

fn spawn_auto_reconnect(app: tauri::AppHandle) {
    if app
        .state::<AppState>()
        .reconnect_running
        .swap(true, Ordering::SeqCst)
    {
        return;
    }
    tauri::async_runtime::spawn(async move {
        loop {
            {
                let state = app.state::<AppState>();
                let config = state.config.snapshot().await;
                if !config.functions.enable_auto_reconnect
                    || !state.session.status().await.connected
                {
                    break;
                }
                let phase = state
                    .session
                    .lcu_get_fresh("/lol-gameflow/v1/gameflow-phase")
                    .await
                    .unwrap_or(Value::Null);
                if phase.as_str() != Some("Reconnect") {
                    break;
                }
                let operation_id = format!("auto-reconnect:{}", unix_millis());
                if let Err(error) = state
                    .writes
                    .execute(&operation_id, "POST", "/lol-gameflow/v1/reconnect", None)
                    .await
                {
                    log::warn!("auto reconnect failed: {error}");
                }
            }
            tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        }
        app.state::<AppState>()
            .reconnect_running
            .store(false, Ordering::SeqCst);
    });
}

const READY_CHECK_ACCEPT_MATCHMAKING: &str = "/lol-matchmaking/v1/ready-check/accept";
const READY_CHECK_ACCEPT_TEAM_BUILDER: &str =
    "/lol-lobby-team-builder/v1/ready-check/accept";

/// Team-builder queues (云顶之弈 and the other AFK-check queues) accept a ready
/// check through the team-builder plugin; classic queues use the matchmaking
/// plugin. The other endpoint stays as a fallback so a client-side routing
/// change never leaves the ready check unanswered.
fn ready_check_accept_paths(tft: bool) -> [&'static str; 2] {
    if tft {
        [
            READY_CHECK_ACCEPT_TEAM_BUILDER,
            READY_CHECK_ACCEPT_MATCHMAKING,
        ]
    } else {
        [
            READY_CHECK_ACCEPT_MATCHMAKING,
            READY_CHECK_ACCEPT_TEAM_BUILDER,
        ]
    }
}

fn is_tft_session(session: &Value) -> bool {
    let Some(queue) = session.pointer("/gameData/queue") else {
        return false;
    };
    let field = |key: &str| queue.get(key).and_then(Value::as_str).unwrap_or_default();
    field("gameMode").eq_ignore_ascii_case("TFT")
        || field("type").to_ascii_uppercase().contains("TFT")
}

fn ready_check_enabled(state: &AppState) -> bool {
    state
        .config
        .peek()
        .map(|config| config.functions.enable_auto_accept_matching)
        .unwrap_or(true)
}

fn trigger_ready_check_accept(handle: &tauri::AppHandle, epoch: u64, seq: u64) {
    let state = handle.state::<AppState>();
    if !ready_check_enabled(&state) {
        return;
    }
    if state.ready_check_running.swap(true, Ordering::SeqCst) {
        return;
    }
    if state.ready_check_handled.swap(true, Ordering::SeqCst) {
        state.ready_check_running.store(false, Ordering::SeqCst);
        return;
    }
    let app = handle.clone();
    tauri::async_runtime::spawn(async move {
        auto_accept_ready_check(app, epoch, seq).await;
    });
}

async fn auto_accept_ready_check(app: tauri::AppHandle, epoch: u64, seq: u64) {
    let state = app.state::<AppState>();
    let config = state.config.snapshot().await;
    if !config.functions.enable_auto_accept_matching {
        state.ready_check_handled.store(false, Ordering::SeqCst);
        state.ready_check_running.store(false, Ordering::SeqCst);
        return;
    }
    if config.functions.auto_accept_matching_delay > 0 {
        tokio::time::sleep(std::time::Duration::from_secs(
            config.functions.auto_accept_matching_delay,
        ))
        .await;
    }
    let phase = state
        .session
        .lcu_get_fresh("/lol-gameflow/v1/gameflow-phase")
        .await
        .unwrap_or(Value::Null);
    if phase.as_str() != Some("ReadyCheck") {
        state.ready_check_handled.store(false, Ordering::SeqCst);
        state.ready_check_running.store(false, Ordering::SeqCst);
        return;
    }
    let tft = state
        .session
        .lcu_get_fresh("/lol-gameflow/v1/session")
        .await
        .ok()
        .is_some_and(|session| is_tft_session(&session));
    let paths = ready_check_accept_paths(tft);
    let mut last_error = None;
    for round in 0..3u32 {
        for path in paths {
            let tag = if path == READY_CHECK_ACCEPT_TEAM_BUILDER {
                "team-builder"
            } else {
                "matchmaking"
            };
            let operation_id =
                format!("ready-check-{tag}:{epoch}:{seq}:{round}:{}", unix_millis());
            match state
                .writes
                .execute(&operation_id, "POST", path, None)
                .await
            {
                Ok(_) => {
                    log::info!("auto accepted match ({tag})");
                    state.ready_check_running.store(false, Ordering::SeqCst);
                    return;
                }
                Err(error) => {
                    last_error = Some(error);
                    let phase = state
                        .session
                        .lcu_get_fresh("/lol-gameflow/v1/gameflow-phase")
                        .await
                        .unwrap_or(Value::Null);
                    if phase.as_str() != Some("ReadyCheck") {
                        log::info!("auto accept skipped: ready check already resolved");
                        state.ready_check_handled.store(false, Ordering::SeqCst);
                        state.ready_check_running.store(false, Ordering::SeqCst);
                        return;
                    }
                }
            }
        }
        if round < 2 {
            tokio::time::sleep(std::time::Duration::from_millis(400)).await;
        }
    }
    if let Some(error) = last_error {
        log::warn!("auto accept failed: {error}");
    }
    // The ready check may still be open (for example the client was not
    // ready to accept yet); let the 1-second fallback poll try again.
    state.ready_check_handled.store(false, Ordering::SeqCst);
    state.ready_check_running.store(false, Ordering::SeqCst);
}

const PRE_END_CURRENT_EVENT: &str = "/lol-pre-end-of-game/v1/currentSequenceEvent";
const PRE_END_COMPLETE_PREFIX: &str = "/lol-pre-end-of-game/v1/complete/";
/// A client that stops responding must not keep the completion loop running
/// forever; after this many consecutive failures the 1-second fallback poll
/// starts a fresh attempt.
const PRE_END_MAX_FAILURES: u32 = 5;

/// The post-game progression screens (honor vote and the level-up / mission /
/// ranked celebrations) only advance when the client UI calls
/// `POST /lol-pre-end-of-game/v1/complete/{name}` for the active event. Doing
/// that for the user turns the post-game screens straight into the settled
/// `EndOfGame` phase, where the automatic play-again switch can take over.
fn trigger_pre_end_advance(handle: &tauri::AppHandle) {
    let state = handle.state::<AppState>();
    if !auto_play_again_enabled(&state) {
        return;
    }
    if state.pre_end_running.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = handle.clone();
    tauri::async_runtime::spawn(async move {
        advance_pre_end_sequence(app).await;
    });
}

async fn advance_pre_end_sequence(app: tauri::AppHandle) {
    let state = app.state::<AppState>();
    let mut failures = 0u32;
    let mut last_completed: Option<(String, Instant)> = None;
    loop {
        if !auto_play_again_enabled(&state) {
            break;
        }
        let phase = state
            .session
            .lcu_get_fresh("/lol-gameflow/v1/gameflow-phase")
            .await
            .unwrap_or(Value::Null);
        if phase.as_str() != Some("PreEndOfGame") {
            break;
        }
        let current = state
            .session
            .lcu_get_optional(PRE_END_CURRENT_EVENT)
            .await
            .ok()
            .flatten()
            .and_then(|value| value.get("name").and_then(Value::as_str).map(str::to_string));
        let Some(name) = current.filter(|name| !name.is_empty()) else {
            failures += 1;
            if failures >= PRE_END_MAX_FAILURES {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(250)).await;
            continue;
        };
        if let Some((last_name, completed_at)) = &last_completed {
            // The next sequence event is published a beat after the previous
            // one completes; do not re-POST the same name within 2 seconds
            // (a duplicate complete is a harmless 204, but needless writes
            // must not pile up while the client switches screens).
            if last_name == &name && completed_at.elapsed() < std::time::Duration::from_secs(2) {
                tokio::time::sleep(std::time::Duration::from_millis(200)).await;
                continue;
            }
        }
        let operation_id = format!("pre-end-complete:{name}:{}", unix_millis());
        let path = format!("{PRE_END_COMPLETE_PREFIX}{name}");
        match state
            .writes
            .execute(&operation_id, "POST", &path, None)
            .await
        {
            Ok(_) => {
                log::info!("auto completed post-game sequence: {name}");
                failures = 0;
                last_completed = Some((name, Instant::now()));
                tokio::time::sleep(std::time::Duration::from_millis(150)).await;
            }
            Err(error) => {
                failures += 1;
                log::warn!("auto complete post-game sequence {name} failed: {error}");
                if failures >= PRE_END_MAX_FAILURES {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(300)).await;
            }
        }
    }
    state.pre_end_running.store(false, Ordering::SeqCst);
}

fn auto_play_again_enabled(state: &AppState) -> bool {
    state
        .config
        .peek()
        .map(|config| config.functions.enable_auto_play_again)
        .unwrap_or(true)
}

fn trigger_auto_play_again(handle: &tauri::AppHandle, epoch: u64, seq: u64) {
    let state = handle.state::<AppState>();
    if !auto_play_again_enabled(&state) {
        return;
    }
    if state.play_again_running.swap(true, Ordering::SeqCst) {
        return;
    }
    if state.play_again_handled.swap(true, Ordering::SeqCst) {
        state.play_again_running.store(false, Ordering::SeqCst);
        return;
    }
    let app = handle.clone();
    tauri::async_runtime::spawn(async move {
        auto_play_again(app, epoch, seq).await;
    });
}

async fn auto_play_again(app: tauri::AppHandle, epoch: u64, seq: u64) {
    let state = app.state::<AppState>();
    let config = state.config.snapshot().await;
    if !config.functions.enable_auto_play_again {
        state.play_again_handled.store(false, Ordering::SeqCst);
        state.play_again_running.store(false, Ordering::SeqCst);
        return;
    }
    let mut last_error = None;
    for attempt in 0..6u32 {
        let phase = state
            .session
            .lcu_get_fresh("/lol-gameflow/v1/gameflow-phase")
            .await
            .unwrap_or(Value::Null);
        if !auto_play_again_phase(phase.as_str().unwrap_or_default()) {
            log::info!("auto play-again skipped: phase={phase:?}");
            state.play_again_handled.store(false, Ordering::SeqCst);
            break;
        }
        let operation_id = format!("play-again:{epoch}:{seq}:{attempt}:{}", unix_millis());
        match state
            .writes
            .execute(
                &operation_id,
                "POST",
                "/lol-lobby/v2/play-again",
                None,
            )
            .await
        {
            Ok(_) => {
                log::info!("auto play-again: returned to room");
                break;
            }
            Err(error) => {
                last_error = Some(error);
                let phase = state
                    .session
                    .lcu_get_fresh("/lol-gameflow/v1/gameflow-phase")
                    .await
                    .unwrap_or(Value::Null);
                if !auto_play_again_phase(phase.as_str().unwrap_or_default()) {
                    log::info!("auto play-again skipped: phase={phase:?}");
                    state.play_again_handled.store(false, Ordering::SeqCst);
                    break;
                }
                if attempt < 5 {
                    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                }
            }
        }
    }
    if let Some(error) = last_error {
        log::warn!("auto play-again failed: {error}");
    }
    state.play_again_running.store(false, Ordering::SeqCst);
}

#[tauri::command]
fn set_window_size(window: tauri::WebviewWindow, width: f64, height: f64) -> Result<(), String> {
    if width < 640.0 || height < 480.0 {
        return Err("window size must be at least 640x480".into());
    }
    window
        .set_size(LogicalSize::new(width, height))
        .map_err(detail)
}

#[tauri::command]
fn app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

#[tauri::command]
async fn config_get(state: State<'_, AppState>) -> Result<AppConfig, String> {
    Ok(state.config.snapshot().await)
}

#[tauri::command]
async fn config_patch(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    patch: Value,
) -> Result<AppConfig, String> {
    let config = state.config.patch(patch).await.map_err(detail)?;
    state
        .close_to_tray
        .store(config.general.enable_close_to_tray, Ordering::SeqCst);
    if let Some(window) = app.get_webview_window("opgg") {
        let _ = window.set_always_on_top(config.functions.enable_opgg_on_top);
        if !config.functions.auto_show_opgg {
            let _ = window.hide();
        }
    }
    apply_skin_window_color(&app, &config);
    if config.theme.show_art {
        seed_theme_assets(&app, &state.paths.state);
    }
    let _ = app.emit("config://changed", ());
    Ok(config)
}

/// The web view acknowledges the close handshake after it wrote everything.
#[tauri::command]
fn settings_flush_done(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
) -> Result<(), String> {
    if !state.close_flush.waiting.load(Ordering::SeqCst) {
        return Ok(());
    }
    state.close_flush.flushed.store(true, Ordering::SeqCst);
    // Re-run the close so the normal close / tray-hide path handles it.
    window.close().map_err(detail)
}

/// Restores the four settings groups to the shipped defaults. The settings
/// page asks for confirmation before calling this.
#[tauri::command]
async fn config_reset_defaults(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<AppConfig, String> {
    let config = state.config.reset_defaults().await.map_err(detail)?;
    state
        .close_to_tray
        .store(config.general.enable_close_to_tray, Ordering::SeqCst);
    apply_skin_window_color(&app, &config);
    let _ = app.emit("config://changed", ());
    Ok(config)
}

/// Reads a themed artwork file from the local cache directory.
///
/// The cache is filled by `rust/app/scripts/fetch-theme-assets.mjs`; the app
/// never downloads artwork itself. A missing file is reported as an error so
/// the web view can fall back to its abstract placeholder.
#[tauri::command]
async fn theme_asset(name: String, state: State<'_, AppState>) -> Result<String, String> {
    const MAX_THEME_ASSET_BYTES: u64 = 10 * 1024 * 1024;
    // Strict allowlist: lowercase letters, digits, dot, dash and underscore.
    // Anything else (path separators, drive letters, `..`) is rejected.
    if name.is_empty()
        || name.len() > 64
        || !name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '-' | '_'))
    {
        return Err("invalid theme asset name".into());
    }
    let extension = name.rsplit('.').next().unwrap_or_default();
    let mime = match extension {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        _ => return Err("unsupported theme asset type".into()),
    };
    let directory = state.paths.state.join("theme-assets");
    let path = directory.join(&name);
    // Second line of defence: the resolved path must stay inside the cache.
    let canonical_directory = std::fs::canonicalize(&directory)
        .map_err(|_| "theme asset cache is missing".to_string())?;
    let canonical_path =
        std::fs::canonicalize(&path).map_err(|_| "theme asset not cached".to_string())?;
    if !canonical_path.starts_with(&canonical_directory) {
        return Err("theme asset path escapes the cache".into());
    }
    let metadata =
        std::fs::metadata(&canonical_path).map_err(|_| "theme asset not cached".to_string())?;
    if metadata.len() > MAX_THEME_ASSET_BYTES {
        return Err("theme asset exceeds the size budget".into());
    }
    let bytes = std::fs::read(&canonical_path).map_err(|_| "theme asset not cached".to_string())?;
    Ok(seraphine_core::catalog::data_url(mime, &bytes))
}

/// One navigation item's artwork slots.
#[derive(serde::Serialize, Default, Clone)]
struct SidebarNavSlot {
    /// Character shown next to the label while the row is not selected.
    rest: Option<String>,
    /// Character that travels onto the row when it becomes selected.
    follower: Option<String>,
    /// Backdrop dedicated to this navigation item.
    background: Option<String>,
}

/// Sidebar artwork slots resolved from the local cache.
///
/// Two roots are consulted, both relative to `theme-assets/`:
///
/// * `skins/<skin>/manifest.json` — the curated set. When present it wins,
///   field by field, over everything else.
/// * `candidates/<skin>/<dir>/<file>` — the collected candidates, optionally
///   ordered by `candidates/manifest.json` (an array of `{ id, file, … }`).
///
/// Every path is verified against the files that really exist, so a stale
/// manifest can never point at a missing image.
#[derive(serde::Serialize, Default)]
#[serde(rename_all = "camelCase")]
struct SidebarAssetIndex {
    skin: String,
    /// `curated` | `manifest` | `scan` | `none`
    source: String,
    sidebar_background: Option<String>,
    backgrounds: Vec<String>,
    nav: HashMap<String, SidebarNavSlot>,
    shared: Vec<String>,
    /// Curated `home.hero` slot: the home page illustration when it is filled.
    hero: Option<String>,
    /// Curated `follower.idle` slot: the home page fallback before the hero.
    idle: Option<String>,
}

const SIDEBAR_NAV_IDS: [&str; 9] = [
    "home",
    "search",
    "gameinfo",
    "tft",
    "opgg",
    "functions",
    "auxiliary",
    "loot",
    "settings",
];

const SIDEBAR_BACKGROUND_DIRS: [&str; 5] =
    ["_backgrounds", "_background", "background", "_bg", "bg"];
const SIDEBAR_SHARED_DIRS: [&str; 3] = ["_shared", "shared", "_common"];

/// Folder names accepted for a navigation id, in priority order.
fn sidebar_nav_aliases(id: &str) -> &'static [&'static str] {
    match id {
        "home" => &["home"],
        "search" => &["search"],
        "gameinfo" => &["gameinfo", "game-info", "game_info"],
        "functions" => &[
            "functions",
            "gamefunctions",
            "game-functions",
            "game_functions",
        ],
        "opgg" => &["opgg", "op-gg", "op_gg"],
        "tft" => &["tft"],
        "auxiliary" => &["auxiliary", "tools"],
        "loot" => &["loot", "loot-manager", "loot_manager"],
        "settings" => &["settings"],
        _ => &[],
    }
}

/// Maps a manifest key (which may use a folder alias) to the canonical
/// navigation id.
fn canonical_nav_id(key: &str) -> Option<&'static str> {
    SIDEBAR_NAV_IDS
        .iter()
        .copied()
        .find(|id| sidebar_nav_aliases(id).contains(&key))
}

fn is_sidebar_image(name: &str) -> bool {
    matches!(
        name.rsplit('.').next(),
        Some("png") | Some("jpg") | Some("jpeg") | Some("webp")
    )
}

/// A relative path is a `/`-separated list of plain segments; `..`, absolute
/// paths and separators inside a segment are rejected.
fn is_safe_relative_path(rel: &str) -> bool {
    if rel.is_empty() || rel.len() > 256 {
        return false;
    }
    let mut segments = 0;
    for segment in rel.split('/') {
        segments += 1;
        if segments > 6 || segment.is_empty() || segment.len() > 64 {
            return false;
        }
        if segment == "." || segment == ".." {
            return false;
        }
        if !segment
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        {
            return false;
        }
    }
    is_sidebar_image(rel)
}

fn file_exists_rel(root: &std::path::Path, rel: &str) -> bool {
    is_safe_relative_path(rel) && root.join(rel).is_file()
}

fn read_json(path: &std::path::Path) -> Option<Value> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
}

/// Sorted image file names directly inside `directory`.
fn list_sidebar_images(directory: &std::path::Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(directory)
        .ok()
        .map(|entries| {
            entries
                .filter_map(|entry| entry.ok())
                .filter(|entry| {
                    entry
                        .file_type()
                        .map(|kind| kind.is_file())
                        .unwrap_or(false)
                })
                .filter_map(|entry| entry.file_name().into_string().ok())
                .filter(|name| is_sidebar_image(name))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// Every candidate file that really exists, grouped by its folder.
fn scan_sidebar_candidates(skin_dir: &std::path::Path) -> BTreeMap<String, Vec<String>> {
    let mut found: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let Ok(entries) = std::fs::read_dir(skin_dir) else {
        return found;
    };
    for entry in entries.filter_map(|entry| entry.ok()) {
        if !entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false) {
            continue;
        }
        let Some(dir_name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let files = list_sidebar_images(&entry.path());
        if !files.is_empty() {
            found.insert(dir_name, files);
        }
    }
    found
}

/// A curated manifest may point at the skin folder, the theme-assets root or
/// the candidate tree; the first existing file wins.
fn resolve_curated_path(root: &std::path::Path, skin: &str, raw: &str) -> Option<String> {
    let clean = raw.trim().trim_start_matches("./").replace('\\', "/");
    if clean.is_empty() {
        return None;
    }
    [
        format!("skins/{skin}/{clean}"),
        clean.clone(),
        format!("skins/{clean}"),
        format!("candidates/{clean}"),
    ]
    .into_iter()
    .find(|rel| file_exists_rel(root, rel))
}

fn sidebar_asset_index(skin: &str, root: &std::path::Path) -> SidebarAssetIndex {
    let mut index = SidebarAssetIndex {
        skin: skin.to_string(),
        source: "none".to_string(),
        ..Default::default()
    };

    // ---------------- candidates ----------------
    let prefix = format!("candidates/{skin}");
    let on_disk = scan_sidebar_candidates(&root.join("candidates").join(skin));
    let mut dir_files = on_disk.clone();
    let mut manifest_used = false;

    if let Some(Value::Array(items)) = read_json(&root.join("candidates").join("manifest.json")) {
        let mut ordered: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for item in items {
            let Some(file) = item.get("file").and_then(Value::as_str) else {
                continue;
            };
            let Some(rest) = file.strip_prefix(&format!("{skin}/")) else {
                continue;
            };
            let Some((dir, name)) = rest.rsplit_once('/') else {
                continue;
            };
            let rel = format!("{prefix}/{dir}/{name}");
            if !file_exists_rel(root, &rel) {
                continue;
            }
            let bucket = ordered.entry(dir.to_string()).or_default();
            if !bucket.iter().any(|existing| existing == name) {
                bucket.push(name.to_string());
                manifest_used = true;
            }
        }
        if manifest_used {
            // Manifest order first, then whatever else is on disk.
            for (dir, files) in ordered {
                let mut merged = files;
                if let Some(disk) = on_disk.get(&dir) {
                    for name in disk {
                        if !merged.iter().any(|existing| existing == name) {
                            merged.push(name.clone());
                        }
                    }
                }
                dir_files.insert(dir, merged);
            }
        }
    }

    let rel_of = |dir: &str, name: &str| format!("{prefix}/{dir}/{name}");
    let mut filled = 0usize;
    for id in SIDEBAR_NAV_IDS {
        let mut slot = SidebarNavSlot::default();
        for alias in sidebar_nav_aliases(id) {
            let Some(files) = dir_files.get(*alias) else {
                continue;
            };
            let Some(first) = files.first() else {
                continue;
            };
            slot.rest = Some(rel_of(alias, first));
            // The second candidate is the follower; one file means both slots
            // show the same picture.
            slot.follower = Some(rel_of(alias, files.get(1).unwrap_or(first)));
            filled += 1;
            break;
        }
        index.nav.insert(id.to_string(), slot);
    }

    let shared: Vec<String> = SIDEBAR_SHARED_DIRS
        .iter()
        .find_map(|dir| {
            dir_files
                .get(*dir)
                .map(|files| files.iter().map(|name| rel_of(dir, name)).collect())
        })
        .unwrap_or_default();
    if !shared.is_empty() {
        let mut cursor = 0usize;
        for id in SIDEBAR_NAV_IDS {
            let slot = index.nav.get_mut(id).expect("slot");
            if slot.rest.is_none() {
                slot.rest = shared.get(cursor).cloned();
                slot.follower = slot.rest.clone();
                cursor = (cursor + 1) % shared.len();
            }
        }
        index.shared = shared;
    }

    for dir in SIDEBAR_BACKGROUND_DIRS {
        if let Some(files) = dir_files.get(dir) {
            index.backgrounds = files.iter().map(|name| rel_of(dir, name)).collect();
            index.sidebar_background = index.backgrounds.first().cloned();
            break;
        }
    }

    if filled > 0 || !index.shared.is_empty() || !index.backgrounds.is_empty() {
        index.source = if manifest_used {
            "manifest".to_string()
        } else {
            "scan".to_string()
        };
    }

    // ---------------- curated root (wins over the candidates) ----------------
    //
    // Two manifest shapes are accepted so a curated set can grow without code
    // changes:
    //
    // * object: `follower.idle`, `follower.poses.<nav-id>`, `nav.<nav-id>.rest`
    //   (alias `badge`), `nav.<nav-id>.bg`, `sidebar.bg`;
    // * items:  `[{ "nav": "<nav-id>|idle", "file": "…", "rest": "…", "bg": "…" }]`.
    //
    // The `items` list is read first and the object fields overwrite it, so a
    // manifest that carries both (a flat inventory plus the authoritative
    // slots) never lets an inventory entry clobber a real slot.
    if let Some(manifest) = read_json(&root.join("skins").join(skin).join("manifest.json")) {
        let mut curated_used = false;
        let mut curated_follower: HashMap<&str, String> = HashMap::new();
        let mut curated_rest: HashMap<&str, String> = HashMap::new();
        let mut curated_bg: HashMap<&str, String> = HashMap::new();
        let mut idle: Option<String> = None;
        let mut hero: Option<String> = None;

        if let Some(items) = manifest.get("items").and_then(Value::as_array) {
            for item in items {
                let Some(key) = item.get("nav").and_then(Value::as_str) else {
                    continue;
                };
                let resolve = |field: &str| {
                    item.get(field)
                        .and_then(Value::as_str)
                        .and_then(|raw| resolve_curated_path(root, skin, raw))
                };
                let file = resolve("file");
                let rest = resolve("rest");
                let background = resolve("bg");
                let hero_slot = resolve("hero");
                if key.eq_ignore_ascii_case("idle") {
                    if let Some(rel) = file {
                        idle = Some(rel);
                        curated_used = true;
                    }
                    continue;
                }
                let Some(id) = canonical_nav_id(key) else {
                    continue;
                };
                if id == "home" {
                    if let Some(rel) = hero_slot {
                        hero = Some(rel);
                        curated_used = true;
                    }
                }
                if let Some(rel) = file {
                    curated_follower.insert(id, rel);
                    curated_used = true;
                }
                if let Some(rel) = rest {
                    curated_rest.insert(id, rel);
                    curated_used = true;
                }
                if let Some(rel) = background {
                    curated_bg.insert(id, rel);
                    curated_used = true;
                }
            }
        }

        if let Some(raw) = manifest
            .get("sidebar")
            .and_then(|node| node.get("bg"))
            .and_then(Value::as_str)
        {
            if let Some(rel) = resolve_curated_path(root, skin, raw) {
                index.sidebar_background = Some(rel);
                curated_used = true;
            }
        }

        if let Some(node) = manifest.get("nav").and_then(Value::as_object) {
            for (key, value) in node {
                let Some(id) = canonical_nav_id(key) else {
                    continue;
                };
                // Object fields override the `items` inventory, exactly like
                // `follower.poses` and `nav.<id>.bg` do; `rest` wins over the
                // legacy `badge` alias.
                let mut chosen: Option<String> = None;
                for field in ["rest", "badge"] {
                    let Some(raw) = value.get(field).and_then(Value::as_str) else {
                        continue;
                    };
                    if let Some(rel) = resolve_curated_path(root, skin, raw) {
                        chosen = Some(rel);
                        if field == "rest" {
                            break;
                        }
                    }
                }
                if let Some(rel) = chosen {
                    curated_rest.insert(id, rel);
                    curated_used = true;
                }
                if let Some(rel) = value
                    .get("bg")
                    .and_then(Value::as_str)
                    .and_then(|raw| resolve_curated_path(root, skin, raw))
                {
                    curated_bg.insert(id, rel);
                    curated_used = true;
                }
                // `nav.home.hero` is the home page illustration slot.
                if id == "home" {
                    if let Some(rel) = value
                        .get("hero")
                        .and_then(Value::as_str)
                        .and_then(|raw| resolve_curated_path(root, skin, raw))
                    {
                        hero = Some(rel);
                        curated_used = true;
                    }
                }
            }
        }

        // A top-level `hero` entry wins over `nav.home.hero`.
        if let Some(raw) = manifest.get("hero").and_then(|node| {
            node.as_str()
                .or_else(|| node.get("file").and_then(Value::as_str))
        }) {
            if let Some(rel) = resolve_curated_path(root, skin, raw) {
                hero = Some(rel);
                curated_used = true;
            }
        }

        if let Some(node) = manifest.get("follower") {
            if let Some(rel) = node
                .get("idle")
                .and_then(Value::as_str)
                .and_then(|raw| resolve_curated_path(root, skin, raw))
            {
                idle = Some(rel);
                curated_used = true;
            }
            if let Some(poses) = node.get("poses").and_then(Value::as_object) {
                for (key, value) in poses {
                    let Some(id) = canonical_nav_id(key) else {
                        continue;
                    };
                    let raw = value
                        .as_str()
                        .or_else(|| value.get("file").and_then(Value::as_str));
                    if let Some(rel) = raw.and_then(|raw| resolve_curated_path(root, skin, raw)) {
                        curated_follower.insert(id, rel);
                        curated_used = true;
                    }
                }
            }
        }

        for id in SIDEBAR_NAV_IDS {
            let follower = curated_follower.get(id).cloned().or_else(|| idle.clone());
            let rest = curated_rest.get(id).cloned().or_else(|| follower.clone());
            // The curated set is all-or-nothing per row: once it speaks about a
            // row, both slots come from it and the candidates are dropped.
            if follower.is_none() && rest.is_none() && curated_bg.get(id).is_none() {
                continue;
            }
            let slot = index.nav.entry(id.to_string()).or_default();
            if let Some(rel) = follower {
                slot.follower = Some(rel);
            }
            if let Some(rel) = rest {
                slot.rest = Some(rel);
            }
            if let Some(rel) = curated_bg.get(id) {
                slot.background = Some(rel.clone());
            }
        }

        if curated_used {
            index.source = "curated".to_string();
        }
        // Both home page slots are curated-only and already verified against
        // the files on disk, so a stale manifest simply leaves them empty.
        index.hero = hero;
        index.idle = idle;
    }

    index
}

#[tauri::command]
async fn sidebar_asset_path(rel: String, state: State<'_, AppState>) -> Result<String, String> {
    if !is_safe_relative_path(&rel) {
        return Err("invalid sidebar asset path".into());
    }
    let root = state.paths.state.join("theme-assets");
    let canonical_root =
        std::fs::canonicalize(&root).map_err(|_| "sidebar asset cache is missing".to_string())?;
    let canonical_path = std::fs::canonicalize(root.join(&rel))
        .map_err(|_| "sidebar asset not cached".to_string())?;
    if !canonical_path.starts_with(&canonical_root) {
        return Err("sidebar asset path escapes the cache".to_string());
    }
    Ok(canonical_path.to_string_lossy().into_owned())
}

#[tauri::command]
async fn sidebar_assets(
    skin: String,
    state: State<'_, AppState>,
) -> Result<SidebarAssetIndex, String> {
    if !skin
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        || skin.is_empty()
        || skin.len() > 32
    {
        return Err("invalid skin id".into());
    }
    let root = state.paths.state.join("theme-assets");
    Ok(sidebar_asset_index(&skin, &root))
}

/// Reads one sidebar image as a data URL. `rel` is relative to `theme-assets/`
/// and validated twice: by the segment allowlist and by the canonical path
/// staying inside the cache.
#[tauri::command]
async fn sidebar_asset(rel: String, state: State<'_, AppState>) -> Result<String, String> {
    const MAX_SIDEBAR_ASSET_BYTES: u64 = 10 * 1024 * 1024;
    if !is_safe_relative_path(&rel) {
        return Err("invalid sidebar asset path".into());
    }
    let mime = match rel.rsplit('.').next().unwrap_or_default() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        _ => return Err("unsupported sidebar asset type".into()),
    };
    let root = state.paths.state.join("theme-assets");
    let canonical_root =
        std::fs::canonicalize(&root).map_err(|_| "sidebar asset cache is missing".to_string())?;
    let canonical_path = std::fs::canonicalize(root.join(&rel))
        .map_err(|_| "sidebar asset not cached".to_string())?;
    if !canonical_path.starts_with(&canonical_root) {
        return Err("sidebar asset path escapes the cache".to_string());
    }
    let metadata =
        std::fs::metadata(&canonical_path).map_err(|_| "sidebar asset not cached".to_string())?;
    if metadata.len() > MAX_SIDEBAR_ASSET_BYTES {
        return Err("sidebar asset exceeds the size budget".to_string());
    }
    let bytes =
        std::fs::read(&canonical_path).map_err(|_| "sidebar asset not cached".to_string())?;
    Ok(seraphine_core::catalog::data_url(mime, &bytes))
}

#[tauri::command]
fn set_mica(
    window: tauri::WebviewWindow,
    state: State<'_, AppState>,
    enabled: bool,
    dark: bool,
) -> Result<(), String> {
    // Skins paint an opaque canvas, so Mica stays off while a skin is active.
    // The saved `micaEnabled` preference is never modified here.
    if let Some(config) = state.config.peek() {
        if !config.theme.skin.eq_ignore_ascii_case("none") {
            return window_vibrancy::clear_mica(&window).map_err(detail);
        }
    }
    if enabled {
        window_vibrancy::apply_mica(&window, Some(dark)).map_err(detail)
    } else {
        window_vibrancy::clear_mica(&window).map_err(detail)
    }
}

#[tauri::command]
async fn session_status(state: State<'_, AppState>) -> Result<SessionStatus, String> {
    Ok(state.session.status().await)
}

#[tauri::command]
async fn lcu_clients() -> Result<Value, String> {
    let pids = list_league_client_pids().map_err(detail)?;
    let mut clients = Vec::new();
    for pid in pids {
        if let Ok(command_line) = read_process_command_line(pid) {
            clients.push(json!({
                "pid": pid,
                "port": command_line.port,
                "server": command_line.server.unwrap_or_default(),
            }));
        }
    }
    Ok(json!(clients))
}

#[tauri::command]
async fn session_connect(
    state: State<'_, AppState>,
    pid: Option<u32>,
) -> Result<seraphine_core::session::SessionInfo, String> {
    state.session.set_auto_connect(true);
    state.session.connect(pid).await.map_err(detail)
}

#[tauri::command]
async fn session_disconnect(state: State<'_, AppState>) -> Result<(), String> {
    state.session.set_auto_connect(false);
    state.session.disconnect("user").await;
    Ok(())
}

#[tauri::command]
async fn career_overview(state: State<'_, AppState>) -> Result<Value, String> {
    let config = state.config.snapshot().await;
    let limit = config.functions.career_games_number.clamp(1, 20) as u32;
    let catalog = state.catalog.read().await.clone();
    career::overview(&state.session, &catalog, limit)
        .await
        .map_err(detail)
}

#[tauri::command]
async fn catalog_get(state: State<'_, AppState>) -> Result<Value, String> {
    Ok(state.catalog.read().await.web_snapshot())
}

#[tauri::command]
async fn player_overview(state: State<'_, AppState>, query: String) -> Result<Value, String> {
    let summoner = career::resolve_summoner(&state.session, &query)
        .await
        .map_err(detail)?;
    if summoner.get("errorCode").is_some() {
        return Err("SummonerNotFound".into());
    }
    let puuid = summoner
        .get("puuid")
        .and_then(Value::as_str)
        .ok_or("SummonerNotFound")?
        .to_string();
    let config = state.config.snapshot().await;
    let limit = config.functions.career_games_number.clamp(1, 20) as u32;
    let catalog = state.catalog.read().await.clone();
    career::overview_for_puuid(&state.session, &catalog, &puuid, limit, Some(summoner))
        .await
        .map_err(detail)
}

#[tauri::command]
async fn matches_page(
    state: State<'_, AppState>,
    puuid: String,
    begin: u32,
    count: u32,
) -> Result<Value, String> {
    let count = count.clamp(1, 50);
    let catalog = state.catalog.read().await.clone();
    career::matches_page(&state.session, &catalog, &puuid, begin, count)
        .await
        .map_err(detail)
}

#[tauri::command]
async fn game_detail(state: State<'_, AppState>, game_id: u64) -> Result<Value, String> {
    career::match_detail(&state.session, game_id)
        .await
        .map_err(detail)
}

#[tauri::command]
async fn gameinfo_fetch(state: State<'_, AppState>, side: String) -> Result<Value, String> {
    let catalog = state.catalog.read().await.clone();
    let config = state.config.snapshot().await;
    let filter = config.functions.queue_filter.clone();
    let queue_filter = if filter.is_empty() {
        None
    } else {
        Some(&filter)
    };
    seraphine_core::gameinfo::fetch(&state.session, &catalog, &side, queue_filter)
        .await
        .map_err(detail)
}

#[tauri::command]
async fn champselect_state(state: State<'_, AppState>) -> Result<Value, String> {
    state
        .session
        .lcu_get_optional("/lol-champ-select/v1/session")
        .await
        .map(|session| session.unwrap_or(Value::Null))
        .map_err(detail)
}

#[tauri::command]
async fn live_game(state: State<'_, AppState>) -> Result<Value, String> {
    let catalog = state.catalog.read().await.clone();
    state
        .live
        .snapshot(&catalog)
        .await
        .map(|snapshot| snapshot.unwrap_or(Value::Null))
        .map_err(detail)
}

#[tauri::command]
async fn fix_client_window(state: State<'_, AppState>) -> Result<Value, String> {
    let zoom = state
        .session
        .lcu_get_fresh("/riotclient/zoom-scale")
        .await
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or(1.0);
    window_fix::launch_elevated(zoom)?;
    Ok(json!({ "launched": true, "zoom": zoom }))
}

/// Game-flow phases where "play again" is safe: the client is showing the
/// post-game screens. Other phases only get the window fix so a stuck queue,
/// champ select or running game is never disturbed.
fn play_again_allowed(phase: &str) -> bool {
    matches!(phase, "EndOfGame" | "PreEndOfGame" | "WaitingForStats")
}

/// The automatic return fires only once the settled post-game screen
/// (`EndOfGame`) is on screen, leaving the earlier stats/honor screens alone.
fn auto_play_again_phase(phase: &str) -> bool {
    phase == "EndOfGame"
}

/// One-click repair: leave a stuck post-game screen via play-again, then run
/// the elevated window fixer. A missing lobby/game (404/409) is expected and
/// must not prevent the window repair.
#[tauri::command]
async fn repair_client(operation_id: String, state: State<'_, AppState>) -> Result<Value, String> {
    let status = state.session.status().await;
    let phase = if status.connected {
        state
            .session
            .lcu_get_fresh("/lol-gameflow/v1/gameflow-phase")
            .await
            .ok()
            .and_then(|value| value.as_str().map(str::to_string))
            .unwrap_or_default()
    } else {
        String::new()
    };
    let play_again = if status.connected && play_again_allowed(&phase) {
        match state
            .writes
            .execute(&operation_id, "POST", "/lol-lobby/v2/play-again", None)
            .await
        {
            Ok(_) => "ok",
            Err(CoreError::NotConnected) => "skipped",
            Err(error) => {
                log::warn!("repair client play-again failed: {error}");
                "failed"
            }
        }
    } else {
        let reason = if status.connected {
            "phase-not-post-game"
        } else {
            "not-connected"
        };
        log::info!("repair client: play-again skipped: reason={reason} phase={phase:?}");
        "skipped"
    };
    let zoom = state
        .session
        .lcu_get_fresh("/riotclient/zoom-scale")
        .await
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or(1.0);
    log::info!("repair client: phase={phase} play_again={play_again} zoom={zoom}");
    match window_fix::launch_elevated(zoom) {
        Ok(()) => Ok(json!({
            "playAgain": play_again,
            "phase": phase,
            "zoom": zoom,
            "launched": true
        })),
        Err(error) => {
            log::warn!("repair client window fix not launched: {error}");
            Ok(json!({
                "playAgain": play_again,
                "phase": phase,
                "zoom": zoom,
                "launched": false,
                "windowError": error
            }))
        }
    }
}

#[tauri::command]
fn persisted_settings_path(state: &AppState) -> Option<std::path::PathBuf> {
    let config = state.config.peek()?;
    let root = config.general.lol_path.first()?;
    Some(std::path::Path::new(root).join("../Game/Config/PersistedSettings.json"))
}

#[tauri::command]
fn lock_config_state(state: State<'_, AppState>) -> Value {
    match persisted_settings_path(&state) {
        Some(path) if path.is_file() => json!({
            "available": true,
            "locked": path
                .metadata()
                .map(|metadata| metadata.permissions().readonly())
                .unwrap_or(false),
        }),
        _ => json!({ "available": false, "locked": false }),
    }
}

#[tauri::command]
fn set_lock_config(state: State<'_, AppState>, enabled: bool) -> Result<bool, String> {
    let path = persisted_settings_path(&state)
        .filter(|path| path.is_file())
        .ok_or("PersistedSettings.json not found")?;
    let mut permissions = path.metadata().map_err(detail)?.permissions();
    permissions.set_readonly(enabled);
    std::fs::set_permissions(&path, permissions).map_err(detail)?;
    path.metadata()
        .map(|metadata| metadata.permissions().readonly())
        .map_err(detail)
}

/// Scheduled task that starts the app at logon with the highest available
/// privileges, so the desktop shortcut no longer needs a UAC prompt.
const AUTOSTART_TASK: &str = "Seraphine Rust Autostart";

#[cfg(windows)]
fn run_schtasks(args: &[&str]) -> std::io::Result<std::process::ExitStatus> {
    use std::os::windows::process::CommandExt;
    // CREATE_NO_WINDOW: schtasks must never flash a console.
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    std::process::Command::new("schtasks")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .status()
}

/// True when the logon task exists. The task, not a config flag, is the
/// source of truth, so deleting it outside the app is reflected immediately.
fn autostart_enabled() -> bool {
    #[cfg(windows)]
    {
        return run_schtasks(&["/Query", "/TN", AUTOSTART_TASK])
            .map(|status| status.success())
            .unwrap_or(false);
    }
    #[cfg(not(windows))]
    false
}

#[cfg(windows)]
fn apply_autostart(enabled: bool) -> Result<bool, String> {
    if enabled {
        let exe = std::env::current_exe().map_err(|error| error.to_string())?;
        let task_command = format!("\"{}\"", exe.display());
        let status = run_schtasks(&[
            "/Create",
            "/TN",
            AUTOSTART_TASK,
            "/TR",
            &task_command,
            "/SC",
            "ONLOGON",
            "/RL",
            "HIGHEST",
            "/DELAY",
            "0000:15",
            "/F",
        ])
        .map_err(|error| error.to_string())?;
        if !status.success() {
            return Err("schtasks could not register the logon task".into());
        }
    } else if autostart_enabled() {
        let status = run_schtasks(&["/Delete", "/TN", AUTOSTART_TASK, "/F"])
            .map_err(|error| error.to_string())?;
        if !status.success() {
            return Err("schtasks could not remove the logon task".into());
        }
    }
    Ok(autostart_enabled())
}

#[cfg(not(windows))]
fn apply_autostart(_enabled: bool) -> Result<bool, String> {
    Err("autostart is only available on Windows".into())
}

#[tauri::command]
fn autostart_state() -> bool {
    autostart_enabled()
}

#[tauri::command]
fn set_autostart(enabled: bool) -> Result<bool, String> {
    log::info!("autostart: requested enabled={enabled}");
    let state = apply_autostart(enabled)?;
    log::info!("autostart: now enabled={state}");
    Ok(state)
}

#[tauri::command]
async fn auxiliary_read(state: State<'_, AppState>, path: String) -> Result<Value, String> {
    const ALLOWED: [&str; 3] = [
        "/lol-chat/v1/me",
        "/lol-regalia/v2/current-summoner/regalia",
        "/lol-summoner/v1/current-summoner/summoner-profile",
    ];
    if !ALLOWED.contains(&path.as_str()) {
        return Err("read path is not allowed".into());
    }
    state.session.lcu_get_fresh(&path).await.map_err(detail)
}

#[tauri::command]
async fn aux_spectate(
    state: State<'_, AppState>,
    operation_id: String,
    name: String,
) -> Result<Value, String> {
    let summoner = career::resolve_summoner(&state.session, &name)
        .await
        .map_err(detail)?;
    let puuid = summoner
        .get("puuid")
        .and_then(Value::as_str)
        .ok_or("SummonerNotFound")?
        .to_string();
    state
        .writes
        .execute(
            &operation_id,
            "POST",
            "/lol-spectator/v1/spectate/launch",
            Some(json!({
                "allowObserveMode": "ALL",
                "dropInSpectateGameId": name,
                "gameQueueType": "",
                "puuid": puuid,
            })),
        )
        .await
        .map_err(detail)
}

#[tauri::command]
async fn write_lcu(
    state: State<'_, AppState>,
    operation_id: String,
    method: String,
    path: String,
    data: Option<Value>,
) -> Result<Value, String> {
    state
        .writes
        .execute(&operation_id, &method, &path, data)
        .await
        .map_err(detail)
}

#[tauri::command]
fn ui_log(message: String) {
    log::warn!("ui: {message}");
}

#[tauri::command]
async fn champion_skins(state: State<'_, AppState>, champion: String) -> Result<Value, String> {
    let catalog = state.catalog.read().await.clone();
    Ok(catalog.champion_skins(&champion))
}

#[tauri::command]
async fn aram_champion(
    state: State<'_, AppState>,
    champion_id: u64,
) -> Result<Option<Value>, String> {
    Ok(state.aram.read().await.champion(champion_id))
}

#[tauri::command]
async fn aram_meta(state: State<'_, AppState>) -> Result<Value, String> {
    let aram = state.aram.read().await;
    Ok(serde_json::json!({
        "version": aram.version(),
        "source": aram.source(),
    }))
}

#[tauri::command]
async fn aram_update(
    state: State<'_, AppState>,
    force: Option<bool>,
) -> Result<seraphine_core::aram::AramUpdate, String> {
    let config = state.config.snapshot().await;
    let current = state.aram.read().await.version().to_string();
    let proxy =
        if config.general.enable_github_proxy && !config.general.github_proxy_addr.is_empty() {
            Some(config.general.github_proxy_addr.clone())
        } else {
            None
        };
    let outcome = seraphine_core::aram::update(
        &state.paths,
        &config.functions.aram_data_feed_url,
        &current,
        force.unwrap_or(false),
        proxy.as_deref(),
    )
    .await
    .map_err(detail)?;
    if outcome.updated {
        *state.aram.write().await = AramData::load(&state.paths);
    }
    Ok(outcome)
}

#[tauri::command]
async fn tft_recent(state: State<'_, AppState>, count: Option<u32>) -> Result<Value, String> {
    let catalog = state.catalog.read().await.clone();
    seraphine_core::tft::recent(&state.session, &catalog, None, count.unwrap_or(20))
        .await
        .map_err(detail)
}

#[tauri::command]
async fn opgg_tier_list(
    state: State<'_, AppState>,
    region: String,
    mode: String,
    tier: String,
) -> Result<Value, String> {
    let opgg = state.opgg.read().await.clone();
    opgg.tier_list(&region, &mode, &tier).await.map_err(detail)
}

#[tauri::command]
async fn opgg_positions(
    state: State<'_, AppState>,
    region: String,
    mode: String,
    tier: String,
    champion_id: u64,
) -> Result<Value, String> {
    let opgg = state.opgg.read().await.clone();
    opgg.positions(&region, &mode, &tier, champion_id)
        .await
        .map_err(detail)
}

#[tauri::command]
async fn opgg_champion_build(
    state: State<'_, AppState>,
    region: String,
    mode: String,
    tier: String,
    champion_id: u64,
    position: String,
) -> Result<Value, String> {
    let opgg = state.opgg.read().await.clone();
    opgg.champion_build(&region, &mode, &tier, champion_id, &position)
        .await
        .map_err(detail)
}

/// Runs the loot read-only overview: live loot map parsed into item views,
/// wallet from CURRENCY_* entries, phase/enabled warnings and quarantined ids.
#[tauri::command]
async fn loot_overview(state: State<'_, AppState>) -> Result<serde_json::Value, String> {
    let transport = seraphine_core::loot::LiveLootTransport::new(Arc::clone(&state.session));
    let map = seraphine_core::loot::transport_map(&transport)
        .await
        .map_err(|error| format!("loot error: LOOT_STALE_STATE: {error}"))?;
    // Reconcile against the exact snapshot the overview renders, so a
    // quarantine cleared here is the one the user sees.
    let quarantined = state
        .writes
        .reconcile_quarantines(&map, unix_seconds() as i64)
        .await
        .map_err(detail)?;
    let overview = seraphine_core::loot::build_overview(&transport, &map, &quarantined).await;
    serde_json::to_value(overview).map_err(detail)
}

/// Returns the live recipes for one loot item (read-only).
#[tauri::command]
async fn loot_recipes(
    state: State<'_, AppState>,
    loot_id: String,
) -> Result<serde_json::Value, String> {
    let transport = seraphine_core::loot::LiveLootTransport::new(Arc::clone(&state.session));
    let recipes = seraphine_core::loot::recipes_from_transport(&transport, &loot_id)
        .await
        .map_err(detail)?;
    serde_json::to_value(recipes).map_err(detail)
}

/// Preview a craft batch without any write: validates live recipes,
/// quarantine, phase, enabled flag and wallet, returns a locked plan hash.
#[tauri::command]
async fn loot_preview_craft(
    state: State<'_, AppState>,
    kind: String,
    items: Vec<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let kind = seraphine_core::loot::BatchKind::parse(&kind).ok_or_else(|| {
        "loot error: LOOT_INVALID_ITEM: 批次类型无效（仅支持 disenchant / open / reroll）".to_string()
    })?;
    let specs = parse_loot_specs(&items)?;
    if specs.is_empty() {
        return Err("loot error: LOOT_INVALID_ITEM: 没有可预览的项目".into());
    }
    if specs.len() > seraphine_core::loot::MAX_BATCH_ITEMS {
        return Err(format!(
            "loot error: LOOT_BATCH_TOO_LARGE: 单批最多 {} 项",
            seraphine_core::loot::MAX_BATCH_ITEMS
        ));
    }
    let transport = seraphine_core::loot::LiveLootTransport::new(Arc::clone(&state.session));
    let map = seraphine_core::loot::transport_map(&transport)
        .await
        .map_err(|error| format!("loot error: LOOT_STALE_STATE: {error}"))?;
    let quarantined = state
        .writes
        .reconcile_quarantines(&map, unix_seconds() as i64)
        .await
        .map_err(detail)?;
    let plan = seraphine_core::loot::plan_with_map(&transport, &map, kind, &specs, &quarantined)
        .await
        .map_err(detail)?;
    serde_json::to_value(plan).map_err(detail)
}

/// Executes a locked craft batch. Emits `loot://progress` events and returns
/// the batch result. Real writes only happen here (never via `write_lcu`).
#[tauri::command]
async fn loot_craft_batch(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    batch_id: String,
    kind: String,
    items: Vec<serde_json::Value>,
    plan_hash: String,
) -> Result<serde_json::Value, String> {
    if plan_hash.trim().is_empty() {
        return Err("loot error: LOOT_STALE_PREVIEW: 缺少预览校验值，请先预览并确认".into());
    }
    let kind = seraphine_core::loot::BatchKind::parse(&kind).ok_or_else(|| {
        "loot error: LOOT_INVALID_ITEM: 批次类型无效（仅支持 disenchant / open / reroll）".to_string()
    })?;
    let specs = parse_loot_specs(&items)?;
    let progress = move |event: seraphine_core::loot::LootProgress| {
        let _ = app.emit("loot://progress", &event);
    };
    let result = state
        .writes
        .craft_loot_batch(&batch_id, kind, &specs, Some(plan_hash.as_str()), &progress)
        .await
        .map_err(detail)?;
    serde_json::to_value(result).map_err(detail)
}

/// Requests a cooperative stop (after the current item).
#[tauri::command]
fn loot_stop_batch(state: State<'_, AppState>, batch_id: String) -> Result<bool, String> {
    Ok(state.writes.stop_loot_batch(&batch_id))
}

/// Parses `[{ lootId, repeat, kind? }]` into validated specs.
fn parse_loot_specs(items: &[serde_json::Value]) -> Result<Vec<seraphine_core::loot::LootCraftSpec>, String> {
    let mut specs = Vec::with_capacity(items.len());
    for item in items {
        let loot_id = item
            .get("lootId")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| "loot error: LOOT_INVALID_ITEM: 缺少 lootId".to_string())?
            .to_string();
        let repeat = item
            .get("repeat")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(1);
        if repeat == 0 || repeat > seraphine_core::loot::MAX_ITEM_REPEAT as u64 {
            return Err(format!(
                "loot error: LOOT_INVALID_ITEM: 数量必须在 1..{} 之间",
                seraphine_core::loot::MAX_ITEM_REPEAT
            ));
        }
        let kind = item
            .get("kind")
            .and_then(serde_json::Value::as_str)
            .map(str::to_string);
        specs.push(seraphine_core::loot::LootCraftSpec {
            loot_id,
            repeat: repeat as u32,
            kind,
        });
    }
    Ok(specs)
}

#[tauri::command]
async fn asset(path: String, state: State<'_, AppState>) -> Result<String, String> {
    {
        let cache = state.assets.lock().await;
        if let Some(url) = cache.get(&path) {
            return Ok(url.clone());
        }
    }
    let url = match asset_data_url(&state.session, &path).await {
        Ok(url) => url,
        Err(error) => {
            log_asset_failure(&state, &path, &error).await;
            return Err(detail(error));
        }
    };
    let mut cache = state.assets.lock().await;
    if cache.len() >= 512 {
        cache.clear();
    }
    cache.insert(path.clone(), url.clone());
    drop(cache);
    // A later failure for the same path must warn again.
    state.asset_failures.lock().await.remove(&path);
    Ok(url)
}

/// Keeps repeated failures for the same icon from flooding the log when the
/// web view retries; the first failure per path is a warning, repeats within a
/// minute drop to debug. The lock is released before writing the log line.
async fn log_asset_failure(state: &AppState, path: &str, error: &CoreError) {
    let now = Instant::now();
    let throttled = {
        let mut failures = state.asset_failures.lock().await;
        if failures.len() > 256 {
            failures.clear();
        }
        let throttled = failures
            .get(path)
            .is_some_and(|last| now.duration_since(*last) < std::time::Duration::from_secs(60));
        if !throttled {
            failures.insert(path.to_string(), now);
        }
        throttled
    };
    if throttled {
        log::debug!("asset fetch failed: {path}: {error}");
    } else {
        log::warn!("asset fetch failed: {path}: {error}");
    }
}

/// Resets the refresh de-duplication flag even when the refresh panics or
/// returns early.
struct RefreshGuard<'a>(&'a AtomicBool);

impl Drop for RefreshGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

/// Claims the refresh slot. Returns `None` without touching the flag when a
/// refresh is already running.
fn try_acquire(flag: &AtomicBool) -> Option<RefreshGuard<'_>> {
    if flag.swap(true, Ordering::SeqCst) {
        None
    } else {
        Some(RefreshGuard(flag))
    }
}

/// Rebuilds the catalog from the connected client and swaps the OP.GG service
/// over to it. Returns `true` when the catalog was refreshed.
///
/// `epoch` guards against publishing a catalog fetched from a connection that
/// was already replaced by a reconnect.
async fn refresh_catalog(handle: &tauri::AppHandle, epoch: u64) -> bool {
    let state = handle.state::<AppState>();
    let Some(_guard) = try_acquire(&state.catalog_refreshing) else {
        return false;
    };
    if !state.session.status().await.connected {
        return false;
    }
    let catalog = match Catalog::refresh(&state.session, &state.paths).await {
        Ok(catalog) => catalog,
        Err(error) => {
            log::warn!("catalog refresh failed: {error}");
            return false;
        }
    };
    let status = state.session.status().await;
    if !status.connected || status.epoch != epoch {
        log::debug!("catalog refresh discarded: connection changed during refresh");
        return false;
    }
    let config = state.config.snapshot().await;
    let proxy = if config.general.enable_opgg_proxy && !config.general.opgg_proxy_addr.is_empty() {
        Some(config.general.opgg_proxy_addr.clone())
    } else {
        None
    };
    let service = OpggService::new(proxy.as_deref(), catalog.clone())
        .or_else(|_| OpggService::new(None, catalog.clone()));
    let applied = if let Ok(service) = service {
        // Publish the new catalog and OP.GG service before notifying the web
        // views so catalog://refreshed listeners always observe fresh data.
        *state.catalog.write().await = catalog;
        *state.opgg.write().await = service;
        let _ = handle.emit("catalog://refreshed", ());
        true
    } else {
        false
    };
    applied
}

/// The session can report "connected" while the client is still starting its
/// game-data backend, so retry for a few minutes after every connection. The
/// loop is bound to the connection epoch so a reconnect cannot leave the
/// previous loop running (and re-emitting) in the background.
async fn refresh_catalog_with_retry(handle: tauri::AppHandle, epoch: u64) {
    for attempt in 0..24u32 {
        if attempt > 0 {
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        }
        let status = handle.state::<AppState>().session.status().await;
        if !status.connected || status.epoch != epoch {
            return;
        }
        if refresh_catalog(&handle, epoch).await {
            return;
        }
    }
    log::warn!("catalog refresh did not succeed after retries");
}

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    if args.get(1).map(String::as_str) == Some("--fix-client-window") {
        let zoom = args
            .get(2)
            .and_then(|value| value.parse::<f64>().ok())
            .unwrap_or(1.0);
        window_fix::apply(zoom);
        return;
    }
    let paths = AppPaths::discover();
    // The logger comes first: a failure before it would leave no trace at all.
    init_logger(&paths, 40);
    // The manifest requests administrator rights; this line tells a field
    // report whether the process actually carries the elevated token.
    startup_log(format!(
        "privileges: {}",
        if is_elevated() { "administrator" } else { "standard user" }
    ));
    if !is_elevated() {
        // The manifest should have elevated us already. If Windows did not
        // (for example an older or rewritten manifest), re-launch through the
        // runas verb once and let the elevated copy own the window. A UAC
        // refusal leaves the standard process running instead of exiting.
        if relaunch_elevated() {
            startup_log("requested administrator rights through runas");
            return;
        }
        startup_log("administrator elevation was declined; continuing as standard user");
    }
    startup_log(format!(
        "Seraphine Rust {} ({}) starting",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS
    ));
    startup_log(format!("state dir: {}", paths.state.display()));
    startup_log(format!(
        "state dir writable: {}",
        match paths.ensure() {
            Ok(()) => "yes".to_string(),
            Err(error) => format!("no ({error})"),
        }
    ));

    let config = ConfigStore::load_or_default(&paths);
    let startup_snapshot = config.peek();
    startup_log(format!(
        "configuration read: {}",
        if startup_snapshot.is_some() {
            "yes"
        } else {
            "no (defaults)"
        }
    ));
    let startup_config = startup_snapshot.clone().unwrap_or_default();
    // Computed once, before the builder exists: the window colour must never
    // depend on a lock a later thread could hold.
    let startup_skin_color = startup_window_color(startup_snapshot.as_ref());
    log::set_max_level(log_level_filter(startup_config.general.log_level));

    let session = SessionManager::new(paths.clone());
    let writes = WriteService::new(Arc::clone(&session), &paths);
    let catalog = Catalog::load(&paths);
    let aram = AramData::load(&paths);
    let live = match LiveClient::new() {
        Ok(client) => client,
        Err(error) => fatal(format!("初始化实时客户端失败：{error}")),
    };
    let proxy = if startup_config.general.enable_opgg_proxy
        && !startup_config.general.opgg_proxy_addr.is_empty()
    {
        Some(startup_config.general.opgg_proxy_addr.clone())
    } else {
        None
    };
    let opgg = match OpggService::new(proxy.as_deref(), catalog.clone())
        .or_else(|_| OpggService::new(None, catalog.clone()))
    {
        Ok(service) => service,
        Err(error) => fatal(format!("初始化 OP.GG 客户端失败：{error}")),
    };
    startup_log("services initialised");

    // Detection never blocks or prompts on its own: only a window that cannot
    // be created at all turns a `missing` verdict into the download prompt.
    let webview2 = webview2_runtime_state();
    startup_log(format!(
        "webview2 runtime: {}",
        match &webview2 {
            Webview2State::Present(version) => format!("present ({version})"),
            Webview2State::Missing => "missing".to_string(),
            Webview2State::Unknown => "unknown (starting anyway)".to_string(),
        }
    ));

    let outcome = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            match app.get_webview_window("main") {
                Some(window) => {
                    // A second launch must bring the window back even when the
                    // first instance is minimised or hidden in the tray.
                    let _ = window.unminimize();
                    let _ = window.show();
                    let _ = window.set_focus();
                    startup_log("single instance hit: main window restored and focused");
                }
                None => {
                    // The second instance exits on its own; the running one has
                    // to say why nothing came up instead of staying silent.
                    startup_log("single instance hit: main window unavailable");
                    show_native_message(&format!(
                        "已有实例在运行，但主窗口不可用。\n\n日志：{}",
                        log_path()
                    ));
                }
            }
        }))
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(AppState {
            paths: paths.clone(),
            config,
            session: Arc::clone(&session),
            catalog: tokio::sync::RwLock::new(catalog),
            aram: tokio::sync::RwLock::new(aram),
            opgg: tokio::sync::RwLock::new(opgg),
            live,
            writes,
            automation: Mutex::new(automation::AutomationState::default()),
            automation_lock: tokio::sync::Mutex::new(()),
            assets: tokio::sync::Mutex::new(HashMap::new()),
            asset_failures: tokio::sync::Mutex::new(HashMap::new()),
            close_to_tray: AtomicBool::new(startup_config.general.enable_close_to_tray),
            close_flush: CloseFlush::default(),
            reconnect_running: AtomicBool::new(false),
            ready_check_running: AtomicBool::new(false),
            ready_check_handled: AtomicBool::new(false),
            play_again_running: AtomicBool::new(false),
            play_again_handled: AtomicBool::new(false),
            pre_end_running: AtomicBool::new(false),
            catalog_refreshing: AtomicBool::new(false),
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                let state = window.state::<AppState>();
                let close_to_tray = state.close_to_tray.load(Ordering::SeqCst);

                // Second pass: the web view has flushed (or we timed out).
                if state.close_flush.flushed.swap(false, Ordering::SeqCst) {
                    state.close_flush.waiting.store(false, Ordering::SeqCst);
                    let scale = window.scale_factor().unwrap_or(1.0);
                    let size = window.inner_size().unwrap_or_default();
                    if close_to_tray {
                        persist_window_size(
                            window.app_handle().clone(),
                            scale,
                            size.width,
                            size.height,
                        );
                        api.prevent_close();
                        let _ = window.hide();
                    } else if state.writes.loot_batch_running() {
                        // The window is the only UI; close_to_tray is off so
                        // the close would terminate the process and interrupt
                        // a running loot batch. Keep the window and explain.
                        api.prevent_close();
                        let _ = window.show();
                        let _ = window.set_focus();
                        startup_log("close blocked: loot batch running");
                        let _ = window.emit("loot://exit-blocked", "战利品批次正在执行，暂不能退出；请在「战利品」页查看进度或点击「完成当前项后停止」。");
                    } else {
                        let patch = window_size_value(scale, size.width, size.height);
                        let _ = state.config.patch_blocking(patch);
                    }
                    return;
                }

                // First pass: give the web view a chance to write its pending
                // settings. Without this a change made moments before closing
                // dies with the web view.
                api.prevent_close();
                let generation = state
                    .close_flush
                    .generation
                    .fetch_add(1, Ordering::SeqCst)
                    + 1;
                state.close_flush.waiting.store(true, Ordering::SeqCst);
                let _ = window.emit("settings://flush", ());
                startup_log("close requested: waiting for the settings flush");

                // Timeout fallback: a silent frontend must never make the
                // window impossible to close.
                let app = window.app_handle().clone();
                let label = window.label().to_string();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(1000));
                    let Some(state) = app.try_state::<AppState>() else {
                        return;
                    };
                    if !state.close_flush.waiting.load(Ordering::SeqCst)
                        || state.close_flush.generation.load(Ordering::SeqCst) != generation
                    {
                        return;
                    }
                    log::warn!(
                        "settings flush timed out after 1000ms; closing anyway (unsaved changes may be lost)"
                    );
                    state.close_flush.flushed.store(true, Ordering::SeqCst);
                    if let Some(window) = app.get_webview_window(&label) {
                        let _ = window.close();
                    }
                });
            }
        })
        .invoke_handler(tauri::generate_handler![
            config_get,
            config_patch,
            config_reset_defaults,
            settings_flush_done,
            set_window_size,
            app_version,
            set_mica,
            session_status,
            lcu_clients,
            session_connect,
            session_disconnect,
            career_overview,
            catalog_get,
            champion_skins,
            ui_log,
            player_overview,
            matches_page,
            game_detail,
            gameinfo_fetch,
            champselect_state,
            live_game,
            fix_client_window,
            repair_client,
            lock_config_state,
            set_lock_config,
            auxiliary_read,
            aux_spectate,
            loot_overview,
            loot_recipes,
            loot_preview_craft,
            loot_craft_batch,
            loot_stop_batch,
            write_lcu,
            aram_champion,
            aram_meta,
            aram_update,
            tft_recent,
            opgg_tier_list,
            opgg_positions,
            opgg_champion_build,
            asset,
            theme_asset,
            sidebar_assets,
            sidebar_asset,
            sidebar_asset_path,
            autostart_state,
            set_autostart
        ])
        .setup(move |app| {
            // The main window is created here instead of by Tauri from the
            // config (`"create": false`). Tauri builds the config windows
            // *before* this hook, so a window born that way starts white and
            // only receives the skin colour afterwards — that is the cold
            // start white frame. Building it from the very same config entry
            // keeps title, size, minimum size, centring, frameless and shadow
            // unchanged while letting it be born with the skin canvas colour.
            //
            // NOTE: a window added to the config with `create: true` is still
            // built by Tauri before this hook and will flash white. Either add
            // it to this loop (with `create: false`) or accept the flash.
            let state = app.state::<AppState>();
            startup_log(format!(
                "setup hook running; config windows: {}",
                app.config().app.windows.len()
            ));
            for window_config in app.config().app.windows.iter().filter(|w| !w.create) {
                let label = window_config.label.clone();
                // Level 1: the config entry with the skin background colour.
                let first = tauri::WebviewWindowBuilder::from_config(app.handle(), window_config)
                    .and_then(|builder| match startup_skin_color {
                        Some(color) => builder.background_color(color).build(),
                        None => builder.build(),
                    });
                match first {
                    Ok(_) => startup_log(format!("window {label}: created with the skin background")),
                    Err(error) => {
                        startup_log(format!(
                            "window {label}: level 1 (config + skin background) failed: {error}"
                        ));
                        // Level 2: the same entry without the background colour.
                        let second = tauri::WebviewWindowBuilder::from_config(
                            app.handle(),
                            window_config,
                        )
                        .and_then(|builder| builder.build());
                        match second {
                            Ok(_) => startup_log(format!(
                                "window {label}: created without a background colour"
                            )),
                            Err(error) => {
                                startup_log(format!(
                                    "window {label}: level 2 (config, no background) failed: {error}"
                                ));
                                // Level 3: explicit parameters, independent of
                                // the config entry.
                                let third = tauri::WebviewWindowBuilder::new(
                                    app.handle(),
                                    label.clone(),
                                    tauri::WebviewUrl::App("index.html".into()),
                                )
                                .title("Seraphine")
                                .inner_size(1134.0, 826.0)
                                .min_inner_size(960.0, 640.0)
                                .decorations(false)
                                .build();
                                match third {
                                    Ok(_) => startup_log(format!(
                                        "window {label}: created from explicit parameters"
                                    )),
                                    Err(error) => {
                                        // Never panic, and never leave a live
                                        // process without a window: say so and
                                        // exit non-zero. Only a `missing`
                                        // verdict gets the download guidance.
                                        startup_log(format!(
                                            "window {label}: level 3 (explicit parameters) failed: {error}"
                                        ));
                                        if webview2 == Webview2State::Missing {
                                            prompt_missing_webview2();
                                        }
                                        fatal(format!(
                                            "窗口创建失败：{error}
请查看日志后重试。"
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if let Some(config) = state.config.peek() {
                // Only while 「主题立绘」 is on: a disabled theme must not read
                // the bundled artwork at all.
                if config.theme.show_art {
                    seed_theme_assets(app.handle(), &state.paths.state);
                } else {
                    startup_log("artwork disabled: bundled assets are not read");
                }
                apply_skin_window_color(app.handle(), &config);
            }
            let handle = app.handle().clone();
            let mut events = state.session.subscribe();
            tauri::async_runtime::spawn(async move {
                while let Ok(event) = events.recv().await {
                    match &event {
                        seraphine_core::SessionEvent::Connected { info } => {
                            {
                                let state = handle.state::<AppState>();
                                state.ready_check_handled.store(false, Ordering::SeqCst);
                                state.play_again_handled.store(false, Ordering::SeqCst);
                            }
                            log::info!(
                                "lcu connected pid={} port={} server={} epoch={}",
                                info.pid,
                                info.port,
                                info.server,
                                info.epoch
                            );
                            let refresh = handle.clone();
                            let epoch = info.epoch;
                            tauri::async_runtime::spawn(async move {
                                refresh_catalog_with_retry(refresh, epoch).await;
                            });
                        }
                        seraphine_core::SessionEvent::Disconnected { reason } => {
                            {
                                let state = handle.state::<AppState>();
                                state.ready_check_handled.store(false, Ordering::SeqCst);
                                state.play_again_handled.store(false, Ordering::SeqCst);
                            }
                            log::warn!("lcu disconnected: {reason}");
                            hide_opgg_window(&handle);
                        }
                        seraphine_core::SessionEvent::Error { message } => {
                            log::error!("session error: {message}");
                        }
                        seraphine_core::SessionEvent::Lcu {
                            epoch,
                            seq,
                            uri,
                            data,
                            ..
                        } if uri.ends_with("gameflow-phase")
                            && data.as_str() == Some("ReadyCheck") =>
                        {
                            {
                                let state = handle.state::<AppState>();
                                state.play_again_handled.store(false, Ordering::SeqCst);
                            }
                            automation::reset(&handle);
                            trigger_ready_check_accept(&handle, *epoch, *seq);
                        }
                        seraphine_core::SessionEvent::Lcu {
                            epoch,
                            seq,
                            uri,
                            data,
                            ..
                        } if uri.ends_with("gameflow-phase") => {
                            let phase_name = data.as_str();
                            {
                                let state = handle.state::<AppState>();
                                if phase_name != Some("ReadyCheck") {
                                    state.ready_check_handled.store(false, Ordering::SeqCst);
                                }
                                if !matches!(
                                    phase_name,
                                    Some("EndOfGame" | "PreEndOfGame" | "WaitingForStats")
                                ) {
                                    state.play_again_handled.store(false, Ordering::SeqCst);
                                }
                            }
                            match phase_name {
                                Some("ChampSelect") => {
                                    automation::begin(&handle, *epoch, *seq);
                                    let config =
                                        handle.state::<AppState>().config.snapshot().await;
                                    if config.functions.auto_show_opgg {
                                        show_opgg_window(
                                            &handle,
                                            config.functions.enable_opgg_on_top,
                                        );
                                    }
                                }
                                Some("Reconnect") => {
                                    automation::reset(&handle);
                                    let config =
                                        handle.state::<AppState>().config.snapshot().await;
                                    if config.functions.enable_auto_reconnect {
                                        spawn_auto_reconnect(handle.clone());
                                    }
                                }
                                Some("PreEndOfGame") => {
                                    automation::reset(&handle);
                                    hide_opgg_window(&handle);
                                    trigger_pre_end_advance(&handle);
                                }
                                Some("EndOfGame") => {
                                    automation::reset(&handle);
                                    hide_opgg_window(&handle);
                                    trigger_auto_play_again(&handle, *epoch, *seq);
                                }
                                Some(_) => {
                                    automation::reset(&handle);
                                    hide_opgg_window(&handle);
                                }
                                None => {}
                            }
                        }
                        seraphine_core::SessionEvent::Lcu {
                            epoch,
                            seq,
                            uri,
                            data,
                            ..
                        } if uri.contains("/lol-champ-select/v1/session") => {
                            let app = handle.clone();
                            let epoch = *epoch;
                            let seq = *seq;
                            let data = data.clone();
                            tauri::async_runtime::spawn(async move {
                                automation::on_champ_select(app, epoch, seq, data).await;
                            });
                        }
                        _ => {}
                    }
                    let _ = handle.emit("session://event", &event);
                }
            });
            let monitor_session = Arc::clone(&state.session);
            tauri::async_runtime::spawn(async move {
                monitor_session.monitor().await;
            });

            let automation_poll = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                loop {
                    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                    let state = automation_poll.state::<AppState>();
                    let status = state.session.status().await;
                    if !status.connected {
                        continue;
                    }
                    let phase = state
                        .session
                        .lcu_get_fresh("/lol-gameflow/v1/gameflow-phase")
                        .await
                        .unwrap_or(Value::Null);
                    match phase.as_str() {
                        Some("ReadyCheck") => {
                            trigger_ready_check_accept(&automation_poll, status.epoch, 0);
                            continue;
                        }
                        Some("PreEndOfGame") => {
                            trigger_pre_end_advance(&automation_poll);
                            continue;
                        }
                        Some("EndOfGame") => {
                            trigger_auto_play_again(&automation_poll, status.epoch, 0);
                            continue;
                        }
                        Some("ChampSelect") => {}
                        _ => {
                            if !state.ready_check_running.load(Ordering::SeqCst) {
                                state.ready_check_handled.store(false, Ordering::SeqCst);
                            }
                            if !state.play_again_running.load(Ordering::SeqCst) {
                                state.play_again_handled.store(false, Ordering::SeqCst);
                            }
                            continue;
                        }
                    }
                    let config = state.config.snapshot().await;
                    if config.functions.auto_show_opgg {
                        show_opgg_window(&automation_poll, config.functions.enable_opgg_on_top);
                    }
                    let session = match state
                        .session
                        .lcu_get_fresh("/lol-champ-select/v1/session")
                        .await
                    {
                        Ok(session) if session.is_object() => session,
                        _ => continue,
                    };
                    automation::on_champ_select(automation_poll.clone(), status.epoch, 0, session)
                        .await;
                }
            });

            let aram_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_secs(5)).await;
                let state = aram_handle.state::<AppState>();
                let config = state.config.snapshot().await;
                if !config.functions.aram_data_auto_update
                    || config.functions.aram_data_feed_url.is_empty()
                {
                    return;
                }
                let current = state.aram.read().await.version().to_string();
                let proxy = if config.general.enable_github_proxy
                    && !config.general.github_proxy_addr.is_empty()
                {
                    Some(config.general.github_proxy_addr.clone())
                } else {
                    None
                };
                match seraphine_core::aram::update(
                    &state.paths,
                    &config.functions.aram_data_feed_url,
                    &current,
                    false,
                    proxy.as_deref(),
                )
                .await
                {
                    Ok(outcome) => {
                        if outcome.updated {
                            *state.aram.write().await = AramData::load(&state.paths);
                            let _ = aram_handle.emit(
                                "aram://updated",
                                serde_json::json!({ "version": outcome.version }),
                            );
                        }
                    }
                    Err(error) => log::warn!("aram update failed: {error}"),
                }
            });

            let config = tauri::async_runtime::block_on(state.config.snapshot());
            if let Some(window) = app.get_webview_window("main") {
                if let Some((width, height)) =
                    parse_window_size(&config.personalization.window_size)
                {
                    let _ = window.set_size(LogicalSize::new(width, height));
                }
            }
            let skin_active = !config.theme.skin.eq_ignore_ascii_case("none");
            if config.personalization.mica_enabled
                && !skin_active
                && seraphine_core::session::is_windows_11()
            {
                if let Some(window) = app.get_webview_window("main") {
                    let dark = config.theme.theme_mode.eq_ignore_ascii_case("dark");
                    let _ = window_vibrancy::apply_mica(&window, Some(dark));
                }
            }

            let show = MenuItemBuilder::with_id("show", "显示主界面").build(app)?;
            let quit = MenuItemBuilder::with_id("quit", "退出").build(app)?;
            let menu = MenuBuilder::new(app).items(&[&show, &quit]).build()?;
            let icon = app
                .default_window_icon()
                .cloned()
                .ok_or("missing application icon")?;
            TrayIconBuilder::new()
                .icon(icon)
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    "quit" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let state = app.state::<AppState>();
                            let scale = window.scale_factor().unwrap_or(1.0);
                            let size = window.inner_size().unwrap_or_default();
                            let patch = window_size_value(scale, size.width, size.height);
                            let _ = state.config.patch_blocking(patch);
                        }
                        let busy = app.state::<AppState>().writes.loot_batch_running();
                        if busy {
                            // A craft batch is mid-flight: refuse to exit and
                            // tell the user where the progress is visible.
                            startup_log("quit blocked: loot batch running");
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.show();
                                let _ = window.set_focus();
                                let _ = window.emit("loot://exit-blocked", "战利品批次正在执行，暂不能退出；请在「战利品」页查看进度或点击「完成当前项后停止」。");
                            }
                            return;
                        }
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                })
                .build(app)?;
            Ok(())
        })
        .run(tauri::generate_context!());
    match outcome {
        Ok(_) => {}
        Err(error) => {
            // `expect` would turn a start-up failure into a bare panic line;
            // report it visibly instead.
            fatal(format!("应用启动失败：{error}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refresh_guard_releases_the_flag_on_drop() {
        let flag = AtomicBool::new(true);
        {
            let _guard = RefreshGuard(&flag);
            assert!(flag.load(Ordering::SeqCst));
        }
        assert!(!flag.load(Ordering::SeqCst));
    }

    #[test]
    fn try_acquire_rejects_an_active_refresh_without_resetting() {
        let flag = AtomicBool::new(true);
        assert!(try_acquire(&flag).is_none());
        assert!(
            flag.load(Ordering::SeqCst),
            "a rejected acquisition must leave the flag owned by the running refresh"
        );
    }

    #[test]
    fn try_acquire_releases_the_flag_on_drop() {
        let flag = AtomicBool::new(false);
        let guard = try_acquire(&flag).expect("the flag starts free");
        assert!(flag.load(Ordering::SeqCst));
        drop(guard);
        assert!(!flag.load(Ordering::SeqCst));
    }

    #[test]
    fn pre_end_sequence_names_are_plain_and_complete_paths_stay_on_the_prefix() {
        // Mirrors the allowlist rule in seraphine-core: only a single plain
        // sequence name is appended to the completion prefix.
        for name in ["honor-vote", "challenge-level-up-celebration", "missions-celebration", "ranked-celebration", "a_b"] {
            assert!(
                !name.is_empty()
                    && name
                        .chars()
                        .all(|character| character.is_ascii_alphanumeric() || character == '-' || character == '_'),
                "{name} should be a valid sequence name"
            );
        }
        for name in ["", "../x", "a/b", "honor vote"] {
            assert!(
                !(!name.is_empty()
                    && name
                        .chars()
                        .all(|character| character.is_ascii_alphanumeric() || character == '-' || character == '_')),
                "{name} must be rejected"
            );
        }
        assert!(format!("{PRE_END_COMPLETE_PREFIX}honor-vote")
            .starts_with("/lol-pre-end-of-game/v1/complete/"));
    }

    #[test]
    fn auto_play_again_runs_only_on_end_of_game() {
        assert!(auto_play_again_phase("EndOfGame"));
        for phase in [
            "",
            "None",
            "WaitingForStats",
            "PreEndOfGame",
            "Lobby",
            "Matchmaking",
            "ReadyCheck",
            "ChampSelect",
            "InProgress",
            "Reconnect",
        ] {
            assert!(
                !auto_play_again_phase(phase),
                "{phase} must not auto return to room"
            );
        }
    }

    #[test]
    fn ready_check_prefers_team_builder_for_tft_and_matchmaking_otherwise() {
        assert_eq!(
            ready_check_accept_paths(true),
            [
                "/lol-lobby-team-builder/v1/ready-check/accept",
                "/lol-matchmaking/v1/ready-check/accept"
            ]
        );
        assert_eq!(
            ready_check_accept_paths(false),
            [
                "/lol-matchmaking/v1/ready-check/accept",
                "/lol-lobby-team-builder/v1/ready-check/accept"
            ]
        );
    }

    #[test]
    fn tft_session_detection_reads_gameflow_queue() {
        assert!(is_tft_session(&json!({
            "gameData": {"queue": {"gameMode": "TFT", "type": "RANKED_TFT", "id": 1100}}
        })));
        assert!(is_tft_session(&json!({
            "gameData": {"queue": {"gameMode": "TFT", "type": "NORMAL_TFT"}}
        })));
        assert!(!is_tft_session(&json!({
            "gameData": {"queue": {"gameMode": "KIWI", "type": "KIWI", "id": 2400}}
        })));
        assert!(!is_tft_session(&json!({})));
        assert!(!is_tft_session(&Value::Null));
    }

    #[test]
    fn play_again_allowed_covers_only_post_game_phases() {
        for phase in ["EndOfGame", "PreEndOfGame", "WaitingForStats"] {
            assert!(play_again_allowed(phase), "{phase} should allow play-again");
        }
        for phase in [
            "",
            "None",
            "Lobby",
            "Matchmaking",
            "ReadyCheck",
            "ChampSelect",
            "GameStart",
            "InProgress",
            "Reconnect",
        ] {
            assert!(
                !play_again_allowed(phase),
                "{phase} must not send play-again"
            );
        }
    }
}

#[cfg(test)]
mod sidebar_tests {
    use super::*;
    use std::path::Path;

    fn temp_root(name: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("seraphine-sidebar-{name}"));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("temp root");
        root
    }

    fn write(root: &Path, rel: &str) {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("dir");
        std::fs::write(path, b"x").expect("file");
    }

    /// Manual gate: touches the real Task Scheduler, so CI skips it.
    /// Run with `cargo test --bin seraphine-app autostart_task_round_trip -- --ignored`.
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn autostart_task_round_trip() {
        let _ = apply_autostart(false);
        assert!(!autostart_enabled(), "task must start absent");
        assert_eq!(apply_autostart(true).unwrap(), true);
        assert!(autostart_enabled(), "task must exist after enabling");
        assert_eq!(apply_autostart(false).unwrap(), false);
        assert!(!autostart_enabled(), "task must be gone after disabling");
    }

    #[test]
    fn seeding_prunes_files_the_bundle_no_longer_ships() {
        let bundle = temp_root("seed-bundle");
        let cache = temp_root("seed-cache");
        write(&bundle, "skins/grok/manifest.json");
        write(&bundle, "skins/grok/follower-idle.webp");
        write(&cache, "skins/grok/manifest.json");
        write(&cache, "skins/grok/follower-idle.png");
        write(&cache, "skins/miku/manifest.json");
        write(&cache, "candidates/gwen/a.png");
        write(&cache, "gwen-hero.jpg");

        let mut report = SeedReport::default();
        prune_stale(&bundle, &cache, &mut report);

        assert!(!cache.join("skins/grok/follower-idle.png").exists());
        assert!(!cache.join("skins/miku").exists());
        assert!(!cache.join("candidates").exists());
        assert!(!cache.join("gwen-hero.jpg").exists());
        assert!(cache.join("skins/grok/manifest.json").is_file());
        assert!(report.pruned >= 6, "pruned {}", report.pruned);
        let _ = std::fs::remove_dir_all(&bundle);
        let _ = std::fs::remove_dir_all(&cache);
    }

    #[test]
    fn seeding_keeps_the_cache_when_the_bundle_is_incomplete() {
        let bundle = temp_root("seed-incomplete");
        let cache = temp_root("seed-keep");
        write(&bundle, ".gitkeep");
        write(&cache, "skins/grok/follower-idle.webp");

        let mut report = SeedReport::default();
        prune_stale(&bundle, &cache, &mut report);

        assert!(cache.join("skins/grok/follower-idle.webp").is_file());
        assert_eq!(report.pruned, 0);
        let _ = std::fs::remove_dir_all(&bundle);
        let _ = std::fs::remove_dir_all(&cache);
    }

    fn slot<'a>(index: &'a SidebarAssetIndex, id: &str) -> &'a SidebarNavSlot {
        index.nav.get(id).expect("slot")
    }

    #[test]
    fn relative_paths_are_validated() {
        assert!(is_safe_relative_path("candidates/gwen/_shared/a.png"));
        assert!(is_safe_relative_path("skins/miku/poses/home.png"));
        assert!(!is_safe_relative_path(""));
        assert!(!is_safe_relative_path("/etc/passwd"));
        assert!(!is_safe_relative_path("../secret.png"));
        assert!(!is_safe_relative_path("gwen/../../secret.png"));
        assert!(!is_safe_relative_path(r"gwen\home\a.png"));
        assert!(!is_safe_relative_path("gwen/home/a.exe"));
        assert!(!is_safe_relative_path("a/b/c/d/e/f/g.png"));
    }

    #[test]
    fn scan_fills_rest_follower_and_backgrounds() {
        let root = temp_root("scan");
        write(&root, "candidates/gwen/home/home-1.png");
        write(&root, "candidates/gwen/home/home-2.png");
        write(&root, "candidates/gwen/_shared/a.png");
        write(&root, "candidates/gwen/_backgrounds/bg-1.jpg");
        write(&root, "candidates/gwen/_backgrounds/bg-2.jpg");

        let index = sidebar_asset_index("gwen", &root);
        assert_eq!(index.source, "scan");
        let home = slot(&index, "home");
        assert_eq!(
            home.rest.as_deref(),
            Some("candidates/gwen/home/home-1.png")
        );
        assert_eq!(
            home.follower.as_deref(),
            Some("candidates/gwen/home/home-2.png")
        );
        assert!(home.background.is_none());
        // The shared pool only fills rows without their own folder.
        assert_eq!(
            slot(&index, "search").rest.as_deref(),
            Some("candidates/gwen/_shared/a.png")
        );
        assert_eq!(index.backgrounds.len(), 2);
        assert_eq!(
            index.sidebar_background.as_deref(),
            Some("candidates/gwen/_backgrounds/bg-1.jpg")
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn one_candidate_is_used_for_both_slots() {
        let root = temp_root("single");
        write(&root, "candidates/gwen/home/only.png");
        let index = sidebar_asset_index("gwen", &root);
        let home = slot(&index, "home");
        assert_eq!(home.rest.as_deref(), Some("candidates/gwen/home/only.png"));
        assert_eq!(home.follower, home.rest);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn nav_folder_aliases_are_accepted() {
        let root = temp_root("alias");
        write(&root, "candidates/gwen/gamefunctions/f.png");
        let index = sidebar_asset_index("gwen", &root);
        assert_eq!(
            slot(&index, "functions").rest.as_deref(),
            Some("candidates/gwen/gamefunctions/f.png")
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn candidate_manifest_orders_and_skips_missing_files() {
        let root = temp_root("candidates-manifest");
        write(&root, "candidates/gwen/home/a.png");
        write(&root, "candidates/gwen/home/b.png");
        std::fs::write(
            root.join("candidates/manifest.json"),
            r#"[
                {"id":"gwen-home-2","file":"gwen/home/b.png"},
                {"id":"gwen-home-missing","file":"gwen/home/missing.png"},
                {"id":"gwen-home-1","file":"gwen/home/a.png"},
                {"id":"star-home-1","file":"star/home/a.png"}
            ]"#,
        )
        .expect("manifest");

        let index = sidebar_asset_index("gwen", &root);
        assert_eq!(index.source, "manifest");
        // Manifest order wins over the alphabetical on-disk order.
        assert_eq!(
            slot(&index, "home").rest.as_deref(),
            Some("candidates/gwen/home/b.png")
        );
        assert_eq!(
            slot(&index, "home").follower.as_deref(),
            Some("candidates/gwen/home/a.png")
        );
        // An entry for another skin never leaks into this skin.
        assert!(slot(&index, "search").rest.is_none());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn curated_object_manifest_overrides_candidates() {
        let root = temp_root("curated");
        write(&root, "candidates/miku/home/cand-1.png");
        write(&root, "candidates/miku/search/cand-s.png");
        write(&root, "skins/miku/idle.png");
        write(&root, "skins/miku/poses/search.png");
        write(&root, "skins/miku/rest/home.png");
        write(&root, "skins/miku/backgrounds/home.jpg");
        write(&root, "skins/miku/sidebar.jpg");
        std::fs::write(
            root.join("skins/miku/manifest.json"),
            r#"{
                "follower": { "idle": "idle.png", "poses": { "search": "poses/search.png" } },
                "nav": { "home": { "rest": "rest/home.png", "bg": "backgrounds/home.jpg" } },
                "sidebar": { "bg": "sidebar.jpg" }
            }"#,
        )
        .expect("manifest");

        let index = sidebar_asset_index("miku", &root);
        assert_eq!(index.source, "curated");
        let home = slot(&index, "home");
        assert_eq!(home.rest.as_deref(), Some("skins/miku/rest/home.png"));
        // `follower.poses.home` is absent, so the follower falls back to idle.
        assert_eq!(home.follower.as_deref(), Some("skins/miku/idle.png"));
        assert_eq!(
            home.background.as_deref(),
            Some("skins/miku/backgrounds/home.jpg")
        );
        assert_eq!(
            slot(&index, "search").follower.as_deref(),
            Some("skins/miku/poses/search.png")
        );
        // A row the curated manifest says nothing about falls back to `idle`.
        assert_eq!(
            slot(&index, "tft").follower.as_deref(),
            Some("skins/miku/idle.png")
        );
        assert_eq!(
            slot(&index, "tft").rest.as_deref(),
            Some("skins/miku/idle.png")
        );
        assert_eq!(
            index.sidebar_background.as_deref(),
            Some("skins/miku/sidebar.jpg")
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn curated_items_manifest_maps_nav_keys_and_rest_fallback() {
        let root = temp_root("curated-items");
        write(&root, "candidates/miku/home/cand-1.png");
        write(&root, "skins/miku/follower-home.png");
        write(&root, "skins/miku/follower-gamefunctions.png");
        write(&root, "skins/miku/rest-opgg.png");
        write(&root, "skins/miku/follower-opgg.png");
        write(&root, "skins/miku/follower-idle.png");
        std::fs::write(
            root.join("skins/miku/manifest.json"),
            r#"{
                "skin": "miku",
                "items": [
                    { "nav": "home", "file": "follower-home.png" },
                    { "nav": "gamefunctions", "file": "follower-gamefunctions.png" },
                    { "nav": "opgg", "file": "follower-opgg.png", "rest": "rest-opgg.png" },
                    { "nav": "idle", "file": "follower-idle.png" }
                ]
            }"#,
        )
        .expect("manifest");

        let index = sidebar_asset_index("miku", &root);
        assert_eq!(index.source, "curated");
        // `follower.poses` is absent, so the items list supplies the follower and
        // the resting slot falls back to the same picture.
        let home = slot(&index, "home");
        assert_eq!(
            home.follower.as_deref(),
            Some("skins/miku/follower-home.png")
        );
        assert_eq!(home.rest, home.follower);
        // The folder alias `gamefunctions` maps onto the `functions` row.
        assert_eq!(
            slot(&index, "functions").follower.as_deref(),
            Some("skins/miku/follower-gamefunctions.png")
        );
        // An explicit `rest` wins over the follower picture.
        let opgg = slot(&index, "opgg");
        assert_eq!(
            opgg.follower.as_deref(),
            Some("skins/miku/follower-opgg.png")
        );
        assert_eq!(opgg.rest.as_deref(), Some("skins/miku/rest-opgg.png"));
        // Rows the manifest never mentions fall back to the idle item.
        assert_eq!(
            slot(&index, "settings").rest.as_deref(),
            Some("skins/miku/follower-idle.png")
        );
        // A curated row never keeps a candidate picture.
        assert_ne!(
            home.rest.as_deref(),
            Some("candidates/miku/home/cand-1.png")
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn curated_object_fields_win_over_the_items_inventory() {
        let root = temp_root("curated-combined");
        write(&root, "skins/miku/follower-home.png");
        write(&root, "skins/miku/rest-home.png");
        write(&root, "skins/miku/follower-idle.png");
        std::fs::write(
            root.join("skins/miku/manifest.json"),
            r#"{
                "follower": { "idle": "follower-idle.png", "poses": { "home": "follower-home.png" } },
                "nav": { "home": { "rest": "rest-home.png", "badge": "rest-home.png" } },
                "items": [
                    { "nav": "home", "file": "follower-home.png" },
                    { "nav": "home", "file": "rest-home.png" },
                    { "nav": "idle", "file": "follower-idle.png" }
                ]
            }"#,
        )
        .expect("manifest");

        let index = sidebar_asset_index("miku", &root);
        assert_eq!(index.source, "curated");
        let home = slot(&index, "home");
        // The inventory entry for the resting picture must not become the follower.
        assert_eq!(
            home.follower.as_deref(),
            Some("skins/miku/follower-home.png")
        );
        assert_eq!(home.rest.as_deref(), Some("skins/miku/rest-home.png"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn curated_object_rest_overrides_the_items_rest() {
        let root = temp_root("curated-rest-conflict");
        write(&root, "skins/miku/follower-home.png");
        write(&root, "skins/miku/rest-from-items.png");
        write(&root, "skins/miku/rest-from-object.png");
        std::fs::write(
            root.join("skins/miku/manifest.json"),
            r#"{
                "follower": { "poses": { "home": "follower-home.png" } },
                "nav": { "home": { "rest": "rest-from-object.png" } },
                "items": [
                    { "nav": "home", "file": "follower-home.png", "rest": "rest-from-items.png" }
                ]
            }"#,
        )
        .expect("manifest");

        let index = sidebar_asset_index("miku", &root);
        let home = slot(&index, "home");
        // The object field must win, not the inventory entry.
        assert_eq!(
            home.rest.as_deref(),
            Some("skins/miku/rest-from-object.png")
        );
        assert_eq!(
            home.follower.as_deref(),
            Some("skins/miku/follower-home.png")
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn curated_entries_pointing_at_missing_files_are_skipped() {
        let root = temp_root("curated-missing");
        write(&root, "candidates/miku/home/cand-1.png");
        write(&root, "skins/miku/idle.png");
        std::fs::write(
            root.join("skins/miku/manifest.json"),
            r#"{
                "follower": { "idle": "idle.png", "poses": { "home": "nope.png" } },
                "nav": { "home": { "rest": "missing.png" } }
            }"#,
        )
        .expect("manifest");

        let index = sidebar_asset_index("miku", &root);
        // `idle` resolved, so the manifest counts as used.
        assert_eq!(index.source, "curated");
        // Both missing entries are skipped, so the row falls back to `idle`
        // rather than keeping the candidate picture.
        assert_eq!(
            slot(&index, "home").rest.as_deref(),
            Some("skins/miku/idle.png")
        );
        assert_eq!(
            slot(&index, "home").follower.as_deref(),
            Some("skins/miku/idle.png")
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn empty_skin_reports_none() {
        let root = temp_root("empty");
        let index = sidebar_asset_index("miku", &root);
        assert_eq!(index.source, "none");
        assert!(index.nav.values().all(|slot| slot.rest.is_none()));
        assert!(index.shared.is_empty());
        assert!(index.backgrounds.is_empty());
        assert!(index.sidebar_background.is_none());
        assert!(index.hero.is_none());
        assert!(index.idle.is_none());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn curated_hero_and_idle_slots_are_exposed() {
        let root = temp_root("curated-hero");
        write(&root, "skins/miku/hero.png");
        write(&root, "skins/miku/follower-idle.png");
        std::fs::write(
            root.join("skins/miku/manifest.json"),
            r#"{
                "hero": "hero.png",
                "nav": { "home": { "rest": "follower-idle.png" } },
                "follower": { "idle": "follower-idle.png" }
            }"#,
        )
        .expect("manifest");

        let index = sidebar_asset_index("miku", &root);
        assert_eq!(index.source, "curated");
        assert_eq!(index.hero.as_deref(), Some("skins/miku/hero.png"));
        assert_eq!(index.idle.as_deref(), Some("skins/miku/follower-idle.png"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn nav_home_hero_and_missing_slots_are_skipped() {
        let root = temp_root("curated-hero-nav");
        write(&root, "skins/miku/nav-hero.png");
        std::fs::write(
            root.join("skins/miku/manifest.json"),
            r#"{
                "nav": { "home": { "hero": "nav-hero.png" } },
                "follower": { "idle": "missing-idle.png" },
                "items": [{ "nav": "home", "file": "missing-follower.png" }]
            }"#,
        )
        .expect("manifest");

        let index = sidebar_asset_index("miku", &root);
        // The hero slot resolved, so the manifest counts as used …
        assert_eq!(index.hero.as_deref(), Some("skins/miku/nav-hero.png"));
        // … while the entries pointing at missing files are skipped.
        assert!(index.idle.is_none());
        assert!(slot(&index, "home").follower.is_none());
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod window_config_tests {
    use super::*;

    /// Reads the shipped configuration through the manifest directory, so the
    /// test does not depend on the working directory `cargo test` happens to
    /// be started from.
    fn window_config(label: &str) -> serde_json::Value {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tauri.conf.json");
        let raw = std::fs::read_to_string(&path).expect("tauri.conf.json");
        let value: serde_json::Value = serde_json::from_str(&raw).expect("json");
        let windows = value["app"]["windows"].as_array().expect("windows");
        windows
            .iter()
            .find(|window| window["label"] == label)
            .cloned()
            .expect("window")
    }

    #[test]
    fn webview2_state_combines_both_probes() {
        let version = |v: &str| Webview2Probe::Version(v.to_string());
        // A usable version from either path wins.
        assert_eq!(
            webview2_state(Webview2Probe::Unavailable, version("120.0.2210.91")),
            Webview2State::Present("120.0.2210.91".to_string())
        );
        assert_eq!(
            webview2_state(version("120.0.2210.91"), version("0.0.0.0")),
            Webview2State::Present("120.0.2210.91".to_string())
        );
        // Neither path could answer: unknown, and unknown never blocks.
        assert_eq!(
            webview2_state(Webview2Probe::Unavailable, Webview2Probe::Unavailable),
            Webview2State::Unknown
        );
        // A definitive "not installed" or a placeholder version is missing.
        assert_eq!(
            webview2_state(Webview2Probe::NotInstalled, Webview2Probe::Unavailable),
            Webview2State::Missing
        );
        assert_eq!(
            webview2_state(Webview2Probe::Unavailable, version("0.0.0.0")),
            Webview2State::Missing
        );
        assert_eq!(
            webview2_state(Webview2Probe::Unavailable, version("   ")),
            Webview2State::Missing
        );
    }

    /// The main window must not be created by Tauri before `setup`: it would
    /// start white and only receive the skin colour afterwards, which is the
    /// cold start white frame. `setup` builds it from the very same config
    /// entry with the skin background colour.
    ///
    /// A window added later with `create: true` is still built by Tauri before
    /// `setup` and will flash white; it has to join the `setup` loop instead.
    #[test]
    fn main_window_is_built_by_setup() {
        let main = window_config("main");
        assert_eq!(main["create"], serde_json::Value::Bool(false));
        // The rest of the window contract must stay in the config entry.
        assert_eq!(main["title"], "Seraphine");
        assert_eq!(main["width"], 1134);
        assert_eq!(main["height"], 826);
        assert_eq!(main["minWidth"], 960);
        assert_eq!(main["minHeight"], 640);
        assert_eq!(main["center"], true);
        assert_eq!(main["decorations"], false);
        assert_eq!(main["shadow"], true);
        assert_eq!(main["transparent"], false);
    }

    /// A configuration that cannot be read must still give the window a
    /// background: `ConfigStore::peek` is a `try_read` and yields `None` while
    /// a writer holds the lock.
    #[test]
    fn startup_colour_never_leaves_the_window_white() {
        // No configuration at all: the default bat canvas colour.
        assert_eq!(
            startup_window_color(None),
            Some(tauri::window::Color(0x14, 0x11, 0x1F, 0xFF))
        );

        // A known skin keeps its own colour …
        let mut config = AppConfig::default();
        config.theme.skin = "bat".into();
        assert_eq!(
            startup_window_color(Some(&config)),
            Some(tauri::window::Color(0x14, 0x11, 0x1F, 0xFF))
        );

        // … and an unknown value falls back to the default skin (bat).
        config.theme.skin = "miku".into();
        assert_eq!(
            startup_window_color(Some(&config)),
            Some(tauri::window::Color(0x14, 0x11, 0x1F, 0xFF))
        );

        // … and "none" still leaves the transparent path alone.
        config.theme.skin = "none".into();
        assert_eq!(startup_window_color(Some(&config)), None);
    }
}
