//! Scatter, site and yield charts.

use egui::Ui;
use egui_plot::{Corner, HLine, Line, Points};
use ft_app_core::AppState;
use ft_io::value::is_pass_token;

use crate::app::UiState;
use crate::theme::{
    ACCENT, FAIL_COLOR, LIMIT_COLOR, MEAN_COLOR, PASS_COLOR, SPACE_XS, TEXT, TEXT_MUTED,
    TEXT_SECONDARY,
};
use crate::ui_kit::ghost_button;
use crate::views::common::{
    chart_header, chart_toolbar, chip_row, empty_hint, empty_hint_action, fmt_opt, nearest_sample,
    plot, plot_scope, point_text, SITE_COLORS,
};

pub fn main_chart(ui: &mut Ui, state: &mut AppState, ui_state: &mut UiState) {
    let AppState {
        series,
        hover_row,
        selected_row,
        point_size,
        show_limits,
        show_mean,
        ..
    } = state;
    let Some(series) = series.as_ref() else {
        if empty_hint_action(ui, "暂无数据", "请先打开 FT 报告并选择测试项", "打开数据源")
        {
            ui_state.rail_page = crate::app::RailPage::Sources;
            ui_state.panel_state[0][0] = true;
        }
        return;
    };
    let n = series.values.len().min(series.x.len());
    if n == 0 {
        empty_hint(ui, "没有数值", "当前筛选条件下没有可绘制的数据");
        return;
    }

    let mut pass = Vec::new();
    let mut fail = Vec::new();
    let mut sample = Vec::new();
    let step = (n / 20_000).max(1);
    for i in (0..n).step_by(step) {
        let Some(value) = series.values[i] else {
            continue;
        };
        if !value.is_finite() {
            continue;
        }
        let x = series.x[i];
        sample.push((x, value, i));
        let is_pass = series.results.get(i).is_some_and(|r| is_pass_token(r));
        if is_pass {
            pass.push([x, value]);
        } else {
            fail.push([x, value]);
        }
    }

    let statistics = &series.statistics;
    let mut clear = false;
    let selected_text = selected_row.and_then(|index| Some(point_text(series, index)));
    chart_header(
        ui,
        &[
            (series.test_name.clone(), TEXT),
            (format!("N {}", statistics.total_count), TEXT_SECONDARY),
            (format!("均值 {}", fmt_opt(statistics.mean)), TEXT_MUTED),
            (format!("σ {}", fmt_opt(statistics.std)), TEXT_MUTED),
        ],
        selected_text.as_deref(),
        &mut clear,
    );
    if clear {
        *selected_row = None;
    }
    chart_toolbar(ui, ui_state);
    ui.horizontal_wrapped(|ui| {
        if ghost_button(ui, "标记 Pass").clicked() {
            ui_state.marked_bins.clear();
            ui_state.marked_rows.clear();
            for (index, result) in series.results.iter().enumerate().take(n) {
                if is_pass_token(result) {
                    ui_state.marked_rows.insert(index);
                }
            }
        }
        if ghost_button(ui, "标记 Fail").clicked() {
            ui_state.marked_bins.clear();
            ui_state.marked_rows.clear();
            for (index, result) in series.results.iter().enumerate().take(n) {
                if !is_pass_token(result) {
                    ui_state.marked_rows.insert(index);
                }
            }
        }
    });
    ui.add_space(SPACE_XS);

    let mut marked_points = Vec::new();
    for index in &ui_state.marked_rows {
        if let (Some(Some(value)), Some(x)) = (
            series.values.get(*index).copied(),
            series.x.get(*index).copied(),
        ) {
            if value.is_finite() {
                marked_points.push([x, value]);
            }
        }
    }

    let radius = *point_size;
    let limits = *show_limits;
    let mean_line = *show_mean;
    let lower = series.lower_limit;
    let upper = series.upper_limit;
    let mean = statistics.mean;

    let chart = plot_scope(ui, |ui| {
        plot("ft_main_plot", Corner::RightTop)
            .height(ui.available_height() - 4.0)
            .show(ui, |plot_ui| {
                if !fail.is_empty() {
                    plot_ui.points(Points::new("Fail", fail).radius(radius).color(FAIL_COLOR));
                }
                if !pass.is_empty() {
                    plot_ui.points(Points::new("Pass", pass).radius(radius).color(PASS_COLOR));
                }
                if !marked_points.is_empty() {
                    plot_ui.points(
                        Points::new("标记", marked_points)
                            .radius(radius + 2.0)
                            .color(ACCENT),
                    );
                }
                if limits {
                    if let Some(lo) = lower {
                        plot_ui.hline(HLine::new("LSL", lo).color(LIMIT_COLOR).width(1.2));
                    }
                    if let Some(hi) = upper {
                        plot_ui.hline(HLine::new("USL", hi).color(LIMIT_COLOR).width(1.2));
                    }
                }
                if mean_line {
                    if let Some(value) = mean {
                        plot_ui.hline(HLine::new("Mean", value).color(MEAN_COLOR).width(1.0));
                    }
                }
                plot_ui
                    .pointer_coordinate()
                    .and_then(|p| nearest_sample(&sample, p.x))
            })
    });

    let hover = chart.inner;
    if chart.response.clicked() {
        if let Some(index) = hover {
            *selected_row = Some(index);
        }
    }
    if let Some(index) = hover {
        *hover_row = Some(index);
        let _ = chart
            .response
            .clone()
            .on_hover_text(point_text(series, index));
    } else {
        *hover_row = None;
    }
}

