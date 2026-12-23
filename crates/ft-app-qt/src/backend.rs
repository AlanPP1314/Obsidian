//! Qt/QML backend bridge.
//!
//! All state lives in `ft-app-core`; this QObject only marshals it into JSON
//! payloads for the QML layer and maps pointer positions back to row indices.

use std::pin::Pin;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QString, QUrl};
use ft_api::{Command, Filter, GroupBy, Query, QueryResult, ScopeMode};
use ft_app_core::AppState;
use ft_domain::{DatasetId, ItemId, RowSet, Selection};
use serde_json::json;

use crate::settings::{self, AppSettings};
use crate::updater::{self, ReleaseInfo, StagedUpdate};

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, status)]
        #[qproperty(QString, datasets_json, cxx_name = "datasetsJson")]
        #[qproperty(QString, scopes_json, cxx_name = "scopesJson")]
        #[qproperty(QString, items_json, cxx_name = "itemsJson")]
        #[qproperty(QString, series_json, cxx_name = "seriesJson")]
        #[qproperty(QString, stats_json, cxx_name = "statsJson")]
        #[qproperty(QString, selected_json, cxx_name = "selectedJson")]
        #[qproperty(QString, site_json, cxx_name = "siteJson")]
        #[qproperty(QString, site_stats_json, cxx_name = "siteStatsJson")]
        #[qproperty(QString, site_bar_json, cxx_name = "siteBarJson")]
        #[qproperty(QString, box_json, cxx_name = "boxJson")]
        #[qproperty(QString, distribution_json, cxx_name = "distributionJson")]
        #[qproperty(QString, yield_json, cxx_name = "yieldJson")]
        #[qproperty(QString, summary_json, cxx_name = "summaryJson")]
        #[qproperty(QString, bin_stats_json, cxx_name = "binStatsJson")]
        #[qproperty(QString, lot_json, cxx_name = "lotJson")]
        #[qproperty(QString, filter_name, cxx_name = "filterName")]
        #[qproperty(QString, group_by_name, cxx_name = "groupByName")]
        #[qproperty(i32, active_item, cxx_name = "activeItem")]
        #[qproperty(i32, row_count, cxx_name = "rowCount")]
        #[qproperty(i32, marked_count, cxx_name = "markedCount")]
        #[qproperty(i32, active_marked_count, cxx_name = "activeMarkedCount")]
        #[qproperty(bool, loading)]
        #[qproperty(f64, load_progress, cxx_name = "loadProgress")]
        #[qproperty(QString, app_name, cxx_name = "appName")]
        #[qproperty(QString, app_version, cxx_name = "appVersion")]
        #[qproperty(QString, settings_json, cxx_name = "settingsJson")]
        #[qproperty(QString, update_status, cxx_name = "updateStatus")]
        #[qproperty(QString, update_message, cxx_name = "updateMessage")]
        #[qproperty(QString, update_latest_version, cxx_name = "updateLatestVersion")]
        #[qproperty(QString, update_release_url, cxx_name = "updateReleaseUrl")]
        #[qproperty(QString, update_asset_url, cxx_name = "updateAssetUrl")]
        #[qproperty(QString, update_asset_name, cxx_name = "updateAssetName")]
        #[qproperty(f64, update_progress, cxx_name = "updateProgress")]
        #[qproperty(bool, update_busy, cxx_name = "updateBusy")]
        type Backend = super::BackendRust;

        #[qinvokable]
        #[cxx_name = "openPaths"]
        fn open_paths(self: Pin<&mut Backend>, urls: &QString) -> QString;

        #[qinvokable]
        #[cxx_name = "selectItem"]
        fn select_item(self: Pin<&mut Backend>, item_number: i32);

        #[qinvokable]
        #[cxx_name = "setFilter"]
        fn set_filter(self: Pin<&mut Backend>, name: &QString);

        #[qinvokable]
        #[cxx_name = "setGroupBy"]
        fn set_group_by(self: Pin<&mut Backend>, name: &QString);

        #[qinvokable]
        #[cxx_name = "hitTest"]
        fn hit_test(self: &Backend, px: f64, py: f64, rx: f64, ry: f64, rw: f64, rh: f64) -> i32;

        #[qinvokable]
        #[cxx_name = "selectRect"]
        fn select_rect(
            self: Pin<&mut Backend>,
            x0: f64,
            y0: f64,
            x1: f64,
            y1: f64,
            rx: f64,
            ry: f64,
            rw: f64,
            rh: f64,
        ) -> i32;

        #[qinvokable]
        #[cxx_name = "clearSelection"]
        fn clear_selection(self: Pin<&mut Backend>);

        #[qinvokable]
        #[cxx_name = "removeDataset"]
        fn remove_dataset(self: Pin<&mut Backend>, id: u64);

        #[qinvokable]
        #[cxx_name = "clearDatasets"]
        fn clear_datasets(self: Pin<&mut Backend>);

        #[qinvokable]
        #[cxx_name = "setActiveDataset"]
        fn set_active_dataset(self: Pin<&mut Backend>, id: u64);

        #[qinvokable]
        #[cxx_name = "setDatasetScope"]
        fn set_dataset_scope(self: Pin<&mut Backend>, ids: &QString);

        #[qinvokable]
        #[cxx_name = "toggleDatasetScope"]
        fn toggle_dataset_scope(self: Pin<&mut Backend>, id: u64, checked: bool);

        #[qinvokable]
        #[cxx_name = "setChartScope"]
        fn set_chart_scope(self: Pin<&mut Backend>, chart: &QString, mode: &QString, ids: &QString);

        #[qinvokable]
        #[cxx_name = "setChartScopeDatasets"]
        fn set_chart_scope_datasets(self: Pin<&mut Backend>, chart: &QString, ids: &QString);

        #[qinvokable]
        #[cxx_name = "setViewport"]
        fn set_viewport(self: Pin<&mut Backend>, x0: f64, x1: f64, y0: f64, y1: f64);

        #[qinvokable]
        #[cxx_name = "selectRows"]
        fn select_rows(self: Pin<&mut Backend>, rows: &QString) -> i32;

        #[qinvokable]
        #[cxx_name = "selectPoints"]
        fn select_points(self: Pin<&mut Backend>, points: &QString) -> i32;

        #[qinvokable]
        #[cxx_name = "saveSettings"]
        fn save_settings(self: Pin<&mut Backend>, json: &QString) -> QString;

        #[qinvokable]
        #[cxx_name = "checkForUpdates"]
        fn check_for_updates(self: Pin<&mut Backend>);

        #[qinvokable]
        #[cxx_name = "downloadUpdate"]
        fn download_update(self: Pin<&mut Backend>) -> bool;

        #[qinvokable]
        #[cxx_name = "installUpdate"]
        fn install_update(self: Pin<&mut Backend>) -> bool;
    }

    impl cxx_qt::Threading for Backend {}
}

pub struct BackendRust {
    state: AppState,
    status: QString,
    datasets_json: QString,
    scopes_json: QString,
    items_json: QString,
    series_json: QString,
    stats_json: QString,
    selected_json: QString,
    site_json: QString,
    site_stats_json: QString,
    site_bar_json: QString,
    box_json: QString,
    distribution_json: QString,
    yield_json: QString,
    summary_json: QString,
    bin_stats_json: QString,
    lot_json: QString,
    filter_name: QString,
    group_by_name: QString,
    active_item: i32,
    row_count: i32,
    marked_count: i32,
    active_marked_count: i32,
    loading: bool,
    load_progress: f64,
    app_name: QString,
    app_version: QString,
    settings_json: QString,
    update_status: QString,
    update_message: QString,
    update_latest_version: QString,
    update_release_url: QString,
    update_asset_url: QString,
    update_asset_name: QString,
    update_progress: f64,
    update_busy: bool,
    settings: AppSettings,
    pending_release: Option<ReleaseInfo>,
    staged_update: Option<StagedUpdate>,
    xs: Vec<f64>,
    ys: Vec<f64>,
    // Selection rows are qualified by dataset id so points from different
    // files that share a row number never collide in linked counts.
    selected_points: Vec<(u64, usize)>,
    xmin: f64,
    xmax: f64,
    ymin: f64,
    ymax: f64,
    viewport: Option<(f64, f64, f64, f64)>,
    import_dirs: Vec<std::path::PathBuf>,
    point_rows: Vec<usize>,
    point_datasets: Vec<DatasetId>,
}

impl Default for BackendRust {
    fn default() -> Self {
        let settings = AppSettings::load();
        let settings_json = settings.to_json();
        Self {
            state: AppState::new(),
            status: QString::from("就绪：打开或拖入 CSV/TXT/ZIP/7z 报告"),
            datasets_json: QString::from("[]"),
            scopes_json: QString::from("{}"),
            items_json: QString::from("[]"),
            series_json: QString::from("{}"),
            stats_json: QString::from("{}"),
            selected_json: QString::from("[]"),
            site_json: QString::from("{}"),
            site_stats_json: QString::from("{}"),
            site_bar_json: QString::from("{}"),
            box_json: QString::from("{}"),
            distribution_json: QString::from("{}"),
            yield_json: QString::from("{}"),
            summary_json: QString::from("[]"),
            bin_stats_json: QString::from("[]"),
            lot_json: QString::from("{}"),
            filter_name: QString::from("all"),
            group_by_name: QString::from("filename"),
            active_item: 0,
            row_count: 0,
            marked_count: 0,
            active_marked_count: 0,
            loading: false,
            load_progress: 0.0,
            app_name: QString::from(settings::APP_NAME),
            app_version: QString::from(env!("CARGO_PKG_VERSION")),
            settings_json: QString::from(settings_json.as_str()),
            update_status: QString::from("idle"),
            update_message: QString::from(""),
            update_latest_version: QString::from(""),
            update_release_url: QString::from(""),
            update_asset_url: QString::from(""),
            update_asset_name: QString::from(""),
            update_progress: 0.0,
            update_busy: false,
            settings,
            pending_release: None,
            staged_update: None,
            xs: Vec::new(),
            ys: Vec::new(),
            selected_points: Vec::new(),
            xmin: 0.0,
            xmax: 1.0,
            ymin: 0.0,
            ymax: 1.0,
            viewport: None,
            import_dirs: Vec::new(),
            point_rows: Vec::new(),
            point_datasets: Vec::new(),
        }
    }
}

/// Property payload produced by [`BackendRust::rebuild`].
///
/// The fields are applied through the generated property setters so that the
/// `*Changed` notifications reach QML; assigning them directly would make the
/// setters compare equal and skip the signal.
struct Snapshot {
    status: QString,
    datasets_json: QString,
    scopes_json: QString,
    items_json: QString,
    series_json: QString,
    stats_json: QString,
    selected_json: QString,
    site_json: QString,
    site_stats_json: QString,
    site_bar_json: QString,
    box_json: QString,
    distribution_json: QString,
    yield_json: QString,
    summary_json: QString,
    bin_stats_json: QString,
    lot_json: QString,
    active_item: i32,
    row_count: i32,
    marked_count: i32,
    active_marked_count: i32,
}

struct ViewData {
    snapshot: Snapshot,
    xs: Vec<f64>,
    ys: Vec<f64>,
    xmin: f64,
    xmax: f64,
    ymin: f64,
    ymax: f64,
    point_rows: Vec<usize>,
    point_datasets: Vec<DatasetId>,
    // Recomputed from the current scope and selection; consumed by tests and
    // kept on the view so callers do not need to re-run the projection.
    #[allow(dead_code)]
    marked_x: Vec<usize>,
}

/// Dataset-qualified point reference sent from the Site chart.
#[derive(serde::Deserialize)]
struct PointRef {
    dataset: u64,
    row: usize,
}

/// Replace the selection with the valid points from a JSON payload. Invalid
/// JSON leaves the current selection untouched and returns 0.
fn apply_select_points(
    state: &AppState,
    selected: &mut Vec<(u64, usize)>,
    json_text: &str,
) -> usize {
    let Ok(points) = serde_json::from_str::<Vec<PointRef>>(json_text) else {
        return 0;
    };
    let mut kept = Vec::new();
    for point in points {
        let id = DatasetId(point.dataset);
        if !state.datasets.contains(&id) {
            continue;
        }
        let Some(dataset) = state.catalog.get(id) else {
            continue;
        };
        if point.row >= dataset.n_rows() {
            continue;
        }
        kept.push((point.dataset, point.row));
    }
    let count = kept.len();
    *selected = kept;
    count
}

