//! egui desktop entry point.

mod app;
mod theme;
mod ui_kit;
mod views;

use app::FtApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1480.0, 920.0])
            .with_min_inner_size([1180.0, 760.0])
            .with_title("FT Analysis"),
        ..Default::default()
    };
    eframe::run_native(
        "FT Analysis",
        options,
        Box::new(|cc| Ok(Box::new(FtApp::new(cc)))),
    )
}
