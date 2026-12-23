# 图表文件范围统一设计

- 日期：2026-12-22
- 范围：`ft-api` / `ft-app-core` / `ft-app-qt`
- 用户目标：所有图表默认使用全部已加载文件；当前文件只作为表格、标记和状态栏的上下文；需要看部分文件的图表有显式范围控制。

## 意图

当前各图表的取数范围不一致：

| 图表 | 当前范围 | 取数位置 |
|---|---|---|
| 散点图 | 全部文件 | `compute_view` 遍历 `state.datasets` |
| Site 分布 | 仅活动文件 | `AppState::refresh` 的 `SiteSeries { dataset: id }` |
| Site 柱状图 | 全部文件 | `site_bar_payload` 遍历 `state.datasets` |
| 箱线图 | 全部文件 | `box_payload` 遍历 `state.datasets` |
| 直方图 | 仅活动文件 | `AppState::refresh` 的 `Distribution { dataset: id }` |
| Yield 趋势 | 仅活动文件 | `AppState::refresh` 的 `YieldTrend { dataset: id }` |
| 文件汇总 / Bin / Lot | 全部文件 | `AppState::refresh` 遍历 `state.datasets` |

根因是 `active_dataset` 同时承担两个角色：当前文件上下文（表格、行选择、标记、状态栏）和图表数据过滤器。数据面板点文件会调用 `setActiveDataset()` 并触发 `refresh()`，所以 Site 分布、直方图、Yield 趋势跟着切换，其他图不变。

本次把两个概念拆开：

- `active_dataset`：当前文件上下文，不再隐式决定图表数据范围。
- `dataset_scope`：全局文件范围，默认全部已加载文件，所有图表默认使用它。
- `chart_scopes`：少数图表的显式覆盖，支持“跟随全局 / 仅当前文件 / 自定义多选”。

## 目标

1. 所有图表默认使用全部已加载文件。
2. 切换当前文件不改变“跟随全局”的图表数据范围；只影响表格、标记、状态栏和“仅当前文件”覆盖。
3. 数据面板提供全局文件范围勾选，默认全选；支持全选/清空。
4. Site 分布、直方图、Yield 趋势在属性面板提供文件范围覆盖：跟随全局、仅当前文件、自定义多选。
5. 新导入文件自动加入全局范围；移除文件时从全局和所有自定义范围中移除。
6. Site 图跨文件显示时，点选和框选仍能正确标记对应数据集的对应行。
7. 范围变化后，散点、Site、Site 柱状、箱线、直方图、Yield、汇总、Bin、Lot 同步刷新。
8. 增加单元测试覆盖默认范围、增删文件、每图覆盖、跨文件 Site 选择和各图取数。

## 非目标

- 不做范围持久化；重启后回到默认全部文件。
- 不统一 Pass/Fail 过滤口径。本次只处理文件范围；`Filter::All` 与 `state.filter` 的差异保持现状，后续单独处理。
- 不重做图表视觉。Yield 趋势在多个文件时使用一条总体累计曲线，不改成每文件一条线。
- 不改变表格、标记、当前文件的基本语义。表格仍显示当前文件；标记仍按 `(dataset_id, row)` 限定。
- 不为散点、Site 柱状、箱线、汇总、Bin、Lot 增加每图覆盖控件；它们固定跟随全局范围。后端接口保持通用，未来可扩展。
- 不做范围变化时的增量计算；当前数据规模下整体重算可接受。

## 约束与取舍

- 范围状态放在 `AppState`，由后端持有并序列化为 `scopesJson`，QML 只读取和发命令，避免 QML 与后端两份状态。
- 数据集顺序始终按加载顺序；范围过滤不改变顺序。
- 允许全局范围为空。此时所有图表显示空状态，数据面板给出“未选择文件”提示；不自动回退到当前文件。
- 新导入文件加入全局范围；自定义范围不自动加入新文件，避免用户明确选定的子集被悄悄扩大。
- 移除文件时，从全局和所有自定义范围删除该 id；自定义范围允许变为空。
- 合并类图表的规格线统一按以下回退链选择（散点、Site 分布、直方图、箱线图 `bySite` 共用）：
  1. 活动文件在范围内，且包含当前测试项、至少有一个规格限；
  2. 范围内第一个包含当前测试项、且至少有一个规格限的文件；
  3. 都没有则为 `None`。
  - 箱线图 `byFile`：每组仍使用该文件自己的规格上下限。
