# Per-Chart Inspector Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Give every chart tab its own display settings and show only the inspector controls that apply to that chart type.

**Architecture:** Store display settings in a `Main.qml` object keyed by chart key and expose read/update helpers plus a capability map. Each chart component binds its own key; `InspectorPanel` receives the active capabilities and renders only matching groups. Data filter/group remain dataset-level controls and appear only on pages whose output they affect.

**Tech Stack:** Qt 6 QML (Quick, Layouts, Controls), Rust/CXX-Qt backend.

**Spec:** `docs/superpowers/specs/2026-12-16-per-chart-inspector-design.md`

## Global Constraints

- Do not change `.ftc` v2, statistics, numpy, query, or import semantics.
- Keep `ft-domain` a leaf; `ft-app-core` must not depend on GUI; `ft-cli` must not link GUI.
- Do not run `cargo update` and do not commit the dirty worktree.
- Preserve existing defaults: scatter limits/mean/outliers/legend on, point size 3; site limits on; histogram limits/mean on.

## Review Focus

- Switching from a chart with many controls to one with none must not leave stale controls visible.
- Changing a setting on one page must not change another page's setting.
- A search term must only reveal controls supported by the current page.
- Menu limit/mean toggles must reflect and edit the active page.
- Filter/group controls must not appear on pages whose data they do not affect.

---

### Task 1: Per-page settings, capabilities, and component bindings

**Files:**
- Modify: `crates/ft-app-qt/ui/Main.qml`
- Modify: `crates/ft-app-qt/ui/AppMenuBar.qml`

**Interfaces:**
- Produces `window.chartSetting(name, fallback)`, `window.chartSettingFor(key, name, fallback)`, `window.setChartSetting(name, value)`, `window.chartSupports(name)`, `window.activeCapabilities`, `window.activeChartTitle`, `window.inspectorStats`.
- `AppMenuBar` gains `limitsAvailable` and `meanAvailable` booleans.

- [ ] **Step 1: Replace global display properties with per-key settings**

Add a `chartSettings` object with entries for `scatter`, `site`, `histogram`, `yield`, `summary`, `bins`, and `lot`, and helper functions that copy objects before updating so QML bindings refresh.

- [ ] **Step 2: Add capability map and derived values**

Add `chartCapabilities`, `activeCapabilities`, `activeChartTitle`, and `inspectorStats`; make `inspectorStats` use `distribution` for histogram and `stats` otherwise.

- [ ] **Step 3: Bind each chart to its own key**

Scatter uses `chartSettingFor("scatter", ...)` for limits/mean/outliers/legend/point size; Site uses `"site"` for limits; Histogram uses `"histogram"` for limits/mean.

- [ ] **Step 4: Wire inspector and menu to active page**

Pass capabilities/title/stats to `InspectorPanel`; pass active limit/mean availability and values to `AppMenuBar`, and update settings through `setChartSetting`.

- [ ] **Step 5: Run qmllint on Main and AppMenuBar**

Run: `qmllint crates/ft-app-qt/ui/Main.qml crates/ft-app-qt/ui/AppMenuBar.qml`
Expected: no syntax or unresolved-property errors introduced. Existing warnings about the `Ft.App` module are acceptable when qmllint is run outside the built module.

### Task 2: Capability-driven inspector panel

**Files:**
- Modify: `crates/ft-app-qt/ui/InspectorPanel.qml`

**Interfaces:**
- Consumes: `capabilities` object with boolean keys `pointSize`, `limits`, `mean`, `outliers`, `legend`, `filter`, `group`, `mark`, `stats`; `chartKey`; `chartTitle`; existing value properties and edit signals.

- [ ] **Step 1: Add capability helpers and visible-label lists**

Add `can(name)`, `chartLabels`, `dataLabels`, `markLabels`, `statsLabels`, `hasAnyControl`, and `hasVisibleGroups`. Include a group header label only when at least one control in that group is supported.

- [ ] **Step 2: Gate chart controls**

Only show point size, limits, mean, outliers, and legend when their capability is true and their label matches the search.

- [ ] **Step 3: Gate data, marking, and statistics groups**

Show filter only for scatter/site, group only for lot, marking only for scatter/site, statistics only for scatter/site/histogram. Bind histogram statistics to the distribution object supplied by `Main.qml`.

- [ ] **Step 4: Add page-change and empty states**

Clear search when `chartKey` changes. Show “此页面暂无可调属性” when no capability exists, and “没有匹配的属性” when supported groups are filtered out by search.

- [ ] **Step 5: Run qmllint on InspectorPanel**

Run: `qmllint crates/ft-app-qt/ui/InspectorPanel.qml`
Expected: no syntax errors; layout warnings already present in the file are acceptable.

### Task 3: Build and interaction verification

**Files:**
- No source changes expected.

- [ ] **Step 1: Format check**

Run: `./scripts/build.ps1 fmt --all -- --check`
Expected: exit code 0.

- [ ] **Step 2: Workspace tests**

Run: `./scripts/build.ps1 test --workspace`
Expected: all tests pass.

- [ ] **Step 3: Build the Qt app**

Run: `./scripts/build.ps1 build --package ft-app-qt`
Expected: build succeeds, including QML cache generation.

- [ ] **Step 4: Launch smoke test**

Launch `target/debug/ft-app-qt.exe` with sample CSV paths, keep it running for several seconds, then close it.
Expected: process stays alive and no QML/backend error is printed.

- [ ] **Step 5: Manually verify page-specific panels**

Open Scatter, Site, Histogram, Yield, Summary, Bins, and Lot tabs. Confirm the inspector matches the capability table, changes on one page do not affect another, filter/group appear only where effective, and empty pages show the empty-state text.
