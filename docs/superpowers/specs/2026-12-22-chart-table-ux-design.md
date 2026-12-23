# 图表多文件区分与表格交互优化设计

日期：2026-12-22

## 目标

在已完成的统一文件范围基础上，改进以下五点：

1. Yield 趋势在自定义范围选中多个文件时，用不同颜色区分各文件。
2. Site 分布的点放大，便于看清。
3. 直方图在多文件时按文件堆叠着色区分。
4. 文件汇总、Bin 统计、Lot Summary 表格支持复制（“复测”=复制表格内容）、横向/纵向滚动、固定表头、自适应列宽、悬停完整内容、行选择与排序，修复信息被自动隐藏的问题。
5. Lot Summary 把 Hard Bin / Soft Bin 从单个字符串拆分为可展开的明细，不再混在一起。

## 已确认的方案

- Yield：仅在图表范围为 `custom` 且有效范围文件数 > 1 时，按文件各画一条累计良率曲线并显示图例；其他情况保留现在的单条总体曲线。
- 直方图：范围内多个文件共享同一组分箱，每个柱子按文件堆叠着色并显示图例；单文件保持现有样式。
- 表格：升级共用 `DataTable`；Lot Summary 行可展开显示 Hard Bin / Soft Bin 明细。
- 复制：选中行后 Ctrl+C 复制为 TSV；提供“复制”和“复制全部”入口，可直接粘贴到 Excel。

## 后端负载（`crates/ft-app-qt/src/backend.rs`）

### Yield（`yield_payload`）

- 现有字段 `groupBy`、`values` 不变，全局/当前/单文件行为不变。
- 新增字段 `series: [{ "file": <dataset.name>, "values": [f64] }]`，仅当 `state.chart_scope("yield").mode == ScopeMode::Custom` 且有效范围文件数 > 1 时输出；否则为空数组或省略。
- 每条 `values` 复用 `Query::YieldTrend { dataset, item }`，与该文件单独查看时的累计良率一致。
- 顺序与有效范围（加载顺序）一致。

### 直方图（`distribution_payload`）

- 现有 `edges`、`counts`、`count`、`mean`、`std` 等字段保持不变，仍表示范围内合并后的结果。
- 新增字段 `series: [{ "file": <dataset.name>, "counts": [usize] }]`。当范围内实际贡献数据的文件数 > 1 时输出；单文件时为空数组。
- 每个文件的 `counts` 基于同一组 `edges` 逐值计数，所有文件逐箱计数之和应等于合并后的 `counts`（边界值归入同一分箱的规则与现有 `histogram` 一致）。
- 图例和堆叠颜色由 QML 按 `series` 顺序分配。

### Lot Summary（`lot_json`）

- 每条 row 在保留现有 `hard` / `soft` 字符串字段的同时，新增数组字段：
  - `hardBins: [{ "bin": i32, "count": usize, "share": f64 }]`
  - `softBins: [{ "bin": i32, "count": usize, "share": f64 }]`
- 按 bin 编号升序；`share` 为该 bin 数量占该类 bin 合计数量的百分比（0–100，保留原始浮点由 QML 格式化），合计为 0 时 share 为 0。
- `lotSummary` 行级数据仍来自 `AppState::lot_summary` 与全局范围规则，不引入新的范围逻辑。

## QML 图表

### `YieldChart.qml`

- 新增辅助函数读取 `chartData.series`。
- 多线模式：
  - 所有文件共用同一 Y 轴范围（取所有 series 的最小/最大值）。
  - X 轴按各 series 的最大长度归一化到同一绘图区；每条线按自己的长度绘制（第 0 个点到各自末点）。
  - 颜色使用 `Theme.chartPalette` 循环；文件数超过 8 时循环使用。
  - 顶部或绘图区右上角显示图例（色块 + 文件名，过长省略，悬停显示完整文件名）。
  - 悬停显示该索引处每个文件的值（按颜色排列）；越界的文件显示“—”。
- 单线模式与现有绘制、悬停完全一致；标题副文案在多线时说明文件数。

### `HistogramChart.qml`

- 当 `chartData.series` 非空且长度 > 1 时，按分箱绘制堆叠柱：
  - 每个文件颜色取自 `Theme.chartPalette`，按 series 顺序自下而上堆叠。
  - Y 轴上限、正态曲线、规格线和均值线仍基于合并统计量，与现在一致。
  - 显示图例（色块 + 文件名）。
- 单文件或无 `series` 时保持现有单色柱状图。
- 注意 Canvas 的下边框和坐标轴绘制顺序不被堆叠柱遮挡。

### `SiteChart.qml`

- 点半径从 `3.2` 提高到 `5.2`；标记点额外增加约 `1.8`，保证仍能与其他点区分。
- 相应调整悬停/点选命中容差，避免点击时只能命中极小区域（以现有逻辑为准，至少覆盖新的半径）。
- 不新增点大小滑块。