- 统计面板跟随图表范围：散点统计使用散点范围（全局），Site 统计使用 Site 范围，直方图统计使用合并后的直方图数据。不再在跨文件图表上显示当前文件的均值/标准差/样本数。
- 直方图跨文件时合并所有有限值，重新计算统计量与分箱数。
- Yield 趋势跨文件时按数据集加载顺序拼接行，计算总体累计良率；单文件时与现有结果一致。
- 汇总 / Bin / Lot 是文件级聚合，只依赖全局范围，不依赖当前测试项；即使当前测试项缺失，也应正常输出范围内文件的行。
- 性能：范围变化触发一次 `refresh()`；大文件下重算直方图和 Site 合并可能变慢，先按当前规模实现，后续再优化。

## 方案

考虑过三种做法：

- **A. 全局范围**：数据面板勾选文件，所有图表共用。简单一致，但一个图只看单文件会影响其他图，不满足“特殊需求单独控制”。
- **B. 全局默认 + 每图覆盖**：全局范围默认全部；需要特殊控制的图表在属性面板选择“跟随全局 / 仅当前文件 / 自定义多选”。默认一致，特殊需求显式控制。
- **C. 每图独立范围**：每个图表都有自己的文件多选，默认全选。最灵活，但 UI、状态和取数重复，容易出现同屏图表口径不一致。

采用 **B**。A 不够灵活，C 的复杂度和误解成本高于收益。

## 实现方案

### 1. 范围数据模型

在 `ft-api::commands` 增加：

```rust
pub enum ScopeMode {
    Global,
    Current,
    Custom,
}

pub struct ChartScope {
    pub mode: ScopeMode,
    pub datasets: Vec<DatasetId>,
}
```

`Command` 增加：

```rust
SetDatasetScope { datasets: Vec<DatasetId> },
SetChartScope { chart: String, mode: ScopeMode, datasets: Vec<DatasetId> },
```

`ft-app-core::AppState` 增加：

```rust
pub dataset_scope: Vec<DatasetId>,
pub chart_scopes: BTreeMap<String, ChartScope>,
```

规则：

- `dataset_scope` 初始为空；`append_files` / `Parse` 后包含全部已加载数据集。
- `append_files` 只把新加载的 id 追加到 `dataset_scope`，不改变已有勾选。
- `remove_dataset` 从 `dataset_scope` 和每个 `chart_scopes[*].datasets` 中删除该 id。
- `clear_datasets` 清空 `dataset_scope` 和 `chart_scopes`。
- `set_active_dataset` 只改 `active_dataset`，不改 `dataset_scope` 或 `chart_scopes`。
- 未配置的图表默认 `ScopeMode::Global`。
- `scope_for_chart(chart)` 返回有效 id 列表：
  - `Global`：`dataset_scope` ∩ 已加载数据集，保持加载顺序。
  - `Current`：`active_dataset` 对应的一项；没有则空。
  - `Custom`：`chart_scopes[chart].datasets` ∩ 已加载数据集，保持加载顺序。
- 所有范围 id 在写入时去重、过滤未加载 id、按加载顺序排序。

### 2. 后端序列化

`Snapshot` 增加 `scopes_json`，QML 解析为 `window.scopes`：

```json
{
  "global": [1, 2],
  "charts": {
    "site": { "mode": "global", "datasets": [], "effective": [1, 2] },
    "histogram": { "mode": "current", "datasets": [], "effective": [1] },
    "yield": { "mode": "custom", "datasets": [1], "effective": [1] }
  }
}
```

- `datasets` 是用户配置；`effective` 是解析后的实际 id，供 UI 显示数量。
- `datasets_json` 每项增加 `"inScope": true/false`，供数据面板勾选框使用。
- `datasets_json` 仍保留 `active`，当前文件高亮不变。

`Backend` 增加 Q_INVOKABLE：

- `setDatasetScope(ids: &QString)`：逗号分隔 id，空字符串表示清空。
- `toggleDatasetScope(id: u64, checked: bool)`：单文件勾选，供数据面板使用。
- `setChartScope(chart: &QString, mode: &QString, ids: &QString)`：`global` / `current` / `custom`；从其他模式首次切到 `custom` 时，QML 把当前 `effective` id 作为初始自定义列表传入，避免图表突然变空；`global` / `current` 忽略 `ids`。
- `setChartScopeDatasets(chart: &QString, ids: &QString)`：自定义范围，逗号分隔 id。
- `selectPoints(points: &QString)`：JSON 数组 `[{"dataset":1,"row":2}]`，供 Site 图跨文件选择。

所有范围命令都走 `AppState` 方法并触发 `refresh()`。

### 3. 图表取数

`ft-app-qt::backend.rs` 中的取数函数改为接收 scope：

