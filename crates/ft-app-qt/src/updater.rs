//! Update checking, download and install for Obsidian.
//!
//! The update source is a GitHub "latest release" API endpoint or a simple
//! JSON manifest (`version` + `downloadUrl` / `notes` / `pageUrl`). HTTP(S)
//! goes through the Windows WinHTTP API, so no additional crates are needed.

use std::path::{Path, PathBuf};

use crate::settings;

pub const REPOSITORY_URL: &str = "https://github.com/AlanPP1314/Obsidian";
const MAX_MANIFEST_BYTES: usize = 4 * 1024 * 1024;
const MAX_ARCHIVE_ENTRIES: usize = 4000;
const MAX_EXTRACTED_BYTES: u64 = 2 * 1024 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseAsset {
    pub name: String,
    pub url: String,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub version: String,
    pub tag: String,
    pub name: String,
    pub notes: String,
    pub page_url: String,
    pub asset: Option<ReleaseAsset>,
}

#[derive(Debug, Clone)]
pub struct HttpError {
    pub status: Option<u16>,
    pub message: String,
}

impl HttpError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            status: None,
            message: message.into(),
        }
    }
}

impl std::fmt::Display for HttpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for HttpError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

pub fn parse_version(text: &str) -> Option<Version> {
    let trimmed = text.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+', ' ']).next().unwrap_or("");
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some(Version {
        major,
        minor,
        patch,
    })
}

pub fn normalize_version(tag: &str) -> String {
    let trimmed = tag.trim().trim_start_matches(['v', 'V']);
    if trimmed.is_empty() {
        tag.trim().to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some(latest), Some(current)) => latest > current,
        _ => false,
    }
}

fn asset_score(name: &str) -> i32 {
    let lower = name.to_ascii_lowercase();
    if !lower.ends_with(".zip") {
        return 0;
    }
    let mut score = 10;
    if lower.contains("windows") || lower.contains("win64") || lower.contains("win-x64") {
        score += 20;
    }
    if lower.contains("x64") || lower.contains("x86_64") || lower.contains("amd64") {
        score += 10;
    }
    if lower.contains("obsidian") {
        score += 5;
    }
    score
}

fn select_asset(assets: &[ReleaseAsset]) -> Option<ReleaseAsset> {
    let mut best: Option<(i32, &ReleaseAsset)> = None;
    for asset in assets {
        let score = asset_score(&asset.name);
        if score > 0 && best.is_none_or(|(best_score, _)| score > best_score) {
            best = Some((score, asset));
        }
    }
    best.map(|(_, asset)| asset.clone())
}

pub fn parse_release(text: &str) -> Result<ReleaseInfo, String> {
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|err| format!("更新源响应不是有效 JSON：{err}"))?;
    let tag = value
        .get("tag_name")
        .and_then(|v| v.as_str())
        .or_else(|| value.get("version").and_then(|v| v.as_str()))
        .or_else(|| value.get("tag").and_then(|v| v.as_str()))
        .ok_or_else(|| "更新源缺少版本字段（tag_name 或 version）".to_string())?;
    let version = normalize_version(tag);
    if parse_version(&version).is_none() {
        return Err(format!("无法解析版本号：{tag}"));
    }
    let page_url = value
        .get("html_url")
        .and_then(|v| v.as_str())
        .or_else(|| value.get("pageUrl").and_then(|v| v.as_str()))
        .or_else(|| value.get("release_url").and_then(|v| v.as_str()))
        .unwrap_or(REPOSITORY_URL)
        .to_string();
    let notes = value
        .get("body")
        .and_then(|v| v.as_str())
        .or_else(|| value.get("notes").and_then(|v| v.as_str()))
        .or_else(|| value.get("changelog").and_then(|v| v.as_str()))
        .unwrap_or("")
        .trim()
        .to_string();
    let name = value
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or(tag)
        .trim()
        .to_string();

    let mut asset = value
        .get("assets")
        .and_then(|v| v.as_array())
        .and_then(|assets| {
            let parsed: Vec<ReleaseAsset> = assets
                .iter()
                .filter_map(|item| {
                    let name = item.get("name").and_then(|v| v.as_str())?.to_string();
                    let url = item
                        .get("browser_download_url")
                        .and_then(|v| v.as_str())
                        .or_else(|| item.get("url").and_then(|v| v.as_str()))?
                        .to_string();
                    let size = item
                        .get("size")
                        .and_then(|v| v.as_u64())
                        .unwrap_or_default();
                    Some(ReleaseAsset { name, url, size })
                })
                .collect();
            select_asset(&parsed)
        });

    if asset.is_none() {
        if let Some(url) = value
            .get("downloadUrl")
            .and_then(|v| v.as_str())
            .or_else(|| value.get("download_url").and_then(|v| v.as_str()))
            .or_else(|| value.get("assetUrl").and_then(|v| v.as_str()))
            .map(str::trim)
            .filter(|url| !url.is_empty())
        {
            let asset_name = value
                .get("assetName")
                .and_then(|v| v.as_str())
                .map(str::to_string)
                .unwrap_or_else(|| format!("Obsidian-{version}-windows-x64.zip"));
            let size = value
                .get("size")
                .and_then(|v| v.as_u64())
                .unwrap_or_default();
            asset = Some(ReleaseAsset {
                name: asset_name,
                url: url.to_string(),
                size,
            });
        }
    }

    Ok(ReleaseInfo {
        version,
        tag: tag.trim().to_string(),
        name,
        notes,
        page_url,
        asset,
    })
}

