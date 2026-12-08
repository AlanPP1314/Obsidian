//! Summary tables backed by the virtualized table widget.

use egui::Ui;
use egui_extras::Column;
use ft_app_core::AppState;

use crate::theme::TEXT_SECONDARY;
use crate::ui_kit::{data_table, Cell, ColumnSpec};
use crate::views::common::{chip_row, empty_hint};

pub fn summary_table(ui: &mut Ui, state: &AppState) {
    if state.file_summary.is_empty() {
        empty_hint(ui, "暂无数据", "打开报告文件后查看文件汇总");
        return;
    }
    let columns = [
        ColumnSpec {
            title: "文件",
            width: Column::initial(200.0).at_least(120.0),
        },
        ColumnSpec {
            title: "设备",
            width: Column::initial(120.0).at_least(90.0),
        },
        ColumnSpec {
            title: "Lot",
            width: Column::initial(120.0).at_least(90.0),
        },
        ColumnSpec {
            title: "日期",
            width: Column::initial(130.0).at_least(100.0),
        },
        ColumnSpec {
            title: "总数",
            width: Column::initial(80.0).at_least(64.0),
        },
        ColumnSpec {
            title: "Pass",
            width: Column::initial(80.0).at_least(64.0),
        },
        ColumnSpec {
            title: "良率",
            width: Column::initial(88.0).at_least(72.0),
        },
        ColumnSpec {
            title: "测试项",
            width: Column::remainder().at_least(70.0),
        },
    ];
    let rows: Vec<Vec<Cell>> = state
        .file_summary
        .iter()
        .map(|f| {
            vec![
                Cell::Text(f.filename.clone()),
                Cell::Text(f.device_name.clone()),
                Cell::Text(f.lot_no.clone()),
                Cell::Muted(f.date.clone()),
                Cell::Num(f.total_parts.to_string()),
                Cell::Num(f.pass_parts.to_string()),
                Cell::Pct(f.pass_rate),
                Cell::Num(f.test_items_count.to_string()),
            ]
        })
        .collect();
    data_table(ui, "summary_table", &columns, &rows);
}

pub fn bin_table(ui: &mut Ui, state: &AppState) {
    if state.bin_stats.is_empty() {
        empty_hint(ui, "暂无数据", "打开报告文件后查看 Bin 统计");
        return;
    }
    let columns = [
        ColumnSpec {
            title: "文件",
            width: Column::initial(260.0).at_least(140.0),
        },
        ColumnSpec {
            title: "Hard Bin",
            width: Column::initial(180.0).at_least(130.0),
        },
        ColumnSpec {
            title: "Soft Bin",
            width: Column::initial(180.0).at_least(130.0),
        },
        ColumnSpec {
            title: "总数",
            width: Column::remainder().at_least(80.0),
        },
    ];
    let rows: Vec<Vec<Cell>> = state
        .bin_stats
        .iter()
        .map(|b| {
            vec![
                Cell::Text(b.filename.clone()),
                Cell::Text(fmt_bins(&b.hard_bin)),
                Cell::Text(fmt_bins(&b.soft_bin)),
                Cell::Num(b.total_results.to_string()),
            ]
        })
        .collect();
    data_table(ui, "bin_table", &columns, &rows);
}

pub fn lot_table(ui: &mut Ui, state: &AppState) {
    let Some(lot) = state.lot_summary.as_ref() else {
        empty_hint(ui, "暂无数据", "打开报告文件后查看 Lot 汇总");
        return;
    };
    if lot.rows.is_empty() {
        empty_hint(ui, "暂无数据", "当前筛选条件下没有汇总行");
        return;
    }
    chip_row(
        ui,
        &[(format!("分组：{}", lot.group_by.label()), TEXT_SECONDARY)],
    );
    ui.add_space(4.0);
    let columns = [
        ColumnSpec {
            title: "文件",
            width: Column::initial(190.0).at_least(110.0),
        },
        ColumnSpec {
            title: "Lot",
            width: Column::initial(110.0).at_least(80.0),
        },
        ColumnSpec {
            title: "设备",
            width: Column::initial(110.0).at_least(80.0),
        },
        ColumnSpec {
            title: "日期",
            width: Column::initial(120.0).at_least(90.0),
        },
        ColumnSpec {
            title: "总数",
            width: Column::initial(72.0).at_least(60.0),
        },
        ColumnSpec {
            title: "Pass",
            width: Column::initial(72.0).at_least(60.0),
        },
        ColumnSpec {
            title: "Fail",
            width: Column::initial(72.0).at_least(60.0),
        },
        ColumnSpec {
            title: "良率",
            width: Column::initial(84.0).at_least(70.0),
        },
        ColumnSpec {
            title: "Hard Bin",
            width: Column::initial(150.0).at_least(110.0),
        },
        ColumnSpec {
            title: "Soft Bin",
            width: Column::remainder().at_least(110.0),
        },
    ];
    let rows: Vec<Vec<Cell>> = lot
        .rows
        .iter()
        .map(|r| {
            vec![
                Cell::Text(r.filename.clone()),
                Cell::Text(r.lot_no.clone()),
                Cell::Text(r.device_name.clone()),
                Cell::Muted(r.date.clone()),
                Cell::Num(r.total_parts.to_string()),
                Cell::Num(r.pass_parts.to_string()),
                Cell::Num(r.fail_parts.to_string()),
                Cell::Pct(r.yield_rate),
                Cell::Text(fmt_bins(&r.hard_bin)),
                Cell::Text(fmt_bins(&r.soft_bin)),
            ]
        })
        .collect();
    data_table(ui, "lot_table", &columns, &rows);
}

fn fmt_bins(bins: &std::collections::BTreeMap<i32, usize>) -> String {
    bins.iter()
        .map(|(bin, count)| format!("{bin}: {count}"))
        .collect::<Vec<_>>()
        .join(", ")
}