- `compute_view`：散点循环 `state.scope_for_chart("scatter")`；`point_rows` / `point_datasets` 只包含范围内点；`marked_x` 从 `selected_points` ∩ 范围内点重新计算，避免范围切换后旧标记残留。
- 规格限回退辅助函数 `scope_limits(state, scope, item)` 按“活动文件 → 范围内第一个有该测试项且有规格限的文件 → None”解析，供散点、Site、直方图、箱线图 `bySite` 共用。
- `stats_json` 改为散点范围的统计（均值、标准差、范围内点数）；新增 `site_stats_json` 为 Site 范围的统计。`series` 仍保留当前文件数据供表格/兼容使用。
- `site_payload(state, scope, selected_points)`：替换直接使用 `state.site_series`。
  - 对范围内每个数据集执行 `SiteSeries`，过滤沿用 `state.filter`，保持现有 Site 图行为。
  - 按 site id 合并；每个 site 输出 `values`、`rows`、`datasets`、`marked` 四个平行数组。
  - `datasets[k]` 是该点所属数据集 id，供 SiteChart 点选/框选。
  - 规格上下限使用 `scope_limits(state, scope, item)`。
- `distribution_payload(state, scope)`：替换直接使用 `state.distribution`。
  - 对范围内每个数据集取当前测试项的值，应用 `state.iqr_filter`（如果开启）。
  - 合并有限值，重新计算 `mean/std/count/bin_count`，再用 `histogram()` 生成 `edges/counts`。
  - 名称/单位取范围内第一个有该测试项的文件；规格线使用 `scope_limits(state, scope, item)`。
  - `count` 使用合并后的有限值数量，与直方图柱状总数一致。
- `yield_payload(state, scope)`：替换直接使用 `state.yield_trend`。
  - 按数据集加载顺序遍历行，累计 pass 数，输出总体累计良率数组。
  - 单文件结果与现有 `yield_trend()` 完全一致。
- `box_payload(state, scope, selected_points)`：`byFile` 和 `bySite` 都只使用范围内文件；`bySite` 仍跨文件合并同一 site，规格线使用 `scope_limits`。
- `site_bar_payload(state, scope, selected_points)`：只输出范围内文件。
- `AppState::refresh`：
  - 先计算 `file_summary` / `bin_stats` / `lot_summary`，只依赖 `dataset_scope` 和已加载数据集，不依赖 `active_dataset` 或 `active_item`；范围为空时输出空。
  - 再按活动数据集和活动测试项计算 `series` / `distribution` / `site_series` / `yield_trend`；缺失时清空这些当前文件字段，但不影响上面的文件级聚合。
- 统计面板：直方图页读取合并后的 `distributionJson`；Site 页读取 `siteStatsJson`；其余页读取 `statsJson`（散点范围）。

### 4. 跨文件 Site 选择

`SiteChart.qml` 当前把 `rows` 直接传给 `backend.selectRows()`，而 `selectRows` 只按 `active_dataset` 解释行号。跨文件后会串行。

改动：

- Site payload 的每个点带 `datasets[k]`。
- `SiteChart.nearestPoint` 返回 `{dataset, row}`。
- `SiteChart.rowsInRect` 返回 `{dataset, row}` 数组。
- `SiteChart` 调用 `backend.selectPoints(JSON.stringify(points))`。
- `Backend::select_points`：
  - 解析 JSON，过滤未加载数据集和越界行。
  - 写入 `selected_points`。
  - 重算散点 `marked_x`（只保留散点范围内点）。
  - 对当前活动数据集构造 `Selection::Rows`，保持表格选中同步。
  - 触发 `refresh()`。
- 保留 `selectRows` 作为表格和旧调用的兼容入口，内部委托给 `select_points`，数据集固定为 `active_dataset`。

### 5. QML

- 新增 `AppCheckbox.qml`：18×18，使用 `Theme` 的颜色和焦点样式，供数据面板和自定义范围列表复用。
- `DataPanel.qml`：
  - 数据集行左侧增加勾选框，绑定 `modelData.inScope`，点击调用 `backend.toggleDatasetScope(id, checked)`。
  - 行点击仍调用 `datasetActivateRequested(id)`，勾选与激活互不干扰。
  - 数据集标题行增加“全选 / 清空”文本按钮，调用 `backend.setDatasetScope()`。
  - 范围内为空时显示“未选择文件，图表将为空”提示。
- `Main.qml`：
  - 解析 `backend.scopesJson` 为 `window.scopes`，解析 `backend.siteStatsJson` 为 `window.siteStats`。
  - 增加 `chartScopeMode(key)`、`chartScopeEffective(key)`、`chartScopeHas(key, id)` 辅助函数。
  - `inspectorStats` 按图表选择：histogram → `distribution`，site → `siteStats`，其余 → `stats`。
  - `chartCapabilities` 给 `site`、`histogram`、`yield` 增加 `"fileScope": true`。
  - 把 `scopes`、`datasets` 和范围编辑信号传给 `InspectorPanel`。
