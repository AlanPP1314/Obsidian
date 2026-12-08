//! UI-independent application state and command dispatch.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use ft_analysis::{DataCatalog, QueryEngine};
use ft_api::{
    BinStatDto, Command, CommandReceipt, DistributionDto, FileSummaryDto, Filter, GroupBy, ItemId,
    LotSummaryDto, Query, QueryResult, SiteSeriesDto, TestItemInfo, TestItemSeriesDto,
};
use ft_domain::{DatasetId, Selection, SelectionId};
use ft_script::{ScriptEngine, ScriptLimits};
use ft_wafer::{merge_maps, parse_file, WaferCache, WaferMapData};
use thiserror::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewTab {
    Main,
    Summary,
    BinStats,
    LotSummary,
    Site,
    Normal,
    Yield,
    Wafer,
}

impl ViewTab {
    pub fn label(self) -> &'static str {
        match self {
            Self::Main => "主图表",
            Self::Summary => "文件汇总",
            Self::BinStats => "Bin统计",
            Self::LotSummary => "Lot Summary",
            Self::Site => "Site分布图",
            Self::Normal => "正态分布图",
            Self::Yield => "Site yield trend",
            Self::Wafer => "Wafer Map",
        }
    }
}

#[derive(Debug, Error)]
pub enum AppError {
    #[error("analysis error: {0}")]
    Analysis(#[from] ft_analysis::AnalysisError),
    #[error("script error: {0}")]
    Script(#[from] ft_script::ScriptError),
    #[error("wafer error: {0}")]
    Wafer(#[from] ft_wafer::WaferError),
    #[error("{0}")]
    Message(String),
}

pub struct AppState {
    pub catalog: Arc<DataCatalog>,
    pub engine: Arc<QueryEngine>,
    pub datasets: Vec<DatasetId>,
    pub active_dataset: Option<DatasetId>,
    pub test_items: Vec<TestItemInfo>,
    pub active_item: Option<ItemId>,
    pub filter: Filter,
    pub group_by: GroupBy,
    pub tab: ViewTab,
    pub series: Option<TestItemSeriesDto>,
    pub file_summary: Vec<FileSummaryDto>,
    pub bin_stats: Vec<BinStatDto>,
    pub distribution: Option<DistributionDto>,
    pub site_series: Option<SiteSeriesDto>,
    pub lot_summary: Option<LotSummaryDto>,
    pub yield_trend: Vec<f64>,
    pub wafer: Option<WaferMapData>,
    pub wafer_cache: WaferCache,
    pub selection: Selection,
    pub selection_id: SelectionId,
    pub selected_row: Option<usize>,
    pub hover_row: Option<usize>,
    pub show_limits: bool,
    pub show_mean: bool,
    pub point_size: f32,
    pub iqr_filter: bool,
    pub status: String,
    pub next_command_id: u64,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    pub fn new() -> Self {
        let catalog = Arc::new(DataCatalog::new());
        let engine = Arc::new(QueryEngine::new(catalog.clone()));
        Self {
            catalog,
            engine,
            datasets: Vec::new(),
            active_dataset: None,
            test_items: Vec::new(),
            active_item: None,
            filter: Filter::All,
            group_by: GroupBy::Filename,
            tab: ViewTab::Main,
            series: None,
            file_summary: Vec::new(),
            bin_stats: Vec::new(),
            distribution: None,
            site_series: None,
            lot_summary: None,
            yield_trend: Vec::new(),
            wafer: None,
            wafer_cache: WaferCache::default(),
            selection: Selection::All,
            selection_id: SelectionId(0),
            selected_row: None,
            hover_row: None,
            show_limits: true,
            show_mean: true,
            point_size: 4.0,
            iqr_filter: false,
            status: "就绪：请打开 CSV/TXT 报告".to_string(),
            next_command_id: 1,
        }
    }

    pub fn current_dataset(&self) -> Option<Arc<ft_analysis::Dataset>> {
        self.active_dataset.and_then(|id| self.catalog.get(id))
    }

    pub fn load_files(&mut self, paths: &[String]) -> Result<(), AppError> {
        let mut loaded = Vec::new();
        let mut errors = Vec::new();
        for path in paths {
            match self.catalog.load_file(path) {
                Ok(id) => loaded.push(id),
                Err(err) => errors.push(format!("{path}: {err}")),
            }
        }
        if loaded.is_empty() {
            let message = if errors.is_empty() {
                "未选择文件".to_string()
            } else {
                errors.join("; ")
            };
            self.status = format!("加载失败：{message}");
            return Err(AppError::Message(message));
        }
        self.datasets = loaded;
        self.active_dataset = self.datasets.first().copied();
        self.active_item = None;
        self.refresh();
        if errors.is_empty() {
            self.status = format!("已加载 {} 个文件", self.datasets.len());
        } else {
            self.status = format!(
                "已加载 {} 个文件；{} 个失败：{}",
                self.datasets.len(),
                errors.len(),
                errors.join("; ")
            );
        }
        Ok(())
    }

    pub fn append_files(&mut self, paths: &[String]) -> Result<usize, AppError> {
        let mut loaded = 0usize;
        let mut errors = Vec::new();
        for path in paths {
            let target = PathBuf::from(path);
            if self.datasets.iter().any(|id| {
                self.catalog
                    .get(*id)
                    .is_some_and(|dataset| dataset.source_path == target)
            }) {
                continue;
            }
            match self.catalog.load_file(path) {
                Ok(id) => {
                    self.datasets.push(id);
                    loaded += 1;
                }
                Err(err) => errors.push(format!("{path}: {err}")),
            }
        }
        if loaded == 0 {
            let message = if errors.is_empty() {
                "没有新的文件".to_string()
            } else {
                errors.join("; ")
            };
            self.status = format!("加载失败：{message}");
            return Err(AppError::Message(message));
        }
        self.active_dataset = self.datasets.first().copied();
        self.active_item = None;
        self.refresh();
        self.status = if errors.is_empty() {
            format!("新增 {loaded} 个文件，共 {} 个", self.datasets.len())
        } else {
            format!(
                "新增 {loaded} 个文件；{} 个失败：{}",
                errors.len(),
                errors.join("; ")
            )
        };
        Ok(loaded)
    }

    pub fn set_active_dataset(&mut self, id: DatasetId) {
        self.active_dataset = Some(id);
        self.active_item = None;
        self.refresh();
    }

    pub fn set_active_item(&mut self, item: ItemId) {
        self.active_item = Some(item);
        self.refresh();
    }

    pub fn set_filter(&mut self, filter: Filter) {
        self.filter = filter;
        self.refresh();
    }

    pub fn set_group_by(&mut self, group_by: GroupBy) {
        self.group_by = group_by;
        self.refresh();
    }

    pub fn refresh(&mut self) {
        let Some(id) = self.active_dataset else {
            self.clear_views();
            return;
        };
        let Some(dataset) = self.catalog.get(id) else {
            self.clear_views();
            return;
        };

        self.test_items = dataset.test_items.iter().map(|i| i.to_dto()).collect();
        if self.active_item.is_none() {
            self.active_item = self.test_items.first().map(|i| ItemId(i.item_number));
        }
        let Some(item) = self.active_item else {
            self.clear_views();
            return;
        };

        let series = self.engine.execute(&Query::TestItemSeries {
            dataset: id,
            item,
            filter: self.filter,
        });
        if let Ok(QueryResult::TestItemSeries(series)) = series {
            self.series = Some(series);
        }

        self.file_summary = self
            .datasets
            .iter()
            .filter_map(|id| {
                self.engine
                    .execute(&Query::FileSummary {
                        datasets: vec![*id],
                    })
                    .ok()
                    .and_then(|r| match r {
                        QueryResult::FileSummary(mut v) => v.pop(),
                        _ => None,
                    })
            })
            .collect();

        self.bin_stats = self
            .datasets
            .iter()
            .filter_map(|id| {
                self.engine
                    .execute(&Query::BinStats {
                        datasets: vec![*id],
                    })
                    .ok()
                    .and_then(|r| match r {
                        QueryResult::BinStats(mut v) => v.pop(),
                        _ => None,
                    })
            })
            .collect();

        self.distribution = self
            .engine
            .execute(&Query::Distribution {
                dataset: id,
                item,
                iqr_k: if self.iqr_filter { Some(1.5) } else { None },
            })
            .ok()
            .and_then(|r| match r {
                QueryResult::Distribution(d) => Some(d),
                _ => None,
            });

        self.site_series = self
            .engine
            .execute(&Query::SiteSeries {
                dataset: id,
                item: Some(item),
                filter: self.filter,
            })
            .ok()
            .and_then(|r| match r {
                QueryResult::SiteSeries(s) => Some(s),
                _ => None,
            });

        self.yield_trend = self
            .engine
            .execute(&Query::YieldTrend { dataset: id, item })
            .ok()
            .and_then(|r| match r {
                QueryResult::YieldTrend(v) => Some(v),
                _ => None,
            })
            .unwrap_or_default();

        self.lot_summary = self
            .engine
            .execute(&Query::LotSummary {
                datasets: self.datasets.clone(),
                group_by: self.group_by,
            })
            .ok()
            .and_then(|r| match r {
                QueryResult::LotSummary(l) => Some(l),
                _ => None,
            });

        self.status = format!(
            "{} 行 / {} 测试项 / 测试项 {}",
            dataset.n_rows(),
            dataset.test_items.len(),
            item.0
        );
    }

    fn clear_views(&mut self) {
        self.test_items.clear();
        self.series = None;
        self.file_summary.clear();
        self.bin_stats.clear();
        self.distribution = None;
        self.site_series = None;
        self.lot_summary = None;
        self.yield_trend.clear();
    }

    pub fn open_wafer(&mut self, path: impl AsRef<std::path::Path>) -> Result<(), AppError> {
        if let Some(map) = self.wafer_cache.get(&path) {
            self.wafer = Some(map);
            self.tab = ViewTab::Wafer;
            self.status = "Wafer 已从缓存加载".to_string();
            return Ok(());
        }
        let map = parse_file(&path)?;
        self.wafer_cache.put(&path, map.clone());
        self.wafer = Some(map);
        self.tab = ViewTab::Wafer;
        self.status = "Wafer 已加载".to_string();
        Ok(())
    }

    pub fn merge_wafers(&mut self, paths: &[String]) -> Result<(), AppError> {
        let mut maps = Vec::new();
        for path in paths {
            maps.push(parse_file(PathBuf::from(path))?);
        }
        let offsets = BTreeMap::new();
        let merged = merge_maps(&maps, &offsets)?;
        self.wafer = Some(merged);
        self.tab = ViewTab::Wafer;
        self.status = format!("已合并 {} 个 Wafer", paths.len());
        Ok(())
    }

    pub fn dispatch(&mut self, command: Command) -> CommandReceipt {
        let id = self.next_command_id;
        self.next_command_id += 1;
        let result = match command {
            Command::LoadSources { paths } => self.load_files(&paths).map(|_| ()),
            Command::Parse { datasets } => {
                self.datasets = datasets;
                self.active_dataset = self.datasets.first().copied();
                self.active_item = None;
                self.refresh();
                Ok(())
            }
            Command::SetFilter { filter } => {
                self.set_filter(filter);
                Ok(())
            }
            Command::SetGroupBy { group_by } => {
                self.set_group_by(group_by);
                Ok(())
            }
            Command::Select { dataset, selection } => {
                self.active_dataset = Some(dataset);
                self.selection = selection;
                self.selection_id = SelectionId(self.selection_id.0 + 1);
                Ok(())
            }
            Command::Export { path, .. } => {
                self.status = format!("导出请求：{path}（由 UI/CLI 执行）");
                Ok(())
            }
            Command::RunScript { source } => {
                let engine = ScriptEngine::new(self.catalog.clone(), ScriptLimits::default());
                engine
                    .run(&source)
                    .map(|out| self.status = format!("脚本输出：{out}"))
                    .map_err(AppError::from)
            }
        };
        match result {
            Ok(()) => CommandReceipt {
                command_id: id,
                accepted: true,
                message: None,
            },
            Err(err) => {
                self.status = err.to_string();
                CommandReceipt {
                    command_id: id,
                    accepted: false,
                    message: Some(err.to_string()),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "Auto Test Report\nDevice Name,DUT123\nLot No.,LOT-001\nEn#,1\nResult,UUT,1\n, ,0\n, ,10\nPass,1,1.5\nFail,2,2.5\nPass,3,3.5\n";

    fn sample_path(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("ft-app-core-{}-{}", std::process::id(), tag));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("sample.csv");
        std::fs::write(&path, SAMPLE).unwrap();
        path
    }

    #[test]
    fn append_files_loads_dataset_and_refreshes_views() {
        let path = sample_path("load");
        let mut state = AppState::new();
        let loaded = state
            .append_files(&[path.to_string_lossy().into_owned()])
            .unwrap();
        assert_eq!(loaded, 1);
        assert_eq!(state.datasets.len(), 1);
        assert_eq!(state.test_items.len(), 1);
        assert_eq!(state.active_item, Some(ItemId(1)));
        assert!(state.series.is_some());
        assert_eq!(state.series.as_ref().unwrap().statistics.total_count, 3);
        assert_eq!(state.file_summary.len(), 1);
        assert_eq!(state.lot_summary.as_ref().unwrap().rows.len(), 1);

        // Re-adding the same path is a no-op and reports an error.
        assert!(state
            .append_files(&[path.to_string_lossy().into_owned()])
            .is_err());
        assert_eq!(state.datasets.len(), 1);

        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn pass_only_filter_drops_fail_rows() {
        let path = sample_path("filter");
        let mut state = AppState::new();
        state
            .append_files(&[path.to_string_lossy().into_owned()])
            .unwrap();
        state.set_filter(Filter::PassOnly);
        let series = state.series.as_ref().unwrap();
        assert_eq!(series.values, vec![Some(1.5), Some(3.5)]);
        assert_eq!(series.statistics.total_count, 2);

        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }
}
