# Obsidian

Obsidian 是一个面向 FT（Final Test）报告分析的 Windows 桌面应用。它可以导入多份测试报告，在同一个工作区里筛选、统计并查看交互式图表，也支持命令行批处理、脚本分析和结果导出。

## 功能

- **数据导入**：导入 CSV、TXT、ZIP、7z 报告，自动识别编码和 Result、LSL/USL、Site、Hard Bin、Soft Bin 等字段；支持多文件工作区，以及按全局、当前文件或自选文件集合限定图表范围。
- **筛选与分组**：切换测试项；按 Pass / Fail / 首 Fail 过滤；按文件、Lot、Site、Tester 分组；支持标记行、点选和框选。
- **图表**：散点图、Site 分布、Site 柱状图、箱线图、直方图（含正态曲线）、Yield 趋势。支持缩放、平移、悬停读数、规格线、均值线、离群点识别，多文件时按文件着色并显示图例。
- **表格**：文件汇总、Bin 统计、Lot Summary；支持排序、选择、TSV 复制（可直接粘贴到 Excel）、滚动和明细展开。
- **设置**：浅色 / 深色 / 跟随系统主题；简体中文 / English 界面；自动检查更新、检查并下载 GitHub Release 更新包、安装后重启。
- **命令行与脚本**：`ft-cli` 提供 `parse`、`aggregate`、`script`、`export` 命令，支持 Rhai 脚本，可导出 SVG、CSV、XLSX。

## 下载与更新

- 发布页：<https://github.com/AlanPP1314/Obsidian/releases/latest>
- 下载 `Obsidian-<版本>-windows-x64.zip`，解压后运行 `Obsidian.exe`；压缩包为便携版，已包含 Qt 运行时，同目录的 `.sha256` 用于校验。
- 应用内更新：打开左侧工具栏底部「设置」→「更新」，可检查新版本、下载更新包、安装并重启。
- 设置文件：`%APPDATA%\Obsidian\settings\settings.json`

## 构建

需要 Windows x64、Rust `1.90.0-x86_64-pc-windows-msvc`、Qt 6.8.3 `msvc2022_64`（默认 `D:/Qt/6.8.3/msvc2022_64`，可用环境变量 `FT_QT_DIR` 指定）。

```powershell
.\scripts\build.ps1 build --workspace
.\scripts\build.ps1 run -p ft-app-qt
.\scripts\package.ps1 -Version 1.1.1
```

打包产物为 `dist\Obsidian-<版本>-windows-x64.zip` 和对应 `.sha256`。版本号统一在根目录 `Cargo.toml` 中维护；推送 `vMAJOR.MINOR.PATCH` 标签会触发 GitHub Actions 自动测试、构建并发布 Release。

## 命令行

```bash
./scripts/build.sh run -p ft-cli -- parse raw/report.csv
./scripts/build.sh run -p ft-cli -- aggregate raw/*.csv --item 5 --filter pass --output out/series.json
./scripts/build.sh run -p ft-cli -- script scripts/example.rhai
./scripts/build.sh run -p ft-cli -- export raw/report.csv --item 5 --format xlsx --output out/item5.xlsx
```
