//! Import preparation: expand archives, keep test logs, drop BIN/TNR files.

use std::borrow::Cow;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_ENTRIES: usize = 4096;
const MAX_ENTRY_BYTES: u64 = 256 * 1024 * 1024;
const MAX_TOTAL_BYTES: u64 = 2 * 1024 * 1024 * 1024;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ImportResult {
    pub accepted: Vec<PathBuf>,
    pub rejected: Vec<String>,
    pub temp_dirs: Vec<PathBuf>,
}

/// Prepare paths for `AppState::append_files`.
///
/// Archives are expanded into unique temp directories. Only CSV/TXT test logs
/// are accepted; BIN/TNR-named CSV reports are explicitly rejected.
pub fn collect_import_paths(paths: &[String]) -> ImportResult {
    let mut result = ImportResult::default();
    for raw in paths {
        let path = PathBuf::from(raw);
        if !path.exists() {
            result.rejected.push(format!("文件不存在: {raw}"));
            continue;
        }
        if path.is_dir() {
            let entries = super::discover_local(&path, "*", true, 8).unwrap_or_default();
            for entry in entries {
                collect_file(&entry.path, &mut result, 0);
            }
            continue;
        }
        collect_file(&path, &mut result, 0);
    }
    result
}

/// Remove temporary directories created by a prior import.
pub fn cleanup_temp_dirs(dirs: &[PathBuf]) {
    for dir in dirs {
        let _ = std::fs::remove_dir_all(dir);
    }
}

fn collect_file(path: &Path, result: &mut ImportResult, depth: usize) {
    if depth > 4 {
        result
            .rejected
            .push(format!("嵌套层级过深: {}", path.display()));
        return;
    }
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".zip") {
        expand_zip(path, result, depth);
    } else if lower.ends_with(".7z") {
        expand_7z(path, result, depth);
    } else if is_test_log(path) {
        result.accepted.push(path.to_path_buf());
    } else if lower.ends_with(".csv") || lower.ends_with(".txt") {
        result.rejected.push(name);
    } else {
        result.rejected.push(format!("不支持的文件: {name}"));
    }
}

fn expand_zip(path: &Path, result: &mut ImportResult, depth: usize) {
    let Ok(dest) = unique_dir("zip") else {
        result
            .rejected
            .push(format!("无法创建临时目录: {}", path.display()));
        return;
    };
    result.temp_dirs.push(dest.clone());
    let Ok(file) = std::fs::File::open(path) else {
        result
            .rejected
            .push(format!("无法打开压缩包: {}", path.display()));
        return;
    };
    let Ok(mut archive) = zip::ZipArchive::new(file) else {
        result
            .rejected
            .push(format!("无法读取 ZIP: {}", path.display()));
        return;
    };
    let count = archive.len().min(MAX_ENTRIES);
    let mut total = 0u64;
    for index in 0..count {
        let Ok(mut entry) = archive.by_index(index) else {
            continue;
        };
        if entry.is_dir() {
            continue;
        }
        let Some(basename) = Path::new(entry.name()).file_name().and_then(|v| v.to_str()) else {
            continue;
        };
        if entry.size() > MAX_ENTRY_BYTES || total + entry.size() > MAX_TOTAL_BYTES {
            result.rejected.push(format!("压缩包条目过大: {basename}"));
            continue;
        }
        let target = unique_path(&dest, basename);
        let Ok(mut output) = std::fs::File::create(&target) else {
            continue;
        };
        let Ok(written) = copy_limited(&mut entry, &mut output) else {
            continue;
        };
        total += written;
        collect_file(&target, result, depth + 1);
    }
}

fn expand_7z(path: &Path, result: &mut ImportResult, depth: usize) {
    let Ok(dest) = unique_dir("7z") else {
        result
            .rejected
            .push(format!("无法创建临时目录: {}", path.display()));
        return;
    };
    result.temp_dirs.push(dest.clone());

    struct SevenZState<'a> {
        dest: PathBuf,
        result: &'a mut ImportResult,
        total: u64,
    }

    let mut state = SevenZState {
        dest,
        result,
        total: 0,
    };
    let write_dir = state.dest.clone();
    let outcome =
        sevenz_rust2::decompress_file_with_extract_fn(path, &write_dir, |entry, reader, _| {
            // In a solid archive, entries share one compressed stream. We MUST
            // drain every reader we skip, otherwise the shared stream position
            // drifts and the next entry fails to decode. Also, returning false
            // aborts the whole block, so skipping must return true to keep
            // iterating (a TNR/BIN may legitimately be the first entry).
            if entry.is_directory || state.total > MAX_TOTAL_BYTES || entry.size > MAX_ENTRY_BYTES {
                let _ = std::io::copy(reader, &mut std::io::sink());
                return Ok(true);
            }
            let Some(basename) = Path::new(&entry.name).file_name().and_then(|v| v.to_str()) else {
                let _ = std::io::copy(reader, &mut std::io::sink());
                return Ok(true);
            };
            let lower = basename.to_ascii_lowercase();
            if !(lower.ends_with(".csv")
                || lower.ends_with(".txt")
                || lower.ends_with(".zip")
                || lower.ends_with(".7z"))
                || super::is_tnr_bin(basename)
            {
                state.result.rejected.push(basename.to_string());
                let _ = std::io::copy(reader, &mut std::io::sink());
                return Ok(true);
            }
            let target = unique_path(&state.dest, basename);
            let mut file = match std::fs::File::create(&target) {
                Ok(file) => file,
                Err(e) => {
                    return Err(sevenz_rust2::Error::Io(
                        e,
                        Cow::Borrowed("create extracted file"),
                    ))
                }
            };
            let written = match copy_limited(reader, &mut file) {
                Ok(written) => written,
                Err(e) => {
                    return Err(sevenz_rust2::Error::Io(
                        e,
                        Cow::Borrowed("write extracted file"),
                    ));
                }
            };
            state.total += written;
            if state.total > MAX_TOTAL_BYTES {
                return Err(sevenz_rust2::Error::Other(Cow::Borrowed(
                    "archive too large",
                )));
            }
            collect_file(&target, state.result, depth + 1);
            Ok(true)
        });
    if outcome.is_err() {
        result
            .rejected
            .push(format!("无法读取 7z: {}", path.display()));
    }
}

