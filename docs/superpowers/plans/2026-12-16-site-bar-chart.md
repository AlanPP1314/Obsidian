# Site Bar Chart Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a per-chart Site bar chart that shows the current test item's sample count per Site, splits Fail samples by spec limits, overlays marked parts, and lets the chart choose its own file.

**Architecture:** The Qt backend emits a `siteBarJson` payload containing per-file Site summaries for the active test item. `SiteBarChart.qml` renders the selected file from that payload and keeps its file choice locally. `Main.qml` passes per-page display settings and capabilities into the existing inspector, and all chart pages default to the pan tool.

**Tech Stack:** Rust, CXX-Qt bridge, Qt 6 QML (Quick, Layouts), serde_json.

**Spec:** `docs/superpowers/specs/2026-12-16-site-bar-chart-design.md`

## Global Constraints

- Do not change `.ftc` v2, statistics, numpy, query, or import semantics.
- Keep `ft-domain` a leaf; `ft-app-core` must not depend on GUI; `ft-cli` must not link GUI.
- Do not run `cargo update` and do not commit the dirty worktree.
- Fail uses the current test item's LSL/USL in each file, not the part-level `Result`.
- Site counts always use `Filter::All`; the data filter must not change the Fail denominator.
- Mark counts apply only to the active dataset; other files show zero marked samples.

## Review Focus

- A file missing the active test item must still appear in the file selector and show an empty-state message, not stale bars.
- Choosing a file in the Site bar chart must not change the app's active dataset or any other chart.
- Mark overlay must appear only when the chart is showing the active dataset, and mark changes must not reset the chart's zoom or pan.
- A file without spec limits must show no Fail segments and no Fail percentage labels.
- Switching, removing, or clearing datasets must clear stale selected rows so old row numbers cannot light up a new file.

---

### Task 1: Backend per-file Site summary payload

**Files:**
- Modify: `crates/ft-app-qt/src/backend.rs`
- Test: `crates/ft-app-qt/src/backend.rs` (`#[cfg(test)] mod tests`)

**Interfaces:**
- Produces `fn site_bar_payload(state: &AppState, selected_rows: &[usize]) -> serde_json::Value`.
- Produces QML property `siteBarJson` (`QString`), containing:
  ```json
  {
    "item": 1,
    "itemName": "Item 1",
    "datasets": [
      {
        "id": 1,
        "file": "sample.csv",
        "active": true,
        "total": 3,
        "fail": 1,
        "hasLimits": true,
        "sites": [
          { "id": 1, "total": 2, "fail": 0, "marked": 1, "markedFail": 0 }
        ]
      }
    ]
  }
  ```
- Consumes existing `AppState`, `Query::SiteSeries`, `ft_io::value::is_pass_token`, and `selected_rows`.

- [x] **Step 1: Write the failing payload tests**

Add these tests to `crates/ft-app-qt/src/backend.rs`:

```rust
#[test]
fn site_bar_payload_uses_item_limits_and_marks() {
    let dir = std::env::temp_dir().join(format!("ft-site-bar-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("sample.csv");
    let sample = "Auto Test Report\nDevice Name,DUT123\nLot No.,LOT-001\nEn#,1\nResult,UUT,1,Site\n, ,0,0\n, ,2,0\nPass,1,1.5,1\nFail,2,2.5,2\nPass,3,1.0,1\n";
    std::fs::write(&path, sample).unwrap();

    let mut state = AppState::new();
    state.append_files(&[path.to_string_lossy().into_owned()]).unwrap();
    let payload = site_bar_payload(&state, &[1]);
    assert_eq!(payload["item"], json!(1));
    let datasets = payload["datasets"].as_array().unwrap();
    assert_eq!(datasets.len(), 1);
    let entry = &datasets[0];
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
fn site_bar_payload_keeps_files_without_active_item() {
    let dir = std::env::temp_dir().join(format!("ft-site-bar-missing-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("sample.csv");
    let sample = "Auto Test Report\nResult,UUT,5\n, ,0\n, ,10\nPass,1,1.5\n";
    std::fs::write(&path, sample).unwrap();

    let mut state = AppState::new();
    state.append_files(&[path.to_string_lossy().into_owned()]).unwrap();
    state.active_item = Some(ItemId(2));
    state.refresh();

    let payload = site_bar_payload(&state, &[]);
    let entry = &payload["datasets"][0];
    assert_eq!(entry["sites"].as_array().unwrap().len(), 0);
    assert_eq!(entry["total"], json!(0));
    assert_eq!(entry["fail"], json!(0));
    assert_eq!(entry["hasLimits"], json!(false));

    let _ = std::fs::remove_dir_all(&dir);
}
```

