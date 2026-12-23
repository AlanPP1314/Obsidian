# ADR-0003：Command/Query 作为唯一应用契约

- 状态：已采纳
- 日期：2026-12-07
- 关联：`ft-api`、`ft-app-core`、`ft-cli`、`ft-script`

## 背景

Python 原版的分析逻辑内嵌在 GUI 回调中：按钮点击直接改控件、读文件、算统计、重绘。结果是同一语义无法在批处理或脚本中复用，也难以为单条逻辑写测试。

Rust 版有三个执行入口：桌面 GUI、批处理 CLI、Rhai 脚本。如果每个入口各自实现一遍筛选/聚合，行为必然漂移。

## 决策

在 `ft-api` 定义全部跨层契约：

- `Command`：会改变应用状态的操作（加载、筛选、分组、选择、导出、运行脚本）。
- `Query`：只读派生（测试项序列、文件汇总、Bin 统计、Site 序列、分布、Yield 趋势、Lot Summary）。
- `CommandReceipt`：命令编号 + 是否接受 + 错误消息。
- DTO：`TestItemSeriesDto`、`DistributionDto`、`LotSummaryDto` 等，字段名尽量对齐 Python 字典，便于 diff。
- 错误：领域错误用 `thiserror` 枚举，UI 层只负责展示。

`ft-app-core::AppState` 实现“命令/查询 → 状态 → DTO”的状态机，不依赖任何 GUI 框架。GUI 只做三件事：把控件事件翻译成命令、调用 `refresh()`、渲染 DTO。CLI 与脚本直接调用同一套 `QueryEngine`/`AppState`。

## 备选方案

| 方案 | 放弃原因 |
| --- | --- |
| 每个前端直连 `ft-analysis` | 语义重复，CLI 与 GUI 会漂移 |
| 用 gRPC/HTTP 分离 | 桌面单机场景引入进程与端口管理，收益低 |
| 事件总线（pub/sub） | 即时模式 UI 不需要异步总线，增加生命周期复杂度 |

## 后果

正面：

- 一个查询实现，三处复用；CLI 输出的 JSON 与脚本查询结果同源。
- 命令可序列化，天然支持“录制—重放”和未来的撤销栈。
- `ft-app-core` 可以在没有窗口的环境下做集成测试。

负面与约束：

- DTO 数量会随视图增长；新增视图应优先复用已有 DTO，必要时才扩展。
- `Command::Export` 在核心层只记录请求，真正写文件由 UI/CLI 调用 `ft-export`，避免核心层依赖具体格式。
- 长任务（批量解析、超大文件）目前是同步执行；后续引入 `JobEvent` 队列时，命令契约不变，只增加进度事件。

## 非目标

- 不把任何 GUI 框架的类型泄漏到 `ft-app-core`。
- 不让 `ft-cli` 链接 GUI crate（当前依赖图已保证）。