/// Merged Site payload for the resolved chart scope.
fn site_payload(
    state: &AppState,
    scope: &[DatasetId],
    selected_points: &[(u64, usize)],
) -> serde_json::Value {
    let Some(item) = state.active_item else {
        return json!({
            "sites": [],
            "lower": null,
            "upper": null,
            "stats": { "mean": null, "std": null, "count": 0 },
        });
    };
    let marked_set: std::collections::HashSet<(u64, usize)> =
        selected_points.iter().copied().collect();
    let mut merged: std::collections::BTreeMap<i32, Vec<(f64, usize, u64, bool)>> =
        std::collections::BTreeMap::new();
    for dataset_id in scope {
        let Ok(QueryResult::SiteSeries(series)) = state.engine.execute(&Query::SiteSeries {
            dataset: *dataset_id,
            item: Some(item),
            filter: state.filter,
        }) else {
            continue;
        };
        for site_id in &series.sites {
            let values = series
                .site_values
                .get(site_id)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let rows = series
                .site_rows
                .get(site_id)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let entry = merged.entry(*site_id).or_default();
            for (index, value) in values.iter().enumerate() {
                if !value.is_finite() {
                    continue;
                }
                let row = rows.get(index).copied().unwrap_or(index);
                entry.push((
                    *value,
                    row,
                    dataset_id.0,
                    marked_set.contains(&(dataset_id.0, row)),
                ));
            }
        }
    }
    let mut all_values = Vec::new();
    let mut sites = Vec::new();
    for (site_id, points) in &merged {
        let values: Vec<f64> = points.iter().map(|point| point.0).collect();
        let rows: Vec<usize> = points.iter().map(|point| point.1).collect();
        let datasets: Vec<u64> = points.iter().map(|point| point.2).collect();
        let marked: Vec<bool> = points.iter().map(|point| point.3).collect();
        all_values.extend(values.iter().copied());
        sites.push(json!({
            "id": site_id,
            "count": values.len(),
            "values": values,
            "rows": rows,
            "datasets": datasets,
            "marked": marked,
        }));
    }
    let (lower, upper) = scope_limits(state, scope, item);
    let stats = ft_stats::compute_stats_for_values(&all_values);
    json!({
        "sites": sites,
        "lower": lower,
        "upper": upper,
        "stats": {
            "mean": stats.mean,
            "std": stats.std,
            "count": stats.total_count,
        },
    })
}

/// Per-file Site summary for the active test item, consumed by the Site bar
/// chart.
///
/// Fail is decided by the item's own spec limits inside each file, so the
/// payload deliberately ignores `state.filter`: a `pass` filter would shrink
/// the denominator of the Fail ratio. Marks are dataset-qualified so every
/// file reports the points marked within it.
fn site_bar_payload(
    state: &AppState,
    scope: &[DatasetId],
    selected_points: &[(u64, usize)],
) -> serde_json::Value {
    let Some(item) = state.active_item else {
        return json!({ "item": 0, "itemName": "", "datasets": [] });
    };
    let marked_set: std::collections::HashSet<(u64, usize)> =
        selected_points.iter().copied().collect();
    let item_name = scope_item_name(state, scope, item);

    let mut datasets = Vec::new();
    for dataset_id in scope {
        let Some(dataset) = state.catalog.get(*dataset_id) else {
            continue;
        };
        let is_active = state.active_dataset == Some(*dataset_id);
        let entry = match state.engine.execute(&Query::SiteSeries {
            dataset: *dataset_id,
            item: Some(item),
            filter: Filter::All,
        }) {
            Ok(QueryResult::SiteSeries(series)) => {
                let lower = series.lower_limit;
                let upper = series.upper_limit;
                let has_limits = lower.is_some() || upper.is_some();
                let mut total = 0usize;
                let mut fail = 0usize;
                let mut sites = Vec::new();
                for site_id in &series.sites {
                    let values = series
                        .site_values
                        .get(site_id)
                        .map(Vec::as_slice)
                        .unwrap_or(&[]);
                    let rows = series
                        .site_rows
                        .get(site_id)
                        .map(Vec::as_slice)
                        .unwrap_or(&[]);
                    let mut site_total = 0usize;
                    let mut site_fail = 0usize;
                    let mut site_marked = 0usize;
                    let mut site_marked_fail = 0usize;
                    for (index, value) in values.iter().enumerate() {
                        if !value.is_finite() {
                            continue;
                        }
                        let is_fail = lower.is_some_and(|limit| *value < limit)
                            || upper.is_some_and(|limit| *value > limit);
                        let row = rows.get(index).copied().unwrap_or(index);
                        let marked = marked_set.contains(&(dataset_id.0, row));
                        site_total += 1;
                        if marked {
                            site_marked += 1;
                            if is_fail {
                                site_marked_fail += 1;
                            }
                        }
                        if is_fail {
                            site_fail += 1;
                        }
                    }
                    total += site_total;
                    fail += site_fail;
                    sites.push(json!({
                        "id": site_id,
                        "total": site_total,
                        "fail": site_fail,
                        "marked": site_marked,
                        "markedFail": site_marked_fail,
                    }));
                }
                json!({
                    "id": dataset_id.0,
                    "file": dataset.name.clone(),
                    "active": is_active,
                    "total": total,
                    "fail": fail,
                    "hasLimits": has_limits,
                    "sites": sites,
                })
            }
            _ => json!({
                "id": dataset_id.0,
                "file": dataset.name.clone(),
                "active": is_active,
                "total": 0,
                "fail": 0,
                "hasLimits": false,
                "sites": [],
            }),
        };
        datasets.push(entry);
    }

    json!({ "item": item.0, "itemName": item_name, "datasets": datasets })
}

/// Build one box (five-number summary + Tukey outliers) from (value, row, dataset) triples.
fn box_from_values(
    label: &str,
    values: &[(f64, usize, u64)],
    lower: Option<f64>,
    upper: Option<f64>,
    dataset_label: Option<&str>,
    id: u64,
    site: Option<i32>,
) -> serde_json::Value {
    let mut sorted: Vec<f64> = values
        .iter()
        .map(|(v, _, _)| *v)
        .filter(|v| v.is_finite())
        .collect();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    if sorted.is_empty() {
        return json!({
            "label": label, "dataset": dataset_label, "id": id, "site": site, "count": 0,
            "min": null, "q1": null, "median": null, "q3": null, "max": null,
            "whislo": null, "whishi": null,
            "outliers": [], "lower": lower, "upper": upper,
        });
    }
    let q1 = ft_stats::percentile(&sorted, 25.0);
    let median = ft_stats::percentile(&sorted, 50.0);
    let q3 = ft_stats::percentile(&sorted, 75.0);
    let iqr = q3 - q1;
    let low_fence = q1 - 1.5 * iqr;
    let high_fence = q3 + 1.5 * iqr;
    let mut outliers = Vec::new();
    for (value, row, dataset) in values {
        if !value.is_finite() {
            continue;
        }
        if *value < low_fence || *value > high_fence {
            outliers.push(json!({ "value": value, "row": row, "dataset": dataset }));
        }
    }
    // Whiskers stop at the most extreme value still inside the Tukey fences.
    let whislo = sorted
        .iter()
        .copied()
        .find(|v| *v >= low_fence)
        .unwrap_or(sorted[0]);
    let whishi = sorted
        .iter()
        .copied()
        .rev()
        .find(|v| *v <= high_fence)
        .unwrap_or(sorted[sorted.len() - 1]);
    json!({
        "label": label,
        "dataset": dataset_label,
        "id": id,
        "site": site,
        "count": sorted.len(),
        "min": sorted[0],
        "q1": q1,
        "median": median,
        "q3": q3,
        "max": sorted[sorted.len() - 1],
        "whislo": whislo,
        "whishi": whishi,
        "lower": lower,
        "upper": upper,
        "outliers": outliers,
    })
}

/// Box-plot payload: precomputed boxes grouped by file and by site.
///
/// Uses `Filter::All` (like `site_bar_payload`) so box statistics reflect all
/// rows. Site grouping uses the real per-row site from `SiteSeriesDto` — NOT
/// `GroupBy::Site`, which actually groups by tester (en_number).
fn box_payload(
    state: &AppState,
    scope: &[DatasetId],
    _selected_points: &[(u64, usize)],
) -> serde_json::Value {
    let Some(item) = state.active_item else {
        return json!({ "item": 0, "itemName": "", "lower": null, "upper": null, "byFile": [], "bySite": [] });
    };
    let item_name = scope_item_name(state, scope, item);

    struct FileBoxData {
        id: u64,
        name: String,
        lower: Option<f64>,
        upper: Option<f64>,
        values: Vec<(f64, usize, u64)>,
    }
    // (value, original row, dataset id) triples, collected per file and per site.
    let mut by_file: Vec<FileBoxData> = Vec::new();
    let mut by_site: std::collections::BTreeMap<i32, Vec<(f64, usize, u64)>> =
        std::collections::BTreeMap::new();
    let (scope_lower, scope_upper) = scope_limits(state, scope, item);

    for dataset_id in scope {
        let Some(dataset) = state.catalog.get(*dataset_id) else {
            continue;
        };
        let Ok(QueryResult::SiteSeries(series)) = state.engine.execute(&Query::SiteSeries {
            dataset: *dataset_id,
            item: Some(item),
            filter: Filter::All,
        }) else {
            continue;
        };
        let mut file_values = Vec::new();
        for site_id in &series.sites {
            let values = series
                .site_values
                .get(site_id)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let rows = series
                .site_rows
                .get(site_id)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            for (index, value) in values.iter().enumerate() {
                if !value.is_finite() {
                    continue;
                }
                let row = rows.get(index).copied().unwrap_or(index);
                let triple = (*value, row, dataset_id.0);
                file_values.push(triple);
                by_site.entry(*site_id).or_default().push(triple);
            }
        }
        by_file.push(FileBoxData {
            id: dataset_id.0,
            name: dataset.name.clone(),
            lower: series.lower_limit,
            upper: series.upper_limit,
            values: file_values,
        });
    }

    let by_file_json: Vec<_> = by_file
        .iter()
        .map(|entry| {
            box_from_values(
                &entry.name,
                &entry.values,
                entry.lower,
                entry.upper,
                Some(entry.name.as_str()),
                entry.id,
                None,
            )
        })
        .collect();
    let by_site_json: Vec<_> = by_site
        .iter()
        .map(|(site_id, values)| {
            box_from_values(
                &format!("S{}", site_id),
                values,
                scope_lower,
                scope_upper,
                None,
                0,
                Some(*site_id),
            )
        })
        .collect();

    json!({
        "item": item.0,
        "itemName": item_name,
        "lower": scope_lower,
        "upper": scope_upper,
        "byFile": by_file_json,
        "bySite": by_site_json,
    })
}

/// Project `AppState` into JSON payloads and hit-test caches. This is pure with
/// respect to the Qt object, so a loader thread can build the next snapshot
/// before handing it to the GUI thread.
/// Return "" when two datasets have the same test-item names in the same order,
/// "count" when the number of items differs, or "items" when names/order differ.
/// SPEC (limits) is intentionally ignored: each report carries its own limits.
fn dataset_compat(base: &[String], other: &[String]) -> &'static str {
    if base.len() != other.len() {
        return "count";
    }
    for (a, b) in base.iter().zip(other.iter()) {
        if a != b {
            return "items";
        }
    }
    ""
}

fn parse_id_list(text: &str) -> Vec<DatasetId> {
    text.split(',')
        .filter_map(|part| part.trim().parse::<u64>().ok())
        .map(DatasetId)
        .collect()
}

fn scopes_json(state: &AppState) -> serde_json::Value {
    let mut charts = serde_json::Map::new();
    for key in ["site", "histogram", "yield"] {
        let scope = state.chart_scope(key);
        let effective = state.scope_for_chart(key);
        charts.insert(
            key.to_string(),
            json!({
                "mode": scope.mode,
                "datasets": scope.datasets.iter().map(|id| id.0).collect::<Vec<_>>(),
                "effective": effective.iter().map(|id| id.0).collect::<Vec<_>>(),
            }),
        );
    }
    json!({
        "global": state.dataset_scope.iter().map(|id| id.0).collect::<Vec<_>>(),
        "charts": charts,
    })
}

/// Shared spec-limit fallback for merged charts:
/// 1. the active dataset when it is in scope and has this item with a limit,
/// 2. the first scoped dataset with this item and at least one limit,
/// 3. no limits.
fn scope_item_name(state: &AppState, scope: &[DatasetId], item: ItemId) -> String {
    if let Some(dataset) = state.current_dataset() {
        if let Some(info) = dataset
            .test_items
            .iter()
            .find(|info| info.item_number == item.0)
        {
            return info.name.clone();
        }
    }
    for dataset_id in scope {
        if let Some(dataset) = state.catalog.get(*dataset_id) {
            if let Some(info) = dataset
                .test_items
                .iter()
                .find(|info| info.item_number == item.0)
            {
                return info.name.clone();
            }
        }
    }
    state
        .series
        .as_ref()
        .map(|series| series.test_name.clone())
        .unwrap_or_default()
}