- [x] **Step 2: Run the tests to verify they fail**

Run: `./scripts/build.ps1 test --package ft-app-qt site_bar_payload`
Expected: compile error because `site_bar_payload` is not defined.

- [x] **Step 3: Implement `site_bar_payload`**

In `crates/ft-app-qt/src/backend.rs`, add a pure helper. It must:

1. Return `json!({ "item": 0, "itemName": "", "datasets": [] })` when `state.active_item` is `None`.
2. Build `let marked_set: std::collections::HashSet<usize> = selected_rows.iter().copied().collect();`.
3. Take `itemName` from the active dataset's test item info for the active item; fall back to `state.series` when needed.
4. For each `dataset_id` in `state.datasets`, execute:
   `state.engine.execute(&Query::SiteSeries { dataset, item, filter: Filter::All })`.
5. On a missing item or query error, push an entry with `id`, `file`, `active`, `total: 0`, `fail: 0`, `hasLimits: false`, `sites: []`.
6. On success, set `has_limits = series.lower_limit.is_some() || series.upper_limit.is_some()`.
7. For each `site_id` in `series.sites`, iterate `series.site_values[site_id]` with the parallel `series.site_rows[site_id]`; skip non-finite values, and fall back to the value index when a row entry is missing. A value is Fail when `value < lower_limit` or `value > upper_limit` for whichever limits exist.
8. Count `total`, `fail`, `marked` (row is in `marked_set` and the dataset is `state.active_dataset`), and `markedFail` (marked and Fail).
9. Sort sites by the order in `series.sites` (already ascending) and emit `{ id, total, fail, marked, markedFail }`.

- [x] **Step 4: Wire `siteBarJson` through the backend**

- Add `#[qproperty(QString, site_bar_json, cxx_name = "siteBarJson")]` to the CXX-Qt bridge.
- Add `site_bar_json: QString` to `BackendRust`, initialized to `QString::from("{}")`.
- Add `site_bar_json: QString` to `Snapshot`.
- In `compute_view`, compute `let site_bar_json = qjson(&site_bar_payload(state, selected_rows));` and put it in the snapshot.
- Set the new property in both `apply_loaded` and `refresh`.

- [x] **Step 5: Clear stale selected rows on dataset changes**

In `remove_dataset`, `clear_datasets`, and `set_active_dataset`, call `backend.selected_rows.clear()` alongside the existing `backend.marked_x.clear()`.

- [x] **Step 6: Run the tests to verify they pass**

Run: `./scripts/build.ps1 test --package ft-app-qt site_bar_payload`
Expected: both tests pass.

- [x] **Step 7: Run formatting and clippy checks**

Run: `./scripts/build.ps1 fmt --all -- --check`
Run: `./scripts/build.ps1 clippy --package ft-app-qt --all-targets -- "-D" "warnings"`
Expected: exit code 0 for both.

---

### Task 2: Standalone Site bar chart component

**Files:**
- Create: `crates/ft-app-qt/ui/SiteBarChart.qml`
- Test: `target/qml-tests/site-bar-chart-check.qml` (gitignored temporary harness)

**Interfaces:**
- Produces `SiteBarChart` root `Item` with:
  - `required property var chartData`
  - `required property bool showFail`
  - `required property bool showMarked`
  - `property string tool: "pan"`
  - `property int resetToken: 0`
  - `readonly property var datasets`
  - `property int selectedDatasetId: -1`
  - `property bool manualSelection: false`
  - `property string manualFile: ""`
  - `property string viewSignature: ""`
  - `readonly property int selectedIndex`
  - `readonly property int selectorIndex`
  - `readonly property var selectedData`
  - `readonly property string summaryText`
  - `function dataSignature()`
  - `function siteSegments(site)`
  - `function selectDataset(index)`
  - `function syncSelection(forceReset)`
  - `function resetView()`
  - `function resetChartView()`
