//! Shared formatting, chart chrome and plot styling.

use std::cmp::Ordering;

use egui::{Color32, RichText, Stroke, TextStyle, Ui};
use egui_plot::{Corner, Legend, Plot};
use ft_api::TestItemSeriesDto;

use crate::app::UiState;
use crate::theme::{AXIS_TEXT, TEXT_MUTED};
use crate::ui_kit::{chip, empty_state, empty_state_with_action, ghost_button};

pub const SITE_COLORS: [Color32; 10] = [
    Color32::from_rgb(31, 119, 180),
    Color32::from_rgb(255, 127, 14),
    Color32::from_rgb(44, 160, 44),
    Color32::from_rgb(214, 39, 40),
    Color32::from_rgb(148, 103, 189),
    Color32::from_rgb(140, 86, 75),
    Color32::from_rgb(227, 119, 194),
    Color32::from_rgb(127, 127, 127),
    Color32::from_rgb(188, 189, 34),
    Color32::from_rgb(23, 190, 207),
];

pub fn empty_hint(ui: &mut Ui, title: &str, hint: &str) {
    empty_state(ui, title, hint);
}

pub fn empty_hint_action(ui: &mut Ui, title: &str, hint: &str, action: &str) -> bool {
    empty_state_with_action(ui, title, hint, Some(action))
}

pub fn fmt_opt(value: Option<f64>) -> String {
    match value {
        Some(v) if v.is_finite() => format!("{v:.4}"),
        Some(v) => v.to_string(),
        None => "-".to_string(),
    }
}

pub fn fmt_num(value: f64) -> String {
    if value.is_finite() {
        format!("{value:.4}")
    } else {
        value.to_string()
    }
}

pub fn point_text(series: &TestItemSeriesDto, index: usize) -> String {
    let value = series
        .values
        .get(index)
        .copied()
        .flatten()
        .map(fmt_num)
        .unwrap_or_else(|| "-".to_string());
    let result = series
        .results
        .get(index)
        .cloned()
        .unwrap_or_else(|| "-".to_string());
    let group = series
        .groups
        .get(index)
        .cloned()
        .unwrap_or_else(|| "-".to_string());
    format!("行 {index} · 值 {value}\n结果 {result} · 分组 {group}")
}

pub fn nearest_sample(sample: &[(f64, f64, usize)], x: f64) -> Option<usize> {
    sample
        .iter()
        .min_by(|a, b| {
            (a.0 - x)
                .abs()
                .partial_cmp(&(b.0 - x).abs())
                .unwrap_or(Ordering::Equal)
        })
        .map(|s| s.2)
}

/// `egui_plot` derives grid and tick colors from the noninteractive text color.
pub fn plot_scope<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.scope(|ui| {
        ui.style_mut().visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, AXIS_TEXT);
        add(ui)
    })
    .inner
}

pub fn plot(id: &'static str, legend: Corner) -> Plot<'static> {
    Plot::new(id)
        .legend(
            Legend::default()
                .position(legend)
                .background_alpha(0.0)
                .text_style(TextStyle::Small),
        )
        .allow_scroll(false)
        .show_background(false)
        .set_margin_fraction(egui::vec2(0.03, 0.05))
}

pub fn chip_row(ui: &mut Ui, items: &[(String, Color32)]) {
    ui.horizontal_wrapped(|ui| {
        for (text, color) in items {
            chip(ui, text.clone(), *color);
        }
    });
}

pub fn chart_header(
    ui: &mut Ui,
    items: &[(String, Color32)],
    selected: Option<&str>,
    clear: &mut bool,
) {
    ui.horizontal_wrapped(|ui| {
        for (text, color) in items {
            chip(ui, text.clone(), *color);
        }
        if let Some(text) = selected {
            ui.separator();
            ui.label(RichText::new(text).small().strong());
            if ghost_button(ui, "清除选中").clicked() {
                *clear = true;
            }
        }
    });
}

/// Compact per-chart toolbar: clearing local marking plus discoverable hints.
pub fn chart_toolbar(ui: &mut Ui, ui_state: &mut UiState) {
    ui.horizontal(|ui| {
        let clear = ghost_button(ui, "清除标记");
        if clear.clicked() {
            ui_state.marked_rows.clear();
            ui_state.marked_bins.clear();
        }
        ui.separator();
        let hint = ghost_button(ui, "交互提示");
        hint.on_hover_text("单击选点；点击图例色块按结果或 BIN 标记。框选与套索将在下一阶段开放。");
        ui.label(RichText::new("·").color(TEXT_MUTED));
        ui.label(
            RichText::new(format!(
                "标记 {} 项",
                ui_state.marked_rows.len() + ui_state.marked_bins.len()
            ))
            .small()
            .color(TEXT_MUTED),
        );
    });
}