fn copy_limited(
    reader: &mut (impl std::io::Read + ?Sized),
    writer: &mut impl Write,
) -> std::io::Result<u64> {
    let mut buffer = [0u8; 64 * 1024];
    let mut written = 0u64;
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        written += read as u64;
        if written > MAX_ENTRY_BYTES {
            return Err(std::io::Error::other("entry too large"));
        }
        writer.write_all(&buffer[..read])?;
    }
    Ok(written)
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
        let path = dir.join(name);
        if !path.exists() {
            return path;
        }
    }
    candidate
}

fn is_test_log(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|v| v.to_str()) else {
        return false;
    };
    let lower = name.to_ascii_lowercase();
    let bin_or_tnr = lower
        .strip_suffix(".csv")
        .or_else(|| lower.strip_suffix(".txt"))
        .is_some_and(|stem| {
            stem == "bin" || stem.ends_with("_bin") || stem == "tnr" || stem.ends_with("_tnr")
        });
    (lower.ends_with(".csv") || lower.ends_with(".txt")) && !bin_or_tnr && !super::is_tnr_bin(name)
}

fn unique_dir(prefix: &str) -> std::io::Result<PathBuf> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let path = std::env::temp_dir().join(format!("ft-import-{prefix}-{nanos}"));
    std::fs::create_dir_all(&path)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("ft-import-test-{name}-{nanos}"));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(path: &Path, body: &str) {
        std::fs::write(path, body).unwrap();
    }

    #[test]
    fn keeps_csv_and_txt_test_logs_and_rejects_bin_tnr() {
        let dir = scratch("logs");
        let csv = dir.join("report.csv");
        let txt = dir.join("report.txt");
        let bin = dir.join("BIN.csv");
        let tnr = dir.join("LOT_TNR.csv");
        write(&csv, "a,b\n1,2\n");
        write(&txt, "a,b\n3,4\n");
        write(&bin, "skip\n");
        write(&tnr, "skip\n");

        let paths = [
            csv.to_string_lossy().into_owned(),
            bin.to_string_lossy().into_owned(),
            tnr.to_string_lossy().into_owned(),
            txt.to_string_lossy().into_owned(),
        ];
        let result = collect_import_paths(&paths);

        assert_eq!(result.accepted.len(), 2);
        assert!(result.accepted.contains(&csv));
        assert!(result.accepted.contains(&txt));
        assert_eq!(result.rejected.len(), 2);
    }

    #[test]
    fn expands_zip_and_keeps_only_test_logs() {
        let dir = scratch("zip");
        let archive = dir.join("reports.zip");
        {
            let file = std::fs::File::create(&archive).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            let options = zip::write::SimpleFileOptions::default();
            zip.start_file("report.csv", options).unwrap();
            use std::io::Write;
            zip.write_all(b"a,b\n1,2\n").unwrap();
            zip.start_file("TNR.csv", options).unwrap();
            zip.write_all(b"skip\n").unwrap();
            zip.finish().unwrap();
        }

        let paths = [archive.to_string_lossy().into_owned()];
        let result = collect_import_paths(&paths);

        assert_eq!(result.accepted.len(), 1);
        assert!(result.accepted[0].file_name().unwrap().to_string_lossy() == "report.csv");
        assert_eq!(result.rejected.len(), 1);
    }

    #[test]
    fn expands_7z_and_keeps_test_logs() {
        let dir = scratch("7z");
        let source = dir.join("source");
        std::fs::create_dir_all(&source).unwrap();
        write(&source.join("report.csv"), "a,b\n1,2\n");
        write(&source.join("BIN.csv"), "skip\n");
        let archive = dir.join("reports.7z");
        sevenz_rust2::compress_to_path(&source, &archive).unwrap();

        let paths = [archive.to_string_lossy().into_owned()];
        let result = collect_import_paths(&paths);

        assert_eq!(result.accepted.len(), 1);
        assert!(result.accepted[0].file_name().unwrap().to_string_lossy() == "report.csv");
    }

    #[test]
    fn keeps_later_entries_when_first_7z_entry_is_tnr() {
        let dir = scratch("7z-first-tnr");
        let archive = dir.join("reports.7z");
        {
            let mut writer = sevenz_rust2::ArchiveWriter::create(&archive).unwrap();
            writer
                .push_archive_entry(
                    sevenz_rust2::ArchiveEntry::new_file("report - TNR.csv"),
                    Some(&b"skip\n"[..]),
                )
                .unwrap();
            writer
                .push_archive_entry(
                    sevenz_rust2::ArchiveEntry::new_file("report.csv"),
                    Some(&b"a,b\n1,2\n"[..]),
                )
                .unwrap();
            writer.finish().unwrap();
        }

        let result = collect_import_paths(&[archive.to_string_lossy().into_owned()]);

        assert_eq!(
            result.accepted.len(),
            1,
            "TNR 排在首位不应中止后续报告 CSV 的解压"
        );
        assert_eq!(
            result.accepted[0].file_name().unwrap().to_string_lossy(),
            "report.csv"
        );
        assert!(result.rejected.iter().any(|name| name.contains("TNR")));
    }

    #[test]
    fn imports_report_from_new_model_solid_archive_with_tnr_first() {
        let sample = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/sample")
            .join("LS-9811-01_JN26908S2_FT_EM11323_BPI3273_20261020_102222.7z");
        assert!(sample.exists(), "样本压缩包不存在: {}", sample.display());
        let result = collect_import_paths(&[sample.to_string_lossy().into_owned()]);
        let reports: Vec<_> = result
            .accepted
            .iter()
            .filter(|p| {
                p.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .ends_with("91353.csv")
            })
            .collect();
        assert_eq!(
            reports.len(),
            1,
            "真实 solid 7z 中排在 TNR 之后的报告 CSV 必须被导入; accepted={:?}, rejected={:?}",
            result.accepted,
            result.rejected
        );
    }

    #[test]
    fn rejects_bin_and_tnr_txt_files() {
        let dir = scratch("txt-bin");
        let bin = dir.join("BIN.txt");
        let tnr = dir.join("LOT_TNR.txt");
        let report = dir.join("report.txt");
        write(&bin, "skip\n");
        write(&tnr, "skip\n");
        write(&report, "ok\n");

        let paths = [
            bin.to_string_lossy().into_owned(),
            tnr.to_string_lossy().into_owned(),
            report.to_string_lossy().into_owned(),
        ];
        let result = collect_import_paths(&paths);

        assert_eq!(result.accepted, vec![report]);
        assert_eq!(result.rejected.len(), 2);
    }

    #[test]
    fn expands_archives_inside_directory() {
        let dir = scratch("dir-archive");
        let source = dir.join("source");
        std::fs::create_dir_all(&source).unwrap();
        write(&source.join("report.csv"), "a,b\n1,2\n");
        let archive = dir.join("nested.zip");
        {
            let file = std::fs::File::create(&archive).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            let options = zip::write::SimpleFileOptions::default();
            zip.start_file("inner.csv", options).unwrap();
            use std::io::Write;
            zip.write_all(b"a,b\n3,4\n").unwrap();
            zip.finish().unwrap();
        }

        let paths = [dir.to_string_lossy().into_owned()];
        let result = collect_import_paths(&paths);

        assert!(result.accepted.iter().any(|p| p.ends_with("report.csv")));
        assert!(result.accepted.iter().any(|p| p.ends_with("inner.csv")));
    }

    #[test]
    fn cleanup_removes_temporary_import_directories() {
        let dir = unique_dir("cleanup").unwrap();
        write(&dir.join("report.csv"), "a,b\n1,2\n");
        cleanup_temp_dirs(std::slice::from_ref(&dir));
        assert!(!dir.exists());
    }

    #[test]
    fn rejects_archive_entries_that_try_to_escape_destination() {
        let dir = scratch("traversal");
        let archive = dir.join("unsafe.zip");
        {
            let file = std::fs::File::create(&archive).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            let options = zip::write::SimpleFileOptions::default();
            zip.start_file("../escape.csv", options).unwrap();
            use std::io::Write;
            zip.write_all(b"a,b\n1,2\n").unwrap();
            zip.finish().unwrap();
        }

        let paths = [archive.to_string_lossy().into_owned()];
        let result = collect_import_paths(&paths);

        assert_eq!(result.accepted.len(), 1);
        assert_eq!(
            result.accepted[0].parent(),
            result.temp_dirs.first().map(PathBuf::as_path)
        );
        assert!(!dir.join("escape.csv").exists());
    }
}
