# 图表多文件区分与表格交互优化 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Yield 自定义多文件多色曲线、直方图堆叠着色、Site 点放大、共用表格交互升级与 Lot Summary Bin 明细拆分。

**Architecture:** 后端在现有 JSON payload 上做增量扩展（`series`、`hardBins`/`softBins`），不改范围语义；QML 侧 YieldChart/HistogramChart 按 payload 绘制多序列，SiteChart 调大点半径，DataTable 统一承载滚动/表头/列宽/排序/选择/复制，ReportTable 用行展开呈现 Lot Bin 明细。

**Tech Stack:** Rust (cxx-qt / serde_json), Qt Quick QML (Canvas, ListView, Flickable, TextEdit clipboard).

**Spec:** `docs/superpowers/specs/2026-12-22-chart-table-ux-design.md`

## Global Constraints

- 不提交、不还原工作区已有的未提交改动；所有任务只改本计划列出的文件。
- cargo 执行前设置：`$env:PATH = "$env:USERPROFILE\.cargo\bin;D:\Qt\6.8.3\msvc2022_64\bin;$env:PATH"`；构建用 `.\scripts\build.ps1 build -p ft-app-qt`。
- 新增 QML 文件必须加入 `crates/ft-app-qt/build.rs` 的 `qml_files`；本计划优先不新增 qrc QML 文件。
- 不新增 Rust crate 或外部依赖；剪贴板用隐藏 `TextEdit`。
- 不改 `AppState` 范围解析规则、`ScopeMode` 语义、全局/当前/单文件已有行为。
- 复制文本必须是格式化显示文本，不复制 JSON 原始结构；字段内制表符/换行清理为空格。

## Review Focus

1. 自定义 Yield 范围里某个文件缺少当前测试项或行数为 0：不崩溃、不出现 NaN 曲线，图例不显示空文件。
2. 直方图某文件缺测试项或所有值相同（单分箱边界 `edges.len()==2`）：各文件分箱计数长度与合并 `counts` 一致、总和等于合并计数，不越界。
3. 表格列多或文件名很长（窄窗口）：出现横向滚动且可看全内容，不静默截断；空表/单行不报错。
4. 排序后展开行与复制内容保持正确对应（Bin 明细不串行，复制按当前显示顺序）。
5. 剪贴板在 Windows 可用且为合法 TSV；无选中时“复制”按钮禁用、`copySelected()` 不产生脏内容。

---

### Task 1: 后端 payload 扩展（Yield series / 直方图 series / Lot bin 数组）

**Files:**
- Modify: `crates/ft-app-qt/src/backend.rs`（`distribution_payload`、`yield_payload`、`lot_json` 构造、`histogram` 附近新增辅助函数、测试模块）
- Test: `crates/ft-app-qt/src/backend.rs` 自带 `#[cfg(test)]` 模块

**Interfaces:**
- Consumes: `state.chart_scope(chart) -> ChartScope`、`state.catalog.get(id)` 返回的 `dataset.name`、`Query::YieldTrend { dataset, item }`、`Query::Distribution { dataset, item, iqr_k }`。
- Produces:
  - `distribution_payload` 新增 `series: [{ "file": String, "counts": Vec<usize> }]`；有数据的文件数 > 1 时输出，否则 `[]`；原有 `edges`/`counts`/统计字段不变。
  - `yield_payload` 新增 `series: [{ "file": String, "values": Vec<f64> }]`；仅 `state.chart_scope("yield").mode == ScopeMode::Custom && scope.len() > 1` 时输出，否则 `[]`；顺序与 scope 一致。
  - `lot_json` 每行新增 `hardBins`、`softBins`：`[{ "bin": i32, "count": usize, "share": f64 }]`，按 bin 升序，`share` 为百分比（合计 100 或 total 0 时为 0）；保留原 `hard`/`soft` 字符串。
  - 辅助函数：
    - `fn bin_entries(bins: &BTreeMap<i32, usize>) -> Vec<serde_json::Value>`
    - `fn histogram_counts_with_edges(values: &[f64], edges: &[f64]) -> Vec<usize>`：`edges.len() == 2` 返回 `[finite_count]`；否则 `width = edges[1] - edges[0]`，`index = (((v - edges[0]) / width) as usize).min(edges.len() - 2)`，忽略非有限值。
    - `fn lot_payload(state: &AppState) -> serde_json::Value`（从 snapshot 构造中抽取，返回 `{groupBy, rows}` 或 `{}`）。

