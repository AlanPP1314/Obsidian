//! Small, reusable widgets for the light JMP-style shell.

use std::cmp::Ordering;

use egui::{
    Align, Button, Color32, Frame, InnerResponse, Label, Layout, Margin, Response, RichText, Sense,
    Stroke, StrokeKind, Ui, Vec2,
};
use egui_extras::{Column, TableBuilder};

use crate::theme::{
    ACCENT, ACCENT_SOFT, BORDER, BORDER_STRONG, DANGER, HEADER_BG, SPACE_LG, SPACE_MD, SPACE_SM,
    SPACE_XS, SURFACE, SURFACE_ALT, TEXT, TEXT_MUTED, TEXT_SECONDARY, WARNING,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Accent,
    Success,
    Warning,
    Danger,
}

impl Tone {
    fn color(self) -> Color32 {
        match self {
            Self::Neutral => TEXT,
            Self::Accent => ACCENT,
            Self::Success => crate::theme::SUCCESS,
            Self::Warning => WARNING,
            Self::Danger => DANGER,
        }
    }
}

pub struct ColumnSpec {
    pub title: &'static str,
    pub width: Column,
}

pub enum Cell {
    Text(String),
    Num(String),
    Pct(f64),
    Muted(String),
}

pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    let frame = Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(8.0)
        .inner_margin(Margin::same(SPACE_MD as i8));
    let mut prepared = frame.begin(ui);
    prepared
        .content_ui
        .set_min_height((ui.available_height() - 2.0 * SPACE_MD).max(0.0));
    let inner = add(&mut prepared.content_ui);
    InnerResponse::new(inner, prepared.end(ui))
}

pub fn group(ui: &mut Ui, title: &str, default_open: bool, add: impl FnOnce(&mut Ui)) {
    egui::CollapsingHeader::new(RichText::new(title).strong().color(TEXT))
        .default_open(default_open)
        .show(ui, |ui| {
            ui.add_space(2.0);
            add(ui);
            ui.add_space(4.0);
        });
}

pub fn section_title(ui: &mut Ui, text: &str) {
    ui.add_space(4.0);
    ui.label(RichText::new(text).small().color(TEXT_MUTED));
}

pub fn primary_button(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        Button::new(RichText::new(text).color(SURFACE).strong())
            .fill(ACCENT)
            .stroke(Stroke::NONE)
            .corner_radius(6.0),
    )
}

pub fn secondary_button(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        Button::new(RichText::new(text).color(TEXT))
            .fill(SURFACE)
            .stroke(Stroke::new(1.0, BORDER_STRONG))
            .corner_radius(6.0),
    )
}

pub fn ghost_button(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        Button::new(RichText::new(text).color(TEXT_SECONDARY))
            .frame(false)
            .corner_radius(6.0),
    )
}

pub fn chip(ui: &mut Ui, text: impl Into<String>, color: Color32) -> Response {
    ui.add(
        Button::new(RichText::new(text).small().color(color))
            .fill(SURFACE_ALT)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(10.0),
    )
}

pub fn stat_tile(ui: &mut Ui, width: f32, label: &str, value: &str, tone: Tone) {
    ui.allocate_ui_with_layout(Vec2::new(width, 60.0), Layout::top_down(Align::Min), |ui| {
        let hovered = ui.rect_contains_pointer(ui.max_rect());
        Frame::new()
            .fill(if hovered { HEADER_BG } else { SURFACE_ALT })
            .stroke(Stroke::new(1.0, if hovered { ACCENT } else { BORDER }))
            .corner_radius(8.0)
            .inner_margin(Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.label(RichText::new(label).small().color(TEXT_SECONDARY));
                ui.label(
                    RichText::new(value)
                        .size(crate::theme::FS_KPI)
                        .color(tone.color()),
                );
            });
    });
}

pub fn empty_state(ui: &mut Ui, title: &str, hint: &str) {
    let _ = empty_state_with_action(ui, title, hint, None);
}