fn scope_limits(state: &AppState, scope: &[DatasetId], item: ItemId) -> (Option<f64>, Option<f64>) {
    let mut candidates: Vec<DatasetId> = Vec::new();
    if let Some(active) = state.active_dataset {
        if scope.contains(&active) {
            candidates.push(active);
        }
    }
    for id in scope {
        if !candidates.contains(id) {
            candidates.push(*id);
        }
    }
    for id in candidates {
        let Some(dataset) = state.catalog.get(id) else {
            continue;
        };
        let Some(info) = dataset
            .test_items
            .iter()
            .find(|info| info.item_number == item.0)
        else {
            continue;
        };
        if info.lower_limit.is_some() || info.upper_limit.is_some() {
            return (info.lower_limit, info.upper_limit);
        }
    }
    (None, None)
}

/// Histogram payload merged over the resolved chart scope.
fn distribution_payload(state: &AppState, scope: &[DatasetId]) -> serde_json::Value {
    let Some(item) = state.active_item else {
        return json!({});
    };
    let mut values = Vec::new();
    let mut name = String::new();
    let mut unit = None;
    let mut any = false;
    let mut files: Vec<(String, Vec<f64>)> = Vec::new();
    for dataset_id in scope {
        let Ok(QueryResult::Distribution(distribution)) =
            state.engine.execute(&Query::Distribution {
                dataset: *dataset_id,
                item,
                iqr_k: if state.iqr_filter { Some(1.5) } else { None },
            })
        else {
            continue;
        };
        if !any {
            any = true;
            name = distribution.test_name;
            unit = distribution.unit;
        }
        if let Some(dataset) = state.catalog.get(*dataset_id) {
            if distribution.values.iter().any(|value| value.is_finite()) {
                files.push((dataset.name.clone(), distribution.values.clone()));
            }
        }
        values.extend(distribution.values);
    }
    if !any {
        return json!({});
    }
    let (lower, upper) = scope_limits(state, scope, item);
    let stats = ft_stats::compute_stats_for_values(&values);
    let bins = ft_stats::compute_bins(&values, 10, 150).max(1);
    let (edges, counts) = histogram(&values, bins);
    let series: Vec<serde_json::Value> = if scope.len() > 1 {
        files
            .iter()
            .map(|(file, file_values)| {
                json!({
                    "file": file,
                    "counts": histogram_counts_with_edges(file_values, &edges),
                })
            })
            .collect()
    } else {
        Vec::new()
    };
    json!({
        "name": name,
        "unit": unit,
        "lower": lower,
        "upper": upper,
        "mean": stats.mean,
        "std": stats.std,
        "count": stats.total_count,
        "edges": edges,
        "counts": counts,
        "series": series,
    })
}

/// Overall cumulative yield concatenated over the resolved chart scope.
fn yield_payload(state: &AppState, scope: &[DatasetId]) -> serde_json::Value {
    let Some(item) = state.active_item else {
        return json!({
            "groupBy": state.group_by.label(),
            "values": [],
            "series": [],
        });
    };
    let values = match state.engine.execute(&Query::YieldTrendMulti {
        datasets: scope.to_vec(),
        item,
    }) {
        Ok(QueryResult::YieldTrend(values)) => values,
        _ => Vec::new(),
    };
    let mut series = Vec::new();
    if state.chart_scope("yield").mode == ScopeMode::Custom && scope.len() > 1 {
        for dataset_id in scope {
            let Some(dataset) = state.catalog.get(*dataset_id) else {
                continue;
            };
            let Ok(QueryResult::YieldTrend(file_values)) =
                state.engine.execute(&Query::YieldTrend {
                    dataset: *dataset_id,
                    item,
                })
            else {
                continue;
            };
            if file_values.is_empty() {
                continue;
            }
            series.push(json!({
                "file": dataset.name.clone(),
                "values": file_values,
            }));
        }
    }
    json!({
        "groupBy": state.group_by.label(),
        "values": values,
        "series": series,
    })
}

fn compute_view(state: &AppState, selected_points: &[(u64, usize)]) -> ViewData {
    // Consistency baseline: active dataset's test-item names. Files that differ
    // (count/order/names) are flagged so the user can drop them before comparing.
    let base_names: Vec<String> = state
        .active_dataset
        .and_then(|id| state.catalog.get(id))
        .map(|dataset| {
            dataset
                .test_items
                .iter()
                .map(|item| item.name.clone())
                .collect()
        })
        .unwrap_or_default();

    let mut datasets = Vec::new();
    for id in &state.datasets {
        if let Some(dataset) = state.catalog.get(*id) {
            let names: Vec<String> = dataset
                .test_items
                .iter()
                .map(|item| item.name.clone())
                .collect();
            let is_active = state.active_dataset == Some(*id);
            let mismatch = if is_active || base_names.is_empty() {
                ""
            } else {
                dataset_compat(&base_names, &names)
            };
            datasets.push(json!({
                "id": id.0,
                "name": dataset.name.clone(),
                "path": dataset.source_path.to_string_lossy().to_string(),
                "rows": dataset.n_rows(),
                "active": is_active,
                "inScope": state.dataset_scope.contains(id),
                "compatible": mismatch.is_empty(),
                "mismatch": mismatch,
            }));
        }
    }
    let datasets_json = qjson(&datasets);

    let items: Vec<_> = state
        .test_items
        .iter()
        .map(|item| {
            json!({
                "number": item.item_number,
                "name": &item.name,
                "lower": item.lower_limit,
                "upper": item.upper_limit,
                "unit": &item.unit,
            })
        })
        .collect();
    let items_json = qjson(&items);
    let active_item = state.active_item.map(|item| item.0 as i32).unwrap_or(0);
    let row_count = state
        .current_dataset()
        .map(|dataset| dataset.n_rows() as i32)
        .unwrap_or(0);

    let mut xs = Vec::new();
    let mut ys = Vec::new();
    let mut name = String::new();
    let mut unit = None;
    let mut chart_series = Vec::new();
    let mut x_offset = 0.0f64;
    let mut point_rows = Vec::new();
    let mut point_datasets = Vec::new();
    let mut marked_x = Vec::new();

    let selected_set: std::collections::HashSet<(u64, usize)> =
        selected_points.iter().copied().collect();
    let scatter_scope = state.scope_for_chart("scatter");
    let (lower, upper) = if let Some(item) = state.active_item {
        let limits = scope_limits(state, &scatter_scope, item);
        for dataset_id in &scatter_scope {
            let Some(dataset) = state.catalog.get(*dataset_id) else {
                continue;
            };
            let Ok(result) = state.engine.execute(&Query::TestItemSeries {
                dataset: *dataset_id,
                item,
                filter: state.filter,
            }) else {
                continue;
            };
            let QueryResult::TestItemSeries(series) = result else {
                continue;
            };
            if name.is_empty() {
                name = series.test_name.clone();
                unit = series.unit.clone();
            }
            let mut local_x = Vec::new();
            let mut local_y = Vec::new();
            let mut local_pass = Vec::new();
            for (index, value) in series.values.iter().enumerate() {
                let Some(value) = value else { continue };
                let x = series.x[index] + x_offset;
                local_x.push(x);
                local_y.push(*value);
                local_pass.push(ft_io::value::is_pass_token(
                    series.results.get(index).map(String::as_str).unwrap_or(""),
                ));
                let row = series.x[index] as usize;
                point_rows.push(row);
                point_datasets.push(*dataset_id);
                if selected_set.contains(&(dataset_id.0, row)) {
                    marked_x.push(x as usize);
                }
            }
            let local_outlier = outlier_flags(&local_y, limits.0, limits.1);
            xs.extend(local_x.iter().copied());
            ys.extend(local_y.iter().copied());
            chart_series.push(json!({
                "name": dataset.name.clone(),
                "datasetId": dataset_id.0,
                "x": &local_x,
                "y": &local_y,
                "pass": &local_pass,
                "outlier": &local_outlier,
            }));
            // Offset by the dataset's total row count, not the filtered point
            // count: series.x keeps original row indices, so a filtered view
            // would otherwise overlap the next dataset's x block.
            x_offset += dataset.n_rows() as f64;
        }
        limits
    } else {
        (None, None)
    };

    let (xmin, xmax) = span(&xs);
    let (mut ymin, mut ymax) = span(&ys);
    for limit in [lower, upper].into_iter().flatten() {
        ymin = ymin.min(limit);
        ymax = ymax.max(limit);
    }
    let (xmin, xmax) = pad(xmin, xmax);
    let (ymin, ymax) = pad(ymin, ymax);

    let stats = ft_stats::compute_stats_for_values(&ys);

    // Point payload lives only once, under `series[]`; the old top-level
    // x/y/pass/outlier copies doubled parse and transfer cost.
    let series_json = qjson(&json!({
        "name": name,
        "unit": unit,
        "series": chart_series,
        "xmin": xmin,
        "xmax": xmax,
        "ymin": ymin,
        "ymax": ymax,
        "lower": lower,
        "upper": upper,
        "mean": stats.mean,
    }));

    let stats_json = qjson(&json!({
        "mean": stats.mean,
        "std": stats.std,
        "count": stats.total_count,
    }));

    let selected_json = qjson(&marked_x);
    // Only rows the user explicitly banded count as marked, so
    // `Selection::All` does not light up the whole chart.
    let marked_count = marked_x.len() as i32;

    let active_dataset_id = state.active_dataset.map(|id| id.0);
    let active_marked_rows: std::collections::HashSet<usize> = selected_points
        .iter()
        .filter(|(dataset, _)| Some(*dataset) == active_dataset_id)
        .map(|(_, row)| *row)
        .collect();
    let active_marked_count = active_marked_rows.len() as i32;
    let site_scope = state.scope_for_chart("site");
    let site = site_payload(state, &site_scope, selected_points);
    let site_stats_json = qjson(&site["stats"]);
    let site_json = qjson(&site);

    let distribution_json = qjson(&distribution_payload(
        state,
        &state.scope_for_chart("histogram"),
    ));

    let yield_json = qjson(&yield_payload(state, &state.scope_for_chart("yield")));

    let summary_json = qjson(
        &state
            .file_summary
            .iter()
            .map(|row| {
                json!({
                    "file": row.filename,
                    "device": row.device_name,
                    "lot": row.lot_no,
                    "date": row.date,
                    "total": row.total_parts,
                    "pass": row.pass_parts,
                    "yield": row.pass_rate,
                    "items": row.test_items_count,
                })
            })
            .collect::<Vec<_>>(),
    );

    let bin_stats_json = qjson(
        &state
            .bin_stats
            .iter()
            .map(|row| {
                json!({
                    "file": row.filename,
                    "hard": fmt_bins(&row.hard_bin),
                    "soft": fmt_bins(&row.soft_bin),
                    "total": row.total_results,
                })
            })
            .collect::<Vec<_>>(),
    );

    let lot_json = qjson(&lot_payload(state));

    ViewData {
        snapshot: Snapshot {
            status: QString::from(state.status.as_str()),
            datasets_json,
            scopes_json: qjson(&scopes_json(state)),
            items_json,
            series_json,
            stats_json,
            selected_json,
            site_json,
            site_stats_json,
            site_bar_json: qjson(&site_bar_payload(
                state,
                &state.scope_for_chart("sitebar"),
                selected_points,
            )),
            box_json: qjson(&box_payload(
                state,
                &state.scope_for_chart("box"),
                selected_points,
            )),
            distribution_json,
            yield_json,
            summary_json,
            bin_stats_json,
            lot_json,
            active_item,
            row_count,
            marked_count,
            active_marked_count,
        },
        xs,
        ys,
        xmin,
        xmax,
        ymin,
        ymax,
        point_rows,
        point_datasets,
        marked_x,
    }
}

impl BackendRust {
    fn rebuild(&mut self) -> Snapshot {
        let view = compute_view(&self.state, &self.selected_points);
        let ViewData {
            snapshot,
            xs,
            ys,
            xmin,
            xmax,
            ymin,
            ymax,
            point_rows,
            point_datasets,
            marked_x: _,
        } = view;
        self.xs = xs;
        self.ys = ys;
        self.xmin = xmin;
        self.xmax = xmax;
        self.ymin = ymin;
        self.ymax = ymax;
        if self.viewport.is_none() {
            self.viewport = Some((xmin, xmax, ymin, ymax));
        }
        self.point_rows = point_rows;
        self.point_datasets = point_datasets;
        snapshot
    }

    fn set_selection(&mut self, points: Vec<(u64, usize)>) {
        self.selected_points = points;
        let Some(dataset) = self.state.active_dataset else {
            return;
        };
        let total = self
            .state
            .current_dataset()
            .map(|d| d.n_rows())
            .unwrap_or(0);
        let active_rows: Vec<usize> = self
            .selected_points
            .iter()
            .filter(|(id, _)| *id == dataset.0)
            .map(|(_, row)| *row)
            .collect();
        let selection = if active_rows.is_empty() {
            Selection::None
        } else {
            let mut set = RowSet::new(total);
            for row in &active_rows {
                set.insert(*row);
            }
            Selection::Rows(set)
        };
        self.state.dispatch(Command::Select { dataset, selection });
    }
}