- Consumes the `siteBarJson` shape from Task 1.

- [x] **Step 1: Write the failing QML harness**

Create `target/qml-tests/site-bar-chart-check.qml`:

```qml
import QtQuick
import "../../crates/ft-app-qt/ui"

Window {
    id: root
    width: 900
    height: 600
    visible: true

    property var failures: []
    property int step: 0

    function near(a, b) { return Math.abs(a - b) < 1e-6; }

    function expect(name, actual, wanted) {
        if (JSON.stringify(actual) !== JSON.stringify(wanted)) {
            root.failures.push(name + ": got " + JSON.stringify(actual)
                + ", wanted " + JSON.stringify(wanted));
        }
    }

    function expectNear(name, actual, wanted) {
        if (!root.near(actual, wanted)) {
            root.failures.push(name + ": got " + actual + ", wanted " + wanted);
        }
    }

    function entries(marked, fail, total, hasLimits, sites) {
        return {
            "item": 1,
            "itemName": "Item 1",
            "datasets": [
                { "id": 1, "file": "a.csv", "active": true, "total": total, "fail": fail,
                  "hasLimits": hasLimits, "sites": sites },
                { "id": 2, "file": "b.csv", "active": false, "total": 5, "fail": 0,
                  "hasLimits": false,
                  "sites": [{ "id": 1, "total": 5, "fail": 0, "marked": 0, "markedFail": 0 }] }
            ]
        };
    }

    function base(marked) {
        return root.entries(marked, 1, 6, true, [
            { "id": 1, "total": 6, "fail": 1, "marked": marked, "markedFail": 1 },
            { "id": 2, "total": 4, "fail": 1, "marked": 0, "markedFail": 0 }
        ]);
    }

    // ... threeFiles(), reloaded(), and step-wise assertions covering:
    // - fresh load computes view bounds from the incoming payload
    // - fail+mark segments sum to total
    // - mark changes keep dataSignature() stable
    // - selectDataset() sets a manual selection and selectorIndex follows it
    // - model replacement keeps the dropdown on the chart's file
    // - reload with reused dataset ids falls back to the active file
    // - an unrelated file's change keeps the current zoom/pan
}
```

The full working harness lives at `target/qml-tests/site-bar-chart-check.qml` and is regenerated before each execution.

- [x] **Step 2: Run the harness to verify it fails**

Run:

```powershell
$env:PATH='D:\Qt\6.8.3\msvc2022_64\bin;' + $env:PATH
$env:QT_QPA_PLATFORM='offscreen'
$env:QT_ASSUME_STDERR_HAS_CONSOLE='1'
& "D:\Qt\6.8.3\msvc2022_64\bin\qml.exe" target\qml-tests\site-bar-chart-check.qml
```

Expected: `SiteBarChart` is not a type (file does not exist). `QT_ASSUME_STDERR_HAS_CONSOLE=1` is required on Windows, otherwise `console.log` goes to the debugger instead of stderr.

- [x] **Step 3: Create `crates/ft-app-qt/ui/SiteBarChart.qml`**

Implement the component with:

- Local state: `property int selectedDatasetId: -1`, `property bool manualSelection: false`, `property string manualFile: ""`, `property string viewSignature: ""`.
- `dataSignature()` covers the selected dataset only (`id`, `file`, `total`, `fail`, `hasLimits`, per-site `id:total`). It must not include `marked` or `markedFail`, and other files' changes must not affect it.
- `syncSelection(forceReset)` picks the file (manual choice kept only when both id and file name still exist, so a reload that reuses dataset ids does not pin an unrelated file), then resets the view only when the selection changed, the selected dataset's signature changed, or `forceReset` is set.
- `onChartDataChanged`: call `syncSelection(false)` and repaint. `Component.onCompleted`: call `syncSelection(true)`.
- `resetView()`/`sites()`/`draw()` read the selected dataset directly from `chartData.datasets` via `selectedDataset()`, because property-change handlers run before dependent bindings are refreshed.
- Expose `readonly property int selectorIndex` for the file dropdown; its binding reads `datasetLabels` so a model replacement re-applies the chart's selection after Controls resets `currentIndex`.
- View state: `viewXMin`, `viewXMax`, `viewYMin`, `viewYMax`, `banding`, `bandX0`, `bandY0`, `bandX1`, `bandY1`, pan fields.
- `datasets` from `chartData.datasets`, `datasetLabels` as file names, `selectedIndex`, `selectedData`, `summaryText`.
- `siteSegments(site)`: clamp counts and return
  `{ passUnmarked, passMarked, failUnmarked, failMarked, total, fail }`.
  When `showFail` is false, set Fail counts to 0. When `showMarked` is false, set marked counts to 0.
- `plotRect()` same margins as `SiteChart.qml`.
- `resetView()`: x from 0 to `max(1, sites.length)`, y from 0 to `max(1, maxTotal * 1.2)`.
- `resetChartView()`: clear banding and double-click state, then call `resetView()`.
- `draw()`:
  - Empty states: no datasets, no selected data, or no sites.
  - Y-axis grid and integer tick labels; x-axis `S<id>` labels, skipping every Nth label when slots are narrow.
  - Bars at `slotWidth * 0.62`, stacked bottom-to-top: pass unmarked (`Theme.accent`), pass marked (`Theme.markMagenta`), Fail unmarked (`Theme.dotFail`), marked Fail (`#9B1B5A`).
  - Clip bars to `plotRect()`.
  - When `showFail && data.hasLimits && seg.fail > 0 && slotWidth >= 34`, draw `((fail / total) * 100).toFixed(1) + "%"` above the bar in `Theme.dotFail`.
  - Legend in the plot's top-right: “通过”, “Fail” only when the selected file has spec limits, “已标记” when any marked count exists, “标记Fail” when both apply. Use a translucent white background and skip the legend when it would be wider than the plot.
- Header: title “Site 柱状图”, `summaryText`, and `AppComboBox` with `model: page.datasetLabels`, `currentIndex: page.selectorIndex`, `onActivated: page.selectDataset(index)`.
- Interaction: `effectiveTool` is `"zoom"` when `tool === "zoom"`, otherwise `"pan"` (marking is not available here). Implement pan, wheel zoom, rubber-band zoom, and double-click reset.
- `onResetTokenChanged: resetChartView()`.

- [x] **Step 4: Run the harness to verify it passes**

Run the same `qml.exe` command from Step 2.
Expected: `SITE BAR CHECK PASSED` and exit code 0.

- [x] **Step 5: Run qmllint on the new component**

Run: `& "D:\Qt\6.8.3\msvc2022_64\bin\qmllint.exe" crates\ft-app-qt\ui\SiteBarChart.qml`
Expected: no syntax errors; existing module-import warnings are acceptable.

---

### Task 3: Register the page and wire Main

**Files:**
- Modify: `crates/ft-app-qt/ui/Main.qml`
- Modify: `crates/ft-app-qt/build.rs`

**Interfaces:**
- Consumes `SiteBarChart` from Task 2 and `backend.siteBarJson` from Task 1.
- Produces chart key `sitebar` with settings `showFail` and `showMarked`, both default `true`.

- [x] **Step 1: Add the QML file to the module build**

In `crates/ft-app-qt/build.rs`, add `"ui/SiteBarChart.qml"` to the `qml_files` list, immediately after `"ui/SiteChart.qml"`.

- [x] **Step 2: Add the page definition, settings, and capabilities to Main.qml**

- Add `property var siteBar: JSON.parse(backend.siteBarJson)` next to `site`.
- Add a `chartDefs` entry after `site`:
  `{ key: "sitebar", title: "Site 柱状图", detail: "按 Site 统计当前测试项样本数，区分 Fail 与已标记 part。", ready: true }`.