pub fn check_source(source: &str, current_version: &str) -> Result<Option<ReleaseInfo>, String> {
    let url = if source.trim().is_empty() {
        settings::DEFAULT_UPDATE_SOURCE
    } else {
        source.trim()
    };
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("更新源必须以 http:// 或 https:// 开头".to_string());
    }
    let text = http::get_text(url).map_err(|err| match err.status {
        Some(404) => "更新源返回 404：请确认仓库已公开或已发布 Release".to_string(),
        Some(403) => "更新源拒绝访问（HTTP 403），可能触发 GitHub 速率限制".to_string(),
        Some(code) => format!("更新源返回 HTTP {code}"),
        None => err.message,
    })?;
    let release = parse_release(&text)?;
    if is_newer(&release.version, current_version) {
        Ok(Some(release))
    } else {
        Ok(None)
    }
}

#[derive(Debug, Clone)]
pub struct StagedUpdate {
    pub version: String,
    pub source_dir: PathBuf,
    pub exe_name: String,
}

fn sanitize_component(text: &str) -> String {
    let cleaned: String = text
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "update".to_string()
    } else {
        cleaned
    }
}

pub fn download_and_extract(
    url: &str,
    version: &str,
    total_bytes: u64,
    progress: &mut dyn FnMut(f64),
) -> Result<StagedUpdate, String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("更新包地址无效".to_string());
    }
    let root = std::env::temp_dir()
        .join("Obsidian")
        .join("updates")
        .join(format!("v{}", sanitize_component(version)));
    if root.exists() {
        let _ = std::fs::remove_dir_all(&root);
    }
    std::fs::create_dir_all(&root).map_err(|err| format!("无法创建更新目录：{err}"))?;
    let archive_path = root.join("update.zip");
    let mut downloaded: u64 = 0;
    let mut last_percent = -1i32;
    let mut on_chunk = |chunk: &[u8]| {
        downloaded = downloaded.saturating_add(chunk.len() as u64);
        if total_bytes > 0 {
            let percent = ((downloaded as f64 / total_bytes as f64).clamp(0.0, 1.0) * 100.0) as i32;
            if percent != last_percent {
                last_percent = percent;
                progress(percent as f64 / 100.0);
            }
        }
    };
    if let Err(err) = http::download(url, &archive_path, &mut on_chunk) {
        let _ = std::fs::remove_file(&archive_path);
        return Err(match err.status {
            Some(code) => format!("下载更新包失败（HTTP {code}）"),
            None => err.message,
        });
    }
    progress(1.0);
    let staging_dir = root.join("staged");
    if staging_dir.exists() {
        let _ = std::fs::remove_dir_all(&staging_dir);
    }
    extract_zip(&archive_path, &staging_dir)?;
    let exe_path =
        find_exe(&staging_dir).ok_or_else(|| "更新包中没有找到可执行程序（*.exe）".to_string())?;
    let source_dir = exe_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| staging_dir.clone());
    let exe_name = exe_path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Obsidian.exe".to_string());
    Ok(StagedUpdate {
        version: version.to_string(),
        source_dir,
        exe_name,
    })
}

