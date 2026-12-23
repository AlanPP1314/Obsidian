# Chart File Scope Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Unify chart file selection so every chart defaults to all loaded files, `active_dataset` is only current-file context, and Site/Histogram/Yield can explicitly override their file scope.

**Architecture:** `ft-app-core::AppState` owns a global `dataset_scope` plus per-chart `ChartScope` overrides. `ft-app-qt` builds every chart payload from the resolved scope and serializes scope state as JSON for QML. QML reads that JSON and sends scope commands; Site points carry dataset ids so selection stays dataset-qualified across files.

**Tech Stack:** Rust workspace, `ft-api` / `ft-app-core` / `ft-analysis` / `ft-app-qt` (cxx-qt + Qt 6 QML), serde_json.

**Spec:** `docs/superpowers/specs/2026-12-22-chart-file-scope-design.md`

## Global Constraints

- Scope state lives in `AppState`; QML only reads `scopesJson` and sends commands.
- Default scope is all loaded files. `active_dataset` must not implicitly filter charts.
- Scope changes refresh all chart payloads; `set_active_dataset` keeps marks and does not change `dataset_scope`.
- New files join the global scope; removed files leave global and all custom scopes.
- Do not add new dependencies or change chart visuals beyond scope controls.
- Do not unify Pass/Fail filter semantics in this plan.
- Existing workspace has many uncommitted changes from earlier work. Do not commit or revert unrelated changes; use test results as task checkpoints instead of git commits.
- Run `cargo fmt --check` before final verification.

## Review Focus

- Empty global scope: charts render empty states, no panic, no fallback to active file.
- A scoped file lacks the active item or has no limits: skip it for that item, fall back limits to the next file with the item and a limit.
- Same row number in two files: Site click/box selection must mark the correct `(dataset, row)`, never collide.
- Removed file still present in a custom scope: effective scope filters it out without breaking JSON.
- Active file outside global scope: `global` charts exclude it, `current` override still shows it.

---

### Task 1: Scope model and AppState lifecycle

**Files:**
- Modify: `crates/ft-api/src/commands.rs`, `crates/ft-api/src/lib.rs`
- Modify: `crates/ft-app-core/src/lib.rs`
- Test: `crates/ft-app-core/src/lib.rs` tests module

**Interfaces:**
- Produces:
  - `ft_api::ScopeMode { Global, Current, Custom }` (`#[serde(rename_all = "snake_case")]`)
  - `ft_api::ChartScope { pub mode: ScopeMode, pub datasets: Vec<DatasetId> }`
  - `Command::SetDatasetScope { datasets: Vec<DatasetId> }`
  - `Command::SetChartScope { chart: String, mode: ScopeMode, datasets: Vec<DatasetId> }`
  - `AppState.dataset_scope: Vec<DatasetId>`
  - `AppState.chart_scopes: BTreeMap<String, ChartScope>`
  - `AppState::set_dataset_scope(&mut self, ids: Vec<DatasetId>)`
  - `AppState::toggle_dataset_scope(&mut self, id: DatasetId, checked: bool)`
  - `AppState::set_chart_scope(&mut self, chart: &str, mode: ScopeMode, datasets: Vec<DatasetId>)`
  - `AppState::scope_for_chart(&self, chart: &str) -> Vec<DatasetId>`
  - `AppState::chart_scope(&self, chart: &str) -> ChartScope`
- Consumes: existing `DatasetId`, `Command`, `AppState` lifecycle methods.

- [ ] **Step 1: Write failing tests in `crates/ft-app-core/src/lib.rs`**

Add to the tests module:

```rust
#[test]
fn scope_defaults_to_all_files_and_tracks_append_remove() {
    let first = sample_path("scope-first");
    let root = first.parent().unwrap();
    let second = root.join("second.csv");
    let third = root.join("third.csv");
    std::fs::write(&second, SAMPLE).unwrap();
    std::fs::write(&third, SAMPLE).unwrap();

    let mut state = AppState::new();
    state.append_files(&[first.to_string_lossy().into_owned()]).unwrap();
    let a = state.datasets[0];
    state.append_files(&[second.to_string_lossy().into_owned()]).unwrap();
    let b = state.datasets[1];
    assert_eq!(state.dataset_scope, vec![a, b]);

    state.set_dataset_scope(vec![a]);
    assert_eq!(state.dataset_scope, vec![a]);
    state.append_files(&[third.to_string_lossy().into_owned()]).unwrap();
    let c = state.datasets[2];
    assert_eq!(state.dataset_scope, vec![a, c], "新文件自动加入，旧排除保留");

    state.remove_dataset(a);
    assert_eq!(state.dataset_scope, vec![c]);
    state.clear_datasets();
    assert!(state.dataset_scope.is_empty());
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn scope_for_chart_resolves_global_current_and_custom() {
    let first = sample_path("scope-resolve");
    let root = first.parent().unwrap();
    let second = root.join("second.csv");
    std::fs::write(&second, SAMPLE).unwrap();
    let mut state = AppState::new();
    state.append_files(&[
        first.to_string_lossy().into_owned(),
        second.to_string_lossy().into_owned(),
    ]).unwrap();
    let (a, b) = (state.datasets[0], state.datasets[1]);

    assert_eq!(state.scope_for_chart("site"), vec![a, b]);
    state.set_chart_scope("site", ScopeMode::Current, vec![]);
    state.set_active_dataset(b);
    assert_eq!(state.scope_for_chart("site"), vec![b]);
    state.set_chart_scope("site", ScopeMode::Custom, vec![b, a, b]);
    assert_eq!(state.scope_for_chart("site"), vec![a, b], "自定义范围按加载顺序去重");
    assert_eq!(state.scope_for_chart("histogram"), vec![a, b]);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn active_dataset_switch_does_not_change_global_scope() {
    let first = sample_path("scope-active");
    let root = first.parent().unwrap();
    let second = root.join("second.csv");
    std::fs::write(&second, SAMPLE).unwrap();
    let mut state = AppState::new();
    state.append_files(&[
        first.to_string_lossy().into_owned(),
        second.to_string_lossy().into_owned(),
    ]).unwrap();
    let (a, b) = (state.datasets[0], state.datasets[1]);
    state.set_dataset_scope(vec![a]);
    state.set_active_dataset(b);
    assert_eq!(state.dataset_scope, vec![a]);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn file_aggregates_follow_global_scope() {
    let first = sample_path("scope-summary");
    let root = first.parent().unwrap();
    let second = root.join("second.csv");
    std::fs::write(&second, SAMPLE).unwrap();
    let mut state = AppState::new();
    state.append_files(&[
        first.to_string_lossy().into_owned(),
        second.to_string_lossy().into_owned(),
    ]).unwrap();
    let a = state.datasets[0];
    state.set_dataset_scope(vec![a]);
    assert_eq!(state.file_summary.len(), 1);
    assert_eq!(state.bin_stats.len(), 1);
    assert_eq!(state.lot_summary.as_ref().unwrap().rows.len(), 1);
    state.set_dataset_scope(vec![]);
    assert!(state.file_summary.is_empty());
    assert!(state.bin_stats.is_empty());
    assert_eq!(state.lot_summary.as_ref().unwrap().rows.len(), 0);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn missing_active_item_keeps_file_aggregates_and_clears_active_views() {
    let path = sample_path("scope-missing-item");
    let mut state = AppState::new();
    state.append_files(&[path.to_string_lossy().into_owned()]).unwrap();
    state.active_item = Some(ItemId(999));
    state.refresh();
    assert_eq!(state.file_summary.len(), 1);
    assert_eq!(state.bin_stats.len(), 1);
    assert_eq!(state.lot_summary.as_ref().unwrap().rows.len(), 1);
    assert!(state.series.is_none());
    assert!(state.distribution.is_none());
    assert!(state.site_series.is_none());
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}
```

- [ ] **Step 2: Run tests to verify failure**

Run: `cargo test -p ft-app-core scope_ -- --nocapture`
Expected: compile errors for missing `ScopeMode`, `set_dataset_scope`, `scope_for_chart`, etc.

- [ ] **Step 3: Implement `ScopeMode` and `ChartScope` in `ft-api`**

