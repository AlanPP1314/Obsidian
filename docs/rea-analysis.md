# FT 分析器的 REA 分析

REA（Resource–Event–Agent）把系统拆成三类原语：**资源**是可持续存在的经济对象，**事件**是资源状态的变化，**代理**是发起或参与事件的角色。本文用 REA 描述 `D:\Public\build` 中的 Python/PyQt6 桌面应用，并说明 Rust 重构如何映射到新的 crate 边界。

## 1. 资源

| 资源 | 形态 | 生命周期 | 归属模块 |
| --- | --- | --- | --- |
| 原始报告（CSV/TXT，UTF-8/GBK/UTF-16） | 外部文件 | 长期 | `ft-io` 读取，`ft-analysis` 消费 |
| Wafer 图（8 种厂商格式） | 外部文件 | 长期 | `ft-wafer` 解析 |
| `.ftc` 列式缓存 | 二进制文件，`FTCOL\x01\x00\x00`，FORMAT_VERSION=2 | 由源文件指纹决定失效 | `ft-store` 独占读写 |
| 数据集（列式表 + 测试项元数据） | 内存 | 一次会话 | `ft-analysis::Dataset` |
| 测试项序列与统计 | 派生值（非持久） | 一次查询 | `ft-stats`、`ft-analysis::query` |
| 筛选/分组/选中状态 | 会话状态 | 一次会话 | `ft-app-core::AppState` |
| 应用配置（分析、UI、路径、数据源） | JSON，未知键保留 | 跨会话 | `ft-config` |
| 导出物（SVG/CSV/XLSX） | 外部文件 | 长期 | `ft-export` |
| 脚本（Rhai）及其命令记录 | 文本/命令日志 | 跨会话 | `ft-script` |

关键资源约束：

- `.ftc` 是不可变契约。Python 端写入的缓存必须能被 Rust 读，反之亦然；因此 `ft-store` 只允许新增 codec，不得修改 v2 布局。
- 统计值必须与 numpy 位级一致（见 ADR-0004），否则同一份数据在两端会得到不同 Cp/Cpk。
- 配置对象必须保留未知键（`#[serde(flatten)] extra`），避免旧版本写回时丢字段。

## 2. 事件

| 事件 | 触发者 | 资源变化 | 对应 Command/Query |
| --- | --- | --- | --- |
| 打开报告文件 | 用户 | 新数据集进入目录 | `Command::LoadSources` → `LoadSources` 内部 `append_files` |
| 扫描文件夹 | 用户 | 批量数据集 | `LoadSources`（配合 `ft-io::discover_local`、`is_tnr_bin` 过滤） |
| 选择数据集/测试项 | 用户 | 活动视图变化 | `Query::TestItemSeries` |
| 切换筛选（全部/Pass/Fail/First Fail） | 用户 | 序列与统计重算 | `Command::SetFilter` |
| 切换分组（Filename/Lot/Site/Tester） | 用户 | Lot Summary 重算 | `Command::SetGroupBy` |
| 应用 IQR 离群剔除 | 用户 | 分布重算 | `Query::Distribution { iqr_k }` |
| 查看 Bin 统计 / Site 分布 / Yield 趋势 | 用户 | 只读派生 | `Query::BinStats`、`SiteSeries`、`YieldTrend` |
| 打开/合并 Wafer | 用户 | Wafer 视图变化 | `AppState::open_wafer` / `merge_wafers` |
| 导出图表或表格 | 用户 | 新文件 | `Command::Export`（UI 直接调用 `ft-export`） |
| 运行脚本 | 用户 | 可能加载数据集、记录命令 | `Command::RunScript` → `ft-script` |
| 缓存命中/失效 | 系统 | 读取或重建 `.ftc` | `ft-store::build_store`、`source_fingerprint` |

事件流的共同形状是：**用户意图 → 命令/查询 → 领域计算 → DTO → 视图**。Python 原版把这条链路散落在 `ft_pyqtgraph_analyzer.py` 的回调里，Rust 版把它收敛到 `ft-api` 的单一契约，使 GUI、CLI 和脚本三条执行路径共享同一套语义。

## 3. 代理

