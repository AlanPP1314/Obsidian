//! Desktop shell: application bar, tab strip, side panels and command dispatch.

use std::collections::HashSet;
use std::path::Path;

use egui::{
    Align, CentralPanel, Color32, Frame, Layout, Margin, RichText, ScrollArea, SidePanel, Stroke,
    TopBottomPanel,
};
use ft_api::{Command, Filter, GroupBy, ItemId};
use ft_app_core::{AppState, ViewTab};
use ft_config::AppConfig;
use ft_io::{discover_local, is_tnr_bin};
use ft_wafer::BinColorScheme;

use crate::theme::{
    ACCENT, ACCENT_SOFT, BG, DANGER, SPACE_MD, SPACE_XS, SUCCESS, SURFACE, TEXT_MUTED,
    TEXT_SECONDARY,
};
use crate::ui_kit::{
    self, chip, ghost_button, group, hairline, primary_button, secondary_button, stat_tile, Tone,
};
use crate::views;

const TABS: [ViewTab; 8] = [
    ViewTab::Main,
    ViewTab::Summary,
    ViewTab::BinStats,
    ViewTab::LotSummary,
    ViewTab::Site,
    ViewTab::Normal,
    ViewTab::Yield,
    ViewTab::Wafer,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum RailPage {
    #[default]
    Sources,
    Data,
    Charts,
    Wafer,
    Script,
}

pub struct FtApp {
    pub state: AppState,
    pub ui: UiState,
    #[allow(dead_code)]
    config: AppConfig,
}

pub struct UiState {
    pub wafer_zoom: f32,
    pub wafer_labels: bool,
    pub wafer_scheme: BinColorScheme,
    pub script_open: bool,
    pub script_source: String,
    pub script_output: String,
    pub rail_page: RailPage,
    /// Panel open state per view tab: [left, right, legend].
    pub panel_state: [[bool; 3]; 8],
    pub property_search: String,
    pub data_search: String,
    pub marked_rows: HashSet<usize>,
    pub marked_bins: HashSet<i32>,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            wafer_zoom: 1.0,
            wafer_labels: true,
            wafer_scheme: BinColorScheme::Default,
            script_source: "// 脚本示例：load_files([\"C:/data/report.csv\"]);\n// 可用函数：dataset_count(), test_items(), series(2), distribution(2)\n"
                .to_string(),
            script_output: String::new(),
            script_open: false,
            rail_page: RailPage::Sources,
            panel_state: [[true; 3]; 8],
            property_search: String::new(),
            data_search: String::new(),
            marked_rows: HashSet::new(),
            marked_bins: HashSet::new(),
        }
    }
}

fn tab_index(tab: ViewTab) -> usize {
    match tab {
        ViewTab::Main => 0,
        ViewTab::Summary => 1,
        ViewTab::BinStats => 2,
        ViewTab::LotSummary => 3,
        ViewTab::Site => 4,
        ViewTab::Normal => 5,
        ViewTab::Yield => 6,
        ViewTab::Wafer => 7,
    }
}