- Add `"sitebar": { "showFail": true, "showMarked": true }` to `chartSettings`.
- Add `"sitebar": { "fail": true, "marked": true }` to `chartCapabilities`.
- Add `"sitebar"` after `"site"` in the `pageIndexFor` order array.
- Change the StackLayout empty-state fallback from `7` to `8`.

- [x] **Step 3: Add the page to the StackLayout**

After the `SiteChart` child, add:

```qml
SiteBarChart {
    chartData: window.siteBar
    showFail: window.chartSettingFor("sitebar", "showFail", true)
    showMarked: window.chartSettingFor("sitebar", "showMarked", true)
    tool: window.chartTool
    resetToken: window.chartResetToken
}
```

- [x] **Step 4: Run qmllint**

Run: `& "D:\Qt\6.8.3\msvc2022_64\bin\qmllint.exe" crates\ft-app-qt\ui\Main.qml crates\ft-app-qt\ui\SiteBarChart.qml`
Expected: no syntax errors.

- [x] **Step 5: Build the Qt app**

Run: `./scripts/build.ps1 build --package ft-app-qt`
Expected: build succeeds, including QML cache generation.

---

### Task 4: Inspector controls for Fail and marked samples

**Files:**
- Modify: `crates/ft-app-qt/ui/InspectorPanel.qml`
- Modify: `crates/ft-app-qt/ui/Main.qml`
- Test: `target/qml-tests/site-bar-inspector-check.qml`

**Interfaces:**
- `InspectorPanel` consumes `required property bool showFail` and `required property bool showMarked`.
- Produces signals `showFailEdited(bool value)` and `showMarkedEdited(bool value)`.
- `Main.qml` binds them to the `sitebar` settings.

- [x] **Step 1: Write the failing inspector harness**

Create `target/qml-tests/site-bar-inspector-check.qml` with a dummy backend object, an `InspectorPanel` using `chartKey: "sitebar"`, `capabilities: ({ "fail": true, "marked": true })`, `showFail: true`, `showMarked: true`, and a timer asserting `chartLabels.join(",") === "图表,显示 Fail,显示标记"`, `hasAnyControl`, and `hasVisibleGroups`.

- [x] **Step 2: Run the harness to verify it fails**

Run:

```powershell
$env:PATH='D:\Qt\6.8.3\msvc2022_64\bin;' + $env:PATH
$env:QT_QPA_PLATFORM='offscreen'
$env:QT_ASSUME_STDERR_HAS_CONSOLE='1'
& "D:\Qt\6.8.3\msvc2022_64\bin\qml.exe" target\qml-tests\site-bar-inspector-check.qml
```

Expected: failure because `showFail` and `showMarked` do not exist.

- [x] **Step 3: Add the properties, signals, labels, and switches**

In `InspectorPanel.qml`:

- Add `required property bool showFail` and `required property bool showMarked`.
- Add `signal showFailEdited(bool value)` and `signal showMarkedEdited(bool value)`.
- In `chartLabels`, append “显示 Fail” when `can("fail")`, and “显示标记” when `can("marked")`.
- Add “fail” and “marked” to `hasAnyControl`.
- Add two `RowLayout` switches after the legend row:
  - `visible: panel.can("fail") && panel.matches("显示 Fail")`, label “显示 Fail”.
  - `visible: panel.can("marked") && panel.matches("显示标记")`, label “显示标记”.

- [x] **Step 4: Bind the inspector to the sitebar settings in Main.qml**

In the `InspectorPanel` instance, add:

```qml
showFail: window.chartSetting("showFail", true)
showMarked: window.chartSetting("showMarked", true)
onShowFailEdited: window.setChartSetting("showFail", value)
onShowMarkedEdited: window.setChartSetting("showMarked", value)
```

- [x] **Step 5: Run the harness to verify it passes**

Run the harness command from Step 2.
Expected: `INSPECTOR CHECK PASSED` and exit code 0.

- [x] **Step 6: Run qmllint**

Run: `& "D:\Qt\6.8.3\msvc2022_64\bin\qmllint.exe" crates\ft-app-qt\ui\InspectorPanel.qml crates\ft-app-qt\ui\Main.qml`
Expected: no syntax errors.

