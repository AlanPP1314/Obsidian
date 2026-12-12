//! Light JMP-inspired palette, typography and widget defaults.
//!
//! egui's bundled fonts have no CJK coverage, so a system font is loaded when
//! available. A separate bold family is registered for headings; if the bold
//! file is missing, the regular face (or an egui default) is used as fallback.

use std::path::PathBuf;
use std::sync::Arc;

use egui::style::WidgetVisuals;
use egui::{
    Color32, Context, FontData, FontDefinitions, FontFamily, FontId, RichText, Stroke, Style,
    Visuals,
};

// Base / canvas tokens
pub const BG: Color32 = Color32::from_rgb(243, 245, 247);
pub const SURFACE: Color32 = Color32::from_rgb(255, 255, 255);
pub const SURFACE_ALT: Color32 = Color32::from_rgb(250, 251, 252);
pub const HEADER_BG: Color32 = Color32::from_rgb(238, 242, 246);
pub const BORDER: Color32 = Color32::from_rgb(216, 222, 229);
pub const BORDER_STRONG: Color32 = Color32::from_rgb(194, 202, 211);
// Text and tab tokens
pub const TEXT: Color32 = Color32::from_rgb(31, 35, 40);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(89, 99, 111);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(138, 148, 159);
// Primary / semantic tokens
pub const ACCENT: Color32 = Color32::from_rgb(47, 111, 179);
pub const ACCENT_SOFT: Color32 = Color32::from_rgb(227, 237, 249);
pub const SUCCESS: Color32 = Color32::from_rgb(27, 138, 90);
pub const DANGER: Color32 = Color32::from_rgb(192, 57, 43);
pub const WARNING: Color32 = Color32::from_rgb(183, 121, 31);
// Scale / title / annotation tokens
pub const GRID: Color32 = Color32::from_rgb(216, 222, 229);
pub const AXIS_TEXT: Color32 = Color32::from_rgb(95, 110, 125);

// Rhythm: all spacing and font sizes used by the shell come from this scale.
pub const SPACE_XS: f32 = 4.0;
pub const SPACE_SM: f32 = 8.0;
pub const SPACE_MD: f32 = 12.0;
pub const SPACE_LG: f32 = 20.0;
pub const FS_SMALL: f32 = 11.0;
pub const FS_BODY: f32 = 13.0;
pub const FS_KPI: f32 = 16.0;
pub const FS_TITLE: f32 = 20.0;

/// Chart colors; names are kept stable so views only need the new values.
pub const PASS_COLOR: Color32 = SUCCESS;
pub const FAIL_COLOR: Color32 = DANGER;
pub const LIMIT_COLOR: Color32 = WARNING;
pub const MEAN_COLOR: Color32 = ACCENT;
pub const CURVE_COLOR: Color32 = Color32::from_rgb(211, 84, 0);

const REGULAR_CANDIDATES: &[&str] = &[
    r"C:\Windows\Fonts\msyh.ttc",
    r"C:\Windows\Fonts\simhei.ttf",
    r"C:\Windows\Fonts\Deng.ttf",
    r"C:\Windows\Fonts\simsun.ttc",
];
const BOLD_CANDIDATES: &[&str] = &[
    r"C:\Windows\Fonts\msyhbd.ttc",
    r"C:\Windows\Fonts\simhei.ttf",
];
const REGULAR_NAME: &str = "ft-ui-cjk";
const BOLD_NAME: &str = "ft-ui-cjk-bold";
const BOLD_FAMILY: &str = "ft-ui-bold";

fn font_family() -> FontFamily {
    FontFamily::Name(Arc::from(BOLD_FAMILY))
}

fn read_font(paths: &[PathBuf]) -> Option<FontData> {
    paths
        .iter()
        .find_map(|path| std::fs::read(path).ok().map(FontData::from_owned))
}

