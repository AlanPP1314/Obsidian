//! Rhai script console.

use egui::{Context, Frame, Margin, RichText, ScrollArea, Stroke, Window};
use ft_app_core::AppState;

use crate::app::UiState;
use crate::theme::{BORDER, BORDER_STRONG, SURFACE, SURFACE_ALT, TEXT, TEXT_SECONDARY};
use crate::ui_kit::{ghost_button, primary_button};

pub fn script_window(
    ctx: &Context,
    state: &AppState,
    ui_state: &mut UiState,
    open: &mut bool,
    run: &mut bool,
) {
    Window::new("脚本控制台")
        .open(open)
        .resizable(true)
        .default_size([680.0, 460.0])
        .frame(
            Frame::new()
                .fill(SURFACE)
                .stroke(Stroke::new(1.0, BORDER_STRONG))
                .corner_radius(10.0)
                .inner_margin(Margin::same(14)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(crate::theme::heading("脚本控制台").size(16.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("Rhai · {} 个数据集", state.datasets.len()))
                            .small()
                            .color(TEXT_SECONDARY),
                    );
                });
            });
            ui.add_space(6.0);
            ui.label(
                RichText::new(
                    "常用函数：dataset_count() / test_items() / series(2) / distribution(2)",
                )
                .small()
                .color(TEXT_SECONDARY),
            );
            ui.add_space(6.0);

            Frame::new()
                .fill(SURFACE_ALT)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(6.0)
                .inner_margin(Margin::same(8))
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut ui_state.script_source)
                            .code_editor()
                            .desired_rows(12)
                            .desired_width(f32::INFINITY),
                    );
                });

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if primary_button(ui, "运行").clicked() {
                    *run = true;
                }
                if ghost_button(ui, "清空输出").clicked() {
                    ui_state.script_output.clear();
                }
            });
            ui.add_space(6.0);
            ui.separator();
            Frame::new()
                .fill(SURFACE_ALT)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(6.0)
                .inner_margin(Margin::same(8))
                .show(ui, |ui| {
                    ScrollArea::vertical()
                        .id_salt("script_output")
                        .auto_shrink([false, true])
                        .max_height(180.0)
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(&ui_state.script_output)
                                    .monospace()
                                    .color(TEXT),
                            );
                        });
                });
        });
}