fn extract_zip(archive_path: &Path, dest_dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dest_dir).map_err(|err| format!("无法创建解压目录：{err}"))?;
    let file = std::fs::File::open(archive_path).map_err(|err| format!("无法打开更新包：{err}"))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|err| format!("更新包不是有效 ZIP：{err}"))?;
    if archive.len() > MAX_ARCHIVE_ENTRIES {
        return Err("更新包条目过多".to_string());
    }
    let mut extracted: u64 = 0;
    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|err| format!("读取更新包条目失败：{err}"))?;
        if entry.is_dir() {
            continue;
        }
        let Some(relative) = entry.enclosed_name() else {
            continue;
        };
        if relative.components().next().is_some_and(|component| {
            matches!(
                component,
                std::path::Component::Prefix(_)
                    | std::path::Component::RootDir
                    | std::path::Component::ParentDir
            )
        }) {
            continue;
        }
        let target = dest_dir.join(&relative);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|err| format!("无法创建解压目录：{err}"))?;
        }
        let mut output =
            std::fs::File::create(&target).map_err(|err| format!("无法写入更新文件：{err}"))?;
        let written = std::io::copy(&mut entry, &mut output)
            .map_err(|err| format!("解压更新文件失败：{err}"))?;
        extracted = extracted.saturating_add(written);
        if extracted > MAX_EXTRACTED_BYTES {
            return Err("更新包解压后体积过大".to_string());
        }
    }
    Ok(())
}

fn collect_exes(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > 4 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_exes(&path, depth + 1, out);
        } else if path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
        {
            out.push(path);
        }
    }
}

fn find_exe(dir: &Path) -> Option<PathBuf> {
    let mut exes = Vec::new();
    collect_exes(dir, 0, &mut exes);
    exes.sort();
    exes.iter()
        .find(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.eq_ignore_ascii_case("obsidian.exe"))
        })
        .cloned()
        .or_else(|| exes.into_iter().next())
}

fn ps_single_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

pub fn build_install_script(
    pid: u32,
    source_dir: &Path,
    install_dir: &Path,
    exe_name: &str,
    log_path: &Path,
) -> String {
    format!(
        r#"$ErrorActionPreference = 'Stop'
$source = {source}
$target = {target}
$exe = {exe}
$log = {log}
try {{
    $deadline = (Get-Date).AddSeconds(45)
    while ((Get-Date) -lt $deadline) {{
        if (-not (Get-Process -Id {pid} -ErrorAction SilentlyContinue)) {{ break }}
        Start-Sleep -Milliseconds 200
    }}
    Start-Sleep -Milliseconds 350
    New-Item -ItemType Directory -Force -Path $target | Out-Null
    Copy-Item -Path (Join-Path $source '*') -Destination $target -Recurse -Force
    Start-Process -FilePath (Join-Path $target $exe) -WorkingDirectory $target
}} catch {{
    try {{ $_ | Out-String | Set-Content -LiteralPath $log -Encoding UTF8 }} catch {{}}
}}
"#,
        source = ps_single_quote(&source_dir.to_string_lossy()),
        target = ps_single_quote(&install_dir.to_string_lossy()),
        exe = ps_single_quote(exe_name),
        log = ps_single_quote(&log_path.to_string_lossy()),
        pid = pid
    )
}

/// Launch a hidden PowerShell helper that waits for the current process to
/// exit, copies staged files over the install directory and restarts the app.
pub fn launch_installer(
    staged: &StagedUpdate,
    install_dir: &Path,
    current_pid: u32,
) -> Result<PathBuf, String> {
    let script_dir = std::env::temp_dir().join("Obsidian").join("updates");
    std::fs::create_dir_all(&script_dir).map_err(|err| format!("无法创建更新目录：{err}"))?;
    let script_path = script_dir.join(format!("install-{current_pid}.ps1"));
    let log_path = script_dir.join(format!("install-{current_pid}.log"));
    let script = build_install_script(
        current_pid,
        &staged.source_dir,
        install_dir,
        &staged.exe_name,
        &log_path,
    );
    std::fs::write(&script_path, script).map_err(|err| format!("无法写入更新脚本：{err}"))?;
    let mut command = std::process::Command::new("powershell.exe");
    command
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-WindowStyle",
            "Hidden",
            "-File",
        ])
        .arg(&script_path);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    command
        .spawn()
        .map_err(|err| format!("无法启动更新程序：{err}"))?;
    Ok(script_path)
}

mod http {
    use std::path::Path;

    use super::HttpError;

    #[cfg(windows)]
    pub fn get_text(url: &str) -> Result<String, HttpError> {
        let mut body = Vec::new();
        super::winhttp::request_stream(url, |chunk| {
            if body.len() + chunk.len() > super::MAX_MANIFEST_BYTES {
                return Err(HttpError::new("更新源响应过大"));
            }
            body.extend_from_slice(chunk);
            Ok(())
        })?;
        String::from_utf8(body).map_err(|_| HttpError::new("更新源响应不是有效 UTF-8"))
    }

