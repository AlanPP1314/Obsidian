//! Local file discovery, glob filtering and deduplication.

use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileEntry {
    pub path: PathBuf,
    pub name: String,
    pub size: u64,
    pub modified_ms: Option<u64>,
    pub is_dir: bool,
}

impl FileEntry {
    pub fn dedup_key(&self) -> (String, u64, Option<u64>) {
        (self.name.clone(), self.size, self.modified_ms)
    }
}

pub fn glob_match(pattern: &str, name: &str) -> bool {
    pattern.split(';').any(|part| {
        let part = part.trim();
        !part.is_empty() && wildcard_match(part, name)
    })
}

fn wildcard_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.to_ascii_lowercase().chars().collect();
    let t: Vec<char> = text.to_ascii_lowercase().chars().collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let (mut star, mut mark) = (None, 0usize);
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            pi += 1;
            mark = ti;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ti = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

/// Original filter: `TNR.csv` and `BIN.csv`, but not `HBIN.csv`. The negative
/// look-behind is implemented explicitly because Rust's regex crate is not a
/// dependency of this crate.
pub fn is_tnr_bin(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    if !upper.ends_with(".CSV") {
        return false;
    }
    let stem = &upper[..upper.len() - 4];
    for suffix in ["TNR", "BIN"] {
        if let Some(prefix) = stem.strip_suffix(suffix) {
            return !prefix
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphabetic());
        }
    }
    false
}

pub fn discover_local(
    root: impl AsRef<Path>,
    filter: &str,
    include_subfolders: bool,
    max_depth: u8,
) -> std::io::Result<Vec<FileEntry>> {
    let root = root.as_ref();
    let mut out = Vec::new();
    walk(root, filter, include_subfolders, max_depth, 0, &mut out)?;
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

fn walk(
    dir: &Path,
    filter: &str,
    include_subfolders: bool,
    max_depth: u8,
    depth: u8,
    out: &mut Vec<FileEntry>,
) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let meta = entry.metadata()?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if meta.is_dir() {
            if include_subfolders && depth < max_depth {
                walk(&path, filter, include_subfolders, max_depth, depth + 1, out)?;
            }
            continue;
        }
        if glob_match(filter, &name) {
            let modified_ms = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as u64);
            out.push(FileEntry {
                path,
                name,
                size: meta.len(),
                modified_ms,
                is_dir: false,
            });
        }
    }
    Ok(())
}

pub fn deduplicate_files(entries: Vec<FileEntry>) -> Vec<FileEntry> {
    let mut seen = std::collections::HashSet::new();
    entries
        .into_iter()
        .filter(|e| seen.insert(e.dedup_key()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_globs() {
        assert!(glob_match("*.csv", "a.csv"));
        assert!(glob_match("*.csv;*.txt", "a.txt"));
        assert!(glob_match("*.*", "a.dat"));
        assert!(!glob_match("*.csv", "a.txt"));
    }

    #[test]
    fn tnr_bin_filter_matches_original() {
        assert!(is_tnr_bin("TNR.csv"));
        assert!(is_tnr_bin("BIN.csv"));
        assert!(!is_tnr_bin("HBIN.csv"));
        assert!(is_tnr_bin("LOT_TNR.csv"));
        assert!(!is_tnr_bin("LOTTNR.csv"));
        assert!(!is_tnr_bin("data.txt"));
    }
}
