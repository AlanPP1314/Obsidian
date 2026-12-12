fn main() {
    cxx_qt_build::CxxQtBuilder::new_qml_module(
        cxx_qt_build::QmlModule::new("Ft.App").qml_files(["ui/Main.qml"]),
    )
    .file("src/backend.rs")
    .qt_module("Quick")
    .qt_module("QuickControls2")
    .build();
}