    #[cfg(not(windows))]
    pub fn get_text(_url: &str) -> Result<String, HttpError> {
        Err(HttpError::new("当前平台不支持自动更新"))
    }

    #[cfg(windows)]
    pub fn download(
        url: &str,
        dest: &Path,
        on_chunk: &mut dyn FnMut(&[u8]),
    ) -> Result<u64, HttpError> {
        let file = std::fs::File::create(dest)
            .map_err(|err| HttpError::new(format!("无法创建下载文件：{err}")))?;
        let mut writer = std::io::BufWriter::new(file);
        let mut total: u64 = 0;
        let result = {
            let mut write_chunk = |chunk: &[u8]| -> Result<(), HttpError> {
                use std::io::Write;
                writer
                    .write_all(chunk)
                    .map_err(|err| HttpError::new(format!("写入下载文件失败：{err}")))?;
                total = total.saturating_add(chunk.len() as u64);
                on_chunk(chunk);
                Ok(())
            };
            super::winhttp::request_stream(url, &mut write_chunk)
        };
        {
            use std::io::Write;
            if let Err(err) = writer.flush() {
                if result.is_ok() {
                    return Err(HttpError::new(format!("写入下载文件失败：{err}")));
                }
            }
        }
        result?;
        Ok(total)
    }

    #[cfg(not(windows))]
    pub fn download(
        _url: &str,
        _dest: &Path,
        _on_chunk: &mut dyn FnMut(&[u8]),
    ) -> Result<u64, HttpError> {
        Err(HttpError::new("当前平台不支持自动更新"))
    }
}

#[cfg(windows)]
mod winhttp {
    use std::ffi::c_void;
    use std::ptr;

    use super::HttpError;

    type Handle = *mut c_void;

    const WINHTTP_FLAG_SECURE: u32 = 0x0080_0000;
    const WINHTTP_ACCESS_TYPE_NO_PROXY: u32 = 1;
    const WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY: u32 = 4;
    const WINHTTP_ACCESS_TYPE_DEFAULT_PROXY: u32 = 0;
    const WINHTTP_QUERY_STATUS_CODE: u32 = 19;
    const WINHTTP_QUERY_FLAG_NUMBER: u32 = 0x2000_0000;
    const WINHTTP_QUERY_LOCATION: u32 = 33;

    #[allow(non_snake_case)]
    #[link(name = "winhttp")]
    extern "system" {
        fn WinHttpOpen(
            agent: *const u16,
            access_type: u32,
            proxy: *const u16,
            proxy_bypass: *const u16,
            flags: u32,
        ) -> Handle;
        fn WinHttpConnect(
            session: Handle,
            server_name: *const u16,
            server_port: u16,
            reserved: u32,
        ) -> Handle;
        fn WinHttpOpenRequest(
            connect: Handle,
            verb: *const u16,
            object_name: *const u16,
            version: *const u16,
            accept_types: *const *const u16,
            flags: u32,
        ) -> Handle;
        fn WinHttpSendRequest(
            request: Handle,
            headers: *const u16,
            headers_length: u32,
            optional: *mut c_void,
            optional_length: u32,
            total_length: u64,
            context: usize,
        ) -> i32;
        fn WinHttpReceiveResponse(request: Handle, reserved: *mut c_void) -> i32;
        fn WinHttpQueryHeaders(
            request: Handle,
            info_level: u32,
            name: *const u16,
            buffer: *mut c_void,
            buffer_length: *mut u32,
            index: *mut u32,
        ) -> i32;
        fn WinHttpQueryDataAvailable(request: Handle, available: *mut u32) -> i32;
        fn WinHttpReadData(
            request: Handle,
            buffer: *mut c_void,
            to_read: u32,
            read: *mut u32,
        ) -> i32;
        fn WinHttpCloseHandle(handle: Handle) -> i32;
        fn WinHttpSetTimeouts(
            handle: Handle,
            resolve_timeout: i32,
            connect_timeout: i32,
            send_timeout: i32,
            receive_timeout: i32,
        ) -> i32;
    }

    extern "system" {
        fn GetLastError() -> u32;
    }

    struct WinHandle(Handle);

    impl Drop for WinHandle {
        fn drop(&mut self) {
            if !self.0.is_null() && self.0 as isize != -1 {
                unsafe {
                    WinHttpCloseHandle(self.0);
                }
            }
        }
    }

