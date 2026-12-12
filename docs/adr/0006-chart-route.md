# ADR-0006：图表渲染与数据层技术路线

- 状态：已采纳
- 日期：2026-12-12
- 关联：`ft-app-qt`、`ft-store`、`ft-analysis`、[ADR-0002](0002-ftc-v2.md)、[ADR-0004](0004-numpy-compat.md)、[ADR-0005](0005-qt-qml.md)

## 背景

垂直切片已用真实报告跑通（10294 行 × 98 个测试项）：加载、切项、筛选、悬停、框选、清除标记全部可用。图表由 QML `Canvas` 自绘，实测 1 万点 8–13 ms/帧、2 万点 8–9 ms/帧。

但数据规模与图表种类都会继续增长：

- 单文件 10⁴–10⁵ 行、多文件 10⁶ 行，极端场景 10⁹ 单元格；
- 图表从单一散点扩展到直方图、箱线、良率趋势、站点分布、Wafer map；
- 交互要求缩放/平移/复位、跨视图联动、导出。

对候选壳层与图表层做了一轮纯技术评估（授权因素单独记录于 ADR-0005，不参与本次排序）。结论：

1. **壳层不换**。Qt/QML 在原生控件、输入法、无障碍、高 DPI、打印/PDF 上没有等价替代。
2. **瓶颈在图表层，不在 UI 框架**。CPU 光栅方案（Canvas、`QQuickPaintedItem`、Qt Charts、QCustomPlot）在 10⁵–10⁶ 可见点都会跌破 10 fps，这是内存带宽与绘制调用量的物理上限；只有 GPU 实例化能兑现「极致性能」。
3. **数据层已有明确短板**。`read_column` 一次分配整列（`ft-store/src/codec.rs:605`），10⁸ 行即 800 MB/列，T2 之前必须改成按 segment 流式读取。

## 决策

### 1. 壳层保持 Qt 6.8 + QML + CXX-Qt

沿用 ADR-0005，不做改动。Rust 持有状态与计算，QML 负责布局与绘制，C++ 仅做胶水。

### 2. 图表层：统一契约 + 三档实现

| 档位 | 实现 | 渲染方式 | 目标规模 | 状态 |
| --- | --- | --- | --- | --- |
| C1 | QML `Canvas` | CPU 光栅，立即模式 | ≤2 万可见点 | 已实现 |
| C2 | `QQuickPaintedItem` + Rust `QImage` | CPU 光栅，Rust 侧生成位图，可并行、可只重绘数据层 | 10⁵ | 未实现 |
| C3 | `QQuickRhiItem`（QRhi）或 `QSGGeometryNode` | GPU 实例化 | ≥10⁶ | 未实现 |

Qt 6.8.3 已提供公开的 `QQuickRhiItem` / `QQuickRhiItemRenderer`（`D:/Qt/6.8.3/msvc2022_64/include/QtQuick/qquickrhiitem.h`），C3 不需要第三方库。

三档实现同一套契约，切换不改变 QML 调用方：

| 方法 | 语义 |
| --- | --- |
| `setSeries(seriesJson)` | 数据、规格限、均值、分组 |
| `setViewport(x0, x1, y0, y1)` | 当前视图范围（缩放/平移后） |
| `hitTest(px, py) -> row` | 屏幕坐标 → 行号 |
| `selectRect(x0, y0, x1, y1) -> count` | 框选 → 行集合 |
| `setSelection(rows)` | 标记集合 |
| `exportImage(path)` / `exportSvg(path)` | 导出 |

坐标换算与命中测试留在 Rust（`ft-app-qt` 的 `Backend`），QML 只负责绘制与事件转发。三档共用同一份 JSON 契约与 `Theme.js` 令牌。

### 3. 辅助图统一自绘

直方图、箱线、良率趋势、站点分布等低密度图用 `Canvas` 自绘（每类约 50–150 行），不引入第二套图表栈。理由：样式与交互必须与主图一致，引入 Qt Charts / QCustomPlot / ECharts 的长期维护成本高于自绘。