## 共用表格 `DataTable.qml`

接口：

- 保持 `columns`、`rows` 两个必填属性，ReportTable 现有调用不需要改签名。
- 新增可选属性/信号：
  - `expandable: bool`（默认 false）
  - `rowKey`/展开内容由调用方通过 `expandedContent` 或行对象上的 `details` 字段提供；设计上 DataTable 只负责展开/收起状态与布局，Lot Bin 的具体呈现放在 `ReportTable` 内通过 delegate 插槽或 `expandedComponent` 提供。
  - `copyRequested`：由 DataTable 自带复制按钮/快捷键处理，不依赖外部。
  - `sortChanged` 可选；排序在 DataTable 内部维护 `sortColumn`、`sortDescending`。

交互要求：

1. **滚动与表头**
   - 表头固定在顶部，不随纵向滚动；横向滚动时表头与行同步。
   - 表体支持横向与纵向滚动；滚动条在内容溢出时显示。
2. **列宽**
   - 使用内容测量（`FontMetrics` / `TextMetrics` 或 Canvas `measureText`）计算每列自然宽度，夹在 `minWidth`（默认 72）与 `maxWidth`（默认 360）之间。
   - 总宽度小于可用宽度时按比例分配剩余空间；大于可用宽度时出现横向滚动条，不再直接截断不可见。
   - 单元格文本超长时省略，并保留悬停 Tooltip 显示完整内容。
3. **排序**
   - 点击表头切换升序/降序，表头显示排序箭头；数值列按数值排序，其他按字符串排序；排序为稳定排序，不修改原始行数组。
   - 展开状态在排序后按行标识保持（Lot Summary 可由行内容本身或稳定 key 标识）。
4. **选择与复制**
   - 点击行选择单行；Ctrl+点击切换多选；Shift+点击连续选择；选中行高亮。
   - Ctrl+C 复制选中行（无选中时禁用或复制全部）；“复制”按钮复制选中行，“复制全部”按钮复制所有行。
   - 复制内容为 TSV：第一行是可见列标题，后续为所选行的格式化显示文本（与界面一致，数值去除千分位或不带逗号？统一使用原始可解析数值更利于 Excel，采用 `cellText` 内容但数字列使用无逗号的数值文本；百分比带 `%`）。行顺序为当前显示顺序。
   - 通过隐藏 `TextEdit` 实现剪贴板写入，保证 Windows 可用。
5. **行展开（Lot Summary）**
   - 首列显示展开箭头（`▸`/`▾`）；点击箭头或双击行切换展开；展开行高自适应内容。
   - Lot Summary 列改为：展开箭头、文件、Lot、设备、日期、总数、Pass、Fail、良率；取消原来的 Hard Bin / Soft Bin 单字符串列。
   - 展开区域左右两栏分别显示 `Hard Bin` 与 `Soft Bin`，每栏列出 `Bin / 数量 / 占比` 小表；空集合显示“无数据”。
   - 复制 Lot Summary 时只复制主行可见列，不把展开明细混入 TSV（避免破坏表格结构）；明细可通过复制按钮之外的后续能力扩展，不在本次范围。

## 非目标

- 不改文件范围语义、不新增范围控件。
- 不改 Bin 统计数据模型（仍按文件输出 Hard/Soft 字符串，但表格可完整查看/复制）。
- 不改散点图、箱线图、Site 柱状图、Wafer Map。
- 不增加表格导出 CSV/Excel 文件功能。
- 不引入 QML 之外的剪贴板依赖或新的 Rust crate。

## 测试与验证

- Rust 单元测试：
  - `yield_payload`：全局多文件不输出 `series`；自定义多文件输出按范围的 `series` 且与单文件 `Query::YieldTrend` 一致；自定义单文件不输出。
  - `distribution_payload`：多文件 `series` 各分箱计数之和等于合并 `counts`；每文件计数之和等于其有效值数量；单文件不输出 `series`。
  - `lot_json`：`hardBins`/`softBins` 按 bin 升序、share 合计约 100（非空时），与字符串字段数量一致。
- QML harness：
  - Yield 多线：数据驱动绘制与图例、悬停读取。
  - 直方图堆叠：series 数据存在时绘制不报错、图例显示。
  - DataTable：排序、选择、复制文本生成、横向滚动、Lot 展开。
- 常规检查：`cargo fmt --check`、`cargo test -p ft-app-core -p ft-app-qt`、`cargo clippy --workspace --all-targets -- -D warnings`、`.\scripts\build.ps1 build -p ft-app-qt`。
- 实际启动 `ft-app-qt.exe` 确认窗口出现，避免再次遗漏 QML 模块注册；若有新增 QML 文件必须加入 `build.rs` 的 `qml_files`。
