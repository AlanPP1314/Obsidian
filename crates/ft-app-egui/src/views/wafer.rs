//! Self-drawn wafer map with a right-hand bin legend.

use egui::{
    Align, Align2, Color32, FontId, Layout, RichText, ScrollArea, Sense, Stroke, StrokeKind, Ui,
};
use ft_app_core::AppState;
use ft_wafer::{assign_bin_colors, BinColorScheme};

use crate::app::UiState;
use crate::theme::{
    ACCENT, BORDER_STRONG, FAIL_COLOR, GRID, PASS_COLOR, SURFACE, TEXT, TEXT_SECONDARY,
};
use crate::ui_kit::ghost_button;
use crate::views::common::{chip_row, empty_hint};

pub fn wafer_view(ui: &mut Ui, state: &AppState, ui_state: &mut UiState) {
    let Some(map) = state.wafer.as_ref() else {
        empty_hint(ui, "尚未加载 Wafer", "请从左侧“选择文件”打开 Wafer CSV/TXT");
        return;
    };

    chip_row(
        ui,
        &[
            (map.wafer_id.clone(), TEXT),
            (format!("Lot {}", map.lot_id), TEXT_SECONDARY),
            (format!("{:.2}% yield", map.yield_rate()), TEXT_SECONDARY),
            (format!("{} dies", map.total_dies), TEXT_SECONDARY),
        ],
    );
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        egui::ComboBox::from_id_salt("bin_scheme")
            .selected_text(scheme_label(ui_state.wafer_scheme))
            .show_ui(ui, |ui| {
                for scheme in [
                    BinColorScheme::Default,
                    BinColorScheme::Tableau10,
                    BinColorScheme::Pastel,
                    BinColorScheme::Vivid,
                    BinColorScheme::Warm,
                    BinColorScheme::Cool,
                ] {
                    ui.selectable_value(&mut ui_state.wafer_scheme, scheme, scheme_label(scheme));
                }
            });
        ui.checkbox(&mut ui_state.wafer_labels, "显示 Bin 编号");
        ui.add(egui::Slider::new(&mut ui_state.wafer_zoom, 0.5..=3.0).text("缩放"));
        let legend_label = if ui_state.panel_state[7][2] {
            "隐藏图例"
        } else {
            "显示图例"
        };
        if ghost_button(ui, legend_label).clicked() {
            ui_state.panel_state[7][2] = !ui_state.panel_state[7][2];
        }
    });
    ui.add_space(6.0);
    ui.separator();

    let colors = assign_bin_colors(&map.bin_summary, ui_state.wafer_scheme);
    let cols = map.cols.max(1) as f32;
    let rows = map.rows.max(1) as f32;
    let available = ui.available_size();
    let legend_width = if ui_state.panel_state[7][2] {
        210.0
    } else {
        0.0
    };
    let legend_height = (available.y - 40.0).max(180.0);
    let fit = ((available.x - legend_width - 50.0) / cols)
        .min((available.y - 60.0) / rows)
        .max(2.0);
    let cell = fit * ui_state.wafer_zoom;
    let canvas = egui::vec2(cols * cell + 24.0, rows * cell + 24.0);

    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(canvas, Layout::top_down(Align::Min), |ui| {
            ScrollArea::both()
                .id_salt("wafer_canvas")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let (response, painter) = ui.allocate_painter(canvas, Sense::hover());
                    painter.rect_filled(response.rect, 6.0, SURFACE);
                    painter.rect_stroke(
                        response.rect,
                        6.0,
                        Stroke::new(1.0, BORDER_STRONG),
                        StrokeKind::Inside,
                    );
                    let origin = response.rect.min + egui::vec2(12.0, 12.0);
                    let center = origin + egui::vec2(cols * cell / 2.0, rows * cell / 2.0);
                    painter.circle_stroke(
                        center,
                        cols.min(rows) * cell / 2.0,
                        Stroke::new(1.0, GRID),
                    );

                    for die in map.die_data.values() {
                        if die.col < 0 || die.row < 0 {
                            continue;
                        }
                        let rect = egui::Rect::from_min_size(
                            origin + egui::vec2(die.col as f32 * cell, die.row as f32 * cell),
                            egui::vec2((cell - 1.0).max(1.0), (cell - 1.0).max(1.0)),
                        );
                        let color = colors
                            .get(&die.bin_code)
                            .copied()
                            .map(rgb_to_color)
                            .unwrap_or_else(|| {
                                if die.result.eq_ignore_ascii_case("pass") {
                                    PASS_COLOR
                                } else {
                                    FAIL_COLOR
                                }
                            });
                        painter.rect_filled(rect, 1.0, color);
                        if ui_state.marked_bins.contains(&die.bin_code) {
                            painter.rect_stroke(
                                rect,
                                1.0,
                                Stroke::new(2.0, ACCENT),
                                StrokeKind::Inside,
                            );
                        }
                        if ui_state.wafer_labels && cell >= 22.0 {
                            painter.text(
                                rect.center(),
                                Align2::CENTER_CENTER,
                                die.bin_code.to_string(),
                                FontId::proportional((cell * 0.4).min(12.0)),
                                contrast_text(color),
                            );
                        }
                    }

                    if let Some(pos) = response.hover_pos() {
                        let local = pos - origin;
                        if local.x >= 0.0 && local.y >= 0.0 {
                            let col = (local.x / cell).floor() as i32;
                            let row = (local.y / cell).floor() as i32;
                            if let Some(die) = map.die_data.get(&(row, col)) {
                                let _ = response.clone().on_hover_text(format!(
                                    "Row {row} · Col {col}\nBin {} ({})\n{}",
                                    die.bin_code, die.bin_name, die.result
                                ));
                            }
                        }
                    }
                });
        });

        if ui_state.panel_state[7][2] {
            ui.add_space(12.0);
            ui.allocate_ui_with_layout(
                egui::vec2(legend_width, legend_height),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.label(RichText::new("Bin 图例").size(13.0).strong());
                    ui.add_space(2.0);
                    ui.separator();
                    ScrollArea::vertical()
                        .id_salt("wafer_legend")
                        .auto_shrink([false, true])
                        .max_height(legend_height - 36.0)
                        .show(ui, |ui| {
                            for (bin, count) in &map.bin_summary {
                                let color = colors
                                    .get(bin)
                                    .copied()
                                    .map(rgb_to_color)
                                    .unwrap_or(Color32::GRAY);
                                let selected = ui_state.marked_bins.contains(bin);
                                ui.horizontal(|ui| {
                                    let (rect, _) = ui.allocate_exact_size(
                                        egui::vec2(12.0, 12.0),
                                        Sense::hover(),
                                    );
                                    ui.painter().rect_filled(rect, 2.0, color);
                                    let label = egui::Button::new(
                                        RichText::new(format!("BIN {bin}"))
                                            .small()
                                            .color(if selected { ACCENT } else { TEXT }),
                                    )
                                    .frame(false)
                                    .selected(selected);
                                    if ui.add(label).clicked() {
                                        if selected {
                                            ui_state.marked_bins.remove(bin);
                                        } else {
                                            ui_state.marked_bins.insert(*bin);
                                        }
                                    }
                                    let pct = if map.total_dies == 0 {
                                        0.0
                                    } else {
                                        *count as f64 / map.total_dies as f64 * 100.0
                                    };
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(
                                            RichText::new(format!("{count} · {pct:.1}%"))
                                                .small()
                                                .color(TEXT_SECONDARY),
                                        );
                                    });
                                });
                            }
                        });
                },
            );
        }
    });
}

fn scheme_label(scheme: BinColorScheme) -> &'static str {
    match scheme {
        BinColorScheme::Default => "默认",
        BinColorScheme::Tableau10 => "Tableau10",
        BinColorScheme::Pastel => "柔和",
        BinColorScheme::Vivid => "高饱和",
        BinColorScheme::Warm => "暖色",
        BinColorScheme::Cool => "冷色",
    }
}

fn rgb_to_color(rgb: (u8, u8, u8)) -> Color32 {
    Color32::from_rgb(rgb.0, rgb.1, rgb.2)
}

fn contrast_text(color: Color32) -> Color32 {
    let luminance =
        0.2126 * color.r() as f32 + 0.7152 * color.g() as f32 + 0.0722 * color.b() as f32;
    if luminance > 150.0 {
        TEXT
    } else {
        Color32::WHITE
    }
}
