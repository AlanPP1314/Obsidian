# FT Analysis（Rust 重构版）

对 `D:\Public\build` 中 Python 3 + PyQt6 版 FT 数据分析器的等价重构。目标是在保持 `.ftc` 缓存、数值统计与文件解析行为一致的前提下，把界面、批处理与脚本统一到一套 Rust 契约上，并吸收 JMP 在列式分析、分布平台、能力指数与脚本化方面的设计。

- 解析：CSV/TXT 报告（编码自动探测、`Result` 行定位、LSL/USL 提取）
- 存储：`.ftc` v2 列式缓存（与 Python 版双向兼容）
- 统计：numpy 位级一致的均值/标准差/分位数/分箱/Cp/Cpk
- 视图：主图表、文件汇总、Bin 统计、Lot Summary、Site 分布、正态分布、Yield 趋势、Wafer Map
- 入口：桌面 GUI、批处理 CLI、Rhai 脚本

REA 分析与架构决策见 `docs/rea-analysis.md` 与 `docs/adr/`。

## 工作区

| crate | 职责 |
| --- | --- |
| `ft-domain` | 标识符、列式表、Schema、选择集、诊断、统计值类型（默认不依赖 serde） |
| `ft-api` | Command/Query/Job 契约与跨层 DTO |
| `ft-config` | 版本化配置、未知键保留、密钥存储抽象 |
| `ft-io` | 编码探测、CSV 解析、本地文件发现、SHA-1、ZIP 解压 |
| `ft-stats` | pairwise 求和、两遍标准差、分位数、分箱、正态曲线、能力指数 |
| `ft-store` | `FTCOL` v2 编解码、缓存指纹、原子写 |
| `ft-wafer` | Wafer 模型、8 种格式解析、LRU 缓存、Bin 配色 |
| `ft-analysis` | 目录、报告解析、查询引擎与聚合 |
| `ft-viz` | 与渲染器无关的 `ChartSpec`/`Mark`/`Encoding`/注记 |
| `ft-script` | Rhai 引擎、资源限制、命令记录 |
| `ft-app-core` | 与 UI 无关的 `AppState`、命令分发、视图数据 |
| `ft-app-egui` | eframe/egui 桌面界面（`ft-app`） |
| `ft-export` | SVG/CSV/XLSX 导出 |
| `ft-cli` | `parse`/`aggregate`/`script`/`export` 批处理入口 |

依赖方向为单向：`ft-domain` 是叶子；`ft-app-core` 不依赖 egui；`ft-cli` 不链接 GUI。

## 构建

工具链由 `rust-toolchain.toml` 固定为 `1.90.0-x86_64-pc-windows-gnu`。

### Windows GNU 的 `dlltool` 前置步骤

`webbrowser` 等依赖使用 `#[link(kind = "raw-dylib")]`，rustc 会调用 `dlltool` 生成导入库，而 rustup 的 GNU 工具链没有可用的汇编器。仓库提供一个小 shim，把 rustc 用到的 `-d/-D/-l` 参数映射到 MSVC 的 `lib.exe`：

```bash
rustc -O tools/dlltool-shim/src/main.rs -o target/tools/dlltool.exe
```

之后用脚本构建即可（脚本会自动完成上述步骤并把 shim 加入 `PATH`）：

```bash
./scripts/build.sh build --workspace
./scripts/build.sh test --workspace
./scripts/build.sh run -p ft-app
```

PowerShell：

```powershell
.\scripts\build.ps1 build --workspace
.\scripts\build.ps1 run -p ft-app
```

> 直接运行 `cargo build` 需要自行把 `target/tools` 放进 `PATH`，否则会报 `Error calling dlltool`。

### 依赖版本锁定

`Cargo.lock` 固定了以下版本，**不要随意 `cargo update`**：

| crate | 固定版本 | 原因 |
| --- | --- | --- |
| `parking_lot` | 0.12.3（`parking_lot_core` 0.9.10） | 0.12.5 / 0.9.12 组合在 GNU 目标下启动即崩溃 |
| `libloading` | 0.8.5 | 0.8.9 走 `windows-link` 的 `raw-dylib` 路径 |
| `arboard` | 3.4.1 | 3.7 引入 `windows-sys 0.61`，增加 `raw-dylib` 依赖面 |
| `ahash` / `const-random` | 0.8.11 / 0.1.17 | 避免 `getrandom 0.4` 链接需求 |

升级任一项后，请重新执行 `./scripts/build.sh run -p ft-app` 做启动冒烟；若崩溃再回退。

### 运行 GUI

```bash
./scripts/build.sh run -p ft-app
```

