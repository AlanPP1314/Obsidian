# ADR-0005：用 Qt 6 + QML（CXX-Qt）替代 egui

- 状态：已采纳，取代 [ADR-0001](0001-egui.md)
- 日期：2026-12-12
- 关联：`ft-app-qt`

## 背景

ADR-0001 在 2026-12-07 选择 `eframe` + `egui`，理由是不引入 WebView、Node 与系统 Qt，保持单二进制，并让 `ft-app-core` 与 UI 解耦。

经过两轮改造（浅色 JMP 风格、Spotfire 式信息架构），egui 版本在功能上完整，但视觉与组件能力已到天花板：

- 没有 CSS 级设计系统，间距、字阶、阴影、圆角、过渡都要用 `Style` 常量与自绘控件拼；
- 字体回退与富文本弱，低 DPI 下文字发虚；
- 表格需要手写虚拟化，图表依赖 `egui_plot`，框选、套索、图例联动都得自绘；
- 属性面板、上下文菜单、停靠等成熟桌面范式缺少原生支持。

用户明确要求：**不用任何 Web 技术**，采用多技术路线各取所长，并以垂直切片方式迁移。

## 决策

使用 **Qt 6.8 LTS（msvc2022_64）+ QML**，通过 **CXX-Qt** 与 Rust 集成，新增 `crates/ft-app-qt`（bin `ft-app-qt`）。`ft-app-egui` 保留到功能对齐后移除。

分层：

| 层 | 职责 |
| --- | --- |
| Rust（`ft-app-core`） | 唯一状态与命令入口，保持不依赖任何 GUI |
| Rust（`ft-app-qt`） | `Backend`（QObject 桥）、`SeriesModel`（QAbstractTableModel）、图表几何与命中测试 |
| QML | 壳层、面板、图表绘制、动效与主题 |
| C++ | 仅 Qt 胶水（按需的 `QQuickPaintedItem`），不承载业务逻辑 |

关键约束：

1. **ABI 必须一致**：Qt 用 msvc2022_64，因此 Rust 也必须使用 MSVC 工具链（`1.90.0-x86_64-pc-windows-msvc`），不再使用 GNU 目标与 `dlltool` shim。
2. **不使用 Qt Charts**：该模块仅 GPLv3 或商业许可。图表由 QML `Canvas` 绘制，性能不足时改用 Rust `QPainter`/`QImage` 离屏渲染，经 `QQuickPaintedItem` 呈现。
3. **仅使用 LGPLv3 模块**：Core、Gui、Qml、Quick、QuickControls2、Svg。禁用 GPL-only 模块（Qt Charts、Qt Graphs、Qt Data Visualization、Qt Quick 3D、Qt Virtual Keyboard）。
4. **构建**：Cargo 构建即可，`cxx-qt-build` 通过 `QMAKE` 定位 Qt，不需要 CMake；`scripts/build.sh` / `build.ps1` 负责注入 `QMAKE`、`QT_VERSION_MAJOR` 与 Qt `bin` 到 `PATH`。

## 备选方案

| 方案 | 放弃原因 |
| --- | --- |
| Tauri 2 + Web 前端 | 用户明确不使用 Web；且需要 Node 构建与 WebView2 运行时 |
| iced 0.14 | 纯 Rust 且单二进制，但无 CSS 级样式；内置 table 渲染全部行，虚拟化需自研或依赖极新的第三方；图表需 canvas 自绘 |
| Slint 1.x | 声明式与动画不错，但数据表格与图表生态最薄，复杂交互需大量自绘 |
| Qt Widgets | 原生表格/图表最成熟，但 UI 需 C++ 编写，Rust 只做后端，与现有 Rust 主体割裂 |
| 继续 egui | 视觉与组件天花板不变，无法满足设计需要 |

## 后果

正面：

- 声明式布局、状态机式样式、过渡动画、原生 IME/CJK/HiDPI，设计上限显著提高。
- `QAbstractTableModel` + `TableView` 提供真正的行级虚拟化，替代手写虚拟表。
- `ft-api` 的 `Command`/DTO 已 serde 化，`Backend::dispatch(json)` 可直接复用，业务层零改动。
- 多技术分层清晰：Rust 负责数据与渲染，QML 负责表现，C++ 仅做胶水。

负面与缓解：

- **部署体积**：Qt DLL 约 50–80 MB（原 egui 单 exe 约 15 MB）。用 `windeployqt --no-translations` 只部署所需模块。
- **许可证义务**：LGPLv3 要求动态链接、随包提供 Qt 库与许可证文本、允许用户替换 Qt DLL。发行包内附 `LICENSES/qt-LGPL-3.0.txt` 与说明。
- **构建依赖**：需要 Qt SDK 与 MSVC 工具链；由脚本注入环境变量，CI/新机器按 README 安装。
- **图表自绘**：没有 Qt Charts，散点/直方/折线/Wafer 需要自己实现，工作量转移到 `chart.rs`。
- **双 UI 过渡期**：对齐前 `ft-app-egui` 仍可运行，两套 UI 并存，直到 P4 删除。

## 验证约定

- 核心不回归：MSVC 下 `cargo test --workspace` 全绿，`.ftc` roundtrip 与 numpy 位级断言不变。
- UI 冒烟：启动、中文、IME、100%/150% DPI、1180×760 与 1920×1080 布局。
- 部署检查：部署目录不含 `Qt6Charts`、`Qt6Graphs`、`Qt6DataVisualization`。
