//! Cache path derivation and validation.

use std::path::{Path, PathBuf};

use ft_io::sha1_hex;

pub fn default_cache_dir() -> PathBuf {
    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from))
            .unwrap_or_else(|| PathBuf::from("."))
    } else {
        std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
            .unwrap_or_else(|| PathBuf::from("."))
    };
    base.join("FT_Offline_App").join("cache")
}

pub fn absolute_path(path: impl AsRef<Path>) -> PathBuf {
    let path = path.as_ref();
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    }
}

pub fn default_cache_path(source_path: impl AsRef<Path>) -> PathBuf {
    let abs = absolute_path(source_path);
    let key = sha1_hex(abs.to_string_lossy().as_bytes());
    default_cache_dir().join(format!("{}.ftc", &key[..32]))
}

pub fn source_fingerprint(source_path: impl AsRef<Path>) -> std::io::Result<(u64, f64)> {
    let meta = std::fs::metadata(source_path)?;
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0);
    Ok((meta.len(), mtime))
}
