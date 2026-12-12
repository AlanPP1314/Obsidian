fn main() {
    let builder = cxx_qt_build::CxxQtBuilder::new_qml_module(
        cxx_qt_build::QmlModule::new("Ft.App").qml_files([
            "ui/Main.qml",
            "ui/DataPanel.qml",
            "ui/InspectorPanel.qml",
            "ui/ScatterPage.qml",
            "ui/EmptyPage.qml",
            "ui/RailButton.qml",
        ]),
    )
    .qrc_resources(["ui/Theme.js"])
    .file("src/backend.rs")
    .qt_module("Quick")
    .qt_module("QuickControls2");

    // qmlcachegen emits UTF-8 C++ sources; without /utf-8 MSVC falls back to the
    // system ANSI code page (936 on this machine) and misparses Chinese literals.
    unsafe {
        builder
            .cc_builder(|cc| {
                cc.flag_if_supported("/utf-8");
            })
            .build();
    }
}