    fn to_wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn last_error(op: &str) -> HttpError {
        let code = unsafe { GetLastError() };
        HttpError::new(format!("{op} 失败（WinHTTP 错误 {code}）"))
    }

    struct UrlParts {
        secure: bool,
        host: String,
        port: u16,
        path: String,
    }

    fn parse_url(raw: &str) -> Result<UrlParts, HttpError> {
        let trimmed = raw.trim();
        let (secure, rest) = if let Some(rest) = trimmed.strip_prefix("https://") {
            (true, rest)
        } else if let Some(rest) = trimmed.strip_prefix("http://") {
            (false, rest)
        } else {
            return Err(HttpError::new("URL 必须以 http:// 或 https:// 开头"));
        };
        let rest = rest.split('#').next().unwrap_or(rest);
        let (authority, path) = match rest.find('/') {
            Some(index) => (&rest[..index], rest[index..].to_string()),
            None => (rest, "/".to_string()),
        };
        let (host, port) = match authority.rsplit_once(':') {
            Some((host, port))
                if !host.is_empty()
                    && !port.is_empty()
                    && port.chars().all(|c| c.is_ascii_digit()) =>
            {
                (
                    host,
                    port.parse::<u16>()
                        .map_err(|_| HttpError::new("URL 端口无效"))?,
                )
            }
            _ => (authority, if secure { 443 } else { 80 }),
        };
        let host = host.trim();
        if host.is_empty() || host.contains('@') || host.contains('/') {
            return Err(HttpError::new("URL 主机名无效"));
        }
        Ok(UrlParts {
            secure,
            host: host.to_string(),
            port,
            path,
        })
    }

    fn resolve_redirect_path(base: &UrlParts, location: &str) -> Result<String, HttpError> {
        let location = location.trim();
        if location.starts_with("http://") || location.starts_with("https://") {
            return Ok(location.to_string());
        }
        if location.starts_with("//") {
            let scheme = if base.secure { "https" } else { "http" };
            return Ok(format!("{scheme}:{location}"));
        }
        let scheme = if base.secure { "https" } else { "http" };
        let port_part = if (base.secure && base.port != 443) || (!base.secure && base.port != 80) {
            format!(":{}", base.port)
        } else {
            String::new()
        };
        if location.starts_with('/') {
            return Ok(format!("{scheme}://{}{}{location}", base.host, port_part));
        }
        let directory = base.path.rsplit_once('/').map(|(dir, _)| dir).unwrap_or("");
        Ok(format!(
            "{scheme}://{}{}{directory}/{location}",
            base.host, port_part
        ))
    }

    fn query_status(request: Handle) -> Result<u16, HttpError> {
        let mut status: u32 = 0;
        let mut length: u32 = std::mem::size_of::<u32>() as u32;
        let mut index: u32 = 0;
        let ok = unsafe {
            WinHttpQueryHeaders(
                request,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                ptr::null(),
                &mut status as *mut u32 as *mut c_void,
                &mut length,
                &mut index,
            )
        };
        if ok == 0 {
            return Err(last_error("WinHttpQueryHeaders(status)"));
        }
        Ok(status as u16)
    }

    fn query_header(request: Handle, info_level: u32) -> Option<String> {
        let mut length: u32 = 0;
        let mut index: u32 = 0;
        unsafe {
            WinHttpQueryHeaders(
                request,
                info_level,
                ptr::null(),
                ptr::null_mut(),
                &mut length,
                &mut index,
            );
        }
        if length == 0 {
            return None;
        }
        let mut buffer = vec![0u16; (length as usize) / 2 + 1];
        let ok = unsafe {
            WinHttpQueryHeaders(
                request,
                info_level,
                ptr::null(),
                buffer.as_mut_ptr() as *mut c_void,
                &mut length,
                &mut index,
            )
        };
        if ok == 0 {
            return None;
        }
        let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
        Some(String::from_utf16_lossy(&buffer[..end]))
    }

    fn read_response<F>(request: Handle, mut on_read: F) -> Result<(), HttpError>
    where
        F: FnMut(&[u8]) -> Result<(), HttpError>,
    {
        loop {
            let mut available: u32 = 0;
            let ok = unsafe { WinHttpQueryDataAvailable(request, &mut available) };
            if ok == 0 {
                return Err(last_error("WinHttpQueryDataAvailable"));
            }
            if available == 0 {
                return Ok(());
            }
            let to_read = available.min(64 * 1024);
            let mut buffer = vec![0u8; to_read as usize];
            let mut read: u32 = 0;
            let ok = unsafe {
                WinHttpReadData(
                    request,
                    buffer.as_mut_ptr() as *mut c_void,
                    to_read,
                    &mut read,
                )
            };
            if ok == 0 {
                return Err(last_error("WinHttpReadData"));
            }
            if read == 0 {
                return Ok(());
            }
            buffer.truncate(read as usize);
            on_read(&buffer)?;
        }
    }