- [ ] **Step 1: 写失败测试**

在 `backend.rs` 测试模块追加（复用现有测试的 state 构造方式；若缺少“常量值文件”/“缺测试项文件”辅助，用现有 parse/catalog 测试工具构造）：

```rust
#[test]
fn distribution_payload_series_sums_to_merged_counts() {
    let payload = distribution_payload(&state, &[da, db]);
    let merged = payload["counts"].as_array().unwrap();
    let series = payload["series"].as_array().unwrap();
    assert_eq!(series.len(), 2);
    for (i, bin) in merged.iter().enumerate() {
        let sum: u64 = series.iter()
            .map(|s| s["counts"].as_array().unwrap()[i].as_u64().unwrap())
            .sum();
        assert_eq!(sum, bin.as_u64().unwrap());
    }
    let one = distribution_payload(&state, &[da]);
    assert!(one["series"].as_array().unwrap().is_empty());
    let with_missing = distribution_payload(&state, &[da, db_without_item]);
    assert_eq!(with_missing["series"].as_array().unwrap().len(), 1);
}

#[test]
fn distribution_payload_series_handles_single_value_file() {
    let payload = distribution_payload(&state, &[da, db_constant]);
    assert_eq!(payload["series"].as_array().unwrap().len(), 2);
    let merged_len = payload["counts"].as_array().unwrap().len();
    for s in payload["series"].as_array().unwrap() {
        assert_eq!(s["counts"].as_array().unwrap().len(), merged_len);
    }
}

#[test]
fn yield_payload_series_only_in_custom_multi_file_scope() {
    let two = [da, db];
    assert!(yield_payload(&state, &two)["series"].as_array().unwrap().is_empty());
    state.set_chart_scope("yield", ScopeMode::Current, vec![]);
    assert!(yield_payload(&state, &two)["series"].as_array().unwrap().is_empty());
    state.set_chart_scope("yield", ScopeMode::Custom, vec![da, db]);
    let payload = yield_payload(&state, &two);
    let series = payload["series"].as_array().unwrap();
    assert_eq!(series.len(), 2);
    let expected = state.engine.execute(&Query::YieldTrend {
        dataset: da, item: state.active_item.unwrap(),
    }).unwrap();
    let QueryResult::YieldTrend(expected) = expected else { panic!() };
    assert_eq!(series[0]["values"], serde_json::json!(expected));
    state.set_chart_scope("yield", ScopeMode::Custom, vec![da]);
    assert!(yield_payload(&state, &[da])["series"].as_array().unwrap().is_empty());
}

#[test]
fn lot_json_rows_include_bin_entries_with_shares() {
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
}
```

- [ ] **Step 2: 运行测试确认失败**

Run: `cargo test -p ft-app-qt series_sums_to_merged_counts`（其余三个同理）
Expected: 编译失败或断言失败（`series`/`hardBins` 不存在）。

- [ ] **Step 3: 实现**

- 抽 `lot_payload`，用 `bin_entries` 填 `hardBins`/`softBins`（`share = count / total * 100.0`，total 0 时为 0.0）。
- `distribution_payload`：循环 scope 时仅对 `Query::Distribution` 成功的 dataset 记录 `(dataset.name, distribution.values)`；合并后算 `edges`，对各文件用 `histogram_counts_with_edges`；实际贡献文件数 > 1 才输出 `series`。
- `yield_payload`：仅 custom 且 `scope.len() > 1` 且 `active_item` 为 Some 时，按 scope 顺序执行 `Query::YieldTrend`，成功且值非空的文件加入 `{file: dataset.name, values}`。
- 更新任何比较完整 payload 的既有测试以包含新字段或只断言相关字段。

- [ ] **Step 4: 验证通过**

Run: `cargo test -p ft-app-qt`
Expected: `test result: ok`（含原有测试）。

---

### Task 2: YieldChart 多文件彩色曲线 + 图例

**Files:**
- Modify: `crates/ft-app-qt/ui/YieldChart.qml`
- Test: `target/qml-tests/yield-multiseries-check.qml`（新建磁盘 harness）

**Interfaces:**
- Consumes: `chartData.values: [f64]`；`chartData.series: [{ file: String, values: [f64] }]`。
- Produces: 页面函数 `seriesList()`、`seriesColor(i)`、`hoverRows(index)`；保留 `values()`、`bounds()`、`draw()`。

