//! Minimal `dlltool` stand-in for the GNU Rust target on Windows.
//!
//! rustc invokes `dlltool` to turn a `.def` file into an import library when a
//! crate uses `#[link(kind = "raw-dylib")]`. The GNU toolchain shipped by
//! rustup does not bundle a working assembler for `dlltool`, so this shim maps
//! the small subset of flags rustc uses onto MSVC's `lib.exe`, which produces
//! a COFF import library that GNU `ld` also accepts.
//!
//! Usage: put the compiled binary on `PATH` as `dlltool.exe`.

use std::path::PathBuf;
use std::process::Command;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("GNU dlltool (ft shim) 2.40");
        return;
    }

    let mut def: Option<PathBuf> = None;
    let mut out: Option<PathBuf> = None;
    let mut dll_name: Option<String> = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-d" | "--input-def" => def = iter.next().map(PathBuf::from),
            "-l" | "--output-lib" => out = iter.next().map(PathBuf::from),
            "-D" | "--dllname" => dll_name = iter.next().cloned(),
            _ => {}
        }
    }

    let (Some(def), Some(out)) = (def, out) else {
        eprintln!("dlltool-shim: missing -d/-l arguments: {args:?}");
        std::process::exit(1);
    };

    if let Ok(log_path) = std::env::var("FT_SHIM_LOG") {
        let mut log = format!("args: {args:?}\ndef: {}\n---\n", def.display());
        if let Ok(text) = std::fs::read_to_string(&def) {
            log.push_str(&text);
            log.push_str("\n===\n");
        }
        let _ = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log_path)
            .and_then(|mut f| std::io::Write::write_all(&mut f, log.as_bytes()));
    }

    let lib_exe = match find_lib_exe() {
        Some(path) => path,
        None => {
            eprintln!("dlltool-shim: lib.exe not found; install MSVC build tools");
            std::process::exit(1);
        }
    };

    // `lib.exe` takes the DLL name from the LIBRARY statement, while rustc
    // passes it as `-D`. Materialize a temporary .def with that statement.
    let mut temp_def = None;
    let effective_def = match &dll_name {
        Some(dll) => {
            let text = match std::fs::read_to_string(&def) {
                Ok(text) => text,
                Err(err) => {
                    eprintln!("dlltool-shim: cannot read {}: {err}", def.display());
                    std::process::exit(1);
                }
            };
            let tmp = def.with_file_name(format!(
                "{}.shim{}.def",
                def.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "imports".to_string()),
                std::process::id()
            ));
            if let Err(err) = std::fs::write(&tmp, format!("LIBRARY {dll}\n{text}")) {
                eprintln!("dlltool-shim: cannot write {}: {err}", tmp.display());
                std::process::exit(1);
            }
            temp_def = Some(tmp.clone());
            tmp
        }
        None => def.clone(),
    };

    let status = Command::new(&lib_exe)
        .arg("/nologo")
        .arg(format!("/def:{}", effective_def.display()))
        .arg(format!("/out:{}", out.display()))
        .arg("/machine:x64")
        .status();
    if let Some(tmp) = temp_def {
        let _ = std::fs::remove_file(tmp);
    }
    match status {
        Ok(s) if s.success() => {}
        Ok(s) => {
            eprintln!("dlltool-shim: lib.exe exited with {s}");
            std::process::exit(1);
        }
        Err(err) => {
            eprintln!("dlltool-shim: failed to run {}: {err}", lib_exe.display());
            std::process::exit(1);
        }
    }
}

fn find_lib_exe() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("FT_LIB_EXE") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    let roots = [
        r"C:\Program Files\Microsoft Visual Studio\2022",
        r"C:\Program Files (x86)\Microsoft Visual Studio\2022",
    ];
    let mut best: Option<(Vec<u32>, PathBuf)> = None;
    for root in roots {
        let Ok(editions) = std::fs::read_dir(root) else {
            continue;
        };
        for edition in editions.flatten() {
            let msvc = edition.path().join(r"VC\Tools\MSVC");
            let Ok(versions) = std::fs::read_dir(&msvc) else {
                continue;
            };
            for version in versions.flatten() {
                let candidate = version.path().join(r"bin\Hostx64\x64\lib.exe");
                if !candidate.is_file() {
                    continue;
                }
                let key: Vec<u32> = version
                    .file_name()
                    .to_string_lossy()
                    .split('.')
                    .filter_map(|part| part.parse().ok())
                    .collect();
                if best.as_ref().is_none_or(|(k, _)| key > *k) {
                    best = Some((key, candidate));
                }
            }
        }
    }
    best.map(|(_, path)| path)
}