fn local_paths(text: &str) -> Vec<String> {
    text.split('\n')
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() {
                return None;
            }
            let direct = std::path::Path::new(line);
            if direct.exists() {
                return Some(line.to_string());
            }
            QUrl::from(line)
                .to_local_file()
                .map(|path| path.to_string())
        })
        .collect()
}

fn qjson(value: &impl serde::Serialize) -> QString {
    QString::from(
        serde_json::to_string(value)
            .unwrap_or_else(|_| "null".into())
            .as_str(),
    )
}

fn summarize_notes(notes: &str) -> String {
    let single = notes.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out: String = single.chars().take(160).collect();
    if single.chars().count() > 160 {
        out.push('…');
    }
    out
}

fn fmt_bins(bins: &std::collections::BTreeMap<i32, usize>) -> String {
    bins.iter()
        .map(|(bin, count)| format!("{bin}:{count}"))
        .collect::<Vec<_>>()
        .join("  ")
}

/// Lot bin detail entries sorted by bin number, with share as a percentage of
/// that bin class's total count (0 when the total is 0).
fn bin_entries(bins: &std::collections::BTreeMap<i32, usize>) -> Vec<serde_json::Value> {
    let total: usize = bins.values().sum();
    bins.iter()
        .map(|(bin, count)| {
            let share = if total == 0 {
                0.0
            } else {
                *count as f64 / total as f64 * 100.0
            };
            json!({
                "bin": bin,
                "count": count,
                "share": share,
            })
        })
        .collect()
}

/// Lot summary payload; rows keep the legacy `hard`/`soft` strings alongside
/// structured `hardBins`/`softBins` arrays for the expandable table detail.
fn lot_payload(state: &AppState) -> serde_json::Value {
    match &state.lot_summary {
        Some(lot) => json!({
            "groupBy": lot.group_by.label(),
            "rows": lot
                .rows
                .iter()
                .map(|row| json!({
                    "file": row.filename,
                    "lot": row.lot_no,
                    "device": row.device_name,
                    "date": row.date,
                    "total": row.total_parts,
                    "pass": row.pass_parts,
                    "fail": row.fail_parts,
                    "yield": row.yield_rate,
                    "hard": fmt_bins(&row.hard_bin),
                    "soft": fmt_bins(&row.soft_bin),
                    "hardBins": bin_entries(&row.hard_bin),
                    "softBins": bin_entries(&row.soft_bin),
                }))
                .collect::<Vec<_>>(),
        }),
        None => json!({}),
    }
}

/// Per-file bin counts over an existing shared edge list, matching the bin
/// assignment rule used by `histogram`.
fn histogram_counts_with_edges(values: &[f64], edges: &[f64]) -> Vec<usize> {
    if edges.len() < 2 {
        return Vec::new();
    }
    if edges.len() == 2 {
        let finite = values.iter().filter(|value| value.is_finite()).count();
        return vec![finite];
    }
    let mut counts = vec![0usize; edges.len() - 1];
    let width = edges[1] - edges[0];
    if !width.is_finite() || width <= 0.0 {
        return counts;
    }
    for value in values {
        if !value.is_finite() {
            continue;
        }
        let index = (((value - edges[0]) / width) as usize).min(edges.len() - 2);
        counts[index] += 1;
    }
    counts
}

fn outlier_flags(values: &[f64], lower: Option<f64>, upper: Option<f64>) -> Vec<bool> {
    if lower.is_some() || upper.is_some() {
        return values
            .iter()
            .map(|value| {
                lower.is_some_and(|limit| *value < limit)
                    || upper.is_some_and(|limit| *value > limit)
            })
            .collect();
    }
    let mut sorted: Vec<f64> = values.iter().copied().filter(|v| v.is_finite()).collect();
    if sorted.len() < 4 {
        return vec![false; values.len()];
    }
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let percentile = |p: f64| {
        let position = (sorted.len() - 1) as f64 * p;
        let low = position.floor() as usize;
        let high = position.ceil() as usize;
        let fraction = position - low as f64;
        sorted[low] + (sorted[high] - sorted[low]) * fraction
    };
    let q1 = percentile(0.25);
    let q3 = percentile(0.75);
    let iqr = q3 - q1;
    if iqr <= 0.0 {
        return vec![false; values.len()];
    }
    let low = q1 - 1.5 * iqr;
    let high = q3 + 1.5 * iqr;
    values
        .iter()
        .map(|value| *value < low || *value > high)
        .collect()
}

/// Fixed-width histogram over the finite values; the last bin absorbs the max.
fn histogram(values: &[f64], bins: usize) -> (Vec<f64>, Vec<usize>) {
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for value in values {
        if value.is_finite() {
            min = min.min(*value);
            max = max.max(*value);
        }
    }
    if !min.is_finite() || !max.is_finite() || bins == 0 {
        return (Vec::new(), Vec::new());
    }
    if (max - min).abs() < f64::EPSILON {
        let finite = values.iter().filter(|value| value.is_finite()).count();
        return (vec![min, max], vec![finite]);
    }
    let width = (max - min) / bins as f64;
    let edges = (0..=bins)
        .map(|index| min + width * index as f64)
        .collect::<Vec<_>>();
    let mut counts = vec![0usize; bins];
    for value in values {
        if !value.is_finite() {
            continue;
        }
        let index = (((value - min) / width) as usize).min(bins - 1);
        counts[index] += 1;
    }
    (edges, counts)
}

fn span(values: &[f64]) -> (f64, f64) {
    if values.is_empty() {
        return (0.0, 1.0);
    }
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for value in values {
        if value.is_finite() {
            min = min.min(*value);
            max = max.max(*value);
        }
    }
    if !min.is_finite() || !max.is_finite() {
        (0.0, 1.0)
    } else {
        (min, max)
    }
}

fn pad(min: f64, max: f64) -> (f64, f64) {
    if (max - min).abs() < f64::EPSILON {
        let delta = if min.abs() > 1.0 {
            min.abs() * 0.05
        } else {
            1.0
        };
        return (min - delta, max + delta);
    }
    let margin = (max - min) * 0.06;
    (min - margin, max + margin)
}

fn to_pixel_x(value: f64, xmin: f64, xmax: f64, rx: f64, rw: f64) -> f64 {
    rx + (value - xmin) / (xmax - xmin) * rw
}

fn to_pixel_y(value: f64, ymin: f64, ymax: f64, ry: f64, rh: f64) -> f64 {
    ry + rh - (value - ymin) / (ymax - ymin) * rh
}

fn summarize_rejected(rejected: &[String]) -> String {
    const LIMIT: usize = 4;
    if rejected.len() <= LIMIT {
        format!("{} 项：{}", rejected.len(), rejected.join("、"))
    } else {
        format!("{} 项：{} 等", rejected.len(), rejected[..LIMIT].join("、"))
    }
}

fn import_into_state<F>(
    state: &mut AppState,
    import_dirs: &mut Vec<std::path::PathBuf>,
    paths: &[String],
    mut on_progress: F,
) where
    F: FnMut(usize, usize, &str),
{
    let imported = ft_io::imports::collect_import_paths(paths);
    let accepted: Vec<String> = imported
        .accepted
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect();
    let rejected = imported.rejected;
    import_dirs.extend(imported.temp_dirs);
    if accepted.is_empty() {
        state.status = if rejected.is_empty() {
            "没有可导入的测试 log".to_string()
        } else {
            format!(
                "没有可导入的测试 log；已过滤 {}",
                summarize_rejected(&rejected)
            )
        };
        return;
    }
    let _ = state.append_files_with_progress_events(&accepted, |done, total, name, finished| {
        // Forward each file start plus the final completion; intermediate
        // completion events are redundant once the next start arrives.
        if !finished || done == total {
            on_progress(done, total, name);
        }
    });
    if !rejected.is_empty() {
        state
            .status
            .push_str(&format!("；已过滤 {}", summarize_rejected(&rejected)));
    }
}

impl qobject::Backend {
    /// Load reports on a worker thread, then install the finished snapshot on
    /// the Qt thread. The returned status is the immediate "loading" message;
    /// `status`/`loading`/`loadProgress` notify QML when the batch completes.
    fn open_paths(mut self: Pin<&mut Self>, urls: &QString) -> QString {
        if *self.as_ref().loading() {
            return self.as_ref().status().clone();
        }
        let paths = local_paths(&urls.to_string());
        if paths.is_empty() {
            self.as_mut()
                .set_status(QString::from("没有可用的本地文件"));
            return self.as_ref().status().clone();
        }
        let qt_thread = self.qt_thread();
        let (state, import_dirs) = {
            let backend = self.as_mut().rust_mut().get_mut();
            backend.selected_points.clear();
            backend.loading = true;
            backend.load_progress = 0.0;
            (
                std::mem::replace(&mut backend.state, AppState::new()),
                std::mem::take(&mut backend.import_dirs),
            )
        };
        self.as_mut().set_loading(true);
        self.as_mut().set_load_progress(0.0);
        self.as_mut().set_status(QString::from("正在准备导入…"));

        let prepare_thread = qt_thread.clone();
        let progress_thread = qt_thread.clone();
        let spawn = std::thread::Builder::new()
            .name("ft-load".into())
            .spawn(move || {
                let _ = prepare_thread.queue(|mut backend| {
                    backend
                        .as_mut()
                        .set_status(QString::from("正在扫描并解压导入文件…"));
                });
                let mut state = state;
                let mut import_dirs = import_dirs;
                import_into_state(&mut state, &mut import_dirs, &paths, |done, total, name| {
                    let progress = if total > 0 {
                        done as f64 / total as f64
                    } else {
                        1.0
                    };
                    let current = if done < total { done + 1 } else { total };
                    let status = format!("正在加载 {current}/{total}：{name}");
                    let _ = progress_thread.queue(move |mut backend| {
                        backend.as_mut().set_load_progress(progress);
                        backend.as_mut().set_status(QString::from(status.as_str()));
                    });
                });
                let view = compute_view(&state, &[]);
                let _ = qt_thread.queue(move |mut backend| {
                    backend.as_mut().apply_loaded(state, view, import_dirs);
                });
            });
        if spawn.is_err() {
            let backend = self.as_mut().rust_mut().get_mut();
            backend.loading = false;
            backend.load_progress = 0.0;
            self.as_mut()
                .set_status(QString::from("加载失败：无法启动后台加载线程"));
            self.as_mut().set_loading(false);
            self.as_mut().set_load_progress(0.0);
        }
        self.as_ref().status().clone()
    }

    fn apply_loaded(
        mut self: Pin<&mut Self>,
        state: AppState,
        view: ViewData,
        import_dirs: Vec<std::path::PathBuf>,
    ) {
        let ViewData {
            snapshot,
            xs,
            ys,
            xmin,
            xmax,
            ymin,
            ymax,
            point_rows,
            point_datasets,
            marked_x: _,
        } = view;
        {
            let backend = self.as_mut().rust_mut().get_mut();
            backend.state = state;
            backend.import_dirs = import_dirs;
            backend.selected_points.clear();
            backend.xs = xs;
            backend.ys = ys;
            backend.xmin = xmin;
            backend.xmax = xmax;
            backend.ymin = ymin;
            backend.ymax = ymax;
            if backend.viewport.is_none() {
                backend.viewport = Some((xmin, xmax, ymin, ymax));
            }
            backend.point_rows = point_rows;
            backend.point_datasets = point_datasets;
            backend.loading = false;
            backend.load_progress = 1.0;
        }
        self.as_mut().set_status(snapshot.status);
        self.as_mut().set_datasets_json(snapshot.datasets_json);
        self.as_mut().set_scopes_json(snapshot.scopes_json);
        self.as_mut().set_items_json(snapshot.items_json);
        self.as_mut().set_series_json(snapshot.series_json);
        self.as_mut().set_stats_json(snapshot.stats_json);
        self.as_mut().set_selected_json(snapshot.selected_json);
        self.as_mut().set_site_json(snapshot.site_json);
        self.as_mut().set_site_stats_json(snapshot.site_stats_json);
        self.as_mut().set_site_bar_json(snapshot.site_bar_json);
        self.as_mut().set_box_json(snapshot.box_json);
        self.as_mut()
            .set_distribution_json(snapshot.distribution_json);
        self.as_mut().set_yield_json(snapshot.yield_json);
        self.as_mut().set_summary_json(snapshot.summary_json);
        self.as_mut().set_bin_stats_json(snapshot.bin_stats_json);
        self.as_mut().set_lot_json(snapshot.lot_json);
        self.as_mut().set_active_item(snapshot.active_item);
        self.as_mut().set_row_count(snapshot.row_count);
        self.as_mut().set_marked_count(snapshot.marked_count);
        self.as_mut()
            .set_active_marked_count(snapshot.active_marked_count);
        self.as_mut().set_load_progress(1.0);
        self.as_mut().set_loading(false);
    }