| 代理 | 职责 | 原 Python 位置 | Rust 落点 |
| --- | --- | --- | --- |
| 用户（测试/产品工程师） | 发起事件、判断结果 | GUI | `ft-app-egui` |
| 文件发现代理 | 枚举、去重、排除 Bin CSV | `core/columnar_parser.py` 周边逻辑 | `ft-io::fs` |
| 解析代理 | 定位 `Result` 行、读取 LSL/USL、构造列 | `core/columnar_parser.py` | `ft-analysis::parse` |
| 缓存代理 | 指纹、原子写、列式编解码 | `core/columnar_store.py` | `ft-store` |
| 统计代理 | pairwise 求和、两遍标准差、Cp/Cpk、分箱 | `core/stats.py`、`core/normal_distribution_stats.py` | `ft-stats` |
| 查询代理 | 把筛选/分组翻译为序列与汇总 | `core/ft_pyqtgraph_analyzer.py` 内联 | `ft-analysis::query` |
| Wafer 代理 | 8 种格式检测、合并规则、配色 | `models/wafer_map_data.py`、`ui/wafer_map_bin_colors.py` | `ft-wafer` |
| 图表代理 | 散点/直方图/趋势的绘制与交互 | pyqtgraph | `egui_plot` + 自绘 Wafer |
| 导出代理 | SVG/CSV/XLSX | 原版分散的保存逻辑 | `ft-export` |
| 脚本代理 | 受限脚本执行与命令记录 | 无（新增） | `ft-script`（Rhai） |

## 4. 事件–代理矩阵

| 事件 | 文件发现 | 解析 | 缓存 | 统计 | 查询 | 视图 |
| --- | --- | --- | --- | --- | --- | --- |
| 打开文件 | ● | ● | ● | ○ | ○ | ● |
| 切换筛选 |  |  | ○ | ● | ● | ● |
| 切换分组 |  |  |  | ● | ● | ● |
| 导出 |  |  | ○ |  | ● | ● |
| Wafer 加载 | ● | ● | ○ | ○ |  | ● |
| 脚本运行 | ● | ● | ● | ● | ● | ○ |

● 直接参与；○ 间接或按需参与。

## 5. 重构边界与取舍

依赖方向（单向，无环）：

```
ft-domain ← ft-config / ft-io / ft-store / ft-stats / ft-wafer / ft-api
ft-api ← ft-analysis / ft-viz / ft-script
上述 ← ft-app-core ← ft-app-egui
ft-viz + ft-domain ← ft-export
ft-analysis / ft-script / ft-export ← ft-cli
```

- `ft-domain` 默认不依赖 serde，保证领域层可独立测试；需要序列化时由上层打开 `serde` feature。
- `ft-app-core` 不依赖 egui，因此 CLI 与未来其它前端可以复用同一状态机。
- `ft-cli` 不依赖 GUI crate，交叉编译和服务器批处理不受 OpenGL/winit 影响。

**有意不移植的代码**（在 Python 端未接线或已知失效）：

| 位置 | 原因 |
| --- | --- |
| `ui/analysis_control.py` | 未被主窗口引用 |
| `ui/data_summary.py` | 同上 |
| `AnalysisWorker` + `ProgressBridge` + `parse_subprocess` | 进程/线程桥接，Rust 版改为同步解析 + 后续可替换为任务队列 |
| `get_bin_statistics()` 恒空路径 | 返回空列表的死分支，Bin 统计改由 `Query::BinStats` 实现 |
| `run_venv.bat:39` | 指向不存在的解释器 |

**已知缺陷不复刻**：

- 100ms `autoRange` 覆盖 `_set_optimal_view_range`：Rust 版让用户缩放/复位，不做定时抢焦点。
- 图例重复/错位：`egui_plot` 图例由系列名驱动，每个系列只注册一次。
- 鼠标移动写 INFO 日志：改为悬停 tooltip，不落日志。
- `cp = inf` 直接 `json.dumps` 产生非法 JSON：DTO 层显式处理非有限值（`StatValue`），序列化保持合法。

## 6. 与 JMP 的对应关系

REA 视角下，JMP 的优势主要体现在**代理能力**而非资源模型：

- 列式数据表 ↔ `ft-domain::Table` / `ColumnData`：按列存储，天然支持整列统计。
- 列切换器 ↔ `active_item`：切换测试项即切换分析列。
- 分布平台 ↔ 正态分布视图：直方图 + 正态曲线 + 偏度/峰度 + 分位数。
- 能力分析 ↔ `CapabilityStats`：Cp/Cpk/CPU/CPL，σ=0 时 `cp = +∞`、`cpk = None`。
- 图形生成器 ↔ `ft-viz::ChartSpec`：标记、编码、尺度、分面、注记都在数据层描述。
- JSL ↔ Rhai 脚本 + `ft-api::Command`：脚本记录可直接重放为命令日志。
- 行状态/选中联动 ↔ `SelectionId` + `Selection`：选择是一等资源，可跨视图共享。

详细映射与现状见根目录 `README.md`。