pub fn site_chart(ui: &mut Ui, state: &AppState, ui_state: &mut UiState) {
    let Some(site) = state.site_series.as_ref() else {
        empty_hint(ui, "暂无数据", "请先选择测试项");
        return;
    };
    if site.sites.is_empty() {
        empty_hint(ui, "没有 Site 信息", "当前数据不包含 Site 列");
        return;
    }
    chip_row(
        ui,
        &[(format!("{} 个 Site", site.sites.len()), TEXT_SECONDARY)],
    );
    chart_toolbar(ui, ui_state);
    ui.add_space(SPACE_XS);
    let lower = site.lower_limit;
    let upper = site.upper_limit;
    let chart = plot_scope(ui, |ui| {
        plot("ft_site_plot", Corner::RightTop)
            .height(ui.available_height() - 4.0)
            .x_axis_label("Site")
            .show(ui, |plot_ui| {
                for (order, site_id) in site.sites.iter().enumerate() {
                    let Some(values) = site.site_values.get(site_id) else {
                        continue;
                    };
                    let points: Vec<[f64; 2]> = values
                        .iter()
                        .enumerate()
                        .filter(|(_, v)| v.is_finite())
                        .map(|(i, v)| {
                            let jitter = ((i % 9) as f64 - 4.0) * 0.015;
                            [*site_id as f64 + jitter, *v]
                        })
                        .collect();
                    if points.is_empty() {
                        continue;
                    }
                    plot_ui.points(
                        Points::new(format!("Site {site_id}"), points)
                            .radius(3.0)
                            .color(SITE_COLORS[order % SITE_COLORS.len()]),
                    );
                }
                if let Some(lo) = lower {
                    plot_ui.hline(HLine::new("LSL", lo).color(LIMIT_COLOR));
                }
                if let Some(hi) = upper {
                    plot_ui.hline(HLine::new("USL", hi).color(LIMIT_COLOR));
                }
            })
    });
    let _ = chart
        .response
        .on_hover_text("每个点为一颗 Die 的测量值；横轴为 Site 编号");
}

pub fn yield_chart(ui: &mut Ui, state: &AppState, ui_state: &mut UiState) {
    if state.yield_trend.is_empty() {
        empty_hint(ui, "暂无数据", "没有 yield 趋势数据");
        return;
    }
    chip_row(
        ui,
        &[(
            format!("{} 个分组", state.yield_trend.len()),
            TEXT_SECONDARY,
        )],
    );
    chart_toolbar(ui, ui_state);
    ui.add_space(SPACE_XS);
    let points: Vec<[f64; 2]> = state
        .yield_trend
        .iter()
        .enumerate()
        .map(|(i, v)| [i as f64, *v])
        .collect();
    let chart = plot_scope(ui, |ui| {
        plot("ft_yield_plot", Corner::RightTop)
            .height(ui.available_height() - 4.0)
            .y_axis_label("Yield %")
            .show(ui, |plot_ui| {
                plot_ui.line(
                    Line::new("Yield", points.clone())
                        .color(MEAN_COLOR)
                        .width(2.0),
                );
                plot_ui.points(Points::new("数据点", points).radius(4.0).color(PASS_COLOR));
                plot_ui.pointer_coordinate().and_then(|p| {
                    let index = p.x.round() as isize;
                    (index >= 0 && (index as usize) < state.yield_trend.len())
                        .then_some(index as usize)
                })
            })
    });
    if let Some(index) = chart.inner {
        let _ = chart.response.clone().on_hover_text(format!(
            "分组 {index} · Yield {:.2}%",
            state.yield_trend[index]
        ));
    }
}