/// Empty state with an optional call-to-action; returns whether it was clicked.
pub fn empty_state_with_action(ui: &mut Ui, title: &str, hint: &str, action: Option<&str>) -> bool {
    let mut clicked = false;
    ui.centered_and_justified(|ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(SPACE_LG);
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
            ui.painter().rect_stroke(
                rect.shrink(2.0),
                4.0,
                Stroke::new(1.5, TEXT_MUTED),
                StrokeKind::Inside,
            );
            ui.painter().line_segment(
                [
                    egui::pos2(rect.left() + 9.0, rect.center().y),
                    egui::pos2(rect.right() - 9.0, rect.center().y),
                ],
                Stroke::new(1.5, TEXT_MUTED),
            );
            ui.add_space(SPACE_SM);
            ui.label(RichText::new(title).size(15.0).color(TEXT_SECONDARY));
            ui.add_space(SPACE_XS);
            ui.label(RichText::new(hint).small().color(TEXT_MUTED));
            if let Some(label) = action {
                ui.add_space(SPACE_SM);
                if secondary_button(ui, label).clicked() {
                    clicked = true;
                }
            }
            ui.add_space(SPACE_LG);
        });
    });
    clicked
}

pub fn segmented<T: Copy + PartialEq>(
    ui: &mut Ui,
    id: &str,
    current: &mut T,
    items: &[(T, &'static str)],
) -> bool {
    ui.push_id(id, |ui| {
        Frame::new()
            .fill(SURFACE_ALT)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(8.0)
            .inner_margin(Margin::symmetric(3, 3))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.style_mut().spacing.item_spacing = egui::vec2(2.0, 0.0);
                    let mut changed = false;
                    for (value, label) in items {
                        let selected = *value == *current;
                        let text = if selected {
                            RichText::new(*label).color(ACCENT).strong()
                        } else {
                            RichText::new(*label).color(TEXT_SECONDARY)
                        };
                        let button = Button::new(text)
                            .fill(if selected {
                                ACCENT_SOFT
                            } else {
                                Color32::TRANSPARENT
                            })
                            .stroke(Stroke::NONE)
                            .corner_radius(6.0);
                        if ui.add(button).clicked() {
                            *current = *value;
                            changed = true;
                        }
                    }
                    changed
                })
                .inner
            })
            .inner
    })
    .inner
}