- [ ] **Step 1: 写失败 harness**

新建 `target/qml-tests/yield-multiseries-check.qml`：`import QtQuick`、`import "../../crates/ft-app-qt/ui"`，用 `Window` 内放 `YieldChart`，逐步切换 `chartData`，用 `expect` 收集失败，结束打印 `OK` 或失败列表并退出。断言：
- 单线 `{ values: [100, 90, 80], series: [] }`：`seriesList().length === 0`。
- 多线 `{ values: [...], series: [{ file: "a.csv", values: [100, 90, 80] }, { file: "b.csv", values: [100, 95] }] }`：`seriesList().length === 2`、`seriesColor(0) !== seriesColor(1)`、`bounds()` 覆盖两条线最小/最大值、`hoverRows(1)` 返回 2 项且第 2 项（b 越界）`value === null`。
- 绘制过程无 QML 警告/异常。

Run: `Start-Process -Wait -PassThru qml.exe target/qml-tests/yield-multiseries-check.qml`（PATH 含 Qt bin）
Expected: 失败（`seriesList` 不存在）。

- [ ] **Step 2: 实现**

- `seriesList()`：`series && series.length > 1 ? series : []`；`seriesColor(i)` = `Theme.chartPalette[i % Theme.chartPalette.length]`。
- `hoverRows(index)`：返回 `[{ file, value: 在范围内则数值否则 null, color }]`。
- `bounds()`：有 series 时遍历全部 series 取 min/max（沿用原 margin 与 0–100 夹取）；无有效值回退 `{min:0,max:100}`。
- `draw()` 多线分支：
  - `maxLen = max(series[i].values.length)`；`xOf(idx)` 按 `maxLen`（`maxLen===1` 居中）。
  - 每条 series 用 `seriesColor(i)` 画折线（1.6px）和点（半径 2.6），跳过非有限值。
  - 图例在绘图区右上角内侧：色块 + 文件名（过长省略，最多 6 条，其余显示 `+N`）。
  - 悬停竖线、高亮点按 `hoverIndex` 对每条 series 定位；tooltip 显示所有文件 `file  value%` 或 `—`。
- 单线分支保持原绘制与文案；多线时副文案 `"按行累计良率 · N 个文件"`。

- [ ] **Step 3: 验证**

Run harness + `target/qml-tests/scope-inspector-check.qml`（加载 ui 目录不回归）。
Expected: 输出 OK，无 QML 错误。

---

### Task 3: HistogramChart 多文件堆叠着色 + 图例

**Files:**
- Modify: `crates/ft-app-qt/ui/HistogramChart.qml`
- Test: `target/qml-tests/histogram-stack-check.qml`（新建磁盘 harness）

**Interfaces:**
- Consumes: `chartData.series: [{ file: String, counts: [int] }]`（缺省 `[]`）以及原有 `edges`/`counts`/`mean`/`std`/`lower`/`upper`/`count`/`name`。
- Produces: 页面函数 `stackSeries()`、`stackColor(i)`；保留 `plotRect()`、`bounds()`、`normalPeak(binWidth)`、`draw()`。

- [ ] **Step 1: 写失败 harness**

新建 harness：两文件 series（3 bins）与合并 `counts`，断言：
- `stackSeries().length === 2`、`stackColor(0) !== stackColor(1)`；
- 对每个 bin，`sum(series[j].counts[k]) === counts[k]`（payload 契约）；
- 无 `series` 时 `stackSeries().length === 0`；
- 在 `showLimits`/`showMean` 各状态下触发绘制无异常。
Run: qml.exe harness → 失败（`stackSeries` 不存在）。

- [ ] **Step 2: 实现**

- `stackSeries()`：`chartData.series` 长度 > 1 且每项 `counts` 是数组时返回它，否则 `[]`。
- `draw()`：柱状绘制处，若存在 stackSeries，对每个 bin 按 series 顺序自下而上累计：
  `bottomCount` 从 0 累加，段矩形 `y0 = yOf(bottomCount + part)`, `y1 = yOf(bottomCount)`，`fillRect(x0, y0, width, Math.max(1, y1 - y0))`，颜色 `stackColor(j)`（纯色不透明）；`width = Math.max(1, x1 - x0 - 1)`。无 series 保持现有单色。
