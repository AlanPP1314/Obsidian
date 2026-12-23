# 数据导入与图表交互优化设计

- 日期：2026-12-15
- 范围：`ft-io` / `ft-api` / `ft-app-core` / `ft-app-qt`
- 用户目标：数据入口能管理多个报告文件；图表区提供常用操作工具；散点图能比较多文件、控制异常值并支持直观缩放。

## 意图

当前桌面端只把“打开报告”路径追加进 `AppState`，`datasetsJson` 没有稳定 id，图表只显示活动文件的一条序列；`ft-io` 里已有 ZIP 解压、BIN/TNR 识别和本地发现函数，但没有接入 GUI。散点图已有框选标记与悬停命中，但命中坐标由后端按固定视图范围计算，新增缩放后必须同步视口。

本次优化把导入前处理收拢到后端，并把图表工具显式化：用户能添加/移除数据集，能打开 ZIP/7z 并只导入测试 log，能在顶栏右侧切换拖动、框选放大、玫红 Mark 和复位视图，散点图按文件分色显示图例、控制异常点、使用更易读的刻度并支持缩放。

## 目标

1. 数据管理：`datasetsJson` 带 `id` 与 `active`；DataPanel 可添加、激活、移除数据集；菜单“关闭数据集”可用。
2. 导入过滤：接受 CSV/TXT 与 ZIP/7z；压缩包解压后提取 CSV/TXT，剔除 BIN/TNR 命名文件，去重后交给 `AppState::append_files`；只保留测试 log。
3. 图表工具：顶栏右侧增加工具条，提供 Pan、Zoom Rect、Mark、Reset；工具为互斥模式，Mark 使用玫红色高亮已标记行。
4. 散点图：多文件分色 + 图例；异常值显示/隐藏开关；1/2/5 制刻度与千位分隔；滚轮围绕鼠标位置缩放；Pan/框选放大/复位均生效。

## 非目标

- 不做服务端/FTP 数据源，不增加 7z 自愿者之外的运行时依赖。
- 不把 Mark 改成自由绘制的几何矩形标注；沿用 `Selection::Rows` 的“标记行”语义，只改变视觉颜色和工具入口。
- 不改 `.ftc` v2 格式、统计口径与 numpy 对齐规则。
- 不做多图联动布局、Wafer 页与导出流程的改造。

## 约束与取舍

- 依赖方向不变：`ft-domain` 仍是叶子，`ft-app-core` 不依赖 GUI；`ft-cli` 不链接 GUI。
- 7z 使用纯 Rust 解码依赖（候选 `sevenz-rust`，加入前检查 MSVC/锁定版本），不调用系统 `7z.exe`，避免部署外部程序。
- 解压写入系统临时目录，只写 basename 防目录穿越；设置条目数/单文件大小/总大小上限；同一批次去重；记录批次对应的临时目录，在应用退出或数据集全部移除时清理。
- `BIN/TNR` 过滤统一使用 `ft_io::is_tnr_bin`；普通 CSV/TXT 直接导入，压缩包中的嵌套 ZIP 递归处理，嵌套 7z 在 7z 解码器可用时递归处理。
- 多文件颜色由 QML 按稳定顺序从 `Theme.chartPalette` 取色，不在 Rust 中固化颜色。

## 实现方案

采用已确认的“后端统一导入”方案；未采用“新建 ft-import crate”（多一个 crate，和精简结构方向相反）或“QML 侧预处理”（7z 解压与路径安全不适合 JS）。

### 1. 数据与命令契约

- `ft-api::Command` 新增 `RemoveDataset { dataset: DatasetId }`、`ClearDatasets`、`SetActiveDataset { dataset: DatasetId }`。
- `ft-app-core::AppState` 实现上述命令：移除目录项、重选活动项、刷新派生视图；`load_files` 与 `append_files` 保留，新增返回数据集 id 的路径以便 GUI 追踪临时目录。
- `backend.rs` 暴露 Q_INVOKABLE：`removeDataset(id)`、`clearDatasets()`、`setActiveDataset(id)`、`setViewport(x0,x1,y0,y1)`；保留 `openPaths`。
- `datasetsJson` 每项改为 `{id,name,path,rows,active}`。
- `seriesJson` 从单序列改为多序列结构：`{series:[{name,datasetId,colorIndex,x,y,pass,outlier}], xmin,xmax,ymin,ymax,lower,upper,mean}`；`pass` 与 `outlier` 按点给出，视图范围与参考线仍在顶层。
- `Backend` 缓存当前视口；`hitTest` / `selectRect` 改用视口坐标换算，避免缩放后命中错位。

### 2. 导入流程

`openPaths(paths)` → 展开每条路径：目录则 `discover_local` + 过滤；ZIP/7z 则解压到临时目录并提取；普通文件只接受 CSV/TXT → `is_tnr_bin` 剔除 BIN/TNR → `deduplicate_files` → `append_files` → `refresh()`。状态栏反馈成功数、过滤数与失败原因。

### 3. QML 交互

- `DataPanel`：数据集行显示激活状态，点击激活，行尾删除按钮调用 `removeDataset`；顶部“打开报告”保留；菜单“关闭数据集”接 `clearDatasets`。
- 新增 `ChartToolbar.qml`，放在顶栏右侧；`AppMenuBar` 改为左侧自适应宽度，给工具条留位。工具条按钮用 `AppButton`，当前工具高亮。
- `ScatterPage`：工具模式为 `pan` / `zoomRect` / `mark` / `select`（默认 select）；滚轮缩放、拖动平移、框选放大、Mark 玫红高亮、Reset 恢复数据范围；图例显示文件名与颜色；异常值开关隐藏 `outlier=true` 的点；刻度使用 1/2/5 步长与千位分隔。
- `Theme.js` 增加 `markMagenta` 语义色；玫红只用于 Mark，不占用多文件序列色。

### 4. 验证

- 单文件、两份 CSV、ZIP、7z 四条导入路径；确认 BIN/TNR 不进入数据集列表。
- 移除单个/全部数据集后状态栏、DataPanel、散点图同步为空或切换活动项。
- 缩放后 hover 与框选命中仍对应正确行；Pan/框选/Reset 后坐标刻度正确。
- Mark 切换工具后玫红高亮保持一致；异常值开关只影响显示，不改变统计。
- `cargo fmt --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`；GUI 启动截图验收。

## 风险与处理

- **7z 依赖兼容**：先在独立小步骤加依赖并构建，若 MSVC 下不可用则停下来反馈，不绕过。
- **视口与后端命中不同步**：把 `setViewport` 作为唯一入口，`hitTest`/`selectRect` 不再使用旧固定范围。
- **临时目录泄漏**：记录每个导入批次，失败路径也清理；退出前清理全部。
- **多文件 x 轴语义**：x 仍表示各文件“行号”，图例标明文件；不假装连续时间序列。
- **性能**：多序列逐点绘制继续用 Canvas；若 2 万点缩放交互掉帧，再按 ADR-0006 的三层 Canvas 方案优化，不在本次扩大范围。

## 待实现者决定

- 7z 依赖的具体 crate 与版本在加依赖时确认并锁定；只选择纯 Rust、可在 MSVC 构建的方案。
- 异常值优先按规格线判定；没有规格线时用 1.5×IQR 计算，作为实现细节写入代码注释。
- Mark 工具默认开启；原“框选标记”行为保留为 select 模式，避免破坏既有操作习惯。