pub fn hairline(ui: &mut Ui, top: bool) {
    let rect = ui.max_rect();
    let y = if top { rect.top() } else { rect.bottom() };
    ui.painter().line_segment(
        [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
        Stroke::new(1.0, BORDER),
    );
}

pub fn data_table(ui: &mut Ui, id: &str, columns: &[ColumnSpec], rows: &[Vec<Cell>]) {
    if columns.is_empty() {
        return;
    }
    let base = egui::Id::new(id);
    let mut sort = ui.memory_mut(|m| *m.data.get_temp_mut_or(base.with("sort"), (0usize, false)));
    let mut dense = ui.memory_mut(|m| *m.data.get_temp_mut_or(base.with("dense"), false));
    let mut selected =
        ui.memory_mut(|m| *m.data.get_temp_mut_or(base.with("selected"), None::<usize>));

    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if selected.is_some() && ghost_button(ui, "清除选中").clicked() {
                selected = None;
            }
            let density = if dense { "标准" } else { "紧凑" };
            if ghost_button(ui, density).clicked() {
                dense = !dense;
            }
        });
    });

    let mut order: Vec<usize> = (0..rows.len()).collect();
    let sorted_column = sort.0.min(columns.len() - 1);
    order.sort_by(|&a, &b| {
        let left = rows[a].get(sorted_column);
        let right = rows[b].get(sorted_column);
        let ordering = match (left, right) {
            (Some(x), Some(y)) => cell_cmp(x, y),
            (Some(_), None) => Ordering::Greater,
            (None, Some(_)) => Ordering::Less,
            (None, None) => Ordering::Equal,
        };
        if sort.1 {
            ordering.reverse()
        } else {
            ordering
        }
    });

    let row_height = if dense { 22.0 } else { 26.0 };
    let mut builder = TableBuilder::new(ui)
        .id_salt(id)
        .striped(true)
        .resizable(true)
        .vscroll(true)
        .auto_shrink([false, false])
        .sense(Sense::click())
        .min_scrolled_height(80.0)
        .cell_layout(Layout::left_to_right(Align::Center));
    for column in columns {
        builder = builder.column(column.width);
    }
    builder
        .header(26.0, |mut header| {
            for (index, column) in columns.iter().enumerate() {
                header.col(|ui| {
                    Frame::new().fill(HEADER_BG).show(ui, |ui| {
                        let indicator = if sort.0 == index {
                            if sort.1 {
                                " ▼"
                            } else {
                                " ▲"
                            }
                        } else {
                            ""
                        };
                        let label = format!("{}{}", column.title, indicator);
                        if ui
                            .add(
                                Button::new(RichText::new(label).small().color(TEXT_SECONDARY))
                                    .frame(false),
                            )
                            .clicked()
                        {
                            if sort.0 == index {
                                sort.1 = !sort.1;
                            } else {
                                sort = (index, false);
                            }
                        }
                    });
                });
            }
        })
        .body(|body| {
            body.rows(row_height, rows.len(), |mut row| {
                let Some(index) = order.get(row.index()).copied() else {
                    return;
                };
                row.set_selected(selected == Some(index));
                for cell in &rows[index] {
                    row.col(|ui| paint_cell(ui, cell));
                }
                if row.response().clicked() {
                    selected = Some(index);
                }
            });
        });

    ui.memory_mut(|m| {
        m.data.insert_temp(base.with("sort"), sort);
        m.data.insert_temp(base.with("dense"), dense);
        m.data.insert_temp(base.with("selected"), selected);
    });
}

fn cell_cmp(left: &Cell, right: &Cell) -> Ordering {
    match (left, right) {
        (Cell::Num(x), Cell::Num(y)) => text_num_cmp(x, y),
        (Cell::Pct(x), Cell::Pct(y)) => x.partial_cmp(y).unwrap_or(Ordering::Equal),
        _ => cell_text(left).cmp(&cell_text(right)),
    }
}

fn text_num_cmp(left: &str, right: &str) -> Ordering {
    match (left.parse::<f64>(), right.parse::<f64>()) {
        (Ok(x), Ok(y)) => x.partial_cmp(&y).unwrap_or(Ordering::Equal),
        _ => left.cmp(right),
    }
}

fn cell_text(cell: &Cell) -> String {
    match cell {
        Cell::Text(text) | Cell::Num(text) | Cell::Muted(text) => text.clone(),
        Cell::Pct(value) => format!("{value:.2}%"),
    }
}

fn paint_cell(ui: &mut Ui, cell: &Cell) {
    match cell {
        Cell::Text(text) => {
            let response = ui.add(Label::new(RichText::new(text).color(TEXT)).truncate());
            if !text.is_empty() {
                response.on_hover_text(text);
            }
        }
        Cell::Muted(text) => {
            let response = ui.add(Label::new(RichText::new(text).color(TEXT_MUTED)).truncate());
            if !text.is_empty() {
                response.on_hover_text(text);
            }
        }
        Cell::Num(text) => {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add(Label::new(RichText::new(text).color(TEXT)).truncate());
            });
        }
        Cell::Pct(value) => {
            let color = if *value >= 90.0 {
                crate::theme::SUCCESS
            } else if *value >= 70.0 {
                WARNING
            } else {
                DANGER
            };
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(format!("{value:.2}%")).color(color));
            });
        }
    }
}