    pub fn request_stream<F>(url: &str, mut on_read: F) -> Result<(), HttpError>
    where
        F: FnMut(&[u8]) -> Result<(), HttpError>,
    {
        let initial = parse_url(url.trim())?;
        let local = matches!(initial.host.as_str(), "localhost" | "127.0.0.1" | "::1");
        let access_type = if local {
            WINHTTP_ACCESS_TYPE_NO_PROXY
        } else {
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY
        };
        let agent = to_wide(&format!("Obsidian/{}", env!("CARGO_PKG_VERSION")));
        let session = unsafe {
            let handle = WinHttpOpen(agent.as_ptr(), access_type, ptr::null(), ptr::null(), 0);
            if handle.is_null() {
                WinHttpOpen(
                    agent.as_ptr(),
                    WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
                    ptr::null(),
                    ptr::null(),
                    0,
                )
            } else {
                handle
            }
        };
        if session.is_null() {
            return Err(last_error("WinHttpOpen"));
        }
        let session = WinHandle(session);
        unsafe {
            WinHttpSetTimeouts(session.0, 10_000, 15_000, 15_000, 30_000);
        }

        let mut current = url.trim().to_string();
        for _ in 0..6 {
            let parts = parse_url(&current)?;
            let host = to_wide(&parts.host);
            let connect = unsafe { WinHttpConnect(session.0, host.as_ptr(), parts.port, 0) };
            if connect.is_null() {
                return Err(last_error("WinHttpConnect"));
            }
            let connect = WinHandle(connect);
            let path = to_wide(&parts.path);
            let verb = to_wide("GET");
            let version = to_wide("HTTP/1.1");
            let accept_types: [*const u16; 1] = [ptr::null()];
            let flags = if parts.secure { WINHTTP_FLAG_SECURE } else { 0 };
            let request = unsafe {
                WinHttpOpenRequest(
                    connect.0,
                    verb.as_ptr(),
                    path.as_ptr(),
                    version.as_ptr(),
                    accept_types.as_ptr(),
                    flags,
                )
            };
            if request.is_null() {
                return Err(last_error("WinHttpOpenRequest"));
            }
            let request = WinHandle(request);
            let headers = to_wide(&format!(
                "User-Agent: Obsidian/{}\r\nAccept: application/vnd.github+json, application/json\r\nX-GitHub-Api-Version: 2022-11-28\r\n",
                env!("CARGO_PKG_VERSION")
            ));
            let ok = unsafe {
                WinHttpSendRequest(
                    request.0,
                    headers.as_ptr(),
                    u32::MAX,
                    ptr::null_mut(),
                    0,
                    0,
                    0,
                )
            };
            if ok == 0 {
                return Err(last_error("WinHttpSendRequest"));
            }
            let ok = unsafe { WinHttpReceiveResponse(request.0, ptr::null_mut()) };
            if ok == 0 {
                return Err(last_error("WinHttpReceiveResponse"));
            }
            let status = query_status(request.0)?;
            if matches!(status, 301 | 302 | 303 | 307 | 308) {
                if let Some(location) = query_header(request.0, WINHTTP_QUERY_LOCATION) {
                    current = resolve_redirect_path(&parts, &location)?;
                    continue;
                }
            }
            if !(200..300).contains(&status) {
                let mut detail = Vec::new();
                let _ = read_response(request.0, |chunk| {
                    if detail.len() < 2048 {
                        let remaining = 2048 - detail.len();
                        detail.extend_from_slice(&chunk[..chunk.len().min(remaining)]);
                    }
                    Ok(())
                });
                let text = String::from_utf8_lossy(&detail).trim().to_string();
                let message = if text.is_empty() {
                    format!("HTTP {status}")
                } else {
                    format!(
                        "HTTP {status}: {}",
                        text.chars().take(200).collect::<String>()
                    )
                };
                return Err(HttpError {
                    status: Some(status),
                    message,
                });
            }
            return read_response(request.0, &mut on_read);
        }
        Err(HttpError::new("重定向次数过多"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_parsing_and_comparison() {
        assert_eq!(
            parse_version("v1.2.3"),
            Some(Version {
                major: 1,
                minor: 2,
                patch: 3
            })
        );
        assert_eq!(
            parse_version("2"),
            Some(Version {
                major: 2,
                minor: 0,
                patch: 0
            })
        );
        assert!(is_newer("1.0.1", "1.0.0"));
        assert!(is_newer("v1.10.0", "1.9.9"));
        assert!(!is_newer("1.0.0", "1.0.0"));
        assert!(!is_newer("1.0.0-beta", "1.0.0"));
        assert!(!is_newer("not-a-version", "1.0.0"));
        assert_eq!(normalize_version("v1.2.3"), "1.2.3");
    }

    #[test]
    fn parses_github_release_and_prefers_windows_zip() {
        let json = r#"{
            "tag_name": "v1.2.0",
            "name": "Obsidian 1.2.0",
            "body": "  Bug fixes  ",
            "html_url": "https://github.com/AlanPP1314/Obsidian/releases/tag/v1.2.0",
            "assets": [
                { "name": "Obsidian-1.2.0-macos.zip", "browser_download_url": "https://example.com/mac.zip", "size": 10 },
                { "name": "Obsidian-1.2.0-windows-x64.zip", "browser_download_url": "https://example.com/win.zip", "size": 12345 }
            ]
        }"#;
        let release = parse_release(json).unwrap();
        assert_eq!(release.version, "1.2.0");
        assert_eq!(release.tag, "v1.2.0");
        assert_eq!(release.name, "Obsidian 1.2.0");
        assert_eq!(release.notes, "Bug fixes");
        let asset = release.asset.unwrap();
        assert_eq!(asset.name, "Obsidian-1.2.0-windows-x64.zip");
        assert_eq!(asset.url, "https://example.com/win.zip");
        assert_eq!(asset.size, 12345);
    }

    #[test]
    fn parses_manifest_format() {
        let json = r#"{
            "version": "v2.0.0",
            "downloadUrl": "https://mirror.example.com/Obsidian-2.0.0-windows-x64.zip",
            "pageUrl": "https://mirror.example.com/releases/v2.0.0",
            "notes": "Manifest release"
        }"#;
        let release = parse_release(json).unwrap();
        assert_eq!(release.version, "2.0.0");
        assert_eq!(
            release.page_url,
            "https://mirror.example.com/releases/v2.0.0"
        );
        assert_eq!(release.notes, "Manifest release");
        let asset = release.asset.unwrap();
        assert_eq!(asset.name, "Obsidian-2.0.0-windows-x64.zip");
        assert_eq!(
            asset.url,
            "https://mirror.example.com/Obsidian-2.0.0-windows-x64.zip"
        );
        assert_eq!(asset.size, 0);
    }

    #[test]
    fn release_without_zip_has_no_asset() {
        let json = r#"{
            "tag_name": "v1.1.0",
            "assets": [
                { "name": "Obsidian-1.1.0-windows-x64.exe", "browser_download_url": "https://example.com/win.exe", "size": 1 }
            ]
        }"#;
        let release = parse_release(json).unwrap();
        assert!(release.asset.is_none());
    }

