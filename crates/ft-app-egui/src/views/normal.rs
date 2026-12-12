//! Normal distribution histogram with capability summary.

use egui::Ui;
use egui_plot::{Bar, BarChart, Corner, Line, VLine};
use ft_app_core::AppState;

use crate::app::UiState;
use crate::theme::{
    CURVE_COLOR, LIMIT_COLOR, MEAN_COLOR, PASS_COLOR, SPACE_XS, TEXT, TEXT_SECONDARY,
};
use crate::views::common::{
    chart_toolbar, chip_row, empty_hint, fmt_num, fmt_opt, plot, plot_scope,
};

pub fn normal_chart(ui: &mut Ui, state: &AppState, ui_state: &mut UiState) {
    let Some(dist) = state.distribution.as_ref() else {
        empty_hint(ui, "暂无数据", "请先选择测试项");
        return;
    };
    let values: Vec<f64> = dist
        .values
        .iter()
        .copied()
        .filter(|v| v.is_finite())
        .collect();
    if values.is_empty() {
        empty_hint(ui, "没有数值", "当前筛选条件下没有可用数值");
        return;
    }

    let describe = ft_stats::describe_distribution(&values);
    let n_bins = ft_stats::compute_bins(&values, 10, 150);
    let (min, max) = (describe.min.unwrap_or(0.0), describe.max.unwrap_or(0.0));
    let (min, max) = if max <= min {
        (min - 0.5, max + 0.5)
    } else {
        (min, max)
    };
    let bin_width = (max - min) / n_bins as f64;
    let edges: Vec<f64> = (0..=n_bins).map(|i| min + bin_width * i as f64).collect();
    let (counts, _) = ft_stats::histogram_density(&values, &edges);
    let bars: Vec<Bar> = counts
        .iter()
        .enumerate()
        .map(|(i, count)| {
            Bar::new(edges[i] + bin_width / 2.0, *count)
                .width(bin_width * 0.92)
                .fill(PASS_COLOR.gamma_multiply(0.45))
        })
        .collect();

    let mean = describe.mean.unwrap_or(0.0);
    let sigma = describe.std.unwrap_or(0.0);
    let curve_x: Vec<f64> = (0..=240)
        .map(|i| min + (max - min) * i as f64 / 240.0)
        .collect();
    let curve_y = ft_stats::normal_curve(&curve_x, mean, sigma, values.len(), bin_width);
    let curve: Vec<[f64; 2]> = curve_x
        .iter()
        .zip(curve_y.iter())
        .map(|(x, y)| [*x, *y])
        .collect();

    let mut chips = vec![
        (dist.test_name.clone(), TEXT),
        (format!("N {}", describe.n), TEXT_SECONDARY),
        (format!("均值 {}", fmt_opt(describe.mean)), TEXT_SECONDARY),
        (format!("σ {}", fmt_opt(describe.std)), TEXT_SECONDARY),
        (
            format!("偏度 {}", fmt_opt(describe.skewness)),
            TEXT_SECONDARY,
        ),
        (
            format!("峰度 {}", fmt_opt(describe.kurtosis)),
            TEXT_SECONDARY,
        ),
    ];
    if let (Some(lo), Some(hi)) = (dist.lower_limit, dist.upper_limit) {
        let cap = ft_stats::compute_capability(&values, lo, hi);
        chips.push((format!("Cp {}", fmt_num(cap.cp.as_f64())), TEXT_SECONDARY));
        chips.push((format!("Cpk {}", fmt_opt(cap.cpk)), TEXT_SECONDARY));
    }
    chip_row(ui, &chips);
    chart_toolbar(ui, ui_state);
    ui.add_space(SPACE_XS);

    let lower = dist.lower_limit;
    let upper = dist.upper_limit;
    let chart = plot_scope(ui, |ui| {
        plot("ft_normal_plot", Corner::RightTop)
            .height(ui.available_height() - 4.0)
            .show(ui, |plot_ui| {
                plot_ui.bar_chart(BarChart::new("直方图", bars));
                if sigma > 0.0 {
                    plot_ui.line(Line::new("正态曲线", curve).color(CURVE_COLOR).width(2.0));
                }
                if let Some(lo) = lower {
                    plot_ui.vline(VLine::new("LSL", lo).color(LIMIT_COLOR));
                }
                if let Some(hi) = upper {
                    plot_ui.vline(VLine::new("USL", hi).color(LIMIT_COLOR));
                }
                if mean.is_finite() {
                    plot_ui.vline(VLine::new("均值", mean).color(MEAN_COLOR));
                }
                plot_ui.pointer_coordinate().and_then(|p| {
                    let index = ((p.x - min) / bin_width).floor() as isize;
                    if index >= 0 && (index as usize) < counts.len() {
                        Some((index as usize, counts[index as usize]))
                    } else {
                        None
                    }
                })
            })
    });
    if let Some((index, count)) = chart.inner {
        let _ = chart.response.clone().on_hover_text(format!(
            "区间 {} · [{:.4}, {:.4}] · 密度 {:.4}",
            index + 1,
            edges[index],
            edges[index + 1],
            count
        ));
    }
}
