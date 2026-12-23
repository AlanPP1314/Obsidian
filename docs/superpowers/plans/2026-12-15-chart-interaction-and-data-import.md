# Data Import and Chart Interaction Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:executing-plans. Steps use checkbox (`- [ ]`) syntax.

**Goal:** Make report import/removal reliable and give the scatter chart multi-file, zoom, mark and outlier controls.

**Architecture:** Add an import pipeline in `ft-io`; expose dataset removal/activation commands through `ft-api`/`ft-app-core`; marshal multi-series + viewport through `ft-app-qt::Backend`; implement tools and interactions in QML.

**Tech Stack:** Rust 1.90 MSVC, CXX-Qt, Qt 6.8/QML, serde_json, zip, sevenz-rust.

**Spec:** `docs/superpowers/specs/2026-12-15-chart-interaction-and-data-import-design.md`

## Global Constraints

- Keep `ft-domain` a leaf; `ft-app-core` must not depend on GUI; `ft-cli` must not link GUI.
- Do not change `.ftc` v2, statistical semantics, or numpy alignment.
- Archive extraction writes only basenames to unique temp dirs; limit entries and total bytes.
- Keep fixed `ahash` 0.8.11 / `const-random` 0.1.17 versions; do not run `cargo update`.
- Existing worktree has unrelated uncommitted work; do not commit in this implementation pass.

## Review Focus

- Malformed ZIP/7z and nested archives must not escape the destination or leave temp files after a failed import.
- BIN/TNR CSV files must be filtered even when nested in ZIP/7z; test with fixture naming.
- Removing the active dataset must select another dataset or empty state without stale series.
- After zoom/pan, hit testing and rectangular marking must still target the correct data rows.
- Toggling outliers must affect display only, never statistics or selection.

---

### Task 1: Import pipeline in ft-io

**Files:** Modify `crates/ft-io/Cargo.toml`, `crates/ft-io/src/lib.rs`; create `crates/ft-io/src/imports.rs`.

**Interfaces:** Produces `ImportResult { accepted: Vec<PathBuf>, rejected: Vec<String>, temp_dirs: Vec<PathBuf> }` and `collect_import_paths(paths: &[String]) -> ImportResult`.

- [ ] **Step 1: Write failing tests for CSV acceptance, BIN/TNR rejection, ZIP/7z extraction, traversal-safe basename handling and temp cleanup.**
- [ ] **Step 2: Run `./scripts/build.sh test -p ft-io imports` and verify RED.**
- [ ] **Step 3: Add `sevenz-rust` with a version compatible with MSVC; implement `imports.rs` with entry/size limits and unique temp dirs.**
- [ ] **Step 4: Run `./scripts/build.sh test -p ft-io imports` and verify GREEN.**
- [ ] **Step 5: Run `./scripts/build.sh fmt --all -- --check`.**

### Task 2: Dataset lifecycle commands

**Files:** Modify `crates/ft-api/src/commands.rs`, `crates/ft-app-core/src/lib.rs`.

**Interfaces:** Consumes `DatasetId`; produces `Command::RemoveDataset`, `Command::ClearDatasets`, `Command::SetActiveDataset` and `AppState::{remove_dataset, clear_datasets, set_active_dataset}`.

- [ ] **Step 1: Write failing tests for removing active dataset, clearing all datasets and activating another dataset.**
- [ ] **Step 2: Run `./scripts/build.sh test -p ft-app-core` and verify RED.**
- [ ] **Step 3: Add command variants and implement the state operations, always calling `refresh()`.**
- [ ] **Step 4: Run `./scripts/build.sh test -p ft-app-core` and verify GREEN.**

### Task 3: Backend bridge and multi-series JSON

**Files:** Modify `crates/ft-app-qt/src/backend.rs`, `crates/ft-app-qt/Cargo.toml`.

**Interfaces:** Consumes import pipeline and dataset commands; produces invokables `removeDataset`, `clearDatasets`, `setActiveDataset`, `setViewport`, and `seriesJson` containing `series[]`, `outlier[]`, and viewport-aware hit testing.

- [ ] **Step 1: Add Rust unit tests for outlier flags and viewport coordinate conversion.**
- [ ] **Step 2: Run `./scripts/build.sh test -p ft-app-qt` and verify RED.**
- [ ] **Step 3: Implement dataset JSON ids/active flags, multi-series construction, viewport cache, import pipeline invocation and dataset lifecycle invokables.**
- [ ] **Step 4: Run `./scripts/build.sh test -p ft-app-qt` and verify GREEN.**
- [ ] **Step 5: Run `./scripts/build.sh clippy -p ft-app-qt --all-targets -- -D warnings`.**

### Task 4: QML toolbar, panels and scatter interactions

**Files:** Modify `crates/ft-app-qt/build.rs`, `crates/ft-app-qt/ui/Main.qml`, `DataPanel.qml`, `ScatterPage.qml`, `Theme.js`, `AppMenuBar.qml`; create `ChartToolbar.qml`.

**Interfaces:** Consumes backend JSON/invokables and passes `tool` mode to `ScatterPage`.

- [ ] **Step 1: Add ChartToolbar with pan/zoom/mark/reset modes in top bar right area and wire dataset remove/activate controls.**
- [ ] **Step 2: Implement ScatterPage multi-series colors/legend, outlier toggle, nice ticks, wheel zoom, pan, rectangle zoom, magenta mark and reset.**
- [ ] **Step 3: Run `./scripts/build.sh build -p ft-app-qt` and confirm no QML errors.**
- [ ] **Step 4: Launch with real report, exercise import/remove and each chart tool; capture screenshots.**

### Task 5: Full verification

- [ ] **Step 1: Run `./scripts/build.sh fmt --all -- --check`.**
- [ ] **Step 2: Run `./scripts/build.sh clippy --workspace --all-targets -- -D warnings`.**
- [ ] **Step 3: Run `./scripts/build.sh test --workspace`.**
- [ ] **Step 4: Review screenshots and report leftovers.**

## Completion

No commit is created in this pass because the worktree already contains extensive uncommitted changes from earlier tasks.
