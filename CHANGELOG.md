# Changelog

本项目遵循 [语义化版本](https://semver.org/lang/zh-CN/)：版本号唯一来源为根目录 `Cargo.toml` 的 `[workspace.package].version`，发布标签格式为 `vMAJOR.MINOR.PATCH`。

## [1.0.0] - 2026-12-23

首个正式发布版本（Obsidian 品牌统一版）。

### Added

- 左侧工具栏底部新增「设置」入口，支持配置主题、语言、更新源与自动检查更新，配置保存在 `%APPDATA%\Obsidian\settings\settings.json`。
- 响应式主题系统：浅色 / 深色 / 跟随系统，切换后立即刷新窗口、面板、菜单与图表。
- 更新检查与自动更新：支持 GitHub 最新 Release API 与自定义 JSON 清单更新源，可检测新版本、下载 ZIP 更新包并校验/解压，通过 PowerShell 辅助脚本替换程序并自动重启。
- 多文件图表区分：Yield 自定义多文件彩色累计良率曲线与图例、直方图按文件堆叠着色与图例。
- 表格交互升级：固定表头、双向滚动、自适应列宽、排序、行选择、TSV 复制与完整内容 Tooltip；Lot Summary 支持 Hard Bin / Soft Bin 双栏展开明细。
- 发布工程：`scripts/package.ps1` 一键打包便携版（含 Qt 运行时）与 SHA-256，`.github/workflows/release.yml` 在推送 `v*` 标签时自动测试、构建并发布 GitHub Release。

### Changed

- 程序名称、窗口标题、关于页、应用元数据与可执行文件统一为 **Obsidian**（二进制目标 `Obsidian.exe`）。
- 工作区版本升级至 `1.0.0`。
- 设置面板增加版本信息与更新状态可视化；更新检查会显示进度与错误提示。
- 优化 Site 分布点尺寸与命中容差，提升可读性与点选体验。

### Fixed

- 修复多文件直方图分箱计数求和、Yield 多文件悬停数据等边界场景。
- 更新检查窗口、设置对话框等界面在深色主题下的对比度与可读性。
