use std::path::PathBuf;
use std::process::Command;

fn main() {
    let builder = cxx_qt_build::CxxQtBuilder::new_qml_module(
        cxx_qt_build::QmlModule::new("Ft.App")
            .qml_files([
                "ui/Main.qml",
                "ui/AppMenuBar.qml",
                "ui/AppMenu.qml",
                "ui/AppMenuItem.qml",
                "ui/AppButton.qml",
                "ui/AppCheckbox.qml",
                "ui/AppTextField.qml",
                "ui/AppComboBox.qml",
                "ui/AppSlider.qml",
                "ui/AppSwitch.qml",
                "ui/ChartGallery.qml",
                "ui/DataPanel.qml",
                "ui/DataTable.qml",
                "ui/InspectorPanel.qml",
                "ui/ReportTable.qml",
                "ui/SettingsDialog.qml",
                "ui/ScatterPage.qml",
                "ui/SiteChart.qml",
                "ui/SiteBarChart.qml",
                "ui/BoxPlotChart.qml",
                "ui/HistogramChart.qml",
                "ui/YieldChart.qml",
                "ui/RailButton.qml",
                "ui/ChartToolbar.qml",
            ])
            .qml_file(cxx_qt_build::QmlFile::from("ui/Theme.qml").singleton(true))
            .qml_file(cxx_qt_build::QmlFile::from("ui/I18n.qml").singleton(true)),
    )
    .qrc_resources(["ui/app-icon.png", "assets/obsidian.ico"])
    .file("src/backend.rs")
    .qt_module("Quick")
    .qt_module("QuickControls2");

    // qmlcachegen emits UTF-8 C++ sources; without /utf-8 MSVC falls back to the
    // system ANSI code page (936 on this machine) and misparses Chinese literals.
    unsafe {
        builder
            .cc_builder(|cc| {
                cc.flag_if_supported("/utf-8");
                cc.file("src/app_icon.cpp");
            })
            .build();
    }

    embed_windows_icon();
}

/// Embed `assets/obsidian.ico` as the executable's icon resource so Windows
/// Explorer, shortcuts and the taskbar show the app icon instead of the default.
fn embed_windows_icon() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let manifest_dir = match std::env::var("CARGO_MANIFEST_DIR") {
        Ok(dir) => PathBuf::from(dir),
        Err(_) => return,
    };
    let out_dir = match std::env::var("OUT_DIR") {
        Ok(dir) => PathBuf::from(dir),
        Err(_) => return,
    };
    let icon = manifest_dir.join("assets").join("obsidian.ico");
    println!("cargo:rerun-if-changed={}", icon.display());
    if !icon.exists() {
        return;
    }
    let rc_path = out_dir.join("ft-analyzer.rc");
    let res_path = out_dir.join("ft-analyzer.res");
    let icon_for_rc = icon.to_string_lossy().replace('\\', "/");
    let rc_source = format!("IDI_ICON1 ICON \"{icon_for_rc}\"\n");
    if std::fs::write(&rc_path, rc_source).is_err() {
        return;
    }
    let Some(rc_exe) = find_rc_exe() else {
        println!("cargo:warning=rc.exe not found; executable icon was not embedded");
        return;
    };
    let status = Command::new(&rc_exe)
        .arg("/nologo")
        .arg("/fo")
        .arg(&res_path)
        .arg(&rc_path)
        .status();
    match status {
        Ok(status) if status.success() => {
            println!("cargo:rustc-link-arg={}", res_path.display());
        }
        _ => {
            println!(
                "cargo:warning=failed to compile icon resource with {}",
                rc_exe.display()
            );
        }
    }
}

fn find_rc_exe() -> Option<PathBuf> {
    if let Ok(rc) = std::env::var("RC") {
        let path = PathBuf::from(rc);
        if path.is_file() {
            return Some(path);
        }
    }
    let arch = match std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86_64") => "x64",
        Ok("aarch64") => "arm64",
        Ok("x86") => "x86",
        _ => "x64",
    };
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Ok(sdk) = std::env::var("WindowsSdkDir") {
        roots.push(PathBuf::from(sdk).join("bin"));
    }
    roots.push(PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\bin"));
    for root in roots {
        let Ok(entries) = std::fs::read_dir(&root) else {
            continue;
        };
        let mut versions: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|path| path.is_dir())
            .collect();
        versions.sort();
        for version in versions.into_iter().rev() {
            let candidate = version.join(arch).join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}
