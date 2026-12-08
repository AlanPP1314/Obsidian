//! ZIP extraction preserving the original safety rule: only the basename of
//! each entry is written, so archive paths cannot escape the destination.

use std::path::{Path, PathBuf};

pub fn extract_zip_csv(
    archive_path: impl AsRef<Path>,
    dest_dir: impl AsRef<Path>,
) -> Result<Vec<PathBuf>, String> {
    let archive_path = archive_path.as_ref();
    let dest_dir = dest_dir.as_ref();
    std::fs::create_dir_all(dest_dir).map_err(|e| e.to_string())?;

    let file = std::fs::File::open(archive_path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    let mut out = Vec::new();

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        if entry.is_dir() {
            continue;
        }
        let raw_name = entry.name().to_string();
        let Some(basename) = Path::new(&raw_name)
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
        else {
            continue;
        };
        let lower = basename.to_ascii_lowercase();
        let is_csv = lower.ends_with(".csv");
        let is_nested = lower.ends_with(".zip") || lower.ends_with(".7z");
        if !is_csv && !is_nested {
            continue;
        }

        let target = unique_path(dest_dir, &basename);
        let mut writer = std::fs::File::create(&target).map_err(|e| e.to_string())?;
        std::io::copy(&mut entry, &mut writer).map_err(|e| e.to_string())?;
        drop(writer);

        if is_csv {
            out.push(target);
        } else if lower.ends_with(".zip") {
            let nested = extract_zip_csv(&target, dest_dir)?;
            out.extend(nested);
        }
        // 7z nested archives are handled by the caller's 7z extractor once the
        // optional extractor is enabled; we do not silently claim success here.
    }

    Ok(out)
}

fn unique_path(dir: &Path, basename: &str) -> PathBuf {
    let candidate = dir.join(basename);
    if !candidate.exists() {
        return candidate;
    }
    let stem = Path::new(basename)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".to_string());
    let ext = Path::new(basename)
        .extension()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    for i in 1..10_000 {
        let name = if ext.is_empty() {
            format!("{stem}_{i}")
        } else {
            format!("{stem}_{i}.{ext}")
        };
        let p = dir.join(name);
        if !p.exists() {
            return p;
        }
    }
    candidate
}