---

### Task 5: Default chart tool is pan

**Files:**
- Modify: `crates/ft-app-qt/ui/Main.qml`
- Modify: `crates/ft-app-qt/ui/ChartToolbar.qml`
- Modify: `crates/ft-app-qt/ui/ScatterPage.qml`
- Modify: `crates/ft-app-qt/ui/SiteChart.qml`

- [x] **Step 1: Change the four defaults**

- `Main.qml`: `property string chartTool: "pan"`.
- `ChartToolbar.qml`: `property string currentTool: "pan"`.
- `ScatterPage.qml`: `property string tool: "pan"`.
- `SiteChart.qml`: `property string tool: "pan"`.

- [x] **Step 2: Confirm no stale mark defaults remain**

Run:

```powershell
Select-String -Path crates\ft-app-qt\ui\*.qml -Pattern 'chartTool: "mark"|currentTool: "mark"|property string tool: "mark"'
```

Expected: no matches.

- [x] **Step 3: Run qmllint**

Run: `& "D:\Qt\6.8.3\msvc2022_64\bin\qmllint.exe" crates\ft-app-qt\ui\Main.qml crates\ft-app-qt\ui\ChartToolbar.qml crates\ft-app-qt\ui\ScatterPage.qml crates\ft-app-qt\ui\SiteChart.qml`
Expected: no syntax errors.

---

### Task 6: Full verification

**Files:**
- No source changes expected.

- [x] **Step 1: Format check**

Run: `./scripts/build.ps1 fmt --all -- --check`
Expected: exit code 0.

- [x] **Step 2: Workspace tests**

Run: `./scripts/build.ps1 test --workspace`
Expected: all tests pass, including the two new `site_bar_payload` tests.

- [x] **Step 3: Clippy**

Run: `./scripts/build.ps1 clippy --workspace --all-targets -- "-D" "warnings"`
Expected: exit code 0.

- [x] **Step 4: QML lint**

Run:

```powershell
& "D:\Qt\6.8.3\msvc2022_64\bin\qmllint.exe" crates\ft-app-qt\ui\Main.qml crates\ft-app-qt\ui\SiteBarChart.qml crates\ft-app-qt\ui\InspectorPanel.qml crates\ft-app-qt\ui\ChartToolbar.qml crates\ft-app-qt\ui\ScatterPage.qml crates\ft-app-qt\ui\SiteChart.qml
```

Expected: no syntax errors.

- [x] **Step 5: Build the Qt app**

Run: `./scripts/build.ps1 build --package ft-app-qt`
Expected: build succeeds.

- [x] **Step 6: Run both QML harnesses**

Run the `qml.exe` commands from Task 2 Step 2 and Task 4 Step 2.
Expected: both print `PASSED` and exit 0.

- [x] **Step 7: Launch smoke test**

Launch `target/debug/ft-app-qt.exe` with three sample CSV paths, keep it running for several seconds, then close it.
Expected: process stays alive and no QML/backend error is printed.

---

## Review fixes applied after Task 6

A fresh-context review of the finished feature found four issues; the harness above now covers them.

1. **View reset used the previous payload.** `onChartDataChanged` runs before dependent bindings refresh, so `resetView()` reading `selectedData` used the outgoing file. All view/reset/draw paths now read `selectedDataset()` from `chartData.datasets` directly.
2. **File dropdown desynced after the model changed.** Controls resets `currentIndex` to 0 when `model` is replaced. The `currentIndex` binding now depends on `datasetLabels` through `selectorIndex`, so it re-applies the chart's selection.
3. **Manual file choice survived a reload by id alone.** Dataset ids restart at 1 on `open_paths`. Manual selection now requires both id and file name to still exist, otherwise the chart follows the new active file.
4. **Any file list change reset zoom.** The view signature is now scoped to the selected dataset, so removing or updating another file keeps the current pan/zoom; only selection changes or the selected file's sample structure reset it.

Also fixed: the legend no longer advertises “Fail” for a file without spec limits.