/// Installs the regular and bold CJK faces. `FT_UI_FONT` overrides both paths.
pub fn install_fonts(ctx: &Context) {
    let override_path = std::env::var_os("FT_UI_FONT").map(PathBuf::from);

    let mut regular_paths = Vec::new();
    if let Some(path) = &override_path {
        regular_paths.push(path.clone());
    }
    regular_paths.extend(REGULAR_CANDIDATES.iter().map(PathBuf::from));

    let mut fonts = FontDefinitions::default();
    let regular = read_font(&regular_paths);
    let regular_name = regular.as_ref().map(|_| REGULAR_NAME.to_string());
    if let Some(data) = regular {
        let name = REGULAR_NAME.to_string();
        fonts.font_data.insert(name.clone(), data.into());
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, name.clone());
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .push(name);
    } else {
        log::warn!("no CJK font found; Chinese labels may render as boxes");
    }

    let mut bold_paths = Vec::new();
    if let Some(path) = &override_path {
        bold_paths.push(path.clone());
    }
    bold_paths.extend(BOLD_CANDIDATES.iter().map(PathBuf::from));
    let bold = read_font(&bold_paths);

    let fallback = fonts
        .families
        .get(&FontFamily::Proportional)
        .and_then(|names| names.first())
        .cloned();
    let mut bold_family = Vec::new();
    if let Some(data) = bold {
        fonts.font_data.insert(BOLD_NAME.to_string(), data.into());
        bold_family.push(BOLD_NAME.to_string());
    }
    if let Some(name) = regular_name.or(fallback) {
        bold_family.push(name);
    }
    fonts
        .families
        .entry(font_family())
        .or_default()
        .extend(bold_family);

    ctx.set_fonts(fonts);
}

pub fn bold_id(size: f32) -> FontId {
    FontId::new(size, font_family())
}

pub fn heading(text: impl Into<String>) -> RichText {
    RichText::new(text)
        .font(bold_id(FS_TITLE))
        .color(TEXT)
        .strong()
}

fn paint_widget(
    widget: &mut WidgetVisuals,
    bg_fill: Color32,
    weak_bg_fill: Color32,
    fg: Color32,
    stroke: Color32,
) {
    widget.bg_fill = bg_fill;
    widget.weak_bg_fill = weak_bg_fill;
    widget.fg_stroke = Stroke::new(1.0, fg);
    widget.bg_stroke = Stroke::new(1.0, stroke);
    widget.corner_radius = 6.0.into();
    widget.expansion = 1.0;
}

fn light_widgets(visuals: &mut Visuals) {
    paint_widget(
        &mut visuals.widgets.noninteractive,
        SURFACE,
        SURFACE_ALT,
        TEXT,
        BORDER,
    );
    paint_widget(
        &mut visuals.widgets.inactive,
        SURFACE,
        SURFACE_ALT,
        TEXT,
        BORDER,
    );
    paint_widget(
        &mut visuals.widgets.hovered,
        HEADER_BG,
        ACCENT_SOFT,
        TEXT,
        ACCENT,
    );
    paint_widget(
        &mut visuals.widgets.active,
        ACCENT_SOFT,
        ACCENT_SOFT,
        TEXT,
        ACCENT,
    );
    paint_widget(
        &mut visuals.widgets.open,
        SURFACE_ALT,
        SURFACE_ALT,
        TEXT,
        BORDER_STRONG,
    );
}

/// The full light theme: panels, widgets, spacing and text sizes.
pub fn install_style(ctx: &Context) {
    let mut style: Style = (*ctx.style()).clone();
    let mut visuals = Visuals::light();
    visuals.panel_fill = BG;
    visuals.window_fill = SURFACE;
    visuals.window_stroke = Stroke::new(1.0, BORDER_STRONG);
    visuals.window_corner_radius = 8.0.into();
    visuals.extreme_bg_color = SURFACE_ALT;
    visuals.text_edit_bg_color = Some(SURFACE_ALT);
    visuals.code_bg_color = SURFACE_ALT;
    visuals.faint_bg_color = SURFACE_ALT;
    visuals.hyperlink_color = ACCENT;
    visuals.weak_text_color = Some(TEXT_SECONDARY);
    visuals.selection.bg_fill = ACCENT_SOFT;
    visuals.selection.stroke = Stroke::new(1.0, ACCENT);
    light_widgets(&mut visuals);
    style.visuals = visuals;

    style.spacing.item_spacing = egui::vec2(SPACE_SM, SPACE_XS + 2.0);
    style.spacing.button_padding = egui::vec2(SPACE_MD, SPACE_XS + 2.0);
    style.spacing.interact_size.y = 26.0;
    style.spacing.scroll.bar_width = SPACE_SM;
    style.text_styles = [
        (egui::TextStyle::Heading, bold_id(FS_TITLE)),
        (
            egui::TextStyle::Body,
            FontId::new(FS_BODY, FontFamily::Proportional),
        ),
        (
            egui::TextStyle::Monospace,
            FontId::new(12.5, FontFamily::Monospace),
        ),
        (
            egui::TextStyle::Button,
            FontId::new(FS_BODY, FontFamily::Proportional),
        ),
        (
            egui::TextStyle::Small,
            FontId::new(FS_SMALL, FontFamily::Proportional),
        ),
    ]
    .into();
    ctx.set_style(style);
}
