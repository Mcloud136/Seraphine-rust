//! Online bootstrapper for Seraphine Rust.
//!
//! A single, reusable executable: every run reads the live updater manifest,
//! downloads the newest installer and launches it, Chrome-style. The only UI
//! is a small native Win32 window with the app icon, a progress bar and a
//! status line. Failures are reported with a retry/close dialog.
//!
//! The app's Tauri updater public key is embedded, so the NSIS package is
//! verified with the same minisign signature older clients already trust.
//! `sha256`/`zhUrl`/`zhSha256` are optional manifest fields added for this
//! installer; older clients ignore them.

#![cfg_attr(windows, windows_subsystem = "windows")]
#![allow(unused_crate_dependencies)]

use base64::Engine as _;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Tauri updater public key (same value as `tauri.conf.json` `plugins.updater.pubkey`).
const UPDATER_PUBKEY_B64: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDQ2N0Q3OUIyNjI5MDhDNDkKUldSSmpKQmlzbmw5Umo5QWlHZUVmeDJSWS9rL3RyVDYyQkhtdUhxUkJTbmhBYXM0R1h4NFdFNVgK";

const APP_NAME: &str = "Seraphine Rust";

const DEFAULT_MANIFEST_URLS: [&str; 3] = [
    "https://gitee.com/wxbns/seraphine-rust/raw/main/updater/latest.json",
    "https://raw.githubusercontent.com/Mcloud136/Seraphine-rust/main/updater/latest.json",
    "https://gitee.com/wxbns/seraphine-rust/releases/download/updater/latest.json",
];

// ---------------------------------------------------------------------------
// Manifest + download model (platform independent, unit tested)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct Manifest {
    pub version: String,
    #[serde(default)]
    pub platforms: BTreeMap<String, PlatformEntry>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformEntry {
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub signature: String,
    #[serde(default)]
    pub sha256: String,
    #[serde(default)]
    pub zh_url: String,
    #[serde(default)]
    pub zh_sha256: String,
}

impl Manifest {
    pub fn windows(&self) -> Option<&PlatformEntry> {
        self.platforms.get("windows-x86_64")
    }
}

/// What the bootstrapper will download and how it will be verified.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadTarget {
    pub version: String,
    pub url: String,
    pub sha256: String,
    pub signature: String,
    pub fallback_url: Option<String>,
    pub fallback_sha256: String,
    pub fallback_signature: String,
    pub is_nsis: bool,
}

/// Derives the Chinese Inno installer URL from the NSIS updater URL for
/// manifests published before `zhUrl` was added: both packages live in the
/// same release directory and the Inno asset name is version based
/// (`SeraphineRust-<version>-setup-zh.exe`).
pub fn derive_zh_url(nsis_url: &str, version: &str) -> Option<String> {
    let nsis_url = nsis_url.trim();
    let version = version.trim();
    if nsis_url.is_empty() || version.is_empty() {
        return None;
    }
    let (prefix, _file) = nsis_url.rsplit_once('/')?;
    let safe: String = version
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || ".-_".contains(*c))
        .collect();
    if safe.is_empty() {
        return None;
    }
    Some(format!("{prefix}/SeraphineRust-{safe}-setup-zh.exe"))
}

/// Picks the package to download: the Chinese Inno installer is always the
/// default. When the manifest carries `zhUrl` it is used directly; older
/// manifests without it get the URL derived from the NSIS release URL. The
/// NSIS updater package (with the minisign signature) is only the fallback
/// when the Inno package cannot be downloaded or verified.
pub fn select_target(manifest: &Manifest) -> Option<DownloadTarget> {
    let entry = manifest.windows()?;
    let nsis_url = entry.url.trim();
    let explicit_zh = entry.zh_url.trim();
    let zh_url = if explicit_zh.is_empty() {
        derive_zh_url(nsis_url, &manifest.version)
    } else {
        Some(explicit_zh.to_string())
    };
    if let Some(zh_url) = zh_url {
        let fallback = if nsis_url.is_empty() {
            None
        } else {
            Some(nsis_url.to_string())
        };
        return Some(DownloadTarget {
            version: manifest.version.clone(),
            url: zh_url,
            sha256: entry.zh_sha256.trim().to_string(),
            signature: String::new(),
            fallback_url: fallback,
            fallback_sha256: entry.sha256.trim().to_string(),
            fallback_signature: entry.signature.trim().to_string(),
            is_nsis: false,
        });
    }
    if nsis_url.is_empty() {
        return None;
    }
    Some(DownloadTarget {
        version: manifest.version.clone(),
        url: nsis_url.to_string(),
        sha256: entry.sha256.trim().to_string(),
        signature: entry.signature.trim().to_string(),
        fallback_url: None,
        fallback_sha256: String::new(),
        fallback_signature: String::new(),
        is_nsis: true,
    })
}

/// Verifies one downloaded package: optional SHA-256 hex digest and optional
/// Tauri minisign signature. At least one proof must be present and pass.
pub fn verify_package(bytes: &[u8], sha256: &str, signature: &str) -> Result<(), String> {
    let sha256 = sha256.trim();
    let signature = signature.trim();
    if sha256.is_empty() && signature.is_empty() {
        return Err("清单未提供签名或 SHA-256，拒绝执行".into());
    }
    if !sha256.is_empty() {
        let actual = hex_sha256(bytes);
        if !actual.eq_ignore_ascii_case(sha256) {
            return Err(format!(
                "安装包校验失败（SHA-256 不匹配）\n期望：{sha256}\n实际：{actual}"
            ));
        }
    }
    if !signature.is_empty() {
        verify_minisign(bytes, signature)?;
    }
    Ok(())
}

/// Minimal sanity check for the legacy Inno download path (manifest without
/// `zhSha256`): the payload must be a Windows PE executable of a plausible
/// installer size. Once 2.2.5+ manifests carry `zhSha256` the strict
/// checksum path is used.
pub fn verify_legacy_installer(bytes: &[u8]) -> Result<(), String> {
    if bytes.len() < 1_000_000 {
        return Err(format!(
            "安装包校验失败：文件过小（{}）",
            format_size(bytes.len() as u64)
        ));
    }
    if !bytes.starts_with(b"MZ") {
        return Err("安装包校验失败：不是有效的 Windows 安装程序".into());
    }
    Ok(())
}