- `InspectorPanel.qml`：
  - “数据”组增加“文件范围”行：`AppComboBox`，选项“跟随全局 / 仅当前文件 / 自定义”。
  - 从其他模式切到“自定义”时，以当前 `effective` 文件作为初始勾选，调用 `setChartScope(chart, "custom", effectiveIds)`；之后再通过 `setChartScopeDatasets` 修改。
  - 选择自定义时显示文件列表，每行 `AppCheckbox` + 文件名，调用 `setChartScopeDatasets`。
  - 显示有效文件数，例如“跟随全局（3 个文件）”。
  - 文件范围控件只对 `can("fileScope")` 的图表显示。
- `SiteChart.qml`：按第 4 节改为数据集限定的点选/框选。
- `HistogramChart.qml` / `YieldChart.qml`：数据形状不变，只消费合并后的 payload；标题可显示“3 个文件”但非必需。

### 6. 生命周期与边界

- 首次加载：`dataset_scope` = 全部新文件。
- 追加文件：新文件加入全局范围；已有勾选保留。
- 移除文件：从全局和所有自定义范围删除；如果移除的是活动文件，沿用现有逻辑切换到第一个剩余文件。
- 清空：范围和覆盖全部清空。
- 全局范围为空：所有图表显示空状态；表格仍显示当前文件（如果有）。
- 当前文件不在全局范围内：允许；“跟随全局”图表不显示它，“仅当前文件”图表显示它。
- 自定义范围包含已移除文件：写入时已清理，读取时再次过滤。
- 活动测试项在某些文件不存在：该文件跳过，不影响其他文件；范围回退到下一个有该测试项且有规格限的文件。
- 没有活动测试项时，汇总 / Bin / Lot 仍按全局范围输出；散点 / Site / 箱线 / 直方图 / Yield 显示空状态。

## 验证

单元测试：

- `ft-app-core`：
  - 加载两个文件后 `dataset_scope` 包含两者。
  - 追加第三个文件后自动加入，已取消的文件保持取消。
  - 移除文件后从全局和自定义范围删除。
  - `set_active_dataset` 不改变全局范围。
  - `scope_for_chart` 的 global/current/custom 解析正确，未配置默认 global。
  - 清空后范围为空。
  - 无活动测试项时，汇总 / Bin / Lot 仍按全局范围输出。
- `ft-app-qt`：
  - `box_payload` / `site_bar_payload` 只包含范围内文件。
  - `site_payload` 跨文件合并同一 site，`datasets` 与 `values/rows` 对齐；规格线回退链正确（活动文件无该测试项/无规格限时落到下一个文件）。
  - `distribution_payload` 合并两个文件的值，`count` 等于有限值总数；规格线回退正确。
  - `yield_payload` 跨文件累计良率，单文件结果与旧函数一致。
  - 散点范围切换后 `point_datasets`、`marked_x` 正确；散点统计与范围一致。
  - Site 统计与 Site 范围一致；切换 Site 覆盖为仅当前文件后统计随之变化。
  - `select_points` 能标记不同文件的相同行号。
  - 自定义范围初始值从当前 effective 文件复制；之后可单独修改。
- QML 检查：
  - 数据面板勾选框默认全选，取消后图表同步。
  - Site/直方图/Yield 属性面板出现文件范围控件，三种模式生效。
  - Site 图跨文件点选后表格和散点高亮对应数据集。
  - 空范围显示空状态。

命令验证：

- `cargo fmt --check`
- `cargo test -p ft-app-core`
- `cargo test -p ft-app-qt`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo build -p ft-app-qt`
- 启动 GUI，用两个样本文件检查默认全选、取消文件、切换当前文件、Site 图跨文件标记。

## 风险与处理

- **跨文件行号冲突**：Site 图的 `rows` 必须和 `datasets` 平行传递，选择接口改为 `(dataset, row)`；不沿用只按行号的 `selectRows`。
- **标记残留**：范围切换后从 `selected_points` 重算 `marked_x`，不保留旧绝对 x。
- **规格线口径**：合并图表只能显示一组规格线；统一按“活动文件 → 范围内第一个有该测试项且有规格限的文件 → None”回退，并在代码注释说明。
- **Yield 语义变化**：多文件从“每文件累计”变为“总体累计”；单文件不变。若后续需要每文件一条线，单独设计。
- **性能**：范围变化整体重算；如果大文件下直方图/Site 合并明显变慢，再按需缓存每个数据集的结果。
- **空范围**：允许为空并显示空状态，避免自动回退导致用户误以为还有数据。

## 待实现者决定

- `AppCheckbox.qml` 的具体视觉细节，保持与现有控件高度和焦点样式一致。
- 自定义文件列表是否加“全选/清空”快捷操作；如果文件很多，放入可滚动区域。
- `selectPoints` 的 JSON 解析失败时的提示文案；默认静默返回 0，不改变现有标记。
