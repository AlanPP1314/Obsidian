//! Qt/QML backend bridge.
//!
//! All state lives in `ft-app-core`; this QObject only marshals it into JSON
//! payloads for the QML layer and maps pointer positions back to row indices.

use std::pin::Pin;

use cxx_qt::CxxQtType;
use cxx_qt_lib::{QString, QUrl};
use ft_api::{Command, Filter, GroupBy};
use ft_app_core::AppState;
use ft_domain::{ItemId, RowSet, Selection};
use serde_json::json;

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
        #[qproperty(QString, items_json, cxx_name = "itemsJson")]
        #[qproperty(QString, series_json, cxx_name = "seriesJson")]
        #[qproperty(QString, stats_json, cxx_name = "statsJson")]
        #[qproperty(QString, selected_json, cxx_name = "selectedJson")]
        #[qproperty(QString, filter_name, cxx_name = "filterName")]
        #[qproperty(QString, group_by_name, cxx_name = "groupByName")]
        #[qproperty(i32, active_item, cxx_name = "activeItem")]
        #[qproperty(i32, row_count, cxx_name = "rowCount")]
        #[qproperty(i32, marked_count, cxx_name = "markedCount")]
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
    }
}

pub struct BackendRust {
    state: AppState,
    status: QString,
    datasets_json: QString,
    items_json: QString,
    series_json: QString,
    stats_json: QString,
    selected_json: QString,
    filter_name: QString,
    group_by_name: QString,
    active_item: i32,
    row_count: i32,
    marked_count: i32,
    xs: Vec<f64>,
    ys: Vec<f64>,
    selected_rows: Vec<usize>,
    xmin: f64,
    xmax: f64,
    ymin: f64,
    ymax: f64,
}