    fn remove_dataset(mut self: Pin<&mut Self>, id: u64) {
        if *self.as_ref().loading() {
            return;
        }
        let backend = self.as_mut().rust_mut().get_mut();
        backend.selected_points.clear();
        backend.state.dispatch(Command::RemoveDataset {
            dataset: DatasetId(id),
        });
        self.as_mut().refresh();
    }

    fn clear_datasets(mut self: Pin<&mut Self>) {
        if *self.as_ref().loading() {
            return;
        }
        let backend = self.as_mut().rust_mut().get_mut();
        backend.selected_points.clear();
        backend.state.dispatch(Command::ClearDatasets);
        let dirs = std::mem::take(&mut self.as_mut().rust_mut().get_mut().import_dirs);
        ft_io::imports::cleanup_temp_dirs(&dirs);
        self.as_mut().refresh();
    }

    fn set_active_dataset(mut self: Pin<&mut Self>, id: u64) {
        if *self.as_ref().loading() {
            return;
        }
        let backend = self.as_mut().rust_mut().get_mut();
        // Marks are dataset-qualified, so switching the active file keeps them.
        backend.state.dispatch(Command::SetActiveDataset {
            dataset: DatasetId(id),
        });
        self.as_mut().refresh();
    }

    fn set_dataset_scope(mut self: Pin<&mut Self>, ids: &QString) {
        if *self.as_ref().loading() {
            return;
        }
        let datasets = parse_id_list(&ids.to_string());
        self.as_mut()
            .rust_mut()
            .get_mut()
            .state
            .dispatch(Command::SetDatasetScope { datasets });
        self.as_mut().refresh();
    }

    fn toggle_dataset_scope(mut self: Pin<&mut Self>, id: u64, checked: bool) {
        if *self.as_ref().loading() {
            return;
        }
        self.as_mut()
            .rust_mut()
            .get_mut()
            .state
            .toggle_dataset_scope(DatasetId(id), checked);
        self.as_mut().refresh();
    }

    fn set_chart_scope(mut self: Pin<&mut Self>, chart: &QString, mode: &QString, ids: &QString) {
        if *self.as_ref().loading() {
            return;
        }
        let mode = match mode.to_string().as_str() {
            "current" => ScopeMode::Current,
            "custom" => ScopeMode::Custom,
            _ => ScopeMode::Global,
        };
        let datasets = if mode == ScopeMode::Custom {
            parse_id_list(&ids.to_string())
        } else {
            Vec::new()
        };
        self.as_mut()
            .rust_mut()
            .get_mut()
            .state
            .dispatch(Command::SetChartScope {
                chart: chart.to_string(),
                mode,
                datasets,
            });
        self.as_mut().refresh();
    }

    fn set_chart_scope_datasets(mut self: Pin<&mut Self>, chart: &QString, ids: &QString) {
        if *self.as_ref().loading() {
            return;
        }
        let datasets = parse_id_list(&ids.to_string());
        self.as_mut()
            .rust_mut()
            .get_mut()
            .state
            .dispatch(Command::SetChartScope {
                chart: chart.to_string(),
                mode: ScopeMode::Custom,
                datasets,
            });
        self.as_mut().refresh();
    }

    fn set_viewport(mut self: Pin<&mut Self>, x0: f64, x1: f64, y0: f64, y1: f64) {
        if x1 > x0 && y1 > y0 {
            self.as_mut().rust_mut().get_mut().viewport = Some((x0, x1, y0, y1));
        }
    }

    fn select_rows(mut self: Pin<&mut Self>, rows: &QString) -> i32 {
        if *self.as_ref().loading() {
            return 0;
        }
        let parsed: Vec<usize> = rows
            .to_string()
            .split(',')
            .filter_map(|part| part.trim().parse::<usize>().ok())
            .collect();
        let backend = self.as_mut().rust_mut().get_mut();
        let active = backend.state.active_dataset;
        let mut selected = Vec::new();
        if let Some(dataset) = active {
            for row in &parsed {
                selected.push((dataset.0, *row));
            }
        }
        let count = parsed.len() as i32;
        backend.set_selection(selected);
        self.as_mut().refresh();
        count
    }

    fn select_points(mut self: Pin<&mut Self>, points: &QString) -> i32 {
        if *self.as_ref().loading() {
            return 0;
        }
        let backend = self.as_mut().rust_mut().get_mut();
        let mut selected = std::mem::take(&mut backend.selected_points);
        let count = apply_select_points(&backend.state, &mut selected, &points.to_string()) as i32;
        backend.set_selection(selected);
        self.as_mut().refresh();
        count
    }

    fn select_item(mut self: Pin<&mut Self>, item_number: i32) {
        if *self.as_ref().loading() {
            return;
        }
        if item_number > 0 {
            self.as_mut()
                .rust_mut()
                .get_mut()
                .state
                .set_active_item(ItemId(item_number as u32));
        }
        self.as_mut().refresh();
    }

    fn set_filter(mut self: Pin<&mut Self>, name: &QString) {
        if *self.as_ref().loading() {
            return;
        }
        let filter = match name.to_string().as_str() {
            "pass" => Filter::PassOnly,
            "fail" => Filter::FailOnly,
            "first_fail" => Filter::FirstFail,
            _ => Filter::All,
        };
        self.as_mut().set_filter_name(name.clone());
        self.as_mut().rust_mut().get_mut().state.set_filter(filter);
        self.as_mut().refresh();
    }

    fn set_group_by(mut self: Pin<&mut Self>, name: &QString) {
        if *self.as_ref().loading() {
            return;
        }
        let group = match name.to_string().as_str() {
            "lot" => GroupBy::LotNo,
            "site" => GroupBy::Site,
            "tester" => GroupBy::Tester,
            _ => GroupBy::Filename,
        };
        self.as_mut().set_group_by_name(name.clone());
        self.as_mut().rust_mut().get_mut().state.set_group_by(group);
        self.as_mut().refresh();
    }

    fn hit_test(&self, px: f64, py: f64, rx: f64, ry: f64, rw: f64, rh: f64) -> i32 {
        if rw <= 0.0 || rh <= 0.0 || self.xs.is_empty() {
            return -1;
        }
        let mut best = -1;
        let mut best_distance = 14.0 * 14.0;
        let (vxmin, vxmax, vymin, vymax) = self
            .viewport
            .unwrap_or((self.xmin, self.xmax, self.ymin, self.ymax));
        for (index, (x, y)) in self.xs.iter().zip(self.ys.iter()).enumerate() {
            let dx = to_pixel_x(*x, vxmin, vxmax, rx, rw) - px;
            let dy = to_pixel_y(*y, vymin, vymax, ry, rh) - py;
            let distance = dx * dx + dy * dy;
            if distance < best_distance {
                best_distance = distance;
                best = index as i32;
            }
        }
        best
    }

    #[allow(clippy::too_many_arguments)]
    fn select_rect(
        mut self: Pin<&mut Self>,
        x0: f64,
        y0: f64,
        x1: f64,
        y1: f64,
        rx: f64,
        ry: f64,
        rw: f64,
        rh: f64,
    ) -> i32 {
        if *self.as_ref().loading() || rw <= 0.0 || rh <= 0.0 {
            return 0;
        }
        let (px0, px1) = if x0 <= x1 { (x0, x1) } else { (x1, x0) };
        let (py0, py1) = if y0 <= y1 { (y0, y1) } else { (y1, y0) };
        let backend = self.as_mut().rust_mut().get_mut();
        let mut selected_points = Vec::new();
        let (vxmin, vxmax, vymin, vymax) =
            backend
                .viewport
                .unwrap_or((backend.xmin, backend.xmax, backend.ymin, backend.ymax));
        for (index, (x, y)) in backend.xs.iter().zip(backend.ys.iter()).enumerate() {
            let px = to_pixel_x(*x, vxmin, vxmax, rx, rw);
            let py = to_pixel_y(*y, vymin, vymax, ry, rh);
            if px >= px0 && px <= px1 && py >= py0 && py <= py1 {
                // 标记按数据集限定：框选范围内所有文件的点都记入
                // selected_points，不同文件相同行号不会混用。
                if let (Some(dataset_id), Some(row)) = (
                    backend.point_datasets.get(index),
                    backend.point_rows.get(index),
                ) {
                    selected_points.push((dataset_id.0, *row));
                }
            }
        }
        let count = selected_points.len() as i32;
        backend.set_selection(selected_points);
        self.as_mut().refresh();
        count
    }

    fn clear_selection(mut self: Pin<&mut Self>) {
        if *self.as_ref().loading() {
            return;
        }
        let backend = self.as_mut().rust_mut().get_mut();
        backend.set_selection(Vec::new());
        self.as_mut().refresh();
    }

    fn refresh(mut self: Pin<&mut Self>) {
        let snapshot = self.as_mut().rust_mut().get_mut().rebuild();
        self.as_mut().set_status(snapshot.status);
        self.as_mut().set_datasets_json(snapshot.datasets_json);
        self.as_mut().set_scopes_json(snapshot.scopes_json);
        self.as_mut().set_items_json(snapshot.items_json);
        self.as_mut().set_series_json(snapshot.series_json);
        self.as_mut().set_stats_json(snapshot.stats_json);
        self.as_mut().set_selected_json(snapshot.selected_json);
        self.as_mut().set_site_json(snapshot.site_json);
        self.as_mut().set_site_stats_json(snapshot.site_stats_json);
        self.as_mut().set_site_bar_json(snapshot.site_bar_json);
        self.as_mut().set_box_json(snapshot.box_json);
        self.as_mut()
            .set_distribution_json(snapshot.distribution_json);
        self.as_mut().set_yield_json(snapshot.yield_json);
        self.as_mut().set_summary_json(snapshot.summary_json);
        self.as_mut().set_bin_stats_json(snapshot.bin_stats_json);
        self.as_mut().set_lot_json(snapshot.lot_json);
        self.as_mut().set_active_item(snapshot.active_item);
        self.as_mut().set_row_count(snapshot.row_count);
        self.as_mut().set_marked_count(snapshot.marked_count);
        self.as_mut()
            .set_active_marked_count(snapshot.active_marked_count);
    }

    fn save_settings(mut self: Pin<&mut Self>, json: &QString) -> QString {
        let parsed = match AppSettings::from_json(&json.to_string()) {
            Ok(settings) => settings,
            Err(err) => return QString::from(err.as_str()),
        };
        let save_error = parsed.save().err();
        if let Some(err) = save_error {
            return QString::from(err.as_str());
        }
        let encoded = parsed.to_json();
        self.as_mut().rust_mut().get_mut().settings = parsed;
        self.as_mut()
            .set_settings_json(QString::from(encoded.as_str()));
        QString::from("")
    }

    fn check_for_updates(mut self: Pin<&mut Self>) {
        if *self.as_ref().update_busy() {
            return;
        }
        let source = self
            .as_mut()
            .rust_mut()
            .get_mut()
            .settings
            .effective_update_source()
            .to_string();
        let current = env!("CARGO_PKG_VERSION").to_string();
        let qt_thread = self.qt_thread();
        {
            let backend = self.as_mut().rust_mut().get_mut();
            backend.pending_release = None;
            backend.staged_update = None;
        }
        self.as_mut().set_update_busy(true);
        self.as_mut().set_update_status(QString::from("checking"));
        self.as_mut().set_update_message(QString::from(""));
        self.as_mut().set_update_latest_version(QString::from(""));
        self.as_mut().set_update_release_url(QString::from(""));
        self.as_mut().set_update_asset_url(QString::from(""));
        self.as_mut().set_update_asset_name(QString::from(""));
        self.as_mut().set_update_progress(0.0);
        let spawn = std::thread::Builder::new()
            .name("obsidian-update-check".into())
            .spawn(move || {
                let result = updater::check_source(&source, &current);
                let _ = qt_thread.queue(move |mut backend| {
                    backend.as_mut().apply_update_check(result);
                });
            });
        if spawn.is_err() {
            self.as_mut().set_update_busy(false);
            self.as_mut().set_update_status(QString::from("error"));
            self.as_mut()
                .set_update_message(QString::from("无法启动更新检查线程"));
        }
    }