- 图例右上角内侧：色块 + 文件名（最多 6 条，超出 `+N`）。
- 确保正态曲线、规格线、均值线、边框绘制在柱子之后。

- [ ] **Step 3: 验证**

Run harness + `target/qml-tests/scope-ui-check.qml`。
Expected: OK，无 QML 错误。

---

### Task 4: SiteChart 点尺寸与命中容差

**Files:**
- Modify: `crates/ft-app-qt/ui/SiteChart.qml`
- Test: `target/qml-tests/site-point-size-check.qml`（新建磁盘 harness）

**Interfaces:**
- Consumes: 现有 `SiteChart` 属性与 `chartData`。
- Produces: 页面只读属性 `readonly property real pointRadius: 5.2`、`readonly property real markExtraRadius: 1.8`，绘制与命中测试共用。

- [ ] **Step 1: 写失败 harness**

新建 harness 实例化无数据/一行数据的 `SiteChart`（参考 `site-bar-chart-check.qml` 的必填属性写法），断言 `page.pointRadius === 5.2`、`page.markExtraRadius === 1.8`，完成一次绘制。
Run: qml.exe harness → 失败（属性不存在）。

- [ ] **Step 2: 实现**

- 在 `draw()` 中：`var radius = drawMarked ? page.pointRadius + page.markExtraRadius : page.pointRadius;`（替换原 `size=3.2` 与 `/2` 公式）。
- 找到 `markAt(px, py)` 的最近点判定阈值，将命中半径改为至少 `page.pointRadius + 4`；框选逻辑不变。
- 若标记点绘制有独立尺寸常量，同样按 `pointRadius + markExtraRadius` 统一。

- [ ] **Step 3: 验证**

Run harness。
Expected: OK，无 QML 错误。

---

### Task 5: DataTable 交互升级（滚动/表头/列宽/排序/选择/复制/展开容器）

**Files:**
- Modify: `crates/ft-app-qt/ui/DataTable.qml`
- Test: `target/qml-tests/data-table-ux-check.qml`（新建磁盘 harness）

**Interfaces:**
- Consumes: `required property var columns`（`title`、`key`、可选 `format`/`align`/`minWidth`/`maxWidth`/`width`）、`required property var rows`。
- Produces:
  - 可选属性：`property var detailComponent: null`（根项需有 `rowData` 与可选 `rowIndex` 属性）、`property var detailHeight: function(row) { return 0 }`。
  - 方法：`visibleColumns()`、`sortedRows()`、`sortBy(columnIndex)`、`toggleRow(index, modifiers)`、`toggleExpand(index)`、`isExpanded(index)`、`copyText(includeAll)`、`copySelected()`、`copyAll()`、`cellText(row, column)`、`copyCellText(row, column)`。
  - 内部/测试可读属性：`sortColumn`、`sortDescending`、`selectedIndices`、`contentWidth`、`columnWidths`。
  - objectName：`tableCopyButton`、`tableCopyAllButton`、`tableHeader`、`tableBody`、`tableClipboard`、`tableTooltip`。

- [ ] **Step 1: 写失败 harness**

加载 `DataTable.qml`，传入 summary 列与 3 行数据（含大数值、文件名、百分比），断言：
- `sortedRows()` 初始等于 rows；`sortBy(4)`（总数列）后升序，再调用降序；`rows` 原数组顺序不变。
- `toggleRow(0, 0)` 后 `copyText(false)` 第一行为列标题 TSV，第二行为第 0 行显示文本（数字列无千分位、百分比带 `%`）；`copyAll()` 后读回剪贴板验证为合法 TSV（用临时 TextEdit `paste()` 或直接验证 `copyText(true)`）。
- 无选中时 `copySelected()` 不抛错。
- 窄宽度下 `contentWidth > width`；足够宽时 `contentWidth === width`（可加 1px 容差）。
- `detailHeight` 返回 60 且有 `detailComponent`：`toggleExpand(0)` 后第 0 行 delegate 高度为 `Theme.rowHeight + 60`，`copyText(true)` 不含明细文本。
- 空 rows 绘制无异常。
Run: qml.exe harness → 失败。

- [ ] **Step 2: 实现**