中文界面会加载 `C:\Windows\Fonts\msyh.ttc`（或 `msyhbd.ttc`、`simhei.ttf`、`Deng.ttf`、`simsun.ttc`）。可用 `FT_UI_FONT` 指定字体文件。

## CLI

```bash
# 解析并输出数据集摘要 JSON
./scripts/build.sh run -p ft-cli -- parse raw/report.csv

# 聚合指定测试项（默认全部行；--filter 支持 all/pass/fail/first_fail）
./scripts/build.sh run -p ft-cli -- aggregate raw/*.csv --item 5 --filter pass --output out/series.json

# 执行 Rhai 脚本
./scripts/build.sh run -p ft-cli -- script scripts/example.rhai

# 导出
./scripts/build.sh run -p ft-cli -- export raw/report.csv --item 5 --format svg  --output out/item5.svg
./scripts/build.sh run -p ft-cli -- export raw/report.csv --item 5 --format xlsx --output out/item5.xlsx
./scripts/build.sh run -p ft-cli -- export raw/report.csv --item 5 --format csv  --output out/item5.csv
```

未指定 `--output` 时，`parse`/`aggregate` 把 JSON 打到 stdout。

## 兼容性保证

1. **`.ftc` v2 布局不变**：`FTCOL\x01\x00\x00`、`FORMAT_VERSION=2`、定点缩放 + NaN 位图 + 字典、原子写。缓存位于 `%LOCALAPPDATA%\FT_Offline_App\cache`，文件名为源文件 SHA-1 前 32 位加 `.ftc`。
2. **统计与 numpy 对齐**：pairwise 分块 128、两遍标准差、线性插值分位数、FD 分箱 `[10,150]`、IQR=0 回退 Scott、`cp=+∞`/`cpk=None` 边界。
3. **解析语义对齐**：`Result` 行定位、其后两行读取 LSL/USL、数据从 `Result+3` 行开始、`start_col=2`、site 元数据优先级 `site > hard > soft`。
4. **配置未知键保留**：旧版本写回不会丢字段。
5. **不复刻已知缺陷**：定时 `autoRange` 覆盖手动视图、图例重复、鼠标移动写 INFO 日志、`cp=inf` 直接进 JSON。

## JMP 设计借鉴

| JMP 概念 | 本项目落点 | 现状 |
| --- | --- | --- |
| 列式数据表 | `ft-domain::{Table, ColumnData}`、`ft-store` | 已实现 |
| 列切换器 | `active_item` + 右侧测试项下拉 | 已实现 |
| 分布平台 | 正态分布视图：直方图 + 正态曲线 + 偏度/峰度 | 已实现 |
| 能力分析 | `ft_stats::compute_capability`（Cp/Cpk/CPU/CPL） | 已实现 |
| 图形生成器 | `ft_viz::ChartSpec`（Mark/Encoding/Scale/Facet/Annotation） | 规范已实现，渲染由 egui/导出消费 |
| 行选择联动 | `Selection`/`SelectionId`，单击选中、状态栏同步 | 已实现 |
| 数据筛选 | `Filter::{All, PassOnly, FailOnly, FirstFail}` | 已实现 |
| 离群剔除 | 分布查询的 `iqr_k` 参数（UI 复选框） | 已实现 |
| JSL 脚本 | Rhai + `ft-api::Command` 记录 | 已实现基础命令与录制结构 |
| 仪表板/多图联动 | `ChartSpec.facet` + 共享 `SelectionId` | 结构就绪，UI 尚未提供多图布局 |

在这些之外，Rust 版还补了原 Python 版没有的能力：无界面 CLI、脚本沙箱（操作数/调用深度/字符串长度/根目录限制）、SVG/XLSX 导出、悬停 tooltip 与明确的非有限值语义。

## 当前未覆盖

- FTP 数据源（MLSD→NLST/SIZE/MDTM 回退、分块下载）与 7z 解压（`ft-io` 目前仅 ZIP）。
- 批量并行解析与 `FT_PARSE_MEMORY_BUDGET_MB` 并发压制；当前为顺序解析。
- `First Fail` 的完整语义校验（筛选已接线，尚未对照原版逐项验证）。
- PDF/PNG 导出（`ft-export` 目前是 SVG/CSV/XLSX）。
- 表格虚拟化：`egui::Grid` 适合中小数据量，超大 Lot 需改为虚拟列表。
- 配置写回（当前只读取 `config/app_settings.json` 的筛选默认值）。

## 测试

```bash
./scripts/build.sh test --workspace
./scripts/build.sh clippy --workspace --all-targets -- -D warnings
./scripts/build.sh fmt --check
```

覆盖重点：CSV/编码边界、`.ftc` roundtrip 与失效、numpy 统计契约、Wafer 解析与合并、端到端解析→查询→统计、CLI 导出、SVG 元素数量。