In `crates/ft-api/src/commands.rs` add:

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ScopeMode {
    #[default]
    Global,
    Current,
    Custom,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ChartScope {
    pub mode: ScopeMode,
    pub datasets: Vec<DatasetId>,
}
```

Add command variants:

```rust
SetDatasetScope { datasets: Vec<DatasetId> },
SetChartScope {
    chart: String,
    mode: ScopeMode,
    datasets: Vec<DatasetId>,
},
```

Export from `crates/ft-api/src/lib.rs`: `ChartScope, ScopeMode`.

- [ ] **Step 4: Implement AppState scope state and methods**

In `crates/ft-app-core/src/lib.rs`:
- Import `ChartScope, ScopeMode` from `ft_api`.
- Add fields to `AppState` and initialize empty in `AppState::new`.
- Add `normalize_scope(&self, ids: &[DatasetId]) -> Vec<DatasetId>`: iterate `self.datasets` and keep ids present in `ids` (preserves load order, dedupes).
- Implement methods:

```rust
pub fn chart_scope(&self, chart: &str) -> ChartScope {
    self.chart_scopes.get(chart).cloned().unwrap_or_default()
}

pub fn scope_for_chart(&self, chart: &str) -> Vec<DatasetId> {
    let scope = self.chart_scope(chart);
    match scope.mode {
        ScopeMode::Global => self.normalize_scope(&self.dataset_scope),
        ScopeMode::Current => self
            .active_dataset
            .filter(|id| self.datasets.contains(id))
            .into_iter()
            .collect(),
        ScopeMode::Custom => self.normalize_scope(&scope.datasets),
    }
}

pub fn set_dataset_scope(&mut self, ids: Vec<DatasetId>) {
    self.dataset_scope = self.normalize_scope(&ids);
    self.refresh();
}

pub fn toggle_dataset_scope(&mut self, id: DatasetId, checked: bool) {
    if !self.datasets.contains(&id) {
        return;
    }
    if checked {
        if !self.dataset_scope.contains(&id) {
            self.dataset_scope.push(id);
            self.dataset_scope = self.normalize_scope(&self.dataset_scope);
        }
    } else {
        self.dataset_scope.retain(|item| *item != id);
    }
    self.refresh();
}

pub fn set_chart_scope(&mut self, chart: &str, mode: ScopeMode, datasets: Vec<DatasetId>) {
    let datasets = if mode == ScopeMode::Custom {
        self.normalize_scope(&datasets)
    } else {
        Vec::new()
    };
    self.chart_scopes
        .insert(chart.to_string(), ChartScope { mode, datasets });
    self.refresh();
}
```

- [ ] **Step 5: Wire lifecycle and commands**

- `load_files`: after `self.datasets = loaded;`, set `self.dataset_scope = self.datasets.clone(); self.chart_scopes.clear();`.
- `append_files_with_progress_events`: collect newly loaded ids in `new_ids`; after loop `self.dataset_scope.extend(new_ids);` (do not re-add existing excluded files).
- `remove_dataset`: `self.dataset_scope.retain(|x| *x != id);` and for each chart scope `scope.datasets.retain(|x| *x != id);`.
- `clear_datasets`: clear `dataset_scope` and `chart_scopes`.
- `Command::Parse`: set `dataset_scope = datasets.clone(); chart_scopes.clear();`.
- `dispatch` add `SetDatasetScope` and `SetChartScope` arms calling the methods.
- `refresh`: compute `file_summary`, `bin_stats`, `lot_summary` from `self.dataset_scope` before the active-dataset/active-item guards; keep `series`/`distribution`/`site_series`/`yield_trend` active-file only. Split `clear_views` so file-level aggregates are not cleared when only the active item is missing.

- [ ] **Step 6: Run tests to verify pass**

Run: `cargo test -p ft-app-core`
Expected: all existing and new tests pass.

---

### Task 2: Backend scope plumbing, scatter scope, scope-driven stats and marks

**Files:**
- Modify: `crates/ft-app-qt/src/backend.rs`
- Test: `crates/ft-app-qt/src/backend.rs` tests module

**Interfaces:**
- Produces:
  - `Backend` properties: `scopesJson` (`scopes_json`)
  - Q_INVOKABLE: `setDatasetScope(ids)`, `toggleDatasetScope(id, checked)`, `setChartScope(chart, mode, ids)`, `setChartScopeDatasets(chart, ids)`
  - `fn parse_id_list(text: &str) -> Vec<DatasetId>`
  - `fn scopes_json(state: &AppState) -> serde_json::Value`
  - `fn scope_limits(state: &AppState, scope: &[DatasetId], item: ItemId) -> (Option<f64>, Option<f64>)`
  - `compute_view(state: &AppState, selected_points: &[(u64, usize)]) -> ViewData` (no separate `marked_x` parameter; `ViewData` gains `marked_x: Vec<usize>`)
  - `datasets_json` items gain `"inScope": bool`
  - `stats_json` becomes scatter-scope stats `{mean, std, count}`.
- Consumes: Task 1 `AppState` scope fields/methods.

- [ ] **Step 1: Write failing tests**

Add helper and tests in `crates/ft-app-qt/src/backend.rs` tests module:

```rust
fn two_file_state(tag: &str) -> (AppState, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("ft-scope-{}-{}", tag, std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let sample = "Auto Test Report\nDevice Name,DUT\nResult,UUT,V\n, ,0,10\nPass,1,1\nPass,2,2\nPass,3,3\n";
    let a = dir.join("a.csv");
    let b = dir.join("b.csv");
    std::fs::write(&a, sample).unwrap();
    std::fs::write(&b, sample).unwrap();
    let mut state = AppState::new();
    state.append_files(&[
        a.to_string_lossy().into_owned(),
        b.to_string_lossy().into_owned(),
    ]).unwrap();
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
    let a = state.datasets[0];
    state.selected_points = vec![(a.0, 1)];
    let view = compute_view(&state, &[(a.0, 1)]);
    let payload: serde_json::Value = serde_json::from_str(&view.snapshot.series_json.to_string()).unwrap();
    assert_eq!(payload["series"].as_array().unwrap().len(), 2);
    assert_eq!(view.point_datasets.iter().filter(|id| **id == a).count(), 3);
    let stats: serde_json::Value = serde_json::from_str(&view.snapshot.stats_json.to_string()).unwrap();
    assert_eq!(stats["count"], json!(6));

    state.set_dataset_scope(vec![a]);
    let view = compute_view(&state, &[(a.0, 1)]);
    assert!(view.point_datasets.iter().all(|id| *id == a));
    let stats: serde_json::Value = serde_json::from_str(&view.snapshot.stats_json.to_string()).unwrap();
    assert_eq!(stats["count"], json!(3));
    let datasets: serde_json::Value = serde_json::from_str(&view.snapshot.datasets_json.to_string()).unwrap();
    assert_eq!(datasets[0]["inScope"], json!(true));
    assert_eq!(datasets[1]["inScope"], json!(false));
    let _ = std::fs::remove_dir_all(dir);
}
```

Note: `AppState.selected_points` does not exist; use `selected_points` passed to `compute_view` and assert `view.marked_x` is empty when scope excludes the marked dataset. Replace the first `state.selected_points` line accordingly:

```rust
let view = compute_view(&state, &[(a.0, 1)]);
assert_eq!(view.marked_x.len(), 1);
state.set_dataset_scope(vec![state.datasets[1]]);
let view = compute_view(&state, &[(a.0, 1)]);
assert!(view.marked_x.is_empty(), "范围外标记不显示");
```

- [ ] **Step 2: Run tests to verify failure**

Run: `cargo test -p ft-app-qt scope_ scatter_uses -- --nocapture`
Expected: compile errors for missing `ScopeMode` import, `scopes_json`, `compute_view` signature, `marked_x`.

- [ ] **Step 3: Add backend properties and scope invokables**

In `backend.rs`:
- Import `ScopeMode` from `ft_api`.
- Add `#[qproperty(QString, scopes_json, cxx_name = "scopesJson")]`.
- Add `scopes_json: QString` to `BackendRust`, `Snapshot`, `Default`, and apply in `refresh`/`apply_loaded`.
- Implement `parse_id_list`: split on `,`, trim, parse `u64`, map to `DatasetId`.
- Implement `scopes_json(state)` returning:
```json
{
  "global": [1,2],
  "charts": {
    "site": {"mode":"global","datasets":[],"effective":[1,2]},
    "histogram": {"mode":"global","datasets":[],"effective":[1,2]},
    "yield": {"mode":"global","datasets":[],"effective":[1,2]}
  }
}
```
Use `state.chart_scope(key)` and `state.scope_for_chart(key)` for the three special keys.
- In `compute_view`, build `datasets_json` with `"inScope": state.dataset_scope.contains(id)`.
- Implement Q_INVOKABLE methods:
  - `set_dataset_scope(ids)`: `state.dispatch(Command::SetDatasetScope { datasets: parse_id_list(...) })`, refresh.
  - `toggle_dataset_scope(id, checked)`: `state.toggle_dataset_scope(DatasetId(id), checked)`, refresh.
  - `set_chart_scope(chart, mode, ids)`: parse mode `global|current|custom`, dispatch `Command::SetChartScope`, refresh.
  - `set_chart_scope_datasets(chart, ids)`: read existing `state.chart_scope`, keep mode (force custom), dispatch with parsed ids, refresh.
- Guard all with `loading` check like existing invokables.

- [ ] **Step 4: Implement `scope_limits`, scatter scope, stats and mark recomputation**

- `scope_limits(state, scope, item)`:
  1. Candidate order: active dataset if in `scope`, then each id in `scope` in order, skipping duplicates.
  2. For each candidate, get dataset from `state.catalog`; find test item `item`; if found and (`lower_limit.is_some() || upper_limit.is_some()`), return that pair.
  3. Return `(None, None)`.
- Change `compute_view` signature to `(state, selected_points)`:
  - Loop scatter datasets over `state.scope_for_chart("scatter")`.
  - Build a `HashSet<(u64, usize)>` from `selected_points`; when pushing a point also push `x as usize` to `marked_x` if the point is selected.
  - Compute `stats_json` from `ft_stats::compute_stats_for_values(&ys)` (serialize `mean`, `std`, `count: total_count`).
  - Return `marked_x` in `ViewData`; remove `BackendRust.marked_x` and update `rebuild`, `apply_loaded`, `open_paths`, `select_rect`, `clear_selection`, `set_active_dataset` to use `selected_points` only.
  - `selected_json = qjson(&view.marked_x)` and `marked_count = marked_x.len() as i32`.
- Update `open_paths` call `compute_view(&state, &[])` and existing tests that call `compute_view`.

- [ ] **Step 5: Run tests**

Run: `cargo test -p ft-app-qt`
Expected: new tests pass; update existing tests for new `compute_view` signature and `marked_x` behavior.

---

### Task 3: Scope-aware Site payload, Site stats and cross-file selection

**Files:**
- Modify: `crates/ft-app-qt/src/backend.rs`
- Modify: `crates/ft-app-qt/ui/SiteChart.qml`
- Test: `crates/ft-app-qt/src/backend.rs` tests module

**Interfaces:**
- Produces:
  - `fn site_payload(state: &AppState, scope: &[DatasetId], selected_points: &[(u64, usize)]) -> serde_json::Value`
  - Backend property `siteStatsJson` (`site_stats_json`)
  - Q_INVOKABLE `selectPoints(points: &QString) -> i32`
  - Site payload sites: `{id, count, values, rows, datasets, marked}`
  - `site_stats_json`: `{mean, std, count}`
- Consumes: Task 1 scope, Task 2 `scope_limits`.

- [ ] **Step 1: Write failing tests**

Add tests:

```rust
#[test]
fn site_payload_merges_sites_across_scoped_files() {
    let dir = std::env::temp_dir().join(format!("ft-site-scope-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let sample = "Auto Test Report\nDevice Name,DUT\nResult,UUT,V,Site\n, ,0,10,0\nPass,1,1,1\nPass,2,2,1\nPass,3,3,2\n";
    let a = dir.join("a.csv");
    let b = dir.join("b.csv");
    std::fs::write(&a, sample).unwrap();
    std::fs::write(&b, sample).unwrap();
    let mut state = AppState::new();
    state.append_files(&[
        a.to_string_lossy().into_owned(),
        b.to_string_lossy().into_owned(),
    ]).unwrap();
    let (da, db) = (state.datasets[0], state.datasets[1]);
    let scope = vec![da, db];
    let payload = site_payload(&state, &scope, &[]);
    let sites = payload["sites"].as_array().unwrap();
    let s1 = sites.iter().find(|s| s["id"] == json!(1)).unwrap();
    assert_eq!(s1["count"], json!(4));
    assert_eq!(s1["datasets"], json!([da.0, da.0, db.0, db.0]));
    assert_eq!(s1["rows"], json!([1, 2, 1, 2]));
    assert_eq!(payload["lower"], json!(0.0));
    assert_eq!(payload["upper"], json!(10.0));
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
    let sample = "Auto Test Report\nDevice Name,DUT\nResult,UUT,V\n, ,0,10\nPass,1,1\nPass,2,2\n";
    let a = dir.join("a.csv");
    let b = dir.join("b.csv");
    std::fs::write(&a, sample).unwrap();
    std::fs::write(&b, sample).unwrap();
    let mut state = AppState::new();
    state.append_files(&[
        a.to_string_lossy().into_owned(),
        b.to_string_lossy().into_owned(),
    ]).unwrap();
    let (da, db) = (state.datasets[0], state.datasets[1]);
    let points = format!("[{{\"dataset\":{},\"row\":1}},{{\"dataset\":{},\"row\":1}}]", da.0, db.0);
    let count = apply_select_points(&mut state, &points);
    assert_eq!(count, 2);
    assert_eq!(state.selected_points.len(), 2);
    assert!(state.selected_points.contains(&(da.0, 1)));
    assert!(state.selected_points.contains(&(db.0, 1)));
    let _ = std::fs::remove_dir_all(dir);
}
```

Note: the last test uses a helper `apply_select_points` introduced in this task so the logic is testable without Qt. Define `fn apply_select_points(state: &mut AppState, json: &str) -> usize` in `backend.rs`; `Backend::select_points` calls it, then updates marks/selection and refreshes.

- [ ] **Step 2: Run tests to verify failure**

Run: `cargo test -p ft-app-qt site_payload_ site_stats_ select_points_ -- --nocapture`
Expected: compile errors for missing functions/fields.

- [ ] **Step 3: Implement `site_payload` and `site_stats_json`**

- Replace the `state.site_series`-based `site_json` block in `compute_view` with:
  - `let site_scope = state.scope_for_chart("site");`
  - `let site = site_payload(state, &site_scope, selected_points);`
  - Serialize `site` as `site_json`; `site_stats_json` from `site["stats"]`.
- `site_payload`:
  - Return `{ "sites": [], "lower": null, "upper": null, "stats": {mean:null,std:null,count:0} }` when no active item.
  - Iterate `scope`; execute `Query::SiteSeries { dataset, item: Some(item), filter: state.filter }`; skip errors.
  - Merge by site id (`BTreeMap<i32, Vec<(f64, usize, u64, bool)>>`): for each site, zip `values` and `rows`, skip non-finite, mark from `selected_points` set.
  - Sort site ids; output `id`, `count`, `values`, `rows`, `datasets`, `marked`.
  - `lower/upper` from `scope_limits(state, scope, item)`.
  - `stats` from all merged finite values via `ft_stats::compute_stats_for_values`.
- Add `site_stats_json` property to cxx bridge, `BackendRust`, `Snapshot`, Default, `refresh`, `apply_loaded`.

- [ ] **Step 4: Implement dataset-qualified selection**

- Add `apply_select_points(state: &mut AppState, json: &str) -> usize`:
  - Deserialize `Vec<PointRef { dataset: u64, row: usize }>`.
  - Keep points whose dataset exists in `state.datasets` and `row < dataset.n_rows()`.
  - Set `state.selected_points` (new field? `selected_points` lives in `BackendRust`, not `AppState`). To make the pure helper testable, put `selected_points` in `AppState` instead of `BackendRust` OR have the helper accept `&mut Vec<(u64, usize)>`. Prefer: change helper signature to `fn apply_select_points(state: &AppState, selected: &mut Vec<(u64, usize)>, json: &str) -> usize`. The test uses a local `selected` vec and asserts its contents; also assert `state` unchanged. This avoids moving `selected_points` into `AppState`.
  - Implementation: parse JSON, filter valid dataset ids and row bounds, replace `selected` with filtered points, return count.
- In `Backend`:
  - Add Q_INVOKABLE `selectPoints(points: &QString) -> i32`.
  - `select_points`: call `apply_select_points(&backend.state, &mut backend.selected_points, &points.to_string())`, call `backend.set_selection(backend.selected_points.clone())`, `refresh()`, return count.
  - `select_rows`: parse comma rows, build JSON/points for active dataset, call same path; return parsed count.
  - Update `clear_selection` and `select_rect` to only modify `selected_points` and call `set_selection`/`refresh`.
  - `set_selection` stays as is (builds `Selection::Rows` for active dataset).
- Update `compute_view` to compute `marked_x` from `selected_points` as in Task 2.

- [ ] **Step 5: Update `SiteChart.qml`**

- `pointRowAt` → `pointAt(px, py)`: use `list[s].datasets || []`; return `{dataset: datasets[k], row: rows[k]}` or `null`; skip if either undefined.
- `rowsInRect`: collect `{dataset, row}` objects from `datasets[k]` and `rows[k]`.
- `markAt`: `var point = page.pointAt(px, py); if (point) page.backend.selectPoints(JSON.stringify([point]))`.
- `markRows(points)`: `page.backend.selectPoints(JSON.stringify(points))`.
- Keep drawing logic unchanged.

- [ ] **Step 6: Run tests and QML smoke check**

Run: `cargo test -p ft-app-qt`
Expected: new Site tests pass.
Run a QML load check for `SiteChart.qml` via existing `target/qml-tests/site-bar-chart-check.qml` or `qml.exe`; ensure no syntax errors.

---

### Task 4: Scope-aware Histogram payload

**Files:**
- Modify: `crates/ft-app-qt/src/backend.rs`
- Test: `crates/ft-app-qt/src/backend.rs` tests module

**Interfaces:**
- Produces: `fn distribution_payload(state: &AppState, scope: &[DatasetId]) -> serde_json::Value`
- Consumes: Task 1 scope, Task 2 `scope_limits`.

- [ ] **Step 1: Write failing test**

```rust
#[test]
fn distribution_payload_merges_scoped_files() {
    let (state, dir) = two_file_state("hist");
    let (a, b) = (state.datasets[0], state.datasets[1]);
    let all = distribution_payload(&state, &[a, b]);
    assert_eq!(all["count"], json!(6));
    assert_eq!(all["mean"], json!(2.0));
    let only = distribution_payload(&state, &[a]);
    assert_eq!(only["count"], json!(3));
    let _ = std::fs::remove_dir_all(dir);
}
```

- [ ] **Step 2: Run test to verify failure**

Run: `cargo test -p ft-app-qt distribution_payload_ -- --nocapture`
Expected: compile error for missing `distribution_payload`.

- [ ] **Step 3: Implement `distribution_payload`**

- Replace the `state.distribution` block in `compute_view` with `distribution_payload(state, &state.scope_for_chart("histogram"))`.
- Implementation:
  - Return `{}` when no active item or no dataset in scope yields the item.
  - For each dataset in scope, execute `Query::Distribution { dataset, item, iqr_k: if state.iqr_filter { Some(1.5) } else { None } }`; skip errors.
  - First success sets `name`, `unit`.
  - Extend merged `values` with `distribution.values` (already finite and IQR-filtered).
  - Compute `stats = ft_stats::compute_stats_for_values(&values)`; `bin_count = ft_stats::compute_bins(&values, 10, 150).max(1)`.
  - `(lower, upper) = scope_limits(state, scope, item)`.
  - Build JSON with `name`, `unit`, `lower`, `upper`, `mean`, `std`, `count: stats.total_count`, `edges`, `counts` via existing `histogram(&values, bin_count)`.
- Remove direct use of `state.distribution` in `compute_view`; keep `AppState.distribution` for compatibility/tests.

- [ ] **Step 4: Run tests**

Run: `cargo test -p ft-app-qt`
Expected: histogram test passes, existing distribution tests unaffected.

---

### Task 5: Scope-aware Yield payload

**Files:**
- Modify: `crates/ft-api/src/query.rs`
- Modify: `crates/ft-analysis/src/query.rs`
- Modify: `crates/ft-app-qt/src/backend.rs`
- Test: `crates/ft-app-qt/src/backend.rs` tests module

**Interfaces:**
- Produces:
  - `Query::YieldTrendMulti { datasets: Vec<DatasetId>, item: ItemId }`
  - `QueryResult::YieldTrend(Vec<f64>)` reused for multi-dataset overall cumulative yield.
  - `fn yield_payload(state: &AppState, scope: &[DatasetId]) -> serde_json::Value`
- Consumes: Task 1 scope.

- [ ] **Step 1: Write failing test**

```rust
#[test]
fn yield_payload_is_overall_cumulative_across_scope() {
    let dir = std::env::temp_dir().join(format!("ft-yield-scope-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let sample = "Auto Test Report\nDevice Name,DUT\nResult,UUT,V\n, ,0,10\nPass,1,1\nFail,2,2\nPass,3,3\n";
    let a = dir.join("a.csv");
    let b = dir.join("b.csv");
    std::fs::write(&a, sample).unwrap();
    std::fs::write(&b, sample).unwrap();
    let mut state = AppState::new();
    state.append_files(&[
        a.to_string_lossy().into_owned(),
        b.to_string_lossy().into_owned(),
    ]).unwrap();
    let (da, db) = (state.datasets[0], state.datasets[1]);
    let one = yield_payload(&state, &[da]);
    assert_eq!(one["values"], json!([100.0, 50.0, 66.67]));
    let both = yield_payload(&state, &[da, db]);
    assert_eq!(both["values"], json!([100.0, 50.0, 66.67, 75.0, 60.0, 66.67]));
    let _ = std::fs::remove_dir_all(dir);
}
```

- [ ] **Step 2: Run test to verify failure**

Run: `cargo test -p ft-app-qt yield_payload_ -- --nocapture`
Expected: compile errors for missing `yield_payload` / `YieldTrendMulti`.

- [ ] **Step 3: Add `Query::YieldTrendMulti`**

- In `crates/ft-api/src/query.rs`, add variant:
```rust
YieldTrendMulti {
    datasets: Vec<DatasetId>,
    item: ItemId,
},
```
- In `crates/ft-analysis/src/query.rs`, handle it by iterating datasets in order, accumulating `pass`/`total` across all rows, rounding to 2 decimals as existing `yield_trend` does, and returning `QueryResult::YieldTrend(out)`.
- Keep existing `YieldTrend` unchanged.

- [ ] **Step 4: Implement `yield_payload`**

- Replace `state.yield_trend` usage in `compute_view` with `yield_payload(state, &state.scope_for_chart("yield"))`.
- `yield_payload` returns `{ "groupBy": state.group_by.label(), "values": values }`; use `state.active_item` and `state.engine.execute(&Query::YieldTrendMulti { datasets: scope.to_vec(), item })`; on error return empty values.

- [ ] **Step 5: Run tests**

Run: `cargo test -p ft-app-qt`
Expected: new yield test passes; existing `state.yield_trend` tests still pass.

---

### Task 6: Scope-aware Box and Site bar payloads

**Files:**
- Modify: `crates/ft-app-qt/src/backend.rs`
- Test: `crates/ft-app-qt/src/backend.rs` tests module

**Interfaces:**
- Produces:
  - `fn box_payload(state: &AppState, scope: &[DatasetId], selected_points: &[(u64, usize)]) -> serde_json::Value`
  - `fn site_bar_payload(state: &AppState, scope: &[DatasetId], selected_points: &[(u64, usize)]) -> serde_json::Value`
- Consumes: Task 1 scope, Task 2 `scope_limits`.

- [ ] **Step 1: Write failing test**

```rust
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
```

- [ ] **Step 2: Run test to verify failure**

Run: `cargo test -p ft-app-qt box_and_site_bar_follow_scope -- --nocapture`
Expected: compile errors for old signatures.

- [ ] **Step 3: Update payload functions and call sites**

- Change `site_bar_payload` signature to accept `scope`; iterate `scope` instead of `state.datasets`.
- Change `box_payload` signature to accept `scope`; iterate `scope` instead of `state.datasets`.
- In `box_payload`:
  - `byFile` uses each file's own `series.lower_limit/upper_limit`.
  - `bySite` uses `scope_limits(state, scope, item)` instead of `active_lower/active_upper`; remove `active_lower/active_upper` tracking if unused.
- In `compute_view`, call both with `&state.scope_for_chart("box")` / `&state.scope_for_chart("sitebar")` (both resolve global since no override configured).
- Update existing tests `box_payload_groups_by_file_and_by_site`, `site_bar_payload_*` to pass `&state.datasets` scope; add scope assertions from Step 1.

- [ ] **Step 4: Run tests**

Run: `cargo test -p ft-app-qt`
Expected: all box/site-bar tests pass.

---

### Task 7: DataPanel global scope controls and AppCheckbox

**Files:**
- Create: `crates/ft-app-qt/ui/AppCheckbox.qml`
- Modify: `crates/ft-app-qt/ui/DataPanel.qml`
- Test: `target/qml-tests/scope-ui-check.qml` (temporary QML harness)

**Interfaces:**
- Consumes: `datasets[i].inScope`, `backend.toggleDatasetScope(id, checked)`, `backend.setDatasetScope(idsCsv)`.
- Produces: `AppCheckbox` component with `checked: bool`, `signal toggled(bool checked)`.

- [ ] **Step 1: Create `AppCheckbox.qml`**

18×18 checkbox using `Theme.accent`, `Theme.border`, `Theme.bgContent`; `MouseArea` emits `toggled(!checked)` without mutating the bound `checked` property; show a white check mark when checked.

- [ ] **Step 2: Update `DataPanel.qml`**

- Add `readonly property int scopedCount` counting `modelData.inScope === true`.
- Dataset row: add `AppCheckbox` at left (`anchors.leftMargin: Theme.spaceSm`, vertical center), bind `checked: modelData.inScope === true`, `onToggled: panel.backend.toggleDatasetScope(modelData.id, checked)`.
- Shift name left margin to leave room for checkbox (e.g. `Theme.spaceLg + 18`).
- Dataset header row: add small “全选” / “清空” `AppButton` (ghost) that call `backend.setDatasetScope(idsCsv)` with all dataset ids or `""`.
- Show a small hint `未选择文件，图表将为空` when `datasets.length > 0 && scopedCount === 0`.

- [ ] **Step 3: Create QML harness and run**

Create `target/qml-tests/scope-ui-check.qml` with a mock backend (`QtObject` with `toggleDatasetScope`, `setDatasetScope`, `loading: false`, `activeItem: 1`, `selectItem`), mock `datasets` with `inScope` values, and `DataPanel`. Assert:
- checkboxes reflect `inScope`;
- toggling emits backend call;
- “清空” calls `setDatasetScope("")`;
- hint visible when `scopedCount === 0`.

Run: `& "D:\Qt\6.8.3\msvc2022_64\bin\qml.exe" target\qml-tests\scope-ui-check.qml`
Expected: exit 0 and no assertion failure.

---

### Task 8: Inspector file-scope controls and Main wiring

**Files:**
- Modify: `crates/ft-app-qt/ui/Main.qml`
- Modify: `crates/ft-app-qt/ui/InspectorPanel.qml`
- Test: `target/qml-tests/scope-inspector-check.qml` (temporary QML harness)

**Interfaces:**
- Consumes: Task 2 `scopesJson`, `setChartScope(chart, mode, ids)`, `setChartScopeDatasets(chart, ids)`, Task 3 `siteStatsJson`.
- Produces:
  - Main properties `scopes`, `siteStats`; `inspectorStats` selects `distribution` / `siteStats` / `stats`.
  - InspectorPanel optional properties `scopes`, `datasets`; signals `fileScopeModeEdited(string mode, string ids)`, `fileScopeDatasetsEdited(string ids)`.

- [ ] **Step 1: Wire Main.qml**

- Add `property var scopes: JSON.parse(backend.scopesJson)` and `property var siteStats: JSON.parse(backend.siteStatsJson)`.
- Change `inspectorStats`:
```qml
readonly property var inspectorStats: window.activeChartKey === "histogram"
    ? window.distribution
    : (window.activeChartKey === "site" ? window.siteStats : window.stats)
```
- Add `"fileScope": true` to capabilities for `site`, `histogram`, `yield`.
- Pass `scopes: window.scopes`, `datasets: window.datasets` to `InspectorPanel`; wire:
```qml
onFileScopeModeEdited: function(mode, ids) {
    backend.setChartScope(window.activeChartKey, mode, ids);
}
onFileScopeDatasetsEdited: function(ids) {
    backend.setChartScopeDatasets(window.activeChartKey, ids);
}
```

- [ ] **Step 2: Add InspectorPanel controls**

- Add optional properties `property var scopes: ({})`, `property var datasets: []` and the two signals.
- Helpers:
```qml
function scopeEntry() {
    var charts = panel.scopes && panel.scopes.charts ? panel.scopes.charts : {};
    return charts[panel.chartKey] || { mode: "global", datasets: [], effective: [] };
}
function scopeModeIndex() {
    var mode = panel.scopeEntry().mode || "global";
    return mode === "current" ? 1 : (mode === "custom" ? 2 : 0);
}
function scopeEffectiveIds() {
    return panel.scopeEntry().effective || [];
}
function scopeHas(id) {
    return panel.scopeEffectiveIds().indexOf(id) >= 0;
}
```
- Add `fileScope` to `dataLabels` (`"文件范围"`) and `hasAnyControl`.
- In the data group, add a `RowLayout` visible when `panel.can("fileScope") && panel.matches("文件范围")`:
  - label “文件范围”;
  - `AppComboBox` model `["跟随全局", "仅当前文件", "自定义"]`, `currentIndex: panel.scopeModeIndex()`;
  - `onActivated`: mode = `["global","current","custom"][index]`; if custom, `ids = panel.scopeEffectiveIds().join(",")` else `""`; emit `fileScopeModeEdited(mode, ids)`.
  - small text showing `panel.scopeEffectiveIds().length + " 个文件"`.
- Below it, when `scopeEntry().mode === "custom" && panel.matches("文件范围")`, add `Repeater` over `panel.datasets`:
  - each row `AppCheckbox { checked: panel.scopeHas(modelData.id); onToggled: ... }` + filename;
  - on toggle, build ids from `panel.datasets` filtered by current effective plus/minus id, emit `fileScopeDatasetsEdited(ids.join(","))`.
- Keep custom list inside the existing `ScrollView`; no new required properties so existing QML harnesses still load.

- [ ] **Step 3: Create QML harness and run**

Create `target/qml-tests/scope-inspector-check.qml` with a mock backend and `InspectorPanel` for `chartKey: "histogram"`, `capabilities: { "fileScope": true }`, `scopes` with `histogram.mode = "global"`, and two datasets. Assert:
- “文件范围” label appears in `dataLabels`;
- combo currentIndex is 0;
- switching to custom emits `fileScopeModeEdited("custom", "1,2")`;
- toggling a custom dataset emits `fileScopeDatasetsEdited` with updated ids.

Run: `& "D:\Qt\6.8.3\msvc2022_64\bin\qml.exe" target\qml-tests\scope-inspector-check.qml`
Expected: exit 0 and no assertion failure.

---

### Task 9: Integration verification and regression cleanup

**Files:**
- Modify: any tests/QML impacted by earlier tasks.
- Test: full workspace.

**Interfaces:**
- Consumes: all previous tasks.

- [ ] **Step 1: Run formatter and unit tests**

Run:
```
cargo fmt --check
cargo test -p ft-app-core
cargo test -p ft-app-qt
```
Expected: all pass. Fix any signature mismatches from `compute_view`, `box_payload`, `site_bar_payload`, or `refresh` changes.

- [ ] **Step 2: Run clippy and build**

Run:
```
cargo clippy --workspace --all-targets -- -D warnings
cargo build -p ft-app-qt
```
Expected: clean build, no warnings.

- [ ] **Step 3: GUI smoke test with two files**

Run the built app with two sample report files. Verify:
- DataPanel shows both files checked by default; charts show both.
- Unchecking one file updates scatter/Site/Site bar/box/histogram/Yield/summary/bins/lot.
- Switching active file does not change global-scope charts.
- Site/Histogram/Yield inspector shows “文件范围”; selecting “仅当前文件” changes only that chart; selecting “自定义” seeds from current effective files.
- Site chart cross-file click marks the correct file/row; scatter highlight matches.
- Empty global scope shows empty chart states, no crash.
- Re-enable all files and confirm everything returns.

- [ ] **Step 4: Final report**

Summarize changed files, tests run, and any remaining issues. Do not commit because the workspace already contains unrelated uncommitted work.