    #[test]
    fn invalid_manifest_reports_error() {
        assert!(parse_release("{}").is_err());
        assert!(parse_release("nope").is_err());
    }

    #[test]
    fn extracts_zip_and_finds_obsidian_exe() {
        let root =
            std::env::temp_dir().join(format!("obsidian-updater-zip-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let archive_path = root.join("update.zip");
        {
            let file = std::fs::File::create(&archive_path).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored);
            zip.start_file("Obsidian/Obsidian.exe", options).unwrap();
            std::io::Write::write_all(&mut zip, b"MZ-fake").unwrap();
            zip.start_file("Obsidian/Qt6Core.dll", options).unwrap();
            std::io::Write::write_all(&mut zip, b"dll").unwrap();
            zip.start_file("../escape.txt", options).unwrap();
            std::io::Write::write_all(&mut zip, b"nope").unwrap();
            zip.finish().unwrap();
        }
        let dest = root.join("staged");
        extract_zip(&archive_path, &dest).unwrap();
        assert!(dest.join("Obsidian").join("Obsidian.exe").is_file());
        assert!(!root.join("..").join("escape.txt").exists());
        assert!(!dest.join("..").join("escape.txt").exists());
        let exe = find_exe(&dest).unwrap();
        assert_eq!(exe.file_name().unwrap(), "Obsidian.exe");
        assert_eq!(exe.parent().unwrap().file_name().unwrap(), "Obsidian");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn install_script_escapes_single_quotes_and_waits_for_pid() {
        let script = build_install_script(
            4242,
            Path::new(r"C:\Users\O'Brien\Updater"),
            Path::new(r"D:\Apps\Obsidian"),
            "Obsidian.exe",
            Path::new(r"C:\Temp\install.log"),
        );
        assert!(script.contains("-Id 4242"));
        assert!(script.contains(r"'C:\Users\O''Brien\Updater'"));
        assert!(script.contains(r"'D:\Apps\Obsidian'"));
        assert!(script.contains("'Obsidian.exe'"));
        assert!(script.contains("Copy-Item"));
        assert!(script.contains("Start-Process"));
    }

    #[test]
    fn rejects_non_http_source() {
        let err = check_source("ftp://example.com/latest", "1.0.0").unwrap_err();
        assert!(err.contains("http://"));
    }

    #[cfg(windows)]
    #[test]
    fn check_and_download_through_local_http_with_redirect() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::Arc;

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let addr = listener.local_addr().unwrap();
        let base = format!("http://{addr}");
        let manifest_url = format!("{base}/latest.json");

        let mut zip_bytes = Vec::new();
        {
            let mut writer = zip::ZipWriter::new(std::io::Cursor::new(&mut zip_bytes));
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored);
            writer.start_file("Obsidian.exe", options).unwrap();
            writer.write_all(b"MZ-new-version").unwrap();
            writer.start_file("Qt6Core.dll", options).unwrap();
            writer.write_all(b"dll").unwrap();
            writer.finish().unwrap();
        }
        let zip_for_server = zip_bytes.clone();
        let manifest = format!(
            r#"{{"version":"9.9.9","downloadUrl":"{base}/redirect","pageUrl":"{base}/release","notes":"local test"}}"#
        );
        let server_base = base.clone();
        let stop = Arc::new(AtomicBool::new(false));
        let stop_thread = stop.clone();
        let server = std::thread::spawn(move || {
            while !stop_thread.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
                        let mut request = [0u8; 2048];
                        let read = stream.read(&mut request).unwrap_or(0);
                        let line = String::from_utf8_lossy(&request[..read]);
                        let path = line
                            .lines()
                            .next()
                            .and_then(|first| first.split_whitespace().nth(1))
                            .unwrap_or("/")
                            .to_string();
                        if path == "/real.zip" {
                            let mut response = format!(
                                "HTTP/1.1 200 OK\r\nContent-Type: application/zip\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                zip_for_server.len()
                            )
                            .into_bytes();
                            response.extend_from_slice(&zip_for_server);
                            let _ = stream.write_all(&response);
                            let _ = stream.flush();
                            continue;
                        }
                        let response = if path == "/latest.json" {
                            format!(
                                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                                manifest.len(),
                                manifest
                            )
                        } else if path == "/redirect" {
                            format!(
                                "HTTP/1.1 302 Found\r\nLocation: {server_base}/real.zip\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                            )
                        } else {
                            "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string()
                        };
                        let _ = stream.write_all(response.as_bytes());
                        let _ = stream.flush();
                    }
                    Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(std::time::Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });

        let release = check_source(&manifest_url, "1.0.0")
            .unwrap()
            .expect("newer release");
        assert_eq!(release.version, "9.9.9");
        let asset = release.asset.clone().unwrap();
        assert_eq!(asset.url, format!("{base}/redirect"));

        let mut progress = Vec::new();
        let staged =
            download_and_extract(&asset.url, "9.9.9", zip_bytes.len() as u64, &mut |value| {
                progress.push(value)
            })
            .unwrap();
        assert_eq!(staged.version, "9.9.9");
        assert_eq!(staged.exe_name, "Obsidian.exe");
        assert!(staged.source_dir.join("Obsidian.exe").is_file());
        assert!(staged.source_dir.join("Qt6Core.dll").is_file());
        assert!(progress.iter().any(|value| *value >= 1.0));

        let current = check_source(&manifest_url, "9.9.9").unwrap();
        assert!(current.is_none());

        stop.store(true, Ordering::Relaxed);
        let _ = server.join();
        let _ = std::fs::remove_dir_all(staged.source_dir.parent().unwrap());
    }

    #[test]
    #[ignore = "requires network access to GitHub"]
    fn live_github_latest_release() {
        let release = check_source(crate::settings::DEFAULT_UPDATE_SOURCE, "0.0.1")
            .expect("live check failed")
            .expect("expected a release newer than 0.0.1");
        assert!(parse_version(&release.version).is_some());
        assert!(
            release.asset.is_some(),
            "release should include a Windows zip asset"
        );
    }
}