### 4. LOD 先于 GPU

可见点超过 5 万时，先做 min/max 分箱降采样（每像素列保留极值），再考虑 C2/C3。10⁶ 行降采样后通常只剩约 2000 个可见点，C1 也能满帧；GPU 只在「必须显示全部原始点」时才必要。

### 5. 数据层：`.ftc` 保持唯一真相源

| 阶段 | 内容 | 触发条件 |
| --- | --- | --- |
| D1 | `.ftc` v2 列存 + Rust 向量化（现状） | — |
| D2 | segment 级流式读取 + `memmap2` 映射 + 聚合下推 | 单次扫描 >10⁷ 单元格 |
| D3 | DuckDB（只读）作为可选查询引擎，注册 `.ftc` 为外部表 | 需要任意切片或 SQL 聚合 |

D2/D3 只改读取路径，**不改文件布局、不改统计实现**，保持 ADR-0002 与 ADR-0004 的位级一致性。

## 备选方案

| 方案 | 放弃原因（技术维度） |
| --- | --- |
| Qt Charts | 无 LOD、无 GPU，10⁴ 量级开始掉帧；Qt 已用 Qt Graphs 作为继任者，本模块处于维护状态 |
| Qt Graphs | 2D 能力仍在补齐，API 新，暂不作为主力 |
| QCustomPlot / Qwt | QWidget 绘制，散点无优势，外观与现代 UI 不一致 |
| PyQtGraph | 功能覆盖最快，但 Python 运行时、GIL 与逐点悬停扫描把规模封顶在 10⁴ |
| ECharts / WebView | 图表能力最强，但 WebView 内存与百万点 JSON 序列化成本高，原生集成受限 |
| egui / Slint / iced | 图表、表格、文本编辑生态薄，复杂桌面 UI 需大量自建 |

## 后果

正面：

- 图表层可按数据规模替换，不必重选 UI 框架。
- 主图与辅助图共用坐标契约与主题，交互与视觉一致。
- 数据层演进不触碰 `.ftc` 与统计，回归风险可控。

负面与缓解：

- C2/C3 开发成本高 → 限定在图表组件内部，保持可回退；GPU 不可用时降级到 C1/C2。
- 三档并存有重复实现风险 → 先做 C1+C2，C3 在触发条件满足后再做。
- `QQuickRhiItem` 在部分驱动上不稳定 → 启动时探测渲染后端，失败回退 CPU 路径。

## 验收指标

| 指标 | 目标 | 现状 |
| --- | --- | --- |
| 1 万点稳态重绘 | <10 ms | 8–13 ms（达标） |
| hover 重绘 | <3 ms | 全量 8–13 ms（P1 分层后达标） |
| 切项/筛选刷新 | <150 ms | 待测 |
| 10⁵ 可见点 | <16 ms | C2 阶段 |
| 10⁶ 可见点 | 60 fps | C3 阶段 |
| 冷启动 | <1.5 s | 待测 |
| 内存占用 | ≤1.5× 数据量 | 待测 |

## 落地顺序

1. **P1**：三层 Canvas（frame / points / overlay）+ 缩放/平移/复位 + 视口裁剪。
2. **P2**：多文件分组着色、直方图、良率趋势、导出 PNG/SVG。
3. **P3**：C2（`QQuickPaintedItem` + Rust 光栅化）+ LOD 分箱。
4. **P4**：D2 流式读取。
5. **P5**：C3 GPU 图层；D3 DuckDB 按需。

## 不做什么

- 不引入 Qt Charts / Qt Graphs / QCustomPlot / ECharts / Python 运行时。
- 不重写 `.ftc` v2 布局与 numpy 位级统计。
- 不在 QML 里做 O(N) 命中扫描。
- 不混用两套图表栈画同一类图。
