//! Small, reusable widgets for the light JMP-style shell.

use egui::{
    Align, Button, Color32, Frame, InnerResponse, Label, Layout, Margin, Response, RichText, Sense,
    Stroke, Ui, Vec2,
};
use egui_extras::{Column, TableBuilder};

use crate::theme::{
    ACCENT, ACCENT_SOFT, BORDER, BORDER_STRONG, DANGER, HEADER_BG, SURFACE, SURFACE_ALT, TEXT,
    TEXT_MUTED, TEXT_SECONDARY, WARNING,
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
        .inner_margin(Margin::same(12));
    let mut prepared = frame.begin(ui);
    prepared
        .content_ui
        .set_min_height((ui.available_height() - 24.0).max(0.0));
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
    let response = Frame::new()
        .fill(SURFACE_ALT)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(10.0)
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| ui.label(RichText::new(text).small().color(color)));
    response.response.union(response.inner)
}

pub fn stat_tile(ui: &mut Ui, width: f32, label: &str, value: &str, tone: Tone) {
    ui.allocate_ui_with_layout(Vec2::new(width, 60.0), Layout::top_down(Align::Min), |ui| {
        Frame::new()
            .fill(SURFACE_ALT)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(8.0)
            .inner_margin(Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.label(RichText::new(label).small().color(TEXT_SECONDARY));
                ui.label(RichText::new(value).size(16.0).color(tone.color()));
            });
    });
}

pub fn empty_state(ui: &mut Ui, title: &str, hint: &str) {
    ui.centered_and_justified(|ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(20.0);
            ui.label(RichText::new(title).size(15.0).color(TEXT_SECONDARY));
            ui.add_space(4.0);
            ui.label(RichText::new(hint).small().color(TEXT_MUTED));
            ui.add_space(20.0);
        });
    });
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
    let mut builder = TableBuilder::new(ui)
        .id_salt(id)
        .striped(true)
        .resizable(true)
        .vscroll(true)
        .auto_shrink([false, false])
        .sense(Sense::hover())
        .min_scrolled_height(80.0)
        .cell_layout(Layout::left_to_right(Align::Center));
    for column in columns {
        builder = builder.column(column.width);
    }
    builder
        .header(26.0, |mut header| {
            for column in columns {
                header.col(|ui| {
                    Frame::new().fill(HEADER_BG).show(ui, |ui| {
                        ui.add(
                            Label::new(RichText::new(column.title).small().color(TEXT_SECONDARY))
                                .truncate(),
                        );
                    });
                });
            }
        })
        .body(|body| {
            body.rows(26.0, rows.len(), |mut row| {
                for cell in &rows[row.index()] {
                    row.col(|ui| paint_cell(ui, cell));
                }
            });
        });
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