- 顶部工具栏（高 30）：显示 `已选 N 行`（否则留空），右侧两个按钮 `objectName: "tableCopyButton"`（无选中禁用，调 `copySelected()`）和 `"tableCopyAllButton"`（调 `copyAll()`）；按钮用轻量 `Rectangle` + `Text` + `MouseArea`，hover/pressed 用 Theme 颜色。
- 列宽：`measureColumns()` 用 Canvas `measureText` 测标题与行 `cellText`（最多前 500 行）宽度加 16 padding，夹在 `minWidth`（默认 72）与 `maxWidth`（默认 360）；自然总宽 <= 可用宽度时按比例摊满，否则保留自然宽并横向滚动；rows/columns/width 变化时重算。
- 表头：`Flickable { objectName: "tableHeader"; interactive: false; clip: true; contentWidth: table.contentWidth; contentX: body.contentX }`，每列 Text 点击 `sortBy(colIndex)`，当前排序列显示 ▲/▼，表头高度 26 固定在顶部。
- 表体：外层 `Flickable { objectName: "tableBody"; clip: true; flickableDirection: Flickable.HorizontalFlick; contentWidth: table.contentWidth; contentHeight: height }`，内部 `ListView` 纵向滚动、宽度 `Math.max(table.contentWidth, body.width)`、高度 `body.height`、`boundsBehavior: Flickable.StopAtBounds`、`reuseItems: false`（避免展开/高度绑定错乱）；横向 `ScrollBar.horizontal` 绑到外层 Flickable，纵向 `ScrollBar.vertical` 绑到 ListView；空数据居中 `"没有可显示的行"`。
- 行 delegate：宽 `table.contentWidth`、高 `Theme.rowHeight + (expanded ? detailHeight(row) : 0)`；背景按选中高亮；行内每列 cell 为 `Item` + `Text`（elide 末尾），右侧列右对齐；鼠标 `HoverHandler` 更新 `table.hoverText`/`hoverX`/`hoverY`，顶层 Tooltip `Rectangle`（objectName `tableTooltip`, 最大宽 420 自动换行）显示完整文本，离开清空。
- 选择：行 `MouseArea` 点击：普通单选、`Ctrl` 切换、`Shift` 范围选择（基于上次点击索引），设置 `selectedIndices`（按当前排序行索引）。根 `Item` `focus: true`、`activeFocusOnTab: true`，`Keys.onPressed` 处理 Ctrl+C → `copySelected()`，Ctrl+A → 全选；点击表格区域时 `forceActiveFocus()`。rows 变化时清理越界选择与展开状态。
- 排序：`sortedRows()` 基于原始 `rows` 生成带原始索引的副本，数值列（format int/pct）按 `Number(value)` 比较，其他按 `String(value).toLowerCase()` 字典序；升/降序；以原始索引 tie-break 保证稳定；不修改原数组。
- 展开：`detailHeight(row) > 0` 时在第一列左侧 overlay 箭头（▸/▾，宽 18px 的点击区），首次点击箭头区域或双击行调 `toggleExpand(displayIndex)`；展开状态按行 key（`row.__key` 若存在，否则 `JSON.stringify(row)`）存 JS 对象，排序后仍正确；展开区 `Loader` 位于行下方 `y: Theme.rowHeight`，宽 `contentWidth`、高 `detailHeight(row)`，`sourceComponent: table.detailComponent`，加载/数据变化时绑定 `rowData = row`、`rowIndex = index`。
- 复制：`copyText(includeAll)` 取当前显示顺序的行（全部或选中行），首行标题，之后每行 `copyCellText` 以 `\t` 连接、行间 `\n`；`copyCellText`：int → `String(value)`，pct → `Number(value).toFixed(2) + "%"`，其他 `String(value)`，并将 `\t`/`\r`/`\n` 替换为空格；写入隐藏 `TextEdit { id: clipboard; objectName: "tableClipboard"; visible: false }`：`text = ...; selectAll(); copy()`。
- 保留 `cellText` 显示格式（千分位、`%`、空值 `—`）。

- [ ] **Step 3: 验证**

Run harness + 现有 `scope-ui-check.qml`。
Expected: OK，无 QML 警告错误。

---

### Task 6: ReportTable 适配与 Lot Summary 行展开

**Files:**
- Modify: `crates/ft-app-qt/ui/ReportTable.qml`
- Test: `target/qml-tests/report-table-lot-check.qml`（新建磁盘 harness）