    fn apply_update_check(mut self: Pin<&mut Self>, result: Result<Option<ReleaseInfo>, String>) {
        self.as_mut().set_update_busy(false);
        match result {
            Ok(Some(release)) => {
                let asset_url = release
                    .asset
                    .as_ref()
                    .map(|asset| asset.url.clone())
                    .unwrap_or_default();
                let asset_name = release
                    .asset
                    .as_ref()
                    .map(|asset| asset.name.clone())
                    .unwrap_or_default();
                let message = if release.notes.trim().is_empty() {
                    format!("发现新版本 v{}", release.version)
                } else {
                    format!(
                        "发现新版本 v{}：{}",
                        release.version,
                        summarize_notes(&release.notes)
                    )
                };
                self.as_mut().set_update_status(QString::from("available"));
                self.as_mut()
                    .set_update_latest_version(QString::from(release.version.as_str()));
                self.as_mut()
                    .set_update_release_url(QString::from(release.page_url.as_str()));
                self.as_mut()
                    .set_update_asset_url(QString::from(asset_url.as_str()));
                self.as_mut()
                    .set_update_asset_name(QString::from(asset_name.as_str()));
                self.as_mut()
                    .set_update_message(QString::from(message.as_str()));
                self.as_mut().rust_mut().get_mut().pending_release = Some(release);
            }
            Ok(None) => {
                self.as_mut().set_update_status(QString::from("up-to-date"));
                self.as_mut()
                    .set_update_message(QString::from("当前已是最新版本"));
            }
            Err(err) => {
                self.as_mut().set_update_status(QString::from("error"));
                self.as_mut()
                    .set_update_message(QString::from(err.as_str()));
            }
        }
    }

    fn download_update(mut self: Pin<&mut Self>) -> bool {
        if *self.as_ref().update_busy() {
            return false;
        }
        let release = self.as_mut().rust_mut().get_mut().pending_release.clone();
        let Some(release) = release else {
            self.as_mut().set_update_status(QString::from("idle"));
            self.as_mut()
                .set_update_message(QString::from("请先检查更新"));
            return false;
        };
        let Some(asset) = release.asset.clone() else {
            self.as_mut().set_update_message(QString::from(
                "当前版本没有提供 Windows 更新包，请打开下载页面手动下载",
            ));
            return false;
        };
        if asset.url.trim().is_empty() {
            self.as_mut().set_update_message(QString::from(
                "当前版本没有提供 Windows 更新包，请打开下载页面手动下载",
            ));
            return false;
        }
        let version = release.version.clone();
        let total = asset.size;
        let qt_thread = self.qt_thread();
        let progress_thread = qt_thread.clone();
        self.as_mut().set_update_busy(true);
        self.as_mut()
            .set_update_status(QString::from("downloading"));
        self.as_mut().set_update_progress(0.0);
        self.as_mut()
            .set_update_message(QString::from("正在下载并准备更新包…"));
        let spawn = std::thread::Builder::new()
            .name("obsidian-update-download".into())
            .spawn(move || {
                let mut last_percent = -1i32;
                let mut report = |fraction: f64| {
                    let percent = (fraction.clamp(0.0, 1.0) * 100.0).round() as i32;
                    if percent != last_percent {
                        last_percent = percent;
                        let value = percent as f64 / 100.0;
                        let thread = progress_thread.clone();
                        let _ = thread.queue(move |mut backend| {
                            backend.as_mut().set_update_progress(value);
                        });
                    }
                };
                let result =
                    updater::download_and_extract(&asset.url, &version, total, &mut report);
                let _ = qt_thread.queue(move |mut backend| {
                    backend.as_mut().apply_download_result(result);
                });
            });
        if spawn.is_err() {
            self.as_mut().set_update_busy(false);
            self.as_mut().set_update_status(QString::from("error"));
            self.as_mut()
                .set_update_message(QString::from("无法启动更新下载线程"));
            return false;
        }
        true
    }

    fn apply_download_result(mut self: Pin<&mut Self>, result: Result<StagedUpdate, String>) {
        self.as_mut().set_update_busy(false);
        match result {
            Ok(staged) => {
                let message = format!(
                    "更新包 v{} 已下载并解压，点击“安装并重启”完成更新",
                    staged.version
                );
                self.as_mut().set_update_progress(1.0);
                self.as_mut().set_update_status(QString::from("ready"));
                self.as_mut()
                    .set_update_message(QString::from(message.as_str()));
                self.as_mut().rust_mut().get_mut().staged_update = Some(staged);
            }
            Err(err) => {
                self.as_mut().set_update_status(QString::from("error"));
                self.as_mut()
                    .set_update_message(QString::from(err.as_str()));
            }
        }
    }