impl FtApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        crate::theme::install_fonts(&cc.egui_ctx);
        crate::theme::install_style(&cc.egui_ctx);
        let config = AppConfig::load_or_default(AppConfig::default_path());
        let mut state = AppState::new();
        state.filter = if config.analysis.filter_pass_only {
            Filter::PassOnly
        } else {
            Filter::All
        };
        Self {
            state,
            ui: UiState::default(),
            config,
        }
    }

    fn open_report_dialog(&mut self) {
        let Some(paths) = rfd::FileDialog::new()
            .set_title("选择 FT 报告")
            .add_filter("FT 报告", &["csv", "txt"])
            .add_filter("所有文件", &["*"])
            .pick_files()
        else {
            return;
        };
        let paths: Vec<String> = paths
            .into_iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
        let _ = self.state.append_files(&paths);
    }

    fn open_folder_dialog(&mut self) {
        let Some(dir) = rfd::FileDialog::new()
            .set_title("选择报告文件夹")
            .pick_folder()
        else {
            return;
        };
        let paths = collect_folder(&dir);
        if paths.is_empty() {
            self.state.status = format!("{} 中没有找到 CSV/TXT 报告", dir.display());
            return;
        }
        let _ = self.state.append_files(&paths);
    }

    fn open_wafer_dialog(&mut self) {
        let Some(files) = rfd::FileDialog::new()
            .set_title("选择 Wafer 文件")
            .add_filter("Wafer 文件", &["csv", "txt"])
            .add_filter("所有文件", &["*"])
            .pick_files()
        else {
            return;
        };
        let paths: Vec<String> = files
            .into_iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
        let result = if paths.len() == 1 {
            self.state.open_wafer(&paths[0])
        } else {
            self.state.merge_wafers(&paths)
        };
        if let Err(err) = result {
            self.state.status = format!("Wafer 加载失败：{err}");
        }
    }

    fn export_series_csv(&mut self) {
        let Some(series) = self.state.series.as_ref() else {
            self.state.status = "没有可导出的序列".to_string();
            return;
        };
        let default_name = format!(
            "item{}_{}.csv",
            series.test_item.0,
            sanitize(&series.test_name)
        );
        let Some(path) = rfd::FileDialog::new()
            .set_file_name(default_name)
            .add_filter("CSV", &["csv"])
            .save_file()
        else {
            return;
        };
        let mut text = String::new();
        text.push_str("# test_item,test_name,lower_limit,upper_limit,mean,std,count\n");
        text.push_str(&format!(
            "# {},{},{},{},{},{},{}\n",
            series.test_item.0,
            csv_escape(&series.test_name),
            fmt_opt(series.lower_limit),
            fmt_opt(series.upper_limit),
            fmt_opt(series.statistics.mean),
            fmt_opt(series.statistics.std),
            series.statistics.total_count
        ));
        text.push_str("row,x,value,result,group,timestamp_ms\n");
        for i in 0..series.values.len() {
            let value = fmt_opt(series.values[i]);
            text.push_str(&format!(
                "{},{},{},{},{},{}\n",
                i,
                series.x.get(i).copied().unwrap_or(i as f64),
                value,
                csv_escape(series.results.get(i).map(String::as_str).unwrap_or("")),
                csv_escape(series.groups.get(i).map(String::as_str).unwrap_or("")),
                series
                    .timestamps
                    .get(i)
                    .and_then(|t| *t)
                    .map(|t| t.to_string())
                    .unwrap_or_default()
            ));
        }
        match std::fs::write(&path, text) {
            Ok(()) => self.state.status = format!("已导出 {}", path.display()),
            Err(err) => self.state.status = format!("导出失败：{err}"),
        }
    }

    fn export_lot_csv(&mut self) {
        let Some(lot) = self.state.lot_summary.as_ref() else {
            self.state.status = "没有 Lot Summary 可导出".to_string();
            return;
        };
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("lot_summary.csv")
            .add_filter("CSV", &["csv"])
            .save_file()
        else {
            return;
        };
        let mut text = String::from("filename,lot_no,device_name,date,total,pass,fail,yield\n");
        for row in &lot.rows {
            text.push_str(&format!(
                "{},{},{},{},{},{},{},{}\n",
                csv_escape(&row.filename),
                csv_escape(&row.lot_no),
                csv_escape(&row.device_name),
                csv_escape(&row.date),
                row.total_parts,
                row.pass_parts,
                row.fail_parts,
                row.yield_rate
            ));
        }
        match std::fs::write(&path, text) {
            Ok(()) => self.state.status = format!("已导出 {}", path.display()),
            Err(err) => self.state.status = format!("导出失败：{err}"),
        }
    }

    fn run_script(&mut self) {
        let receipt = self.state.dispatch(Command::RunScript {
            source: self.ui.script_source.clone(),
        });
        self.ui.script_output = if receipt.accepted {
            self.state.status.clone()
        } else {
            receipt
                .message
                .unwrap_or_else(|| "脚本执行失败".to_string())
        };
    }

    fn app_bar(&mut self, ctx: &egui::Context) {
        TopBottomPanel::top("app_bar")
            .exact_height(52.0)
            .frame(
                Frame::new()
                    .fill(SURFACE)
                    .inner_margin(Margin::symmetric(16, 0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    Frame::new()
                        .fill(ACCENT)
                        .corner_radius(8.0)
                        .inner_margin(Margin::symmetric(9, 7))
                        .show(ui, |ui| {
                            ui.label(RichText::new("FT").size(16.0).color(SURFACE).strong());
                        });
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("FT Analysis").size(14.0).strong());
                        ui.label(
                            RichText::new("功能测试分析平台")
                                .small()
                                .color(TEXT_SECONDARY),
                        );
                    });
                    ui.add_space(12.0);
                    let rows = self
                        .state
                        .datasets
                        .iter()
                        .filter_map(|id| self.state.catalog.get(*id))
                        .map(|ds| ds.n_rows())
                        .sum::<usize>();
                    chip(ui, format!("数据集 {}", self.state.datasets.len()), ACCENT);
                    chip(ui, format!("{rows} 行"), TEXT_SECONDARY);
                    if let Some(item) = self.state.active_item {
                        chip(ui, format!("ITEM {}", item.0), TEXT_SECONDARY);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        chip(ui, format!("v{}", env!("CARGO_PKG_VERSION")), TEXT_MUTED);
                        let index = tab_index(self.state.tab);
                        let properties = ghost_button(ui, "属性");
                        let properties_clicked = properties.clicked();
                        properties.on_hover_text("显示 / 隐藏右侧属性面板");
                        if properties_clicked {
                            self.ui.panel_state[index][1] = !self.ui.panel_state[index][1];
                        }
                        if secondary_button(ui, "打开文件夹").clicked() {
                            self.open_folder_dialog();
                        }
                        if primary_button(ui, "打开报告").clicked() {
                            self.open_report_dialog();
                        }
                    });
                });
                hairline(ui, false);
            });
    }

    fn tab_strip(&mut self, ctx: &egui::Context) {
        TopBottomPanel::top("tab_strip")
            .exact_height(44.0)
            .frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(16, 5)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ScrollArea::horizontal()
                        .id_salt("view_tabs_scroll")
                        .auto_shrink([true, false])
                        .show(ui, |ui| {
                            let mut tab = self.state.tab;
                            let items: Vec<(ViewTab, &'static str)> = TABS
                                .iter()
                                .map(|candidate| (*candidate, candidate.label()))
                                .collect();
                            ui_kit::segmented(ui, "view_tabs", &mut tab, &items);
                            if tab != self.state.tab {
                                self.state.tab = tab;
                            }
                        });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        chip(ui, filter_label(self.state.filter), TEXT_SECONDARY);
                    });
                });
                hairline(ui, false);
            });
    }

    fn rail_panel(&mut self, ctx: &egui::Context) {
        SidePanel::left("authoring_rail")
            .exact_width(48.0)
            .resizable(false)
            .frame(Frame::new().fill(SURFACE))
            .show(ctx, |ui| {
                ui.add_space(SPACE_XS);
                let index = tab_index(self.state.tab);
                let entries: [(RailPage, &str, &str); 5] = [
                    (RailPage::Sources, "源", "数据源与数据集"),
                    (RailPage::Data, "列", "数据列与测试项"),
                    (RailPage::Charts, "图", "图表类型"),
                    (RailPage::Wafer, "W", "Wafer 文件"),
                    (RailPage::Script, "S", "Rhai 脚本控制台"),
                ];
                for (page, label, hint) in entries {
                    let selected = self.ui.rail_page == page && self.ui.panel_state[index][0];
                    let button = egui::Button::new(RichText::new(label).size(13.0).strong())
                        .min_size(egui::vec2(40.0, 40.0))
                        .corner_radius(8.0)
                        .selected(selected);
                    let response = ui.add(button);
                    let clicked = response.clicked();
                    response.on_hover_text(hint);
                    if clicked {
                        if selected {
                            self.ui.panel_state[index][0] = false;
                        } else {
                            self.ui.rail_page = page;
                            self.ui.panel_state[index][0] = true;
                        }
                    }
                    ui.add_space(SPACE_XS);
                }
            });
    }

    fn left_panel(&mut self, ctx: &egui::Context) {
        if !self.ui.panel_state[tab_index(self.state.tab)][0] {
            return;
        }
        match self.ui.rail_page {
            RailPage::Sources => self.sources_panel(ctx),
            RailPage::Data => self.data_panel(ctx),
            RailPage::Charts => self.chart_panel(ctx),
            RailPage::Wafer => self.wafer_panel(ctx),
            RailPage::Script => self.script_panel(ctx),
        }
    }

    fn data_panel(&mut self, ctx: &egui::Context) {
        SidePanel::left("data_panel")
            .resizable(true)
            .width_range(220.0..=320.0)
            .default_width(260.0)
            .frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(10, 8)))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(SURFACE)
                    .stroke(Stroke::new(1.0, crate::theme::BORDER))
                    .corner_radius(8.0)
                    .inner_margin(Margin::same(SPACE_MD as i8))
                    .show(ui, |ui| {
                        ui.label(RichText::new("数据（分析中）").size(14.0).strong());
                        ui.add(
                            egui::TextEdit::singleline(&mut self.ui.data_search)
                                .hint_text("搜索列 / 测试项")
                                .desired_width(f32::INFINITY),
                        );
                        ui.add_space(SPACE_XS);
                        let query = self.ui.data_search.trim().to_lowercase();
                        let items = self.state.test_items.clone();
                        let matches = |name: &str, number: u32| {
                            query.is_empty()
                                || name.to_lowercase().contains(&query)
                                || number.to_string().contains(&query)
                        };
                        ui_kit::group(ui, "NUMBERS · 测试项", true, |ui| {
                            ScrollArea::vertical()
                                .id_salt("numeric_columns")
                                .max_height(320.0)
                                .auto_shrink([false, true])
                                .show(ui, |ui| {
                                    for item in items.iter().filter(|item| {
                                        matches(&item.name, item.item_number)
                                            && item.lower_limit.is_none()
                                    }) {
                                        let selected = self.state.active_item
                                            == Some(ItemId(item.item_number));
                                        if ui
                                            .add(
                                                egui::Button::new(format!(
                                                    "{} · {}",
                                                    item.item_number, item.name
                                                ))
                                                .frame(false)
                                                .selected(selected),
                                            )
                                            .clicked()
                                        {
                                            self.state.set_active_item(ItemId(item.item_number));
                                        }
                                    }
                                });
                        });
                        ui_kit::group(ui, "规格限 · SPEC LIMITS", true, |ui| {
                            ScrollArea::vertical()
                                .id_salt("spec_columns")
                                .max_height(200.0)
                                .auto_shrink([false, true])
                                .show(ui, |ui| {
                                    for item in items.iter().filter(|item| {
                                        matches(&item.name, item.item_number)
                                            && item.lower_limit.is_some()
                                    }) {
                                        let label = format!(
                                            "{} · {}  [{:.3}, {:.3}]",
                                            item.item_number,
                                            item.name,
                                            item.lower_limit.unwrap_or_default(),
                                            item.upper_limit.unwrap_or_default()
                                        );
                                        if ui.add(egui::Button::new(label).frame(false)).clicked() {
                                            self.state.set_active_item(ItemId(item.item_number));
                                        }
                                    }
                                });
                        });
                        ui.label(
                            RichText::new("列可点击载入分析；拖拽到轴将在后续版本提供。")
                                .small()
                                .color(TEXT_MUTED),
                        );
                    });
            });
    }

    fn chart_panel(&mut self, ctx: &egui::Context) {
        SidePanel::left("chart_panel")
            .resizable(true)
            .width_range(220.0..=320.0)
            .default_width(260.0)
            .frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(10, 8)))
            .show(ctx, |ui| {
                ui_kit::card(ui, |ui| {
                    ui.label(RichText::new("图表类型").size(14.0).strong());
                    ui_kit::section_title(ui, "跳转到视图");
                    for (tab, label) in [
                        (ViewTab::Main, "散点图"),
                        (ViewTab::Site, "Site 分布"),
                        (ViewTab::Normal, "正态分布"),
                        (ViewTab::Yield, "良率趋势"),
                        (ViewTab::Wafer, "Wafer Map"),
                    ] {
                        if ui.add(egui::Button::new(label).frame(false)).clicked() {
                            self.state.tab = tab;
                        }
                    }
                    ui.label(
                        RichText::new("提示：主散点支持点击选点与 Pass/Fail 标记。")
                            .small()
                            .color(TEXT_MUTED),
                    );
                });
            });
    }

    fn wafer_panel(&mut self, ctx: &egui::Context) {
        SidePanel::left("wafer_panel")
            .resizable(true)
            .width_range(220.0..=320.0)
            .default_width(260.0)
            .frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(10, 8)))
            .show(ctx, |ui| {
                ui_kit::card(ui, |ui| {
                    ui.label(RichText::new("Wafer").size(14.0).strong());
                    if secondary_button(ui, "打开 Wafer 文件").clicked() {
                        self.open_wafer_dialog();
                    }
                    if let Some(map) = self.state.wafer.as_ref() {
                        ui.label(format!(
                            "{} · Lot {} · {:.2}%",
                            map.wafer_id,
                            map.lot_id,
                            map.yield_rate()
                        ));
                    }
                });
            });
    }

    fn script_panel(&mut self, ctx: &egui::Context) {
        SidePanel::left("script_panel")
            .resizable(true)
            .width_range(220.0..=320.0)
            .default_width(260.0)
            .frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(10, 8)))
            .show(ctx, |ui| {
                ui_kit::card(ui, |ui| {
                    ui.label(RichText::new("脚本控制台").size(14.0).strong());
                    ui.label(
                        RichText::new("使用 Rhai 查询当前数据集与统计结果。")
                            .small()
                            .color(TEXT_SECONDARY),
                    );
                    if secondary_button(ui, "打开 / 关闭").clicked() {
                        self.ui.script_open = !self.ui.script_open;
                    }
                });
            });
    }

    fn sources_panel(&mut self, ctx: &egui::Context) {
        SidePanel::left("sources_panel")
            .resizable(true)
            .width_range(220.0..=320.0)
            .default_width(260.0)
            .frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(10, 8)))
            .show(ctx, |ui| {
                ui_kit::card(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("数据源").size(14.0).strong());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            chip(
                                ui,
                                format!("{} 个数据集", self.state.datasets.len()),
                                ACCENT,
                            );
                        });
                    });
                    ui_kit::section_title(ui, "数据集列表");
                    let mut remove = None;
                    ScrollArea::vertical()
                        .id_salt("datasets")
                        .max_height(280.0)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            for id in self.state.datasets.clone() {
                                let Some(ds) = self.state.catalog.get(id) else {
                                    continue;
                                };
                                let selected = self.state.active_dataset == Some(id);
                                let response = Frame::new()
                                    .fill(if selected {
                                        ACCENT_SOFT
                                    } else {
                                        Color32::TRANSPARENT
                                    })
                                    .corner_radius(6.0)
                                    .inner_margin(Margin::symmetric(8, 6))
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.horizontal(|ui| {
                                                if ui.selectable_label(selected, &ds.name).clicked()
                                                {
                                                    self.state.set_active_dataset(id);
                                                }
                                                if ui.small_button("✕").clicked() {
                                                    remove = Some(id);
                                                }
                                            });
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} 行 · {} 测试项",
                                                    ds.n_rows(),
                                                    ds.test_items.len()
                                                ))
                                                .small()
                                                .color(TEXT_SECONDARY),
                                            );
                                        });
                                    })
                                    .response;
                                if selected {
                                    ui.painter().rect_filled(
                                        egui::Rect::from_min_size(
                                            response.rect.min,
                                            egui::vec2(3.0, response.rect.height()),
                                        ),
                                        2.0,
                                        ACCENT,
                                    );
                                }
                            }
                        });
                    if let Some(id) = remove {
                        self.state.datasets.retain(|d| *d != id);
                        self.state.catalog.remove(id);
                        if self.state.active_dataset == Some(id) {
                            self.state.active_dataset = self.state.datasets.first().copied();
                            self.state.active_item = None;
                        }
                        self.state.refresh();
                    }
                    if ghost_button(ui, "清空数据集").clicked() {
                        self.state.datasets.clear();
                        self.state.active_dataset = None;
                        self.state.active_item = None;
                        self.state.catalog.clear();
                        self.state.refresh();
                        self.state.status = "已清空数据集".to_string();
                    }

                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Wafer").size(13.0).strong());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ghost_button(ui, "选择文件").clicked() {
                                self.open_wafer_dialog();
                            }
                        });
                    });
                    if let Some(map) = self.state.wafer.as_ref() {
                        ui.label(
                            RichText::new(format!(
                                "{} · {:.2}% · {} dies",
                                map.wafer_id,
                                map.yield_rate(),
                                map.total_dies
                            ))
                            .small()
                            .color(TEXT_SECONDARY),
                        );
                    } else {
                        ui.label(RichText::new("尚未加载").small().color(TEXT_MUTED));
                    }

                    ui.separator();
                    if secondary_button(ui, "脚本控制台").clicked() {
                        self.ui.script_open = !self.ui.script_open;
                    }
                });
            });
    }

    fn inspector_panel(&mut self, ctx: &egui::Context) {
        if !self.ui.panel_state[tab_index(self.state.tab)][1] {
            return;
        }
        SidePanel::right("inspector_panel")
            .resizable(true)
            .width_range(260.0..=340.0)
            .default_width(280.0)
            .frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(10, 8)))
            .show(ctx, |ui| {
                ScrollArea::vertical()
                    .id_salt("inspector_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        Frame::new()
                            .fill(SURFACE)
                            .stroke(Stroke::new(1.0, crate::theme::BORDER))
                            .corner_radius(8.0)
                            .inner_margin(Margin::same(SPACE_MD as i8))
                            .show(ui, |ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.ui.property_search)
                                        .hint_text("搜索属性")
                                        .desired_width(f32::INFINITY),
                                );
                                ui.add_space(SPACE_XS);
                                let query = self.ui.property_search.trim().to_lowercase();
                                let visible = |title: &str| {
                                    query.is_empty() || title.to_lowercase().contains(&query)
                                };
                                group(ui, "当前视图", true, |ui| self.inspector_context(ui));
                                if visible("数据") {
                                    group(ui, "数据", true, |ui| self.inspector_data(ui));
                                }
                                if visible("筛选与分组") {
                                    group(ui, "筛选与分组", true, |ui| {
                                        self.inspector_filter(ui)
                                    });
                                }
                                if visible("显示") {
                                    group(ui, "显示", true, |ui| self.inspector_display(ui));
                                }
                                if visible("统计摘要") {
                                    group(ui, "统计摘要", true, |ui| self.inspector_stats(ui));
                                }
                                if visible("导出") {
                                    group(ui, "导出", true, |ui| self.inspector_export(ui));
                                }
                            });
                    });
            });
    }

    fn inspector_context(&mut self, ui: &mut egui::Ui) {
        ui.label(
            RichText::new(format!("视图：{}", tab_title(self.state.tab)))
                .small()
                .color(TEXT_SECONDARY),
        );
        let marked = self.ui.marked_rows.len();
        let bins = self.ui.marked_bins.len();
        if marked == 0 && bins == 0 {
            ui.label(RichText::new("未标记数据").small().color(TEXT_MUTED));
        } else {
            ui.label(
                RichText::new(format!("标记 {marked} 行 · {} 个 BIN", bins))
                    .small()
                    .color(ACCENT),
            );
            if ghost_button(ui, "清除标记").clicked() {
                self.ui.marked_rows.clear();
                self.ui.marked_bins.clear();
            }
        }
        ui.label(
            RichText::new("提示：点击图例色块可按结果或 BIN 标记；标记不会过滤数据。")
                .small()
                .color(TEXT_MUTED),
        );
    }

    fn inspector_data(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("数据集").small().color(TEXT_SECONDARY));
        let names: Vec<(ft_api::DatasetId, String)> = self
            .state
            .datasets
            .iter()
            .filter_map(|id| self.state.catalog.get(*id).map(|d| (*id, d.name.clone())))
            .collect();
        let current = self.state.active_dataset;
        let label = current
            .and_then(|id| {
                names
                    .iter()
                    .find(|(nid, _)| *nid == id)
                    .map(|(_, n)| n.clone())
            })
            .unwrap_or_else(|| "未选择".to_string());
        let mut chosen = current;
        egui::ComboBox::from_id_salt("dataset_select")
            .selected_text(label)
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for (id, name) in &names {
                    ui.selectable_value(&mut chosen, Some(*id), name);
                }
            });
        if chosen != current {
            if let Some(id) = chosen {
                self.state.set_active_dataset(id);
            }
        }

        ui.add_space(4.0);
        ui.label(RichText::new("测试项").small().color(TEXT_SECONDARY));
        let items = self.state.test_items.clone();
        let current = self.state.active_item;
        let label = current
            .and_then(|id| {
                items
                    .iter()
                    .find(|item| item.item_number == id.0)
                    .map(|item| format!("{} · {}", item.item_number, item.name))
            })
            .unwrap_or_else(|| "未选择".to_string());
        let mut chosen = current;
        egui::ComboBox::from_id_salt("item_select")
            .selected_text(label)
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for item in &items {
                    ui.selectable_value(
                        &mut chosen,
                        Some(ItemId(item.item_number)),
                        format!("{} · {}", item.item_number, item.name),
                    );
                }
            });
        if chosen != current {
            if let Some(id) = chosen {
                self.state.set_active_item(id);
            }
        }
        if let Some(item) = items
            .iter()
            .find(|i| Some(ItemId(i.item_number)) == current)
        {
            if let (Some(lo), Some(hi)) = (item.lower_limit, item.upper_limit) {
                ui.label(
                    RichText::new(format!(
                        "规格 {lo} … {hi} {}",
                        item.unit.clone().unwrap_or_default()
                    ))
                    .small()
                    .color(TEXT_SECONDARY),
                );
            }
        }
    }

    fn inspector_filter(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("筛选").small().color(TEXT_SECONDARY));
        let mut filter = self.state.filter;
        ui_kit::segmented(
            ui,
            "filter_mode",
            &mut filter,
            &[
                (Filter::All, "全部"),
                (Filter::PassOnly, "仅 Pass"),
                (Filter::FailOnly, "仅 Fail"),
                (Filter::FirstFail, "First Fail"),
            ],
        );
        if filter != self.state.filter {
            self.state.set_filter(filter);
        }

        ui.add_space(6.0);
        ui.label(RichText::new("分组方式").small().color(TEXT_SECONDARY));
        let mut group_by = self.state.group_by;
        egui::ComboBox::from_id_salt("group_select")
            .selected_text(group_by.label())
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for candidate in [
                    GroupBy::Filename,
                    GroupBy::LotNo,
                    GroupBy::Site,
                    GroupBy::Tester,
                ] {
                    ui.selectable_value(&mut group_by, candidate, candidate.label());
                }
            });
        if group_by != self.state.group_by {
            self.state.set_group_by(group_by);
        }
    }

    fn inspector_display(&mut self, ui: &mut egui::Ui) {
        ui.checkbox(&mut self.state.show_limits, "显示规格限");
        ui.checkbox(&mut self.state.show_mean, "显示均值");
        ui.add(
            egui::Slider::new(&mut self.state.point_size, 1.0..=10.0)
                .text("点大小")
                .fixed_decimals(1),
        );
        let mut iqr = self.state.iqr_filter;
        ui.checkbox(&mut iqr, "剔除 IQR 离群点 (k=1.5)");
        if iqr != self.state.iqr_filter {
            self.state.iqr_filter = iqr;
            self.state.refresh();
        }
    }

    fn inspector_stats(&mut self, ui: &mut egui::Ui) {
        let Some(dist) = self.state.distribution.as_ref() else {
            ui.label(RichText::new("暂无统计数据").small().color(TEXT_MUTED));
            return;
        };
        let width = (ui.available_width() - 8.0) / 2.0;
        ui.horizontal(|ui| {
            stat_tile(
                ui,
                width,
                "样本数 N",
                &dist.statistics.total_count.to_string(),
                Tone::Neutral,
            );
            stat_tile(
                ui,
                width,
                "均值",
                &fmt_opt(dist.statistics.mean),
                Tone::Accent,
            );
        });
        ui.add_space(6.0);
        let cpk_value = if let (Some(lo), Some(hi)) = (dist.lower_limit, dist.upper_limit) {
            ft_stats::compute_capability(&dist.values, lo, hi).cpk
        } else {
            None
        };
        let cpk = cpk_value.map_or_else(|| "—".to_string(), |value| fmt_opt(Some(value)));
        let cpk_tone = match cpk_value {
            Some(value) if value >= 1.33 => Tone::Success,
            Some(value) if value >= 1.0 => Tone::Warning,
            Some(_) => Tone::Danger,
            None => Tone::Neutral,
        };
        ui.horizontal(|ui| {
            stat_tile(
                ui,
                width,
                "标准差 σ",
                &fmt_opt(dist.statistics.std),
                Tone::Neutral,
            );
            stat_tile(ui, width, "Cpk", &cpk, cpk_tone);
        });
        if dist.lower_limit.is_none() || dist.upper_limit.is_none() {
            ui.label(
                RichText::new("未定义规格限，Cpk 不可用")
                    .small()
                    .color(TEXT_MUTED),
            );
        }
    }

    fn inspector_export(&mut self, ui: &mut egui::Ui) {
        if secondary_button(ui, "导出当前序列 CSV").clicked() {
            self.export_series_csv();
        }
        if secondary_button(ui, "导出 Lot Summary CSV").clicked() {
            self.export_lot_csv();
        }
    }

    fn status_bar(&mut self, ctx: &egui::Context) {
        TopBottomPanel::bottom("status_bar")
            .exact_height(28.0)
            .frame(
                Frame::new()
                    .fill(SURFACE)
                    .inner_margin(Margin::symmetric(16, 3)),
            )
            .show(ctx, |ui| {
                hairline(ui, true);
                ui.horizontal(|ui| {
                    let dot = status_tone(&self.state.status);
                    ui.painter()
                        .circle_filled(ui.cursor().min + egui::vec2(4.0, 9.0), 3.5, dot);
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new(self.state.status.clone())
                            .small()
                            .color(TEXT_SECONDARY),
                    );
                    ui.separator();
                    let rows = self
                        .state
                        .datasets
                        .iter()
                        .filter_map(|id| self.state.catalog.get(*id))
                        .map(|ds| ds.n_rows())
                        .sum::<usize>();
                    let marked = self.ui.marked_rows.len();
                    ui.label(
                        RichText::new(format!(
                            "数据集 {} · {marked} / {rows} 行",
                            self.state.datasets.len()
                        ))
                        .small()
                        .color(TEXT_MUTED),
                    );
                    if let Some(row) = self.state.hover_row {
                        chip(ui, format!("悬停 {row}"), TEXT_MUTED);
                    }
                    if let Some(row) = self.state.selected_row {
                        chip(ui, format!("选中 {row}"), ACCENT);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                                .small()
                                .color(TEXT_MUTED),
                        );
                    });
                });
            });
    }

    fn view_shell(&mut self, ctx: &egui::Context) {
        CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(Margin::symmetric(10, 8)))
            .show(ctx, |ui| {
                ui_kit::card(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(crate::theme::heading(tab_title(self.state.tab)));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            for (text, color) in self.tab_meta() {
                                chip(ui, text, color);
                            }
                        });
                    });
                    ui.add_space(2.0);
                    ui.separator();
                    match self.state.tab {
                        ViewTab::Main => views::main_chart(ui, &mut self.state, &mut self.ui),
                        ViewTab::Summary => views::summary_table(ui, &self.state),
                        ViewTab::BinStats => views::bin_table(ui, &self.state),
                        ViewTab::LotSummary => views::lot_table(ui, &self.state),
                        ViewTab::Site => views::site_chart(ui, &self.state, &mut self.ui),
                        ViewTab::Normal => views::normal_chart(ui, &self.state, &mut self.ui),
                        ViewTab::Yield => views::yield_chart(ui, &self.state, &mut self.ui),
                        ViewTab::Wafer => views::wafer_view(ui, &self.state, &mut self.ui),
                    }
                });
            });
    }

    fn tab_meta(&self) -> Vec<(String, Color32)> {
        let mut meta = Vec::new();
        if let Some(id) = self.state.active_dataset {
            if let Some(ds) = self.state.catalog.get(id) {
                meta.push((ds.name.clone(), TEXT_SECONDARY));
            }
        }
        if let Some(item) = self.state.active_item {
            meta.push((format!("ITEM {}", item.0), ACCENT));
        }
        match self.state.tab {
            ViewTab::Main | ViewTab::Normal | ViewTab::Site => {
                if let Some(series) = self.state.series.as_ref() {
                    meta.push((format!("N {}", series.statistics.total_count), TEXT_MUTED));
                }
            }
            ViewTab::Wafer => {
                if let Some(map) = self.state.wafer.as_ref() {
                    meta.push((
                        format!("{:.2}% yield", map.yield_rate()),
                        crate::theme::SUCCESS,
                    ));
                }
            }
            _ => {}
        }
        meta
    }
}

