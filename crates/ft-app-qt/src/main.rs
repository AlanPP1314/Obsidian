// QML invokables mirror chart pixel geometry, so hit testing and band
// selection legitimately take a long argument list.
#![allow(clippy::too_many_arguments)]
// Windows GUI subsystem: no console window behind the application.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod backend;
mod settings;
mod updater;

use cxx_qt_lib::{
    QFont, QGuiApplication, QQmlApplicationEngine, QQuickStyle, QString, QStringList, QUrl,
};

unsafe extern "C" {
    fn ft_set_window_icon();
}

fn main() {
    let mut app = QGuiApplication::new();
    unsafe {
        ft_set_window_icon();
    }

    // 字体链：西文 UI 字体在前，中文回退在后。只设单一中文族时，
    // 西文与数字会走雅黑的拉丁字形，字重和字距都偏松。
    let families: QStringList = [
        "Segoe UI Variable Text",
        "Segoe UI",
        "Microsoft YaHei UI",
        "Microsoft YaHei",
    ]
    .iter()
    .map(|family| QString::from(*family))
    .collect();

    let mut font = QFont::default();
    font.set_families(&families);
    if let Some(mut app) = app.as_mut() {
        app.as_mut()
            .set_application_name(&QString::from(settings::APP_NAME));
        app.as_mut()
            .set_application_display_name(&QString::from(settings::APP_NAME));
        app.as_mut()
            .set_application_version(&QString::from(env!("CARGO_PKG_VERSION")));
        app.as_mut()
            .set_organization_name(&QString::from(settings::APP_NAME));
        app.as_mut().set_application_font(&font);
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