    fn install_update(mut self: Pin<&mut Self>) -> bool {
        if *self.as_ref().update_busy() {
            return false;
        }
        let staged = self.as_mut().rust_mut().get_mut().staged_update.clone();
        let Some(staged) = staged else {
            self.as_mut()
                .set_update_message(QString::from("请先下载更新包"));
            return false;
        };
        let exe = match std::env::current_exe() {
            Ok(path) => path,
            Err(err) => {
                self.as_mut().set_update_status(QString::from("error"));
                self.as_mut()
                    .set_update_message(QString::from(format!("无法定位当前程序：{err}").as_str()));
                return false;
            }
        };
        let Some(install_dir) = exe.parent() else {
            self.as_mut().set_update_status(QString::from("error"));
            self.as_mut()
                .set_update_message(QString::from("无法定位当前程序目录"));
            return false;
        };
        match updater::launch_installer(&staged, install_dir, std::process::id()) {
            Ok(_) => {
                self.as_mut().set_update_status(QString::from("installing"));
                self.as_mut()
                    .set_update_message(QString::from("更新程序已启动，应用即将退出并重启"));
                true
            }
            Err(err) => {
                self.as_mut().set_update_status(QString::from("error"));
                self.as_mut()
                    .set_update_message(QString::from(err.as_str()));
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outlier_flags_use_spec_limits_when_present() {
        let values = vec![0.2, 0.5, 0.9];
        assert_eq!(
            outlier_flags(&values, Some(0.3), Some(0.7)),
            vec![true, false, true]
        );
    }

    #[test]
    fn outlier_flags_fall_back_to_iqr_without_limits() {
        let values = vec![1.0, 1.1, 1.2, 1.3, 1.4, 9.0];
        assert_eq!(
            outlier_flags(&values, None, None),
            vec![false, false, false, false, false, true]
        );
    }

    #[test]
    fn pixel_mapping_uses_full_viewport() {
        assert!((to_pixel_x(60.0, 0.0, 100.0, 10.0, 200.0) - 130.0).abs() < 1e-9);
        assert!((to_pixel_y(75.0, 0.0, 100.0, 20.0, 100.0) - 45.0).abs() < 1e-9);
    }

    #[test]
    fn local_paths_accept_existing_directory() {
        let dir = std::env::temp_dir().join("ft-backend-local-dir");
        std::fs::create_dir_all(&dir).unwrap();
        let paths = local_paths(&dir.to_string_lossy());
        assert_eq!(paths, vec![dir.to_string_lossy().into_owned()]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn background_import_reports_progress_and_builds_compact_series() {
        let dir = std::env::temp_dir().join(format!("ft-backend-import-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("sample.csv");
        let sample = "Auto Test Report\nDevice Name,DUT123\nLot No.,LOT-001\nEn#,1\nResult,UUT,1\n, ,0\n, ,10\nPass,1,1.5\nFail,2,2.5\nPass,3,3.5\n";
        std::fs::write(&path, sample).unwrap();

        let mut state = AppState::new();
        let mut import_dirs = Vec::new();
        let mut progress = Vec::new();
        import_into_state(
            &mut state,
            &mut import_dirs,
            &[path.to_string_lossy().into_owned()],
            |done, total, name| progress.push((done, total, name.to_string())),
        );

        assert_eq!(
            progress,
            vec![
                (0, 1, "sample.csv".to_string()),
                (1, 1, "sample.csv".to_string()),
            ]
        );
        assert_eq!(state.datasets.len(), 1);
        let view = compute_view(&state, &[]);
        let payload: serde_json::Value =
            serde_json::from_str(&view.snapshot.series_json.to_string()).unwrap();
        assert!(payload.get("x").is_none());
        assert!(payload.get("y").is_none());
        assert_eq!(payload["series"].as_array().unwrap().len(), 1);
        assert_eq!(payload["series"][0]["y"].as_array().unwrap().len(), 3);
        assert_eq!(view.xs.len(), 3);
        assert_eq!(view.point_rows.len(), 3);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn multi_dataset_x_offset_does_not_overlap_under_filter() {
        let dir = std::env::temp_dir().join(format!("ft-backend-offset-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let sample = "Auto Test Report\nDevice Name,DUT\nResult,UUT,V\n, ,0\n, ,10\nPass,1,1\nFail,2,2\nPass,3,3\n";
        let a = dir.join("a.csv");
        let b = dir.join("b.csv");
        std::fs::write(&a, sample).unwrap();
        std::fs::write(&b, sample).unwrap();

        let mut state = AppState::new();
        state
            .append_files(&[
                a.to_string_lossy().into_owned(),
                b.to_string_lossy().into_owned(),
            ])
            .unwrap();
        state.set_filter(Filter::PassOnly);

        let view = compute_view(&state, &[]);
        let payload: serde_json::Value =
            serde_json::from_str(&view.snapshot.series_json.to_string()).unwrap();
        let series = payload["series"].as_array().unwrap();
        assert_eq!(series.len(), 2);
        // 第一个文件保留行 0、2（过滤后长度 2 但行号到 2），总行数 3。
        // 第二个文件的 x 必须从 3 开始，不能与第一个文件重叠。
        let first_x: Vec<f64> = series[0]["x"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect();
        let second_x: Vec<f64> = series[1]["x"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect();
        assert_eq!(first_x, vec![0.0, 2.0]);
        assert_eq!(second_x, vec![3.0, 5.0], "过滤后第二数据集仍按总行数偏移");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn dataset_compat_detects_item_count_order_and_ignores_spec() {
        // Only names matter: order/count differences flag a file as incompatible;
        // SPEC (limits) differences are intentionally ignored.
        let a = vec!["VDD".to_string(), "IDD".to_string()];
        let b = vec!["VDD".to_string(), "IDD".to_string()]; // different SPEC upstream, same names
        let c = vec!["IDD".to_string(), "VDD".to_string()]; // same count, different order
        let d = vec!["VDD".to_string()]; // different count

        assert_eq!(dataset_compat(&a, &b), "");
        assert_eq!(dataset_compat(&a, &c), "items");
        assert_eq!(dataset_compat(&a, &d), "count");
    }

    fn box_sample() -> &'static str {
        // item 1 values by site: S1=[1,2,3,4,100], S2=[2,3,4,5]
        // combined = [1,2,2,3,3,4,4,5,100]
        "Auto Test Report\nDevice Name,DUT\nResult,UUT,V,Site\n, ,0,0\n, ,10,0\nPass,1,1,1\nPass,2,2,1\nPass,3,3,1\nPass,4,4,1\nFail,5,100,1\nPass,6,2,2\nPass,7,3,2\nPass,8,4,2\nPass,9,5,2\n"
    }

    #[test]
    fn box_payload_groups_by_file_and_by_site() {
        let dir = std::env::temp_dir().join(format!("ft-box-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("box.csv");
        std::fs::write(&path, box_sample()).unwrap();

        let mut state = AppState::new();
        state
            .append_files(&[path.to_string_lossy().into_owned()])
            .unwrap();
        let payload = box_payload(&state, &state.datasets, &[]);

        let by_file = payload["byFile"].as_array().unwrap();
        assert_eq!(by_file.len(), 1, "按文件分组应每文件一箱");
        let f = &by_file[0];
        assert_eq!(f["label"], json!("box.csv"));
        assert_eq!(f["count"], json!(9));
        assert_eq!(f["min"], json!(1.0));
        assert_eq!(f["max"], json!(100.0));
        assert_eq!(f["median"], json!(3.0));
        assert_eq!(f["lower"], json!(0.0));
        assert_eq!(f["upper"], json!(10.0));
        let outliers = f["outliers"].as_array().unwrap();
        assert_eq!(outliers.len(), 1, "100 超出 1.5×IQR 应为离群点");
        assert_eq!(outliers[0]["value"], json!(100.0));
        assert_eq!(outliers[0]["row"], json!(4), "离群点应带原始行号");

        let by_site = payload["bySite"].as_array().unwrap();
        assert_eq!(by_site.len(), 2, "按 site 分组应每 site 一箱");
        assert_eq!(by_site[0]["label"], json!("S1"));
        assert_eq!(by_site[0]["count"], json!(5));
        assert_eq!(by_site[1]["label"], json!("S2"));
        assert_eq!(by_site[1]["count"], json!(4));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn site_bar_payload_uses_item_limits_and_marks() {
        let dir = std::env::temp_dir().join(format!("ft-site-bar-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("sample.csv");
        let sample = "Auto Test Report\nDevice Name,DUT123\nLot No.,LOT-001\nEn#,1\nResult,UUT,1,Site\n, ,0,0\n, ,2,0\nPass,1,1.5,1\nFail,2,2.5,2\nPass,3,1.0,1\n";
        std::fs::write(&path, sample).unwrap();

        let mut state = AppState::new();
        state
            .append_files(&[path.to_string_lossy().into_owned()])
            .unwrap();
        let payload = site_bar_payload(&state, &state.datasets, &[(state.datasets[0].0, 1)]);
        assert_eq!(payload["item"], json!(1));
        let datasets = payload["datasets"].as_array().unwrap();
        assert_eq!(datasets.len(), 1);
        let entry = &datasets[0];
        assert_eq!(entry["file"], json!("sample.csv"));
        assert_eq!(entry["active"], json!(true));
        assert_eq!(entry["total"], json!(3));
        assert_eq!(entry["fail"], json!(1));
        assert_eq!(entry["hasLimits"], json!(true));
        let sites = entry["sites"].as_array().unwrap();
        assert_eq!(sites.len(), 2);
        assert_eq!(sites[0]["id"], json!(1));
        assert_eq!(sites[0]["total"], json!(2));
        assert_eq!(sites[0]["fail"], json!(0));
        assert_eq!(sites[0]["marked"], json!(0));
        assert_eq!(sites[1]["id"], json!(2));
        assert_eq!(sites[1]["total"], json!(1));
        assert_eq!(sites[1]["fail"], json!(1));
        assert_eq!(sites[1]["marked"], json!(1));
        assert_eq!(sites[1]["markedFail"], json!(1));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn site_bar_payload_marks_are_dataset_scoped() {
        let dir = std::env::temp_dir().join(format!("ft-site-bar-multi-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let sample = "Auto Test Report\nDevice Name,DUT123\nLot No.,LOT-001\nEn#,1\nResult,UUT,1,Site\n, ,0,0\n, ,2,0\nPass,1,1.5,1\nFail,2,2.5,2\nPass,3,1.0,1\n";
        let a = dir.join("a.csv");
        let b = dir.join("b.csv");
        std::fs::write(&a, sample).unwrap();
        std::fs::write(&b, sample).unwrap();

        let mut state = AppState::new();
        state
            .append_files(&[
                a.to_string_lossy().into_owned(),
                b.to_string_lossy().into_owned(),
            ])
            .unwrap();
        assert_eq!(state.datasets.len(), 2);
        let second = state.datasets[1];
        // Same row number exists in both files; marking the second file's row 1
        // must not light up the first file's row 1.
        let payload = site_bar_payload(&state, &state.datasets, &[(second.0, 1)]);
        let datasets = payload["datasets"].as_array().unwrap();
        let first_site2 = &datasets[0]["sites"][1];
        let second_site2 = &datasets[1]["sites"][1];
        assert_eq!(first_site2["marked"], json!(0));
        assert_eq!(first_site2["markedFail"], json!(0));
        assert_eq!(second_site2["marked"], json!(1));
        assert_eq!(second_site2["markedFail"], json!(1));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn switching_active_dataset_keeps_marks_and_updates_active_count() {
        let dir = std::env::temp_dir().join(format!("ft-switch-marks-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let sample = "Auto Test Report\nDevice Name,DUT123\nLot No.,LOT-001\nEn#,1\nResult,UUT,1,Site\n, ,0,0\n, ,2,0\nPass,1,1.5,1\nFail,2,2.5,2\nPass,3,1.0,1\n";
        let a = dir.join("a.csv");
        let b = dir.join("b.csv");
        std::fs::write(&a, sample).unwrap();
        std::fs::write(&b, sample).unwrap();

        let mut state = AppState::new();
        state
            .append_files(&[
                a.to_string_lossy().into_owned(),
                b.to_string_lossy().into_owned(),
            ])
            .unwrap();
        state.set_active_item(ItemId(1));
        let first = state.datasets[0];
        let second = state.datasets[1];
        // Three marks spread across both files; switching the active file must
        // keep them all while the active-file count follows the selection.
        let selected = vec![(first.0, 0), (first.0, 2), (second.0, 1)];

        let view = compute_view(&state, &selected);
        assert_eq!(view.snapshot.marked_count, 3);
        assert_eq!(view.snapshot.active_marked_count, 2);
        assert_eq!(
            view.xs.len(),
            6,
            "scatter still shows points from both files"
        );

        state.dispatch(Command::SetActiveDataset { dataset: second });
        state.set_active_item(ItemId(1));
        let view = compute_view(&state, &selected);
        assert_eq!(view.snapshot.marked_count, 3);
        assert_eq!(view.snapshot.active_marked_count, 1);
        let site: serde_json::Value =
            serde_json::from_str(&view.snapshot.site_json.to_string()).unwrap();
        let sites = site["sites"].as_array().unwrap();
        let marked_rows: Vec<usize> = sites
            .iter()
            .flat_map(|site| {
                let rows = site["rows"].as_array().unwrap();
                let marked = site["marked"].as_array().unwrap();
                rows.iter()
                    .zip(marked)
                    .filter(|(_, flag)| flag.as_bool() == Some(true))
                    .map(|(row, _)| row.as_u64().unwrap() as usize)
                    .collect::<Vec<_>>()
            })
            .collect();
        assert_eq!(
            marked_rows,
            vec![0, 2, 1],
            "Site payload merges files and marks each dataset-qualified point"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn site_bar_payload_keeps_files_without_active_item() {
        let dir = std::env::temp_dir().join(format!("ft-site-bar-missing-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("sample.csv");
        let sample = "Auto Test Report\nResult,UUT,5\n, ,0\n, ,10\nPass,1,1.5\n";
        std::fs::write(&path, sample).unwrap();

        let mut state = AppState::new();
        state
            .append_files(&[path.to_string_lossy().into_owned()])
            .unwrap();
        state.active_item = Some(ItemId(2));
        state.refresh();

        let payload = site_bar_payload(&state, &state.datasets, &[]);
        let entry = &payload["datasets"][0];
        assert_eq!(entry["sites"].as_array().unwrap().len(), 0);
        assert_eq!(entry["total"], json!(0));
        assert_eq!(entry["fail"], json!(0));
        assert_eq!(entry["hasLimits"], json!(false));

        let _ = std::fs::remove_dir_all(&dir);
    }

    fn two_file_state(tag: &str) -> (AppState, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("ft-scope-{}-{}", tag, std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let sample = "Auto Test Report\nDevice Name,DUT\nResult,UUT,V\n, ,0\n, ,10\nPass,1,1\nPass,2,2\nPass,3,3\n";
        let a = dir.join("a.csv");
        let b = dir.join("b.csv");
        std::fs::write(&a, sample).unwrap();
        std::fs::write(&b, sample).unwrap();
        let mut state = AppState::new();
        state
            .append_files(&[
                a.to_string_lossy().into_owned(),
                b.to_string_lossy().into_owned(),
            ])
            .unwrap();
        (state, dir)
    }

    #[test]
    fn scopes_json_lists_global_and_effective_chart_ids() {
        let (mut state, dir) = two_file_state("json");
        let (a, b) = (state.datasets[0], state.datasets[1]);
        let value = scopes_json(&state);
        assert_eq!(value["global"], json!([a.0, b.0]));
        assert_eq!(value["charts"]["site"]["mode"], json!("global"));
        assert_eq!(value["charts"]["site"]["effective"], json!([a.0, b.0]));
        state.set_chart_scope("site", ScopeMode::Current, vec![]);
        let value = scopes_json(&state);
        assert_eq!(value["charts"]["site"]["mode"], json!("current"));
        assert_eq!(value["charts"]["site"]["effective"], json!([a.0]));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn scatter_uses_scope_and_recomputes_marks_and_stats() {
        let (mut state, dir) = two_file_state("scatter");
        let (a, b) = (state.datasets[0], state.datasets[1]);
        let view = compute_view(&state, &[(a.0, 1)]);
        let payload: serde_json::Value =
            serde_json::from_str(&view.snapshot.series_json.to_string()).unwrap();
        assert_eq!(payload["series"].as_array().unwrap().len(), 2);
        assert_eq!(view.point_datasets.iter().filter(|id| **id == a).count(), 3);
        assert_eq!(view.marked_x, vec![1]);
        let stats: serde_json::Value =
            serde_json::from_str(&view.snapshot.stats_json.to_string()).unwrap();
        assert_eq!(stats["count"], json!(6));

        state.set_dataset_scope(vec![b]);
        let view = compute_view(&state, &[(a.0, 1)]);
        assert!(view.point_datasets.iter().all(|id| *id == b));
        assert!(view.marked_x.is_empty(), "范围外标记不显示");
        let stats: serde_json::Value =
            serde_json::from_str(&view.snapshot.stats_json.to_string()).unwrap();
        assert_eq!(stats["count"], json!(3));
        let datasets: serde_json::Value =
            serde_json::from_str(&view.snapshot.datasets_json.to_string()).unwrap();
        assert_eq!(datasets[0]["inScope"], json!(false));
        assert_eq!(datasets[1]["inScope"], json!(true));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn scope_limits_prefers_active_then_first_with_limits() {
        let dir = std::env::temp_dir().join(format!("ft-scope-limits-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let no_limits = "Auto Test Report\nResult,UUT,V\n, ,\n, ,\nPass,1,1\n";
        let with_limits = "Auto Test Report\nResult,UUT,V\n, ,0\n, ,10\nPass,1,1\n";
        let a = dir.join("a.csv");
        let b = dir.join("b.csv");
        std::fs::write(&a, no_limits).unwrap();
        std::fs::write(&b, with_limits).unwrap();
        let mut state = AppState::new();
        state
            .append_files(&[
                a.to_string_lossy().into_owned(),
                b.to_string_lossy().into_owned(),
            ])
            .unwrap();
        let (da, db) = (state.datasets[0], state.datasets[1]);
        let item = ItemId(1);
        assert_eq!(
            scope_limits(&state, &[da, db], item),
            (Some(0.0), Some(10.0))
        );
        assert_eq!(scope_limits(&state, &[da], item), (None, None));
        state.set_active_dataset(db);
        assert_eq!(
            scope_limits(&state, &[da, db], item),
            (Some(0.0), Some(10.0))
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn site_payload_merges_sites_across_scoped_files() {
        let dir = std::env::temp_dir().join(format!("ft-site-scope-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let sample = "Auto Test Report\nDevice Name,DUT\nResult,UUT,V,Site\n, ,0,0\n, ,10,0\nPass,1,1,1\nPass,2,2,1\nPass,3,3,2\n";
        let a = dir.join("a.csv");
        let b = dir.join("b.csv");
        std::fs::write(&a, sample).unwrap();
        std::fs::write(&b, sample).unwrap();
        let mut state = AppState::new();
        state
            .append_files(&[
                a.to_string_lossy().into_owned(),
                b.to_string_lossy().into_owned(),
            ])
            .unwrap();
        let (da, db) = (state.datasets[0], state.datasets[1]);
        let scope = vec![da, db];
        let payload = site_payload(&state, &scope, &[]);
        let sites = payload["sites"].as_array().unwrap();
        let s1 = sites.iter().find(|s| s["id"] == json!(1)).unwrap();
        assert_eq!(s1["count"], json!(4));
        assert_eq!(s1["datasets"], json!([da.0, da.0, db.0, db.0]));
        assert_eq!(s1["rows"], json!([0, 1, 0, 1]));
        assert_eq!(payload["lower"], json!(0.0));
        assert_eq!(payload["upper"], json!(10.0));
        let only_a = site_payload(&state, &[da], &[]);
        assert_eq!(only_a["sites"][0]["count"], json!(2));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn site_stats_follow_site_scope() {
        let (state, dir) = two_file_state("site-stats");
        let (a, b) = (state.datasets[0], state.datasets[1]);
        let all = site_payload(&state, &[a, b], &[]);
        assert_eq!(all["stats"]["count"], json!(6));
        let only = site_payload(&state, &[a], &[]);
        assert_eq!(only["stats"]["count"], json!(3));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn select_points_marks_same_row_in_different_datasets() {
        let dir = std::env::temp_dir().join(format!("ft-select-points-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let sample =
            "Auto Test Report\nDevice Name,DUT\nResult,UUT,V\n, ,0\n, ,10\nPass,1,1\nPass,2,2\n";
        let a = dir.join("a.csv");
        let b = dir.join("b.csv");
        std::fs::write(&a, sample).unwrap();
        std::fs::write(&b, sample).unwrap();
        let mut state = AppState::new();
        state
            .append_files(&[
                a.to_string_lossy().into_owned(),
                b.to_string_lossy().into_owned(),
            ])
            .unwrap();
        let (da, db) = (state.datasets[0], state.datasets[1]);
        let points = format!(
            "[{{\"dataset\":{},\"row\":1}},{{\"dataset\":{},\"row\":1}},{{\"dataset\":{},\"row\":99}}]",
            da.0, db.0, da.0
        );
        let mut selected = Vec::new();
        let count = apply_select_points(&state, &mut selected, &points);
        assert_eq!(count, 2);
        assert_eq!(selected.len(), 2);
        assert!(selected.contains(&(da.0, 1)));
        assert!(selected.contains(&(db.0, 1)));
        let invalid = apply_select_points(&state, &mut selected, "not json");
        assert_eq!(invalid, 0);
        assert_eq!(selected.len(), 2, "invalid payload leaves marks unchanged");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn site_payload_limits_follow_scope_fallback() {
        let dir = std::env::temp_dir().join(format!("ft-site-fallback-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let no_limits = "Auto Test Report\nDevice Name,DUT\nResult,UUT,V\n, ,\n, ,\nPass,1,1\n";
        let two_items =
            "Auto Test Report\nDevice Name,DUT\nResult,UUT,A,B\n, ,0,0\n, ,10,10\nPass,1,1,1\n";
        let a = dir.join("a.csv");
        let b = dir.join("b.csv");
        std::fs::write(&a, no_limits).unwrap();
        std::fs::write(&b, two_items).unwrap();
        let mut state = AppState::new();
        state
            .append_files(&[
                a.to_string_lossy().into_owned(),
                b.to_string_lossy().into_owned(),
            ])
            .unwrap();
        let (da, db) = (state.datasets[0], state.datasets[1]);
        let item1 = site_payload(&state, &[da, db], &[]);
        assert_eq!(item1["lower"], json!(0.0));
        assert_eq!(item1["upper"], json!(10.0));

        state.active_item = Some(ItemId(2));
        state.refresh();
        let item2 = site_payload(&state, &[da, db], &[]);
        assert_eq!(item2["lower"], json!(0.0));
        assert_eq!(item2["upper"], json!(10.0));
        assert_eq!(item2["stats"]["count"], json!(1));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn distribution_payload_merges_scoped_files() {
        let (state, dir) = two_file_state("hist");
        let (a, b) = (state.datasets[0], state.datasets[1]);
        let all = distribution_payload(&state, &[a, b]);
        assert_eq!(all["count"], json!(6));
        assert_eq!(all["mean"], json!(2.0));
        assert_eq!(all["lower"], json!(0.0));
        assert_eq!(all["upper"], json!(10.0));
        let only = distribution_payload(&state, &[a]);
        assert_eq!(only["count"], json!(3));
        assert_eq!(distribution_payload(&state, &[]), json!({}));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn distribution_payload_limits_follow_scope_fallback() {
        let dir = std::env::temp_dir().join(format!("ft-hist-fallback-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let no_limits = "Auto Test Report\nResult,UUT,V\n, ,\n, ,\nPass,1,1\n";
        let with_limits = "Auto Test Report\nResult,UUT,V\n, ,0\n, ,10\nPass,1,1\n";
        let a = dir.join("a.csv");
        let b = dir.join("b.csv");
        std::fs::write(&a, no_limits).unwrap();
        std::fs::write(&b, with_limits).unwrap();
        let mut state = AppState::new();
        state
            .append_files(&[
                a.to_string_lossy().into_owned(),
                b.to_string_lossy().into_owned(),
            ])
            .unwrap();
        let (da, db) = (state.datasets[0], state.datasets[1]);
        let payload = distribution_payload(&state, &[da, db]);
        assert_eq!(payload["count"], json!(2));
        assert_eq!(payload["lower"], json!(0.0));
        assert_eq!(payload["upper"], json!(10.0));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn yield_payload_is_overall_cumulative_across_scope() {
        let dir = std::env::temp_dir().join(format!("ft-yield-scope-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let sample = "Auto Test Report\nDevice Name,DUT\nResult,UUT,V\n, ,0\n, ,10\nPass,1,1\nFail,2,2\nPass,3,3\n";
        let a = dir.join("a.csv");
        let b = dir.join("b.csv");
        std::fs::write(&a, sample).unwrap();
        std::fs::write(&b, sample).unwrap();
        let mut state = AppState::new();
        state
            .append_files(&[
                a.to_string_lossy().into_owned(),
                b.to_string_lossy().into_owned(),
            ])
            .unwrap();
        let (da, db) = (state.datasets[0], state.datasets[1]);
        let one = yield_payload(&state, &[da]);
        assert_eq!(one["values"], json!([100.0, 50.0, 66.67]));
        let both = yield_payload(&state, &[da, db]);
        assert_eq!(
            both["values"],
            json!([100.0, 50.0, 66.67, 75.0, 60.0, 66.67])
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn box_and_site_bar_follow_scope() {
        let (state, dir) = two_file_state("box-scope");
        let (a, b) = (state.datasets[0], state.datasets[1]);
        let box_all = box_payload(&state, &[a, b], &[]);
        assert_eq!(box_all["byFile"].as_array().unwrap().len(), 2);
        let box_one = box_payload(&state, &[a], &[]);
        assert_eq!(box_one["byFile"].as_array().unwrap().len(), 1);
        let bar_one = site_bar_payload(&state, &[a], &[]);
        assert_eq!(bar_one["datasets"].as_array().unwrap().len(), 1);
        let bar_none = site_bar_payload(&state, &[], &[]);
        assert!(bar_none["datasets"].as_array().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    const REPORT_THREE: &str = "Auto Test Report\nDevice Name,DUT\nResult,UUT,V\n, ,0\n, ,10\nPass,1,1\nPass,2,2\nPass,3,3\n";
    const REPORT_CONSTANT: &str = "Auto Test Report\nDevice Name,DUT\nResult,UUT,V\n, ,0\n, ,10\nPass,1,5\nPass,2,5\nPass,3,5\n";
    const REPORT_TWO_COLUMNS: &str = "Auto Test Report\nDevice Name,DUT\nResult,UUT,V,W\n, ,0,0\n, ,10,10\nPass,1,1,4\nPass,2,2,5\nPass,3,3,6\n";
    const REPORT_WITH_BINS: &str = "Auto Test Report\nDevice Name,DUT123\nLot No.,LOT-001\nResult,UUT,V,HardBin,SoftBin\n, ,0,,\n, ,10,,\nPass,1,1.5,1,10\nFail,2,2.5,2,20\nPass,3,3.5,1,10\n";

    fn payload_state(tag: &str, files: &[(&str, &str)]) -> (AppState, std::path::PathBuf) {
        let dir = std::env::temp_dir().join(format!("ft-payload-{}-{}", tag, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut paths = Vec::new();
        for (name, content) in files {
            let path = dir.join(name);
            std::fs::write(&path, content).unwrap();
            paths.push(path.to_string_lossy().into_owned());
        }
        let mut state = AppState::new();
        state.append_files(&paths).unwrap();
        (state, dir)
    }

    #[test]
    fn distribution_payload_series_sums_to_merged_counts() {
        let (state, dir) = payload_state(
            "dist-series",
            &[("a.csv", REPORT_THREE), ("b.csv", REPORT_THREE)],
        );
        let (da, db) = (state.datasets[0], state.datasets[1]);
        let payload = distribution_payload(&state, &[da, db]);
        let merged = payload["counts"].as_array().unwrap();
        let series = payload["series"].as_array().unwrap();
        assert_eq!(series.len(), 2);
        for (i, bin) in merged.iter().enumerate() {
            let sum: u64 = series
                .iter()
                .map(|s| s["counts"].as_array().unwrap()[i].as_u64().unwrap())
                .sum();
            assert_eq!(sum, bin.as_u64().unwrap());
        }
        let one = distribution_payload(&state, &[da]);
        assert!(one["series"].as_array().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&dir);

        let (mut state, dir) = payload_state(
            "dist-missing",
            &[("a.csv", REPORT_THREE), ("b.csv", REPORT_TWO_COLUMNS)],
        );
        state.set_active_item(ItemId(2));
        let (da, db_missing) = (state.datasets[0], state.datasets[1]);
        let with_missing = distribution_payload(&state, &[da, db_missing]);
        let series = with_missing["series"].as_array().unwrap();
        assert_eq!(series.len(), 1);
        assert_eq!(series[0]["file"], json!("b.csv"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn distribution_payload_series_handles_single_value_file() {
        let (state, dir) = payload_state(
            "dist-constant",
            &[("a.csv", REPORT_THREE), ("b.csv", REPORT_CONSTANT)],
        );
        let (da, db_constant) = (state.datasets[0], state.datasets[1]);
        let payload = distribution_payload(&state, &[da, db_constant]);
        let merged = payload["counts"].as_array().unwrap();
        let series = payload["series"].as_array().unwrap();
        assert_eq!(series.len(), 2);
        for s in series {
            let counts = s["counts"].as_array().unwrap();
            assert_eq!(counts.len(), merged.len());
            let sum: u64 = counts.iter().map(|c| c.as_u64().unwrap()).sum();
            assert_eq!(sum, 3);
        }
        for (i, merged_count) in merged.iter().enumerate() {
            let sum: u64 = series
                .iter()
                .map(|s| s["counts"].as_array().unwrap()[i].as_u64().unwrap())
                .sum();
            assert_eq!(sum, merged_count.as_u64().unwrap());
        }
        let _ = std::fs::remove_dir_all(&dir);

        // Both files constant at the same value collapses the merged histogram
        // to a single bin (edges.len() == 2).
        let (state, dir) = payload_state(
            "dist-same-constant",
            &[("a.csv", REPORT_CONSTANT), ("b.csv", REPORT_CONSTANT)],
        );
        let (da, db) = (state.datasets[0], state.datasets[1]);
        let payload = distribution_payload(&state, &[da, db]);
        assert_eq!(payload["counts"], json!([6]));
        let series = payload["series"].as_array().unwrap();
        assert_eq!(series.len(), 2);
        for s in series {
            assert_eq!(s["counts"], json!([3]));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn yield_payload_series_only_in_custom_multi_file_scope() {
        let (mut state, dir) = two_file_state("yield-series");
        let (da, db) = (state.datasets[0], state.datasets[1]);
        let two = [da, db];
        assert!(yield_payload(&state, &two)["series"]
            .as_array()
            .unwrap()
            .is_empty());
        state.set_chart_scope("yield", ScopeMode::Current, vec![]);
        assert!(yield_payload(&state, &two)["series"]
            .as_array()
            .unwrap()
            .is_empty());
        state.set_chart_scope("yield", ScopeMode::Custom, vec![da, db]);
        let payload = yield_payload(&state, &two);
        let series = payload["series"].as_array().unwrap();
        assert_eq!(series.len(), 2);
        assert_eq!(series[0]["file"], json!("a.csv"));
        assert_eq!(series[1]["file"], json!("b.csv"));
        let expected = state
            .engine
            .execute(&Query::YieldTrend {
                dataset: da,
                item: state.active_item.unwrap(),
            })
            .unwrap();
        let QueryResult::YieldTrend(expected) = expected else {
            panic!("expected yield trend");
        };
        assert_eq!(series[0]["values"], serde_json::json!(expected));
        state.set_chart_scope("yield", ScopeMode::Custom, vec![da]);
        assert!(yield_payload(&state, &[da])["series"]
            .as_array()
            .unwrap()
            .is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn lot_json_rows_include_bin_entries_with_shares() {
        let (state, dir) = payload_state("lot-bins", &[("a.csv", REPORT_WITH_BINS)]);
        let lot = lot_payload(&state);
        let rows = lot["rows"].as_array().unwrap();
        assert!(!rows.is_empty());
        for row in rows {
            for key in ["hardBins", "softBins"] {
                let entries = row[key].as_array().unwrap();
                let total: u64 = entries.iter().map(|e| e["count"].as_u64().unwrap()).sum();
                if total > 0 {
                    let share_sum: f64 = entries.iter().map(|e| e["share"].as_f64().unwrap()).sum();
                    assert!((share_sum - 100.0).abs() < 1e-6);
                }
                let bins: Vec<i64> = entries.iter().map(|e| e["bin"].as_i64().unwrap()).collect();
                let mut sorted = bins.clone();
                sorted.sort();
                assert_eq!(bins, sorted);
            }
        }
        let row = &rows[0];
        let hard = row["hardBins"].as_array().unwrap();
        assert_eq!(hard.len(), 2);
        assert_eq!(hard[0]["bin"], json!(1));
        assert_eq!(hard[0]["count"], json!(2));
        assert!((hard[0]["share"].as_f64().unwrap() - 66.66666666666667).abs() < 1e-6);
        assert_eq!(hard[1]["bin"], json!(2));
        assert_eq!(hard[1]["count"], json!(1));
        let soft = row["softBins"].as_array().unwrap();
        assert_eq!(soft.len(), 2);
        assert_eq!(soft[0]["bin"], json!(10));
        assert_eq!(soft[1]["bin"], json!(20));
        assert_eq!(row["hard"], json!("1:2  2:1"));
        assert_eq!(row["soft"], json!("10:2  20:1"));
        let _ = std::fs::remove_dir_all(&dir);

        let (state, dir) = payload_state("lot-bins-empty", &[("a.csv", REPORT_THREE)]);
        let lot = lot_payload(&state);
        let rows = lot["rows"].as_array().unwrap();
        assert_eq!(rows.len(), 1);
        assert!(rows[0]["hardBins"].as_array().unwrap().is_empty());
        assert!(rows[0]["softBins"].as_array().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