impl Default for BackendRust {
    fn default() -> Self {
        Self {
            state: AppState::new(),
            status: QString::from("就绪：请打开 CSV/TXT 报告"),
            datasets_json: QString::from("[]"),
            items_json: QString::from("[]"),
            series_json: QString::from("{}"),
            stats_json: QString::from("{}"),
            selected_json: QString::from("[]"),
            filter_name: QString::from("all"),
            group_by_name: QString::from("filename"),
            active_item: 0,
            row_count: 0,
            marked_count: 0,
            xs: Vec::new(),
            ys: Vec::new(),
            selected_rows: Vec::new(),
            xmin: 0.0,
            xmax: 1.0,
            ymin: 0.0,
            ymax: 1.0,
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
    items_json: QString,
    series_json: QString,
    stats_json: QString,
    selected_json: QString,
    active_item: i32,
    row_count: i32,
    marked_count: i32,
}

impl BackendRust {
    fn rebuild(&mut self) -> Snapshot {
        let state = &self.state;

        let mut datasets = Vec::new();
        for id in &state.datasets {
            if let Some(dataset) = state.catalog.get(*id) {
                datasets.push(json!({
                    "name": dataset.name.clone(),
                    "path": dataset.source_path.to_string_lossy().to_string(),
                    "rows": dataset.n_rows(),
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
        let mut pass = Vec::new();
        let mut lower = None;
        let mut upper = None;
        let mut mean = None;
        let mut name = String::new();
        let mut unit = None;

        if let Some(series) = &state.series {
            name = series.test_name.clone();
            unit = series.unit.clone();
            lower = series.lower_limit;
            upper = series.upper_limit;
            mean = series.statistics.mean;
            for (index, value) in series.values.iter().enumerate() {
                let Some(value) = value else { continue };
                xs.push(series.x[index]);
                ys.push(*value);
                pass.push(ft_io::value::is_pass_token(
                    series.results.get(index).map(String::as_str).unwrap_or(""),
                ));
            }
        }

        let (xmin, xmax) = span(&xs);
        let (mut ymin, mut ymax) = span(&ys);
        for limit in [lower, upper].into_iter().flatten() {
            ymin = ymin.min(limit);
            ymax = ymax.max(limit);
        }
        let (xmin, xmax) = pad(xmin, xmax);
        let (ymin, ymax) = pad(ymin, ymax);
        self.xmin = xmin;
        self.xmax = xmax;
        self.ymin = ymin;
        self.ymax = ymax;

        let series_json = qjson(&json!({
            "name": name,
            "unit": unit,
            "x": &xs,
            "y": &ys,
            "pass": &pass,
            "xmin": xmin,
            "xmax": xmax,
            "ymin": ymin,
            "ymax": ymax,
            "lower": lower,
            "upper": upper,
            "mean": mean,
        }));
        self.xs = xs;
        self.ys = ys;

        let stats_json = match &state.series {
            Some(series) => qjson(&json!({
                "mean": series.statistics.mean,
                "std": series.statistics.std,
                "count": series.statistics.total_count,
            })),
            None => QString::from("{}"),
        };

        let selected_json = qjson(&self.selected_rows);
        // Mirrors the egui app: only rows the user explicitly banded count as
        // marked, so `Selection::All` does not light up the whole chart.
        let marked_count = self.selected_rows.len() as i32;

        Snapshot {
            status: QString::from(state.status.as_str()),
            datasets_json,
            items_json,
            series_json,
            stats_json,
            selected_json,
            active_item,
            row_count,
            marked_count,
        }
    }

    fn set_selection(&mut self, rows: Vec<usize>) {
        self.selected_rows = rows;
        let Some(dataset) = self.state.active_dataset else {
            return;
        };
        let total = self
            .state
            .current_dataset()
            .map(|d| d.n_rows())
            .unwrap_or(0);
        let selection = if self.selected_rows.is_empty() {
            Selection::None
        } else {
            let mut set = RowSet::new(total);
            for row in &self.selected_rows {
                set.insert(*row);
            }
            Selection::Rows(set)
        };
        self.state.dispatch(Command::Select { dataset, selection });
    }
}

fn qjson(value: &impl serde::Serialize) -> QString {
    QString::from(
        serde_json::to_string(value)
            .unwrap_or_else(|_| "null".into())
            .as_str(),
    )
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

impl qobject::Backend {
    fn open_paths(mut self: Pin<&mut Self>, urls: &QString) -> QString {
        let text = urls.to_string();
        let paths: Vec<String> = text
            .split('\n')
            .filter(|line| !line.trim().is_empty())
            .filter_map(|line| {
                let line = line.trim();
                QUrl::from(line)
                    .to_local_file()
                    .map(|path| path.to_string())
                    .or_else(|| {
                        // Command-line arguments arrive as plain paths, not URLs.
                        std::path::Path::new(line)
                            .is_file()
                            .then(|| line.to_string())
                    })
            })
            .collect();
        if paths.is_empty() {
            self.as_mut().rust_mut().get_mut().state.status = "没有可用的本地文件".to_string();
        } else {
            // `append_files` records both the success summary and any error text
            // in `state.status`, which `refresh` forwards to QML.
            let _ = self
                .as_mut()
                .rust_mut()
                .get_mut()
                .state
                .append_files(&paths);
        }
        self.as_mut().refresh();
        self.as_ref().status().clone()
    }

    fn select_item(mut self: Pin<&mut Self>, item_number: i32) {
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
        for (index, (x, y)) in self.xs.iter().zip(self.ys.iter()).enumerate() {
            let dx = to_pixel_x(*x, self.xmin, self.xmax, rx, rw) - px;
            let dy = to_pixel_y(*y, self.ymin, self.ymax, ry, rh) - py;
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
        if rw <= 0.0 || rh <= 0.0 {
            return 0;
        }
        let (px0, px1) = if x0 <= x1 { (x0, x1) } else { (x1, x0) };
        let (py0, py1) = if y0 <= y1 { (y0, y1) } else { (y1, y0) };
        let backend = self.as_mut().rust_mut().get_mut();
        let mut rows = Vec::new();
        for (index, (x, y)) in backend.xs.iter().zip(backend.ys.iter()).enumerate() {
            let px = to_pixel_x(*x, backend.xmin, backend.xmax, rx, rw);
            let py = to_pixel_y(*y, backend.ymin, backend.ymax, ry, rh);
            if px >= px0 && px <= px1 && py >= py0 && py <= py1 {
                rows.push(backend.xs[index] as usize);
            }
        }
        backend.set_selection(rows);
        let count = backend.selected_rows.len() as i32;
        self.as_mut().refresh();
        count
    }

    fn clear_selection(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().get_mut().set_selection(Vec::new());
        self.as_mut().refresh();
    }

    fn refresh(mut self: Pin<&mut Self>) {
        let snapshot = self.as_mut().rust_mut().get_mut().rebuild();
        self.as_mut().set_status(snapshot.status);
        self.as_mut().set_datasets_json(snapshot.datasets_json);
        self.as_mut().set_items_json(snapshot.items_json);
        self.as_mut().set_series_json(snapshot.series_json);
        self.as_mut().set_stats_json(snapshot.stats_json);
        self.as_mut().set_selected_json(snapshot.selected_json);
        self.as_mut().set_active_item(snapshot.active_item);
        self.as_mut().set_row_count(snapshot.row_count);
        self.as_mut().set_marked_count(snapshot.marked_count);
    }
}
