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
    if let Err(err) = http::download(url, &archive_path, progress) {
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
    use std::io::Read;
    use std::path::Path;
    use std::process::{Command, Stdio};

    use super::HttpError;

    const USER_AGENT: &str = concat!("Obsidian/", env!("CARGO_PKG_VERSION"));

    fn curl_program() -> &'static str {
        "curl.exe"
    }

    // 后台调用 curl 时不创建控制台窗口，避免检查更新时闪烁黑色 CMD 窗口。
    fn hidden_command(program: &str) -> Command {
        let mut command = Command::new(program);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000);
        }
        command
    }

    fn stderr_tail(text: &str) -> String {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return "curl 请求失败".to_string();
        }
        trimmed.chars().take(200).collect()
    }

    pub fn get_text(url: &str) -> Result<String, HttpError> {
        let output = hidden_command(curl_program())
            .args([
                "-sS",
                "--location",
                "--max-time",
                "30",
                "--connect-timeout",
                "15",
                "--max-filesize",
                "4194304",
                "-A",
                USER_AGENT,
                "-H",
                "Accept: application/vnd.github+json",
                "-H",
                "X-GitHub-Api-Version: 2022-11-28",
                "-w",
                "\n%{http_code}",
                url,
            ])
            .stdin(Stdio::null())
            .output()
            .map_err(|err| HttpError::new(format!("无法启动 curl.exe：{err}")))?;
        if !output.status.success() {
            return Err(HttpError::new(format!(
                "HTTP 请求失败：{}",
                stderr_tail(&String::from_utf8_lossy(&output.stderr))
            )));
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        let Some((body, status_text)) = stdout.rsplit_once('\n') else {
            return Err(HttpError::new("HTTP 响应缺少状态码"));
        };
        let status = status_text
            .trim()
            .parse::<u16>()
            .map_err(|_| HttpError::new("无法解析 HTTP 状态码"))?;
        if !(200..300).contains(&status) {
            let text = body.trim();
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
        if body.len() > super::MAX_MANIFEST_BYTES {
            return Err(HttpError::new("更新源响应过大"));
        }
        Ok(body.to_string())
    }

    pub fn download(
        url: &str,
        dest: &Path,
        on_progress: &mut dyn FnMut(f64),
    ) -> Result<u64, HttpError> {
        let dest_text = dest.to_string_lossy().into_owned();
        let mut child = hidden_command(curl_program())
            .args([
                "-S",
                "--location",
                "--max-time",
                "600",
                "--connect-timeout",
                "15",
                "-A",
                USER_AGENT,
                "--progress-bar",
                "-o",
                &dest_text,
                "-w",
                "%{http_code}",
                url,
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|err| HttpError::new(format!("无法启动 curl.exe：{err}")))?;

        let mut error_tail = String::new();
        if let Some(mut stderr) = child.stderr.take() {
            let mut buffer = [0u8; 512];
            let mut pending = Vec::new();
            let mut last_percent = -1i32;
            loop {
                let read = stderr
                    .read(&mut buffer)
                    .map_err(|err| HttpError::new(format!("读取下载进度失败：{err}")))?;
                if read == 0 {
                    break;
                }
                pending.extend_from_slice(&buffer[..read]);
                while let Some(position) = pending
                    .iter()
                    .position(|byte| *byte == b'\r' || *byte == b'\n')
                {
                    let segment: Vec<u8> = pending.drain(..=position).collect();
                    let line = String::from_utf8_lossy(&segment[..segment.len().saturating_sub(1)]);
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    if let Some(percent_pos) = trimmed.find('%') {
                        let prefix = &trimmed[..percent_pos];
                        let digits: String = prefix
                            .chars()
                            .rev()
                            .take_while(|c| c.is_ascii_digit() || *c == '.')
                            .collect::<String>()
                            .chars()
                            .rev()
                            .collect();
                        if let Ok(value) = digits.parse::<f64>() {
                            let percent = (value.clamp(0.0, 100.0)).round() as i32;
                            if percent != last_percent {
                                last_percent = percent;
                                on_progress(percent as f64 / 100.0);
                            }
                        }
                    } else {
                        error_tail = trimmed.chars().take(200).collect();
                    }
                }
            }
            if !pending.is_empty() {
                let line = String::from_utf8_lossy(&pending);
                let trimmed = line.trim();
                if !trimmed.is_empty() && !trimmed.contains('%') {
                    error_tail = trimmed.chars().take(200).collect();
                }
            }
        }

        let output = child
            .wait_with_output()
            .map_err(|err| HttpError::new(format!("等待 curl.exe 失败：{err}")))?;
        if !output.status.success() {
            let message = if error_tail.is_empty() {
                String::from_utf8_lossy(&output.stderr).trim().to_string()
            } else {
                error_tail
            };
            let _ = std::fs::remove_file(dest);
            return Err(HttpError::new(format!(
                "下载失败：{}",
                stderr_tail(&message)
            )));
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        let status = stdout
            .trim()
            .parse::<u16>()
            .map_err(|_| HttpError::new("无法解析 HTTP 状态码"))?;
        if !(200..300).contains(&status) {
            let _ = std::fs::remove_file(dest);
            return Err(HttpError {
                status: Some(status),
                message: format!("HTTP {status}"),
            });
        }
        Ok(std::fs::metadata(dest).map(|meta| meta.len()).unwrap_or(0))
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
        let zip_for_server = Arc::new(zip_bytes);
        let manifest = Arc::new(format!(
            r#"{{"version":"9.9.9","downloadUrl":"{base}/redirect","pageUrl":"{base}/release","notes":"local test"}}"#
        ));
        let server_base = Arc::new(base.clone());
        let stop = Arc::new(AtomicBool::new(false));
        let stop_thread = stop.clone();
        let server = std::thread::spawn(move || {
            while !stop_thread.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let zip_for_server = Arc::clone(&zip_for_server);
                        let manifest = Arc::clone(&manifest);
                        let server_base = Arc::clone(&server_base);
                        std::thread::spawn(move || {
                            let _ =
                                stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
                            // 读取完整请求头，避免客户端分包发送时提前关闭让 curl 收到 RST。
                            let mut request = Vec::new();
                            let mut buffer = [0u8; 1024];
                            loop {
                                match stream.read(&mut buffer) {
                                    Ok(0) => break,
                                    Ok(read) => {
                                        request.extend_from_slice(&buffer[..read]);
                                        if request.windows(4).any(|window| window == b"\r\n\r\n") {
                                            break;
                                        }
                                    }
                                    Err(_) => break,
                                }
                            }
                            let line = String::from_utf8_lossy(&request);
                            let path = line
                                .lines()
                                .next()
                                .and_then(|first| first.split_whitespace().nth(1))
                                .unwrap_or("/")
                                .to_string();
                            let response: Vec<u8> = if path == "/real.zip" {
                                let mut response = format!(
                                    "HTTP/1.1 200 OK\r\nContent-Type: application/zip\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                    zip_for_server.len()
                                )
                                .into_bytes();
                                response.extend_from_slice(&zip_for_server);
                                response
                            } else if path == "/latest.json" {
                                format!(
                                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                                    manifest.len(),
                                    manifest
                                )
                                .into_bytes()
                            } else if path == "/redirect" {
                                format!(
                                    "HTTP/1.1 302 Found\r\nLocation: {server_base}/real.zip\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                                )
                                .into_bytes()
                            } else {
                                b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                                    .to_vec()
                            };
                            let _ = stream.write_all(&response);
                            let _ = stream.flush();
                            let _ = stream.shutdown(std::net::Shutdown::Write);
                        });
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
            download_and_extract(&asset.url, "9.9.9", &mut |value| progress.push(value)).unwrap();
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