**Interfaces:**
- Consumes: DataTable 的 `detailComponent`/`detailHeight`；`chartData.rows[*].hardBins/softBins`；`kind`。
- Produces: Lot 表列改为 8 列：`文件、Lot、设备、日期、总数、Pass、Fail、良率`（移除 `Hard Bin`/`Soft Bin` 字符串列）；详情包含 `objectName: "hardBinDetail"` 与 `"softBinDetail"` 的两栏。

- [ ] **Step 1: 写失败 harness**

加载 `ReportTable` kind `"lot"`，传入 2 行：一行 `hardBins`/`softBins` 含多项，另一行两数组都为空。断言：
- `page.columns` 标题不含 `Hard Bin`/`Soft Bin`，长度为 8；
- `detailHeight(row) > 0`；
- 展开第 0 行后 `hardBinDetail` / `softBinDetail` 存在，条目数与 payload 一致，显示 bin、count、`share.toFixed(2)+"%"`；
- 展开第 1 行显示“无数据”；
- `copyText(true)` 不含 `hardBins` 明细内容。
Run: 失败。

- [ ] **Step 2: 实现**

- `lotColumns` 改为 8 列（文件 200、Lot 100、设备 100、日期 118、总数 76、Pass 76、Fail 76、良率 84，数字右对齐）；`summaryColumns`/`binColumns` 保留，必要时给 `minWidth`/`maxWidth`。
- `detailHeight(row)`：`kind === "lot" ? (两栏最大条目数 * 22 + 44) : 0`（空 bins 也返回至少 44 以显示“无数据”）。
- 定义内联 `Component { id: lotDetail; Item { property var rowData; property int rowIndex; RowLayout(anchors.fill, margins 12, spacing 24) { Column { objectName: "hardBinDetail" ... } Column { objectName: "softBinDetail" ... } } } }`：每栏标题 + 表头 `Bin / 数量 / 占比` + `Repeater` 渲染条目（百分比 `Number(entry.share).toFixed(2) + "%"`，数字加 `%`），空数组显示 `Text { text: "无数据" }`；背景浅色（Theme.bgStatus）与主行分隔。
- 传给 DataTable：`detailHeight: page.detailHeight`、`detailComponent: page.kind === "lot" ? lotDetail : null`。
- 顶部 note 保持原逻辑。

- [ ] **Step 3: 验证**

Run harness + `target/qml-tests/scope-ui-check.qml`。
Expected: OK。

---

### Task 7: 全量验证、实际启动与 ledger

**Files:**
- Modify: `.superpowers/sdd/2026-12-22-chart-file-scope/progress.md`（追加本轮记录，不提交）
- 若新增 QML 文件则同步 `crates/ft-app-qt/build.rs` 的 `qml_files`（本计划预期仅新增 `target/qml-tests/*.qml`，无需改 build.rs）。

- [ ] **Step 1: 运行检查**

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;D:\Qt\6.8.3\msvc2022_64\bin;$env:PATH"
cargo fmt --check
cargo test -p ft-app-core -p ft-app-qt
cargo clippy --workspace --all-targets -- -D warnings
.\scripts\build.ps1 build -p ft-app-qt
```
Expected: 全部通过（以退出码与 `test result: ok` 判断；PowerShell 的 NativeCommandError 噪声可忽略）。

- [ ] **Step 2: 运行相关 QML harness**

`target/qml-tests/yield-multiseries-check.qml`、`histogram-stack-check.qml`、`data-table-ux-check.qml`、`report-table-lot-check.qml`、`site-point-size-check.qml`，以及既有 `scope-ui-check.qml`、`scope-inspector-check.qml`、`ui-improvements-check.qml`、`scatter-fixes-check.qml`、`site-bar-chart-check.qml`。
Expected: 全部 OK。用 `Start-Process -Wait -PassThru -RedirectStandardOutput/-RedirectStandardError` 捕获输出与退出码。

- [ ] **Step 3: 实际启动验证**

确认无残留 `ft-app-qt` 进程后 `Start-Process target\debug\ft-app-qt.exe`，等待 4 秒，检查 `HasExited === false`、`MainWindowHandle != 0`、`MainWindowTitle == "FT Analyzer"`，然后停止进程。
Expected: 窗口正常出现且标题正确；无 QML 加载失败（应用为 GUI 子系统，必要时设置 `QT_LOGGING_RULES` 或查看事件查看器，但不得提交临时调试改动）。

- [ ] **Step 4: 追加 ledger**，记录改动、测试结果与启动证据。