impl eframe::App for FtApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.app_bar(ctx);
        self.tab_strip(ctx);
        self.status_bar(ctx);
        self.rail_panel(ctx);
        self.left_panel(ctx);
        self.inspector_panel(ctx);
        if self.ui.script_open {
            let mut open = true;
            let mut run = false;
            views::script_window(ctx, &self.state, &mut self.ui, &mut open, &mut run);
            if run {
                self.run_script();
            }
            self.ui.script_open = open;
        }
        self.view_shell(ctx);
    }
}

fn tab_title(tab: ViewTab) -> &'static str {
    match tab {
        ViewTab::Main => "测试项散点",
        ViewTab::Summary => "文件汇总",
        ViewTab::BinStats => "Bin 统计",
        ViewTab::LotSummary => "Lot 汇总",
        ViewTab::Site => "Site 分布",
        ViewTab::Normal => "正态分布",
        ViewTab::Yield => "良率趋势",
        ViewTab::Wafer => "Wafer Map",
    }
}

fn filter_label(filter: Filter) -> &'static str {
    match filter {
        Filter::All => "全部数据",
        Filter::PassOnly => "仅 Pass",
        Filter::FailOnly => "仅 Fail",
        Filter::FirstFail => "First Fail",
    }
}

fn status_tone(status: &str) -> Color32 {
    if status.contains("失败") || status.contains("错误") {
        DANGER
    } else if status.contains("已导出") || status.contains("已清空") || status.contains("已加载")
    {
        SUCCESS
    } else {
        ACCENT
    }
}

fn collect_folder(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for pattern in ["*.csv", "*.CSV", "*.txt", "*.TXT"] {
        let Ok(entries) = discover_local(root, pattern, true, 3) else {
            continue;
        };
        for entry in entries {
            if is_tnr_bin(&entry.name) {
                continue;
            }
            out.push(entry.path.to_string_lossy().into_owned());
        }
    }
    out.sort();
    out.dedup();
    out
}

fn fmt_opt(value: Option<f64>) -> String {
    match value {
        Some(v) if v.is_finite() => format!("{v:.4}"),
        Some(v) => v.to_string(),
        None => "-".to_string(),
    }
}

fn csv_escape(field: &str) -> String {
    if field.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

fn sanitize(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}