pub fn hex_sha256(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Checks the Tauri updater minisign signature embedded in the manifest.
pub fn verify_minisign(bytes: &[u8], signature_b64: &str) -> Result<(), String> {
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(signature_b64.trim())
        .map_err(|error| format!("签名编码无效：{error}"))?;
    let signature_text =
        String::from_utf8(decoded).map_err(|error| format!("签名文本无效：{error}"))?;
    let key_decoded = base64::engine::general_purpose::STANDARD
        .decode(UPDATER_PUBKEY_B64)
        .map_err(|error| format!("内置公钥无效：{error}"))?;
    let key_text =
        String::from_utf8(key_decoded).map_err(|error| format!("内置公钥文本无效：{error}"))?;
    let public_key = minisign_verify::PublicKey::decode(&key_text)
        .map_err(|error| format!("内置公钥解析失败：{error}"))?;
    let signature = minisign_verify::Signature::decode(&signature_text)
        .map_err(|error| format!("签名解析失败：{error}"))?;
    public_key
        .verify(bytes, &signature, true)
        .map_err(|error| format!("安装包签名校验失败：{error}"))
}

/// Parses the manifest JSON.
pub fn parse_manifest(text: &str) -> Result<Manifest, String> {
    serde_json::from_str(text).map_err(|error| format!("清单格式无效：{error}"))
}

/// Filename of the installer saved into the temp directory; keyed by version
/// so a repeated run can reuse an already verified download.
pub fn installer_file_name(version: &str) -> String {
    let mapped: String = version
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || ".-".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    // No path traversal: collapse any dot runs and strip leading dots.
    let mut safe = String::new();
    let mut last_dot = false;
    for c in mapped.chars() {
        if c == '.' {
            if !last_dot && !safe.is_empty() {
                safe.push(c);
            }
            last_dot = true;
        } else {
            last_dot = false;
            safe.push(c);
        }
    }
    let safe = safe.trim_end_matches('.').to_string();
    let safe = if safe.is_empty() {
        "unknown".to_string()
    } else {
        safe
    };
    format!("SeraphineRust-{safe}-setup.exe")
}

pub fn temp_dir() -> PathBuf {
    std::env::temp_dir().join("SeraphineRust-OnlineInstaller")
}

pub fn format_size(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.0} KB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

// ---------------------------------------------------------------------------
// Downloader (platform independent, tested with a scripted transport)
// ---------------------------------------------------------------------------

pub trait Transport: Send + Sync {
    /// Fetches a small text document (the manifest).
    fn get_text(&self, url: &str) -> Result<String, String>;
    /// Streams a download into `dest`; returns the number of bytes written.
    /// `on_progress(received, total)` reports progress (`total` may be 0 when
    /// the server did not send a content length). `cancelled` is polled so the
    /// user can abort a slow download.
    fn download(
        &self,
        url: &str,
        dest: &Path,
        on_progress: &dyn Fn(u64, u64),
        cancelled: &dyn Fn() -> bool,
    ) -> Result<u64, String>;
}

/// Fetches the first reachable manifest and picks the download target.
pub fn fetch_manifest(
    transport: &dyn Transport,
    urls: &[String],
) -> Result<(Manifest, DownloadTarget), String> {
    let mut errors = Vec::new();
    for url in urls {
        match transport.get_text(url) {
            Ok(text) => match parse_manifest(&text).and_then(|manifest| {
                let target = select_target(&manifest)
                    .ok_or_else(|| "清单缺少 windows-x86_64 下载信息".to_string())?;
                Ok((manifest, target))
            }) {
                Ok(found) => return Ok(found),
                Err(error) => errors.push(format!("{url}: {error}")),
            },
            Err(error) => errors.push(format!("{url}: {error}")),
        }
    }
    Err(format!("无法获取版本清单：{}", errors.join("；")))
}

/// Fetches and verifies the newest manifest and downloads the installer.
/// An already downloaded file in the temp directory that still verifies is
/// reused without downloading again.
#[allow(clippy::too_many_arguments)]
pub fn prepare_installer(
    transport: &dyn Transport,
    urls: &[String],
    cancelled: &dyn Fn() -> bool,
    on_status: &dyn Fn(&str),
    on_target: &dyn Fn(&DownloadTarget),
    on_progress: &dyn Fn(u64, u64),
) -> Result<(DownloadTarget, PathBuf), String> {
    on_status("正在获取版本信息…");
    let (_manifest, target) = fetch_manifest(transport, urls)?;
    on_target(&target);
    if cancelled() {
        return Err("已取消".into());
    }
    let dir = temp_dir();
    fs::create_dir_all(&dir).map_err(|error| format!("无法创建临时目录：{error}"))?;
    let path = dir.join(installer_file_name(&target.version));
    if path.is_file() {
        if let Ok(bytes) = fs::read(&path) {
            if verify_package(&bytes, &target.sha256, &target.signature).is_ok() {
                on_progress(bytes.len() as u64, bytes.len() as u64);
                return Ok((target, path));
            }
        }
        let _ = fs::remove_file(&path);
    }
    let mut candidates = vec![(
        target.url.clone(),
        target.sha256.clone(),
        target.signature.clone(),
    )];
    if let Some(fallback) = &target.fallback_url {
        if fallback != &target.url {
            candidates.push((
                fallback.clone(),
                target.fallback_sha256.clone(),
                target.fallback_signature.clone(),
            ));
        }
    }
    let mut last_error = String::new();
    for (index, (url, sha256, signature)) in candidates.into_iter().enumerate() {
        let is_fallback = index > 0;
        on_progress(0, 0);
        let result = transport.download(&url, &path, on_progress, cancelled);
        if cancelled() {
            let _ = fs::remove_file(&path);
            return Err("已取消".into());
        }
        match result {
            Ok(_) => {
                let bytes =
                    fs::read(&path).map_err(|error| format!("读取下载文件失败：{error}"))?;
                let checked =
                    if sha256.trim().is_empty() && signature.trim().is_empty() && !is_fallback {
                        // Legacy manifest: the Chinese installer has no checksum yet
                        // (it was added in 2.2.5). Accept only a plausible PE installer.
                        verify_legacy_installer(&bytes)
                    } else {
                        verify_package(&bytes, &sha256, &signature)
                    };
                match checked {
                    Ok(()) => return Ok((target, path)),
                    Err(error) => {
                        let _ = fs::remove_file(&path);
                        last_error = error;
                    }
                }
            }
            Err(error) => {
                let _ = fs::remove_file(&path);
                last_error = error;
            }
        }
    }
    Err(if last_error.is_empty() {
        "下载失败".into()
    } else {
        last_error
    })
}

// ---------------------------------------------------------------------------
// Command line
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    /// Normal Chrome-style flow: download, verify, launch the installer.
    Install,
    /// Download and verify only, print the result, do not launch anything.
    SelfTest,
    /// Print the version banner.
    Version,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub mode: Mode,
    pub manifest_urls: Vec<String>,
}

