// QML invokables mirror chart pixel geometry, so hit testing and band
// selection legitimately take a long argument list.
#![allow(clippy::too_many_arguments)]

mod backend;

use cxx_qt_lib::{QFont, QGuiApplication, QQmlApplicationEngine, QQuickStyle, QString, QUrl};

fn main() {
    let mut app = QGuiApplication::new();

    let mut font = QFont::default();
    font.set_family(&QString::from("Microsoft YaHei UI"));
    if let Some(app) = app.as_mut() {
        app.set_application_font(&font);
    }

    QQuickStyle::set_style(&QString::from("Basic"));

    let mut engine = QQmlApplicationEngine::new();
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from("qrc:/qt/qml/Ft/App/ui/Main.qml"));
    }

    let code = match app.as_mut() {
        Some(app) => app.exec(),
        None => 1,
    };
    std::process::exit(code);
}