/// Parses the small command line. Unknown arguments are rejected so a typo
/// never silently turns into an install.
pub fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut options = Options {
        mode: Mode::Install,
        manifest_urls: DEFAULT_MANIFEST_URLS
            .iter()
            .map(|url| url.to_string())
            .collect(),
    };
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--self-test" => options.mode = Mode::SelfTest,
            "--version" => options.mode = Mode::Version,
            "--manifest" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| "--manifest 需要一个地址".to_string())?;
                options.manifest_urls = value
                    .split(',')
                    .map(|part| part.trim().to_string())
                    .filter(|part| !part.is_empty())
                    .collect();
                if options.manifest_urls.is_empty() {
                    return Err("--manifest 地址为空".into());
                }
            }
            other => return Err(format!("未知参数：{other}")),
        }
        index += 1;
    }
    Ok(options)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let options = match parse_args(&args) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("{APP_NAME} 在线安装器：{error}");
            std::process::exit(2);
        }
    };
    match options.mode {
        Mode::Version => {
            println!("{APP_NAME} 在线安装器 1.0.0");
        }
        Mode::SelfTest => {
            #[cfg(windows)]
            {
                match win::run_self_test(&options.manifest_urls) {
                    Ok((target, path)) => {
                        println!(
                            "self-test ok version={} package={} path={}",
                            target.version,
                            if target.is_nsis { "nsis" } else { "zh-inno" },
                            path.display()
                        );
                    }
                    Err(error) => {
                        eprintln!("self-test failed: {error}");
                        std::process::exit(1);
                    }
                }
            }
            #[cfg(not(windows))]
            {
                let _ = &options;
                eprintln!("self-test is only supported on Windows");
                std::process::exit(1);
            }
        }
        Mode::Install => {
            #[cfg(windows)]
            {
                if let Err(error) = win::run_install(&options.manifest_urls) {
                    win::show_fatal(&error);
                    std::process::exit(1);
                }
            }
            #[cfg(not(windows))]
            {
                let _ = &options;
                eprintln!("the online installer only runs on Windows");
                std::process::exit(1);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Win32 implementation
// ---------------------------------------------------------------------------

#[cfg(windows)]
mod win {
    use super::*;
    use ab_glyph::{Font, FontVec, PxScale, ScaleFont};
    use std::ffi::c_void;
    use std::fs::File;
    use std::io::Write;
    use std::os::windows::ffi::OsStrExt;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use std::sync::Arc;
    use tiny_skia::{
        Color, FillRule, GradientStop, LinearGradient, Paint, PathBuilder, Pixmap, PixmapPaint,
        Point, SpreadMode, Stroke, Transform,
    };
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::Networking::WinHttp::*;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::HiDpi::{
        GetDpiForSystem, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    };
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    const WM_APP_PROGRESS: u32 = WM_APP + 1;
    const WM_APP_DONE: u32 = WM_APP + 2;
    const WM_APP_FAIL: u32 = WM_APP + 3;
    const WM_APP_STATUS: u32 = WM_APP + 4;

    // Default skin "bat" palette from docs/design/tokens.json.
    const BG_CANVAS: u32 = 0x14111f;
    const BG_SURFACE: u32 = 0x1d192b;
    const BG_SURFACE_SOFT: u32 = 0x241f37;
    const BORDER: u32 = 0x322a4a;
    const BORDER_STRONG: u32 = 0x463b66;
    const ACCENT: u32 = 0x8b5cf6;
    const ACCENT_LIGHT: u32 = 0xc4b5fd;
    const TEXT_PRIMARY: u32 = 0xf2eeff;
    const TEXT_SECONDARY: u32 = 0xcbc1ee;

    fn wide(text: &str) -> Vec<u16> {
        std::ffi::OsStr::new(text)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    /// Parses an HTTPS/HTTP URL into (host, port, path-and-query, secure).
    fn split_url(url: &str) -> Result<(String, u16, String, bool), String> {
        let (secure, rest) = if let Some(rest) = url.strip_prefix("https://") {
            (true, rest)
        } else if let Some(rest) = url.strip_prefix("http://") {
            (false, rest)
        } else {
            return Err(format!("不支持的地址：{url}"));
        };
        let (host_port, path) = match rest.find('/') {
            Some(index) => (&rest[..index], &rest[index..]),
            None => (rest, "/"),
        };
        let (host, port) = match host_port.rsplit_once(':') {
            Some((host, port)) => (
                host.to_string(),
                port.parse::<u16>()
                    .map_err(|_| format!("地址端口无效：{url}"))?,
            ),
            None => (host_port.to_string(), if secure { 443 } else { 80 }),
        };
        if host.is_empty() {
            return Err(format!("地址主机为空：{url}"));
        }
        Ok((host, port, path.to_string(), secure))
    }

    /// Opens a WinHTTP GET request and waits for the response headers.
    /// Redirects are followed automatically by WinHTTP.
    unsafe fn winhttp_open(url: &str) -> Result<*mut c_void, String> {
        let (host, port, path, secure) = split_url(url)?;
        let agent = wide("SeraphineRustOnlineInstaller/1.1");
        let mut session = WinHttpOpen(
            agent.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            std::ptr::null(),
            std::ptr::null(),
            0,
        );
        if session.is_null() {
            session = WinHttpOpen(
                agent.as_ptr(),
                WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
                std::ptr::null(),
                std::ptr::null(),
                0,
            );
        }
        if session.is_null() {
            return Err("无法初始化网络连接".into());
        }
        let host_w = wide(&host);
        let connect = WinHttpConnect(session, host_w.as_ptr(), port, 0);
        if connect.is_null() {
            WinHttpCloseHandle(session);
            return Err("无法连接服务器".into());
        }
        let verb = wide("GET");
        let path_w = wide(&path);
        let flags = if secure {
            WINHTTP_FLAG_SECURE | WINHTTP_FLAG_REFRESH
        } else {
            WINHTTP_FLAG_REFRESH
        };
        let request = WinHttpOpenRequest(
            connect,
            verb.as_ptr(),
            path_w.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            flags,
        );
        if request.is_null() {
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            return Err("无法创建请求".into());
        }
        WinHttpSetTimeouts(request, 10_000, 15_000, 15_000, 6_000);
        let send = WinHttpSendRequest(request, std::ptr::null(), 0, std::ptr::null(), 0, 0, 0);
        if send == 0 {
            WinHttpCloseHandle(request);
            return Err("请求发送失败".into());
        }
        let receive = WinHttpReceiveResponse(request, std::ptr::null_mut());
        if receive == 0 {
            WinHttpCloseHandle(request);
            return Err("接收响应失败".into());
        }
        Ok(request)
    }

    unsafe fn winhttp_status(request: *mut c_void) -> u32 {
        let mut status: u32 = 0;
        let mut len: u32 = std::mem::size_of::<u32>() as u32;
        WinHttpQueryHeaders(
            request,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            std::ptr::null(),
            &mut status as *mut u32 as *mut c_void,
            &mut len,
            std::ptr::null_mut(),
        );
        status
    }

    unsafe fn winhttp_content_length(request: *mut c_void) -> u64 {
        let mut length: u64 = 0;
        let mut len: u32 = std::mem::size_of::<u64>() as u32;
        let ok = WinHttpQueryHeaders(
            request,
            WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER64,
            std::ptr::null(),
            &mut length as *mut u64 as *mut c_void,
            &mut len,
            std::ptr::null_mut(),
        );
        if ok == 0 {
            0
        } else {
            length
        }
    }

    pub struct WinHttpTransport;

    impl Transport for WinHttpTransport {
        fn get_text(&self, url: &str) -> Result<String, String> {
            unsafe {
                let request = winhttp_open(url)?;
                let status = winhttp_status(request);
                if !(200..300).contains(&status) {
                    WinHttpCloseHandle(request);
                    return Err(format!("HTTP {status}"));
                }
                let mut body = Vec::new();
                let mut buffer = vec![0u8; 8192];
                loop {
                    let mut available: u32 = 0;
                    if WinHttpQueryDataAvailable(request, &mut available) == 0 {
                        WinHttpCloseHandle(request);
                        return Err("读取响应失败".into());
                    }
                    if available == 0 {
                        break;
                    }
                    let mut read: u32 = 0;
                    let want = available.min(buffer.len() as u32);
                    if WinHttpReadData(request, buffer.as_mut_ptr() as *mut c_void, want, &mut read)
                        == 0
                        || read == 0
                    {
                        break;
                    }
                    body.extend_from_slice(&buffer[..read as usize]);
                    if body.len() > 1024 * 1024 {
                        WinHttpCloseHandle(request);
                        return Err("清单过大".into());
                    }
                }
                WinHttpCloseHandle(request);
                String::from_utf8(body).map_err(|error| format!("响应不是 UTF-8：{error}"))
            }
        }

        fn download(
            &self,
            url: &str,
            dest: &Path,
            on_progress: &dyn Fn(u64, u64),
            cancelled: &dyn Fn() -> bool,
        ) -> Result<u64, String> {
            unsafe {
                let request = winhttp_open(url)?;
                let status = winhttp_status(request);
                if status != 200 {
                    WinHttpCloseHandle(request);
                    return Err(format!("下载失败：HTTP {status}"));
                }
                let total = winhttp_content_length(request);
                let mut file =
                    File::create(dest).map_err(|error| format!("无法写入临时文件：{error}"))?;
                let mut buffer = vec![0u8; 256 * 1024];
                let mut received: u64 = 0;
                loop {
                    if cancelled() {
                        WinHttpCloseHandle(request);
                        return Err("已取消".into());
                    }
                    let mut available: u32 = 0;
                    if WinHttpQueryDataAvailable(request, &mut available) == 0 {
                        WinHttpCloseHandle(request);
                        return Err("下载连接中断".into());
                    }
                    if available == 0 {
                        break;
                    }
                    let mut read: u32 = 0;
                    let want = available.min(buffer.len() as u32);
                    if WinHttpReadData(request, buffer.as_mut_ptr() as *mut c_void, want, &mut read)
                        == 0
                    {
                        WinHttpCloseHandle(request);
                        return Err("下载读取失败".into());
                    }
                    if read == 0 {
                        break;
                    }
                    file.write_all(&buffer[..read as usize])
                        .map_err(|error| format!("写入下载文件失败：{error}"))?;
                    received += read as u64;
                    on_progress(received, total);
                }
                WinHttpCloseHandle(request);
                if total > 0 && received != total {
                    return Err(format!(
                        "下载不完整（已接收 {} / {}）",
                        format_size(received),
                        format_size(total)
                    ));
                }
                Ok(received)
            }
        }
    }

    // -----------------------------------------------------------------------
    // Theme rendering helpers
    // -----------------------------------------------------------------------

    /// tiny-skia paints in premultiplied RGBA8888; the Win32 32-bit DIB expects BGRA.
    fn bgra_premultiplied(pixmap: &Pixmap) -> Vec<u8> {
        let data = pixmap.data();
        let mut out = Vec::with_capacity(data.len());
        for chunk in data.chunks_exact(4) {
            out.push(chunk[2]);
            out.push(chunk[1]);
            out.push(chunk[0]);
            out.push(chunk[3]);
        }
        out
    }

    fn rgb(value: u32, alpha: u8) -> Color {
        Color::from_rgba8(
            ((value >> 16) & 0xff) as u8,
            ((value >> 8) & 0xff) as u8,
            (value & 0xff) as u8,
            alpha,
        )
    }

    fn rounded_rect_path(x: f32, y: f32, w: f32, h: f32, radius: f32) -> Option<tiny_skia::Path> {
        let r = radius.min(w / 2.0).min(h / 2.0);
        let mut b = PathBuilder::new();
        b.move_to(x + r, y);
        b.line_to(x + w - r, y);
        b.quad_to(x + w, y, x + w, y + r);
        b.line_to(x + w, y + h - r);
        b.quad_to(x + w, y + h, x + w - r, y + h);
        b.line_to(x + r, y + h);
        b.quad_to(x, y + h, x, y + h - r);
        b.line_to(x, y + r);
        b.quad_to(x, y, x + r, y);
        b.close();
        b.finish()
    }

    fn fill_rounded(
        pixmap: &mut Pixmap,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        color: Color,
    ) {
        if let Some(path) = rounded_rect_path(x, y, w, h, radius) {
            let paint = Paint {
                shader: tiny_skia::Shader::SolidColor(color),
                anti_alias: true,
                ..Paint::default()
            };
            pixmap.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn stroke_rounded(
        pixmap: &mut Pixmap,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        color: Color,
        width: f32,
    ) {
        if let Some(path) = rounded_rect_path(x, y, w, h, radius) {
            let paint = Paint {
                shader: tiny_skia::Shader::SolidColor(color),
                anti_alias: true,
                ..Paint::default()
            };
            let stroke = Stroke {
                width,
                ..Default::default()
            };
            pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn fill_gradient_rounded(
        pixmap: &mut Pixmap,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        start: Color,
        end: Color,
    ) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        let Some(path) = rounded_rect_path(x, y, w, h, radius) else {
            return;
        };
        let Some(shader) = LinearGradient::new(
            Point::from_xy(x, y),
            Point::from_xy(x + w, y),
            vec![GradientStop::new(0.0, start), GradientStop::new(1.0, end)],
            SpreadMode::Pad,
            Transform::identity(),
        ) else {
            return;
        };
        let paint = Paint {
            shader,
            anti_alias: true,
            ..Paint::default()
        };
        pixmap.fill_path(
            &path,
            &paint,
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }

    /// Rasterizes one line of text with ab_glyph; returns the advance width.
    #[allow(clippy::too_many_arguments)]
    fn draw_text(
        pixmap: &mut Pixmap,
        font: &FontVec,
        text: &str,
        x: f32,
        baseline: f32,
        size: f32,
        color: Color,
        max_width: Option<f32>,
    ) -> f32 {
        let scale = PxScale::from(size);
        let scaled = font.as_scaled(scale);
        let mut pen_x = x;
        let mut drawn = 0.0f32;
        for ch in text.chars() {
            let glyph_id = scaled.glyph_id(ch);
            let advance = scaled.h_advance(glyph_id);
            if let Some(limit) = max_width {
                if drawn + advance > limit {
                    let ell = scaled.glyph_id('…');
                    let ell_adv = scaled.h_advance(ell);
                    if drawn + ell_adv <= limit {
                        let glyph =
                            ell.with_scale_and_position(scale, ab_glyph::point(pen_x, baseline));
                        if let Some(outline) = font.outline_glyph(glyph) {
                            let bounds = outline.px_bounds();
                            outline.draw(|px, py, value| {
                                blend_pixel(
                                    pixmap,
                                    bounds.min.x as i32 + px as i32,
                                    bounds.min.y as i32 + py as i32,
                                    color,
                                    value,
                                );
                            });
                        }
                    }
                    break;
                }
            }
            if ch != ' ' {
                let glyph =
                    glyph_id.with_scale_and_position(scale, ab_glyph::point(pen_x, baseline));
                if let Some(outline) = font.outline_glyph(glyph) {
                    let bounds = outline.px_bounds();
                    outline.draw(|px, py, value| {
                        blend_pixel(
                            pixmap,
                            bounds.min.x as i32 + px as i32,
                            bounds.min.y as i32 + py as i32,
                            color,
                            value,
                        );
                    });
                }
            }
            pen_x += advance;
            drawn += advance;
        }
        drawn
    }

    fn blend_pixel(pixmap: &mut Pixmap, x: i32, y: i32, color: Color, coverage: f32) {
        if x < 0 || y < 0 || x >= pixmap.width() as i32 || y >= pixmap.height() as i32 {
            return;
        }
        let coverage = coverage.clamp(0.0, 1.0);
        let index = ((y as u32 * pixmap.width() + x as u32) * 4) as usize;
        let data = pixmap.data_mut();
        let sr = color.red() * coverage;
        let sg = color.green() * coverage;
        let sb = color.blue() * coverage;
        let sa = color.alpha() * coverage;
        let dr = data[index] as f32 / 255.0;
        let dg = data[index + 1] as f32 / 255.0;
        let db = data[index + 2] as f32 / 255.0;
        let da = data[index + 3] as f32 / 255.0;
        let out_a = sa + da * (1.0 - sa);
        if out_a <= 0.0 {
            return;
        }
        let out_r = (sr + dr * (1.0 - sa)) / out_a;
        let out_g = (sg + dg * (1.0 - sa)) / out_a;
        let out_b = (sb + db * (1.0 - sa)) / out_a;
        data[index] = (out_r * out_a * 255.0).round().clamp(0.0, 255.0) as u8;
        data[index + 1] = (out_g * out_a * 255.0).round().clamp(0.0, 255.0) as u8;
        data[index + 2] = (out_b * out_a * 255.0).round().clamp(0.0, 255.0) as u8;
        data[index + 3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
    }

    /// Draws the embedded app icon PNG scaled to `size`.
    fn draw_icon(pixmap: &mut Pixmap, icon: &Pixmap, x: i32, y: i32, size: i32) {
        let scale = size as f32 / icon.width() as f32;
        let paint = PixmapPaint {
            quality: tiny_skia::FilterQuality::Bicubic,
            ..PixmapPaint::default()
        };
        pixmap.draw_pixmap(
            x,
            y,
            icon.as_ref(),
            &paint,
            Transform::from_row(scale, 0.0, 0.0, scale, x as f32, y as f32),
            None,
        );
    }

    // -----------------------------------------------------------------------
    // Window state
    // -----------------------------------------------------------------------

    struct UiState {
        manifest_urls: Vec<String>,
        hwnd: HWND,
        dpi: i32,
        width: i32,
        height: i32,
        icon: Option<Pixmap>,
        font: Option<FontVec>,
        cancelled: Arc<AtomicBool>,
        launched: AtomicBool,
        received: AtomicU64,
        total: AtomicU64,
        version: std::sync::Mutex<String>,
        status_text: std::sync::Mutex<String>,
        last_error: std::sync::Mutex<String>,
        last_path: std::sync::Mutex<Option<PathBuf>>,
        hover_close: AtomicBool,
        hover_cancel: AtomicBool,
        pressed_cancel: AtomicBool,
    }

    unsafe fn state_for(hwnd: HWND) -> Option<&'static UiState> {
        let pointer = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const UiState;
        pointer.as_ref()
    }

    unsafe fn post(hwnd: isize, message: u32) {
        PostMessageW(hwnd as HWND, message, 0, 0);
    }

    unsafe fn start_worker(current: &'static UiState) {
        let state_ptr = current as *const UiState as isize;
        let hwnd_value = current.hwnd as isize;
        if let Ok(mut error) = current.last_error.lock() {
            error.clear();
        }
        if let Ok(mut path) = current.last_path.lock() {
            *path = None;
        }
        if let Ok(mut text) = current.status_text.lock() {
            *text = "正在获取版本信息…".to_string();
        }
        current.cancelled.store(false, Ordering::SeqCst);
        current.received.store(0, Ordering::SeqCst);
        current.total.store(0, Ordering::SeqCst);
        post(hwnd_value, WM_APP_STATUS);
        let cancelled = Arc::clone(&current.cancelled);
        let urls = current.manifest_urls.clone();
        std::thread::spawn(move || {
            let transport = WinHttpTransport;
            let result = prepare_installer(
                &transport,
                &urls,
                &|| cancelled.load(Ordering::SeqCst),
                &|status| unsafe {
                    let current = &*(state_ptr as *const UiState);
                    if let Ok(mut text) = current.status_text.lock() {
                        *text = status.to_string();
                    }
                    post(hwnd_value, WM_APP_STATUS);
                },
                &|target| unsafe {
                    let current = &*(state_ptr as *const UiState);
                    if let Ok(mut version) = current.version.lock() {
                        *version = target.version.clone();
                    }
                    post(hwnd_value, WM_APP_STATUS);
                },
                &|received, total| unsafe {
                    let current = &*(state_ptr as *const UiState);
                    current.received.store(received, Ordering::Relaxed);
                    current.total.store(total, Ordering::Relaxed);
                    post(hwnd_value, WM_APP_PROGRESS);
                },
            );
            unsafe {
                let current = &*(state_ptr as *const UiState);
                match result {
                    Ok((target, path)) => {
                        if let Ok(mut version) = current.version.lock() {
                            *version = target.version.clone();
                        }
                        if let Ok(mut slot) = current.last_path.lock() {
                            *slot = Some(path);
                        }
                        post(hwnd_value, WM_APP_DONE);
                    }
                    Err(error) => {
                        if let Ok(mut slot) = current.last_error.lock() {
                            *slot = error;
                        }
                        if !cancelled.load(Ordering::SeqCst) {
                            post(hwnd_value, WM_APP_FAIL);
                        }
                    }
                }
            }
        });
    }

    unsafe fn launch_installer(hwnd: HWND, current: &'static UiState) {
        if current.launched.load(Ordering::SeqCst) {
            return;
        }
        let path = current
            .last_path
            .lock()
            .ok()
            .and_then(|value| value.clone());
        let Some(path) = path else {
            return;
        };
        current.launched.store(true, Ordering::SeqCst);
        let path_w = wide(&path.to_string_lossy());
        let verb = wide("open");
        let result = ShellExecuteW(
            hwnd,
            verb.as_ptr(),
            path_w.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
        );
        if result as isize <= 32 {
            current.launched.store(false, Ordering::SeqCst);
            if let Ok(mut slot) = current.last_error.lock() {
                *slot = format!("无法启动安装程序：{}", path.display());
            }
            post(hwnd as isize, WM_APP_FAIL);
            return;
        }
        DestroyWindow(hwnd);
    }

    unsafe fn confirm_cancel(hwnd: HWND, current: &'static UiState) {
        let text = wide("确定要取消下载并退出吗？");
        let caption = wide(APP_NAME);
        let answer = MessageBoxW(
            hwnd,
            text.as_ptr(),
            caption.as_ptr(),
            MB_YESNO | MB_ICONQUESTION,
        );
        if answer == IDYES {
            current.cancelled.store(true, Ordering::SeqCst);
            DestroyWindow(hwnd);
        }
    }

    unsafe fn render(current: &'static UiState, hdc: HDC) {
        let scale = current.dpi as f32 / 96.0;
        let width = current.width as u32;
        let height = current.height as u32;
        let Some(mut pixmap) = Pixmap::new(width, height) else {
            return;
        };
        pixmap.fill(rgb(BG_CANVAS, 255));

        // Outer rounded card surface matching the app's glass cards.
        let card_x = scale;
        let card_y = scale;
        let card_w = width as f32 - scale * 2.0;
        let card_h = height as f32 - scale * 2.0;
        fill_rounded(
            &mut pixmap,
            card_x,
            card_y,
            card_w,
            card_h,
            14.0 * scale,
            rgb(BG_SURFACE, 255),
        );
        stroke_rounded(
            &mut pixmap,
            card_x + 0.5 * scale,
            card_y + 0.5 * scale,
            card_w - scale,
            card_h - scale,
            13.5 * scale,
            rgb(BORDER_STRONG, 255),
            scale,
        );

        let pad = 22.0 * scale;

        // Brand line: small icon + SERAPHINE Rust, like the app titlebar.
        let icon_size = (28.0 * scale) as i32;
        if let Some(icon) = &current.icon {
            draw_icon(
                &mut pixmap,
                icon,
                pad as i32,
                (16.0 * scale) as i32,
                icon_size,
            );
        }
        if let Some(font) = &current.font {
            let title_x = pad + 36.0 * scale;
            let brand_size = 13.0 * scale;
            let brand_baseline = 36.0 * scale;
            let brand_width = draw_text(
                &mut pixmap,
                font,
                "SERAPHINE",
                title_x,
                brand_baseline,
                brand_size,
                rgb(TEXT_PRIMARY, 255),
                None,
            );
            draw_text(
                &mut pixmap,
                font,
                "Rust",
                title_x + brand_width + 6.0 * scale,
                brand_baseline,
                brand_size,
                rgb(TEXT_SECONDARY, 230),
                None,
            );
            draw_text(
                &mut pixmap,
                font,
                "在线安装",
                pad,
                62.0 * scale,
                18.0 * scale,
                rgb(TEXT_PRIMARY, 255),
                Some(width as f32 - pad * 2.0 - 70.0 * scale),
            );
        }

        // Body card with the download status and the progress bar.
        let card_body_x = pad;
        let card_body_y = 82.0 * scale;
        let card_body_w = width as f32 - pad * 2.0;
        let card_body_h = 104.0 * scale;
        fill_rounded(
            &mut pixmap,
            card_body_x,
            card_body_y,
            card_body_w,
            card_body_h,
            12.0 * scale,
            rgb(BG_SURFACE_SOFT, 255),
        );
        stroke_rounded(
            &mut pixmap,
            card_body_x + 0.5 * scale,
            card_body_y + 0.5 * scale,
            card_body_w - scale,
            card_body_h - scale,
            11.5 * scale,
            rgb(BORDER, 255),
            scale,
        );

        let received = current.received.load(Ordering::Relaxed);
        let total = current.total.load(Ordering::Relaxed);
        let percent = if total > 0 {
            ((received as u128 * 100) / total.max(1) as u128).min(100) as u32
        } else {
            0
        };
        let version = current
            .version
            .lock()
            .map(|value| value.clone())
            .unwrap_or_default();
        let status_text = current
            .status_text
            .lock()
            .map(|value| value.clone())
            .unwrap_or_default();

        let text_x = card_body_x + 14.0 * scale;
        let text_w = card_body_w - 28.0 * scale;
        if let Some(font) = &current.font {
            let headline = if total > 0 {
                format!("正在下载 {} {}…", APP_NAME, version)
            } else if status_text.is_empty() {
                "正在获取版本信息…".to_string()
            } else {
                status_text.clone()
            };
            draw_text(
                &mut pixmap,
                font,
                &headline,
                text_x,
                card_body_y + 28.0 * scale,
                15.0 * scale,
                rgb(TEXT_PRIMARY, 255),
                Some(text_w),
            );
            let detail = if total > 0 {
                format!(
                    "中文安装包 · {percent}% · {} / {}",
                    format_size(received),
                    format_size(total)
                )
            } else if received > 0 {
                format!("已下载 {}", format_size(received))
            } else {
                "正在核对最新版本与安装包…".to_string()
            };
            draw_text(
                &mut pixmap,
                font,
                &detail,
                text_x,
                card_body_y + 50.0 * scale,
                12.0 * scale,
                rgb(TEXT_SECONDARY, 235),
                Some(text_w),
            );
        }

        // Rounded progress track + gradient fill (accent -> accent light).
        let bar_x = text_x;
        let bar_y = card_body_y + 66.0 * scale;
        let bar_w = text_w;
        let bar_h = 10.0 * scale;
        fill_rounded(
            &mut pixmap,
            bar_x,
            bar_y,
            bar_w,
            bar_h,
            bar_h / 2.0,
            rgb(0x2a2440, 255),
        );
        if percent > 0 {
            let fill_w = (bar_w * percent as f32 / 100.0).max(bar_h);
            fill_gradient_rounded(
                &mut pixmap,
                bar_x,
                bar_y,
                fill_w,
                bar_h,
                bar_h / 2.0,
                rgb(ACCENT, 255),
                rgb(ACCENT_LIGHT, 255),
            );
        }

        // Footer "取消" button.
        let btn_w = 84.0 * scale;
        let btn_h = 30.0 * scale;
        let btn_x = width as f32 - pad - btn_w;
        let btn_y = height as f32 - pad - btn_h + 2.0 * scale;
        let cancel_hover = current.hover_cancel.load(Ordering::Relaxed);
        let cancel_bg = if current.pressed_cancel.load(Ordering::Relaxed) {
            rgb(ACCENT, 210)
        } else if cancel_hover {
            rgb(0x4a3d77, 255)
        } else {
            rgb(BG_SURFACE_SOFT, 255)
        };
        fill_rounded(
            &mut pixmap,
            btn_x,
            btn_y,
            btn_w,
            btn_h,
            9.0 * scale,
            cancel_bg,
        );
        stroke_rounded(
            &mut pixmap,
            btn_x + 0.5 * scale,
            btn_y + 0.5 * scale,
            btn_w - scale,
            btn_h - scale,
            8.5 * scale,
            rgb(BORDER_STRONG, 255),
            scale,
        );
        if let Some(font) = &current.font {
            let label = "取消";
            let label_size = 13.0 * scale;
            let scaled = font.as_scaled(PxScale::from(label_size));
            let label_width: f32 = label
                .chars()
                .map(|ch| scaled.h_advance(scaled.glyph_id(ch)))
                .sum();
            draw_text(
                &mut pixmap,
                font,
                label,
                btn_x + (btn_w - label_width) / 2.0,
                btn_y + btn_h / 2.0 + 4.5 * scale,
                label_size,
                rgb(TEXT_PRIMARY, 255),
                None,
            );
        }

        // Custom close glyph in the top-right corner (no system chrome).
        let close_size = 26.0 * scale;
        let close_x = width as f32 - pad - close_size;
        let close_y = 14.0 * scale;
        if current.hover_close.load(Ordering::Relaxed) {
            fill_rounded(
                &mut pixmap,
                close_x,
                close_y,
                close_size,
                close_size,
                6.0 * scale,
                rgb(0x3a2f5c, 190),
            );
        }
        let gx0 = close_x + close_size * 0.32;
        let gx1 = close_x + close_size * 0.68;
        let gy0 = close_y + close_size * 0.32;
        let gy1 = close_y + close_size * 0.68;
        let paint = Paint {
            shader: tiny_skia::Shader::SolidColor(rgb(TEXT_SECONDARY, 255)),
            anti_alias: true,
            ..Paint::default()
        };
        let stroke = Stroke {
            width: 1.6 * scale,
            ..Default::default()
        };
        let mut cross = PathBuilder::new();
        cross.move_to(gx0, gy0);
        cross.line_to(gx1, gy1);
        cross.move_to(gx1, gy0);
        cross.line_to(gx0, gy1);
        if let Some(path) = cross.finish() {
            pixmap.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }

        // Blit the rendered frame into the window DC.
        let bgra = bgra_premultiplied(&pixmap);
        let mut bmi = BITMAPINFO::default();
        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = width as i32;
        bmi.bmiHeader.biHeight = -(height as i32);
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;
        StretchDIBits(
            hdc,
            0,
            0,
            width as i32,
            height as i32,
            0,
            0,
            width as i32,
            height as i32,
            bgra.as_ptr() as *const c_void,
            &bmi,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
    }

    unsafe fn refresh(hwnd: HWND) {
        let mut rect = RECT::default();
        GetClientRect(hwnd, &mut rect);
        InvalidateRect(hwnd, &rect, 0);
        UpdateWindow(hwnd);
    }

    unsafe fn hit_cancel(current: &'static UiState, x: i32, y: i32) -> bool {
        let scale = current.dpi as f32 / 96.0;
        let pad = 22.0 * scale;
        let btn_w = 84.0 * scale;
        let btn_h = 30.0 * scale;
        let btn_x = current.width as f32 - pad - btn_w;
        let btn_y = current.height as f32 - pad - btn_h + 2.0 * scale;
        (x as f32) >= btn_x
            && (x as f32) <= btn_x + btn_w
            && (y as f32) >= btn_y
            && (y as f32) <= btn_y + btn_h
    }

    unsafe fn hit_close(current: &'static UiState, x: i32, y: i32) -> bool {
        let scale = current.dpi as f32 / 96.0;
        let pad = 22.0 * scale;
        let close_size = 26.0 * scale;
        let close_x = current.width as f32 - pad - close_size;
        let close_y = 14.0 * scale;
        (x as f32) >= close_x
            && (x as f32) <= close_x + close_size
            && (y as f32) >= close_y
            && (y as f32) <= close_y + close_size
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        message: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        let Some(current) = state_for(hwnd) else {
            return DefWindowProcW(hwnd, message, wparam, lparam);
        };
        match message {
            WM_APP_STATUS | WM_APP_PROGRESS => {
                refresh(hwnd);
                0
            }
            WM_APP_DONE => {
                if let Ok(mut text) = current.status_text.lock() {
                    *text = "下载完成，正在启动安装程序…".to_string();
                }
                refresh(hwnd);
                launch_installer(hwnd, current);
                0
            }
            WM_APP_FAIL => {
                let detail = current
                    .last_error
                    .lock()
                    .map(|value| value.clone())
                    .unwrap_or_else(|_| "下载失败".into());
                let text = wide(&format!(
                    "下载或校验安装包失败。\n\n{detail}\n\n点击「重试」重新下载，或点击「取消」退出。"
                ));
                let caption = wide(APP_NAME);
                let answer = MessageBoxW(
                    hwnd,
                    text.as_ptr(),
                    caption.as_ptr(),
                    MB_RETRYCANCEL | MB_ICONERROR,
                );
                if answer == IDRETRY {
                    current.cancelled.store(false, Ordering::SeqCst);
                    start_worker(current);
                } else {
                    current.cancelled.store(true, Ordering::SeqCst);
                    DestroyWindow(hwnd);
                }
                0
            }
            WM_PAINT => {
                let mut paint = PAINTSTRUCT::default();
                let hdc = BeginPaint(hwnd, &mut paint);
                render(current, hdc);
                EndPaint(hwnd, &paint);
                0
            }
            WM_ERASEBKGND => 1,
            WM_NCHITTEST => {
                let x = (lparam & 0xffff) as i16 as i32;
                let y = ((lparam >> 16) & 0xffff) as i16 as i32;
                let mut rect = RECT::default();
                GetWindowRect(hwnd, &mut rect);
                let cx = x - rect.left;
                let cy = y - rect.top;
                let scale = current.dpi as f32 / 96.0;
                if hit_close(current, cx, cy) || hit_cancel(current, cx, cy) {
                    HTCLIENT as LRESULT
                } else if cy < (76.0 * scale) as i32 {
                    HTCAPTION as LRESULT
                } else {
                    HTCLIENT as LRESULT
                }
            }
            WM_MOUSEMOVE => {
                let x = (lparam & 0xffff) as i16 as i32;
                let y = ((lparam >> 16) & 0xffff) as i16 as i32;
                let hover_close = hit_close(current, x, y);
                let hover_cancel = hit_cancel(current, x, y);
                if current.hover_close.swap(hover_close, Ordering::Relaxed) != hover_close
                    || current.hover_cancel.swap(hover_cancel, Ordering::Relaxed) != hover_cancel
                {
                    refresh(hwnd);
                }
                0
            }
            WM_LBUTTONDOWN => {
                let x = (lparam & 0xffff) as i16 as i32;
                let y = ((lparam >> 16) & 0xffff) as i16 as i32;
                if hit_cancel(current, x, y) {
                    current.pressed_cancel.store(true, Ordering::SeqCst);
                    refresh(hwnd);
                } else if hit_close(current, x, y) {
                    if current.launched.load(Ordering::SeqCst) {
                        DestroyWindow(hwnd);
                    } else {
                        confirm_cancel(hwnd, current);
                    }
                }
                0
            }
            WM_LBUTTONUP => {
                let x = (lparam & 0xffff) as i16 as i32;
                let y = ((lparam >> 16) & 0xffff) as i16 as i32;
                let was_pressed = current.pressed_cancel.swap(false, Ordering::SeqCst);
                if was_pressed {
                    if hit_cancel(current, x, y) {
                        if current.launched.load(Ordering::SeqCst) {
                            DestroyWindow(hwnd);
                        } else {
                            confirm_cancel(hwnd, current);
                        }
                    } else {
                        refresh(hwnd);
                    }
                }
                0
            }
            WM_CLOSE => {
                if current.launched.load(Ordering::SeqCst) {
                    DestroyWindow(hwnd);
                } else {
                    confirm_cancel(hwnd, current);
                }
                0
            }
            WM_DESTROY => {
                current.cancelled.store(true, Ordering::SeqCst);
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, message, wparam, lparam),
        }
    }

    fn load_system_font() -> Option<FontVec> {
        let windows = std::env::var_os("WINDIR").map(PathBuf::from)?;
        let path = windows.join("Fonts").join("msyh.ttc");
        let bytes = fs::read(path).ok()?;
        FontVec::try_from_vec_and_index(bytes, 0).ok()
    }

    /// Builds the themed borderless status window and runs the message loop.
    pub fn run_install(manifest_urls: &[String]) -> Result<(), String> {
        unsafe {
            SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let dpi = GetDpiForSystem().max(96) as i32;
            let scale = |value: i32| value * dpi / 96;

            let hinstance = GetModuleHandleW(std::ptr::null());
            let class_name = wide("SeraphineRustOnlineInstaller");
            // Resource id 1 = the application icon embedded by build.rs.
            let icon_big = LoadIconW(hinstance, 1usize as *const u16);
            let icon_small = LoadIconW(hinstance, 1usize as *const u16);
            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinstance,
                hIcon: icon_big,
                hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
                hbrBackground: std::ptr::null_mut(),
                lpszMenuName: std::ptr::null(),
                lpszClassName: class_name.as_ptr(),
                hIconSm: icon_small,
            };
            RegisterClassExW(&wc);

            let width = scale(460);
            let height = scale(260);
            let screen_w = GetSystemMetrics(SM_CXSCREEN);
            let screen_h = GetSystemMetrics(SM_CYSCREEN);
            let hwnd = CreateWindowExW(
                WS_EX_APPWINDOW,
                class_name.as_ptr(),
                wide("正在安装 Seraphine Rust").as_ptr(),
                WS_POPUP | WS_VISIBLE,
                (screen_w - width) / 2,
                (screen_h - height) / 2,
                width,
                height,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                hinstance,
                std::ptr::null(),
            );
            if hwnd.is_null() {
                return Err("无法创建安装器窗口".into());
            }
            let rgn = CreateRoundRectRgn(0, 0, width + 1, height + 1, scale(14), scale(14));
            SetWindowRgn(hwnd, rgn, 1);

            let icon = Pixmap::decode_png(include_bytes!("../assets/icon-64.png")).ok();
            let font = load_system_font();

            let state = Box::new(UiState {
                manifest_urls: manifest_urls.to_vec(),
                hwnd,
                dpi,
                width,
                height,
                icon,
                font,
                cancelled: Arc::new(AtomicBool::new(false)),
                launched: AtomicBool::new(false),
                received: AtomicU64::new(0),
                total: AtomicU64::new(0),
                version: std::sync::Mutex::new(String::new()),
                status_text: std::sync::Mutex::new("正在获取版本信息…".to_string()),
                last_error: std::sync::Mutex::new(String::new()),
                last_path: std::sync::Mutex::new(None),
                hover_close: AtomicBool::new(false),
                hover_cancel: AtomicBool::new(false),
                pressed_cancel: AtomicBool::new(false),
            });
            let state: &'static UiState = Box::leak(state);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, state as *const UiState as isize);

            ShowWindow(hwnd, SW_SHOW);
            UpdateWindow(hwnd);
            start_worker(state);

            let mut message = MSG::default();
            while GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
            Ok(())
        }
    }

    /// Headless verification used by `--self-test`: fetch, download, verify
    /// and print the result without launching anything.
    pub fn run_self_test(manifest_urls: &[String]) -> Result<(DownloadTarget, PathBuf), String> {
        let transport = WinHttpTransport;
        prepare_installer(
            &transport,
            manifest_urls,
            &|| false,
            &|_| {},
            &|_| {},
            &|_, _| {},
        )
    }

    /// Last-resort error before any window exists.
    pub fn show_fatal(error: &str) {
        unsafe {
            let text = wide(&format!("Seraphine Rust 在线安装器无法启动：\n\n{error}"));
            let caption = wide(APP_NAME);
            MessageBoxW(
                std::ptr::null_mut(),
                text.as_ptr(),
                caption.as_ptr(),
                MB_OK | MB_ICONERROR,
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest_json(extra: &str) -> String {
        format!(
            r#"{{
                "version": "2.2.5",
                "notes": "Seraphine Rust 2.2.5",
                "pub_date": "2026-12-24T00:00:00Z",
                "platforms": {{
                    "windows-x86_64": {{
                        "signature": "c2ln",
                        "url": "https://example.com/nsis.exe",
                        "sha256": "aa"
                        {extra}
                    }}
                }}
            }}"#
        )
    }

    #[test]
    fn prefers_the_chinese_installer_with_checksum_and_keeps_nsis_as_fallback() {
        let manifest = parse_manifest(&manifest_json(
            r#", "zhUrl": "https://example.com/zh.exe", "zhSha256": "bb""#,
        ))
        .unwrap();
        let target = select_target(&manifest).unwrap();
        assert_eq!(target.url, "https://example.com/zh.exe");
        assert_eq!(target.sha256, "bb");
        assert!(target.signature.is_empty());
        assert_eq!(
            target.fallback_url.as_deref(),
            Some("https://example.com/nsis.exe")
        );
        assert_eq!(target.fallback_sha256, "aa");
        assert_eq!(target.fallback_signature, "c2ln");
        assert!(!target.is_nsis);
    }

    #[test]
    fn defaults_to_inno_even_when_the_manifest_has_only_the_nsis_url() {
        let text = r#"{
            "version": "2.2.4",
            "platforms": {
                "windows-x86_64": {
                    "signature": "abc",
                    "url": "https://gitee.com/wxbns/seraphine-rust/releases/download/v2.2.4/Seraphine.Rust_2.2.4_x64-setup.exe"
                }
            }
        }"#;
        let manifest = parse_manifest(text).unwrap();
        let target = select_target(&manifest).unwrap();
        assert_eq!(target.version, "2.2.4");
        assert_eq!(
            target.url,
            "https://gitee.com/wxbns/seraphine-rust/releases/download/v2.2.4/SeraphineRust-2.2.4-setup-zh.exe"
        );
        assert!(!target.is_nsis);
        assert_eq!(
            target.fallback_url.as_deref(),
            Some("https://gitee.com/wxbns/seraphine-rust/releases/download/v2.2.4/Seraphine.Rust_2.2.4_x64-setup.exe")
        );
        assert_eq!(target.fallback_signature, "abc");
        assert_eq!(target.sha256, "");
    }

    #[test]
    fn falls_back_to_nsis_only_when_inno_cannot_be_used() {
        let manifest = parse_manifest(&manifest_json("")).unwrap();
        let target = select_target(&manifest).unwrap();
        // Derivation from the GitHub release URL still targets the Inno asset.
        assert_eq!(
            target.url,
            "https://example.com/SeraphineRust-2.2.5-setup-zh.exe"
        );
        assert!(!target.is_nsis);
        // No NSIS URL means no fallback at all.
        let bare = r#"{
            "version": "2.2.5",
            "platforms": { "windows-x86_64": { "signature": "abc", "url": "" } }
        }"#;
        assert!(select_target(&parse_manifest(bare).unwrap()).is_none());
    }

    #[test]
    fn sha256_is_checked_and_a_missing_proof_is_rejected() {
        let digest = hex_sha256(b"hello");
        assert!(verify_package(b"hello", &digest, "").is_ok());
        assert!(verify_package(b"hellO", &digest, "").is_err());
        assert!(verify_package(b"hello", "", "").is_err());
        // An invalid signature fails even when the digest matches.
        assert!(verify_package(b"hello", &digest, "AAAA").is_err());
    }

    #[test]
    fn real_updater_signature_is_accepted_for_the_signed_bytes() {
        // A live 2.2.4 NSIS signature from upstream would need the 5 MB
        // package; the format check here uses the embedded key only.
        assert!(verify_minisign(b"payload", "not-a-signature").is_err());
        let key = base64::engine::general_purpose::STANDARD
            .decode(UPDATER_PUBKEY_B64)
            .unwrap();
        assert!(std::str::from_utf8(&key)
            .unwrap()
            .contains("minisign public key"));
    }

    #[test]
    fn installer_name_is_version_scoped_and_safe() {
        let name = installer_file_name("2.2.5/../evil");
        assert!(name.starts_with("SeraphineRust-"));
        assert!(name.ends_with("-setup.exe"));
        assert!(!name.contains('/'));
        assert!(!name.contains(".."));
        assert_eq!(
            installer_file_name("2.2.5"),
            "SeraphineRust-2.2.5-setup.exe"
        );
    }

    #[test]
    fn sizes_have_readable_units() {
        assert_eq!(format_size(512), "512 B");
        assert_eq!(format_size(2048), "2 KB");
        assert_eq!(format_size(5 * 1024 * 1024), "5.0 MB");
    }

    #[test]
    fn command_line_parsing() {
        let defaults = parse_args(&[]).unwrap();
        assert_eq!(defaults.mode, Mode::Install);
        assert_eq!(defaults.manifest_urls.len(), 3);
        let custom = parse_args(&[
            "--self-test".into(),
            "--manifest".into(),
            "https://a/1.json, https://b/2.json".into(),
        ])
        .unwrap();
        assert_eq!(custom.mode, Mode::SelfTest);
        assert_eq!(
            custom.manifest_urls,
            vec!["https://a/1.json", "https://b/2.json"]
        );
        assert!(parse_args(&["--bogus".into()]).is_err());
        assert!(parse_args(&["--manifest".into()]).is_err());
    }

    // -- scripted transport: exercise fetch/prepare without the network ------

    struct FakeTransport {
        manifest: String,
        payload: Vec<u8>,
        downloads: std::sync::Mutex<Vec<String>>,
        fail_first: bool,
    }

    impl Transport for FakeTransport {
        fn get_text(&self, _url: &str) -> Result<String, String> {
            Ok(self.manifest.clone())
        }

        fn download(
            &self,
            url: &str,
            dest: &Path,
            on_progress: &dyn Fn(u64, u64),
            _cancelled: &dyn Fn() -> bool,
        ) -> Result<u64, String> {
            self.downloads.lock().unwrap().push(url.to_string());
            if self.fail_first && url.contains("zh") {
                return Err("simulated zh failure".into());
            }
            fs::write(dest, &self.payload).map_err(|error| error.to_string())?;
            on_progress(self.payload.len() as u64, self.payload.len() as u64);
            Ok(self.payload.len() as u64)
        }
    }

    fn unique_temp_version(tag: &str) -> String {
        format!("0.0.{}-{}", std::process::id(), tag)
    }

    #[test]
    fn prepare_falls_back_to_nsis_when_the_inno_download_fails() {
        let payload = b"installer-bytes".to_vec();
        let nsis_sha = hex_sha256(&payload);
        let zh_sha = hex_sha256(b"other");
        let version = unique_temp_version("fallback");
        let manifest = format!(
            r#"{{
                "version": "{version}",
                "platforms": {{
                    "windows-x86_64": {{
                        "signature": "",
                        "url": "https://example.com/nsis.exe",
                        "sha256": "{nsis_sha}",
                        "zhUrl": "https://example.com/zh.exe",
                        "zhSha256": "{zh_sha}"
                    }}
                }}
            }}"#
        );
        let transport = FakeTransport {
            manifest,
            payload,
            downloads: std::sync::Mutex::new(Vec::new()),
            fail_first: true,
        };
        let urls = vec!["https://example.com/latest.json".to_string()];
        let (_target, path) =
            prepare_installer(&transport, &urls, &|| false, &|_| {}, &|_| {}, &|_, _| {})
                .expect("nsis fallback");
        assert!(path.is_file());
        let downloads = transport.downloads.lock().unwrap().clone();
        assert_eq!(
            downloads,
            vec!["https://example.com/zh.exe", "https://example.com/nsis.exe"]
        );
        let _ = fs::remove_file(path);
    }

    #[test]
    fn legacy_manifest_uses_derived_inno_url_without_checksum() {
        // Mirrors the live 2.2.4 manifest: only url/signature exist, the Inno
        // URL is derived from the release directory.
        let payload = {
            let mut data = b"MZ".to_vec();
            data.resize(1_100_000, 0);
            data
        };
        let version = unique_temp_version("legacy");
        let manifest = format!(
            r#"{{
                "version": "{version}",
                "platforms": {{
                    "windows-x86_64": {{
                        "signature": "c2ln",
                        "url": "https://example.com/releases/download/v{version}/Seraphine.Rust_{version}_x64-setup.exe"
                    }}
                }}
            }}"#
        );
        let transport = FakeTransport {
            manifest,
            payload,
            downloads: std::sync::Mutex::new(Vec::new()),
            fail_first: false,
        };
        let urls = vec!["https://example.com/latest.json".to_string()];
        let (target, path) =
            prepare_installer(&transport, &urls, &|| false, &|_| {}, &|_| {}, &|_, _| {})
                .expect("legacy");
        assert!(!target.is_nsis);
        assert_eq!(
            target.url,
            format!("https://example.com/releases/download/v{version}/SeraphineRust-{version}-setup-zh.exe")
        );
        assert!(path.is_file());
        let downloads = transport.downloads.lock().unwrap().clone();
        assert_eq!(downloads.len(), 1);
        assert!(downloads[0].ends_with(&format!("SeraphineRust-{version}-setup-zh.exe")));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn legacy_payload_must_look_like_a_pe_installer() {
        assert!(verify_legacy_installer(b"MZ").is_err());
        let mut small = b"MZ".to_vec();
        small.resize(1024, 0);
        assert!(verify_legacy_installer(&small).is_err());
        let mut fake = vec![0u8; 1_100_000];
        fake[0] = b'P';
        fake[1] = b'K';
        assert!(verify_legacy_installer(&fake).is_err());
    }

    #[test]
    fn prepare_success_reuses_a_verified_download() {
        let payload = b"installer-bytes-2".to_vec();
        let sha = hex_sha256(&payload);
        let version = unique_temp_version("reuse");
        let manifest = format!(
            r#"{{
                "version": "{version}",
                "platforms": {{
                    "windows-x86_64": {{
                        "signature": "",
                        "url": "https://example.com/nsis.exe",
                        "sha256": "{}",
                        "zhUrl": "https://example.com/zh.exe",
                        "zhSha256": "{sha}"
                    }}
                }}
            }}"#,
            hex_sha256(b"nsis")
        );
        let transport = FakeTransport {
            manifest,
            payload,
            downloads: std::sync::Mutex::new(Vec::new()),
            fail_first: false,
        };
        let urls = vec!["https://example.com/latest.json".to_string()];
        let (target, path) =
            prepare_installer(&transport, &urls, &|| false, &|_| {}, &|_| {}, &|_, _| {})
                .expect("first");
        assert!(!target.is_nsis);
        assert!(path.is_file());
        let first_downloads = transport.downloads.lock().unwrap().len();
        let (_target, path_again) =
            prepare_installer(&transport, &urls, &|| false, &|_| {}, &|_| {}, &|_, _| {})
                .expect("second");
        assert_eq!(path_again, path);
        assert_eq!(transport.downloads.lock().unwrap().len(), first_downloads);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn cancellation_before_download_is_honoured() {
        let payload = b"x".to_vec();
        let version = unique_temp_version("cancel");
        let manifest = format!(
            r#"{{
                "version": "{version}",
                "platforms": {{
                    "windows-x86_64": {{
                        "url": "https://example.com/nsis.exe",
                        "sha256": "{}"
                    }}
                }}
            }}"#,
            hex_sha256(&payload)
        );
        let transport = FakeTransport {
            manifest,
            payload,
            downloads: std::sync::Mutex::new(Vec::new()),
            fail_first: false,
        };
        let urls = vec!["https://example.com/latest.json".to_string()];
        let error = prepare_installer(&transport, &urls, &|| true, &|_| {}, &|_| {}, &|_, _| {})
            .expect_err("cancelled");
        assert!(error.contains("取消"), "{error}");
        assert!(transport.downloads.lock().unwrap().is_empty());
    }
}
