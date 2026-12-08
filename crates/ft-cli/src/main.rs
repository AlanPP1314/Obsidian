//! Batch CLI: parse reports, aggregate series, replay scripts, export files.
//!
//! The CLI deliberately links no GUI crates.

use std::path::PathBuf;
use std::sync::Arc;

use ft_analysis::{DataCatalog, QueryEngine};
use ft_api::{Filter, ItemId, ParseOutcomeDto, Query, QueryResult, SelectionId, TestItemSeriesDto};
use ft_export::{write_rows_csv, write_rows_xlsx, write_scatter_svg};
use ft_script::{ScriptEngine, ScriptLimits};
use ft_viz::{Annotation, AnnotationKind, ChartSpec, DataView};
use serde::Serialize;

type CliResult<T> = Result<T, Box<dyn std::error::Error>>;

fn main() {
    match run() {
        Ok(()) => {}
        Err(err) => {
            eprintln!("错误: {err}");
            std::process::exit(2);
        }
    }
}

fn run() -> CliResult<()> {
    let mut args = std::env::args().skip(1);
    let Some(command) = args.next() else {
        print_usage();
        return Err("缺少子命令".into());
    };
    if command == "--help" || command == "-h" || command == "help" {
        print_usage();
        return Ok(());
    }
    let options = Options::parse(args.collect())?;
    match command.as_str() {
        "parse" => cmd_parse(&options),
        "aggregate" => cmd_aggregate(&options),
        "script" => cmd_script(&options),
        "export" => cmd_export(&options),
        other => Err(format!("未知子命令：{other}").into()),
    }
}

fn print_usage() {
    println!(
        "ft-cli {version}

用法:
  ft-cli parse <文件...> [--output out.json]
  ft-cli aggregate <文件...> [--item N] [--filter all|pass|fail|first_fail] [--output out.json]
  ft-cli script <脚本.rhai> [--output out.txt]
  ft-cli export <文件...> --format csv|svg|xlsx --output <路径> [--item N] [--filter ...]

说明:
  parse     解析报告并输出数据集摘要 JSON
  aggregate 输出指定测试项的序列与统计 JSON
  script    用 Rhai 引擎执行脚本并打印结果
  export    将测试项序列导出为 CSV/SVG/XLSX",
        version = env!("CARGO_PKG_VERSION")
    );
}

#[derive(Default)]
struct Options {
    files: Vec<String>,
    item: Option<u32>,
    filter: Filter,
    output: Option<PathBuf>,
    format: Option<String>,
}

impl Options {
    fn parse(args: Vec<String>) -> CliResult<Self> {
        let mut options = Self::default();
        let mut iter = args.into_iter();
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--item" => {
                    let value = iter.next().ok_or("--item 需要一个数字")?;
                    options.item = Some(value.parse().map_err(|_| "--item 必须是数字")?);
                }
                "--filter" => {
                    let value = iter.next().ok_or("--filter 需要一个值")?;
                    options.filter = parse_filter(&value)?;
                }
                "--output" | "--json" | "-o" => {
                    options.output = Some(iter.next().ok_or("--output 需要一个路径")?.into());
                }
                "--format" => {
                    options.format = Some(iter.next().ok_or("--format 需要一个值")?);
                }
                other if other.starts_with("--") => {
                    return Err(format!("未知参数：{other}").into());
                }
                file => options.files.push(file.to_string()),
            }
        }
        Ok(options)
    }
}

fn parse_filter(text: &str) -> CliResult<Filter> {
    match text.to_ascii_lowercase().as_str() {
        "all" => Ok(Filter::All),
        "pass" | "passonly" | "pass_only" => Ok(Filter::PassOnly),
        "fail" | "failonly" | "fail_only" => Ok(Filter::FailOnly),
        "first_fail" | "firstfail" | "first" => Ok(Filter::FirstFail),
        other => Err(format!("未知筛选：{other}").into()),
    }
}

fn load_catalog() -> (Arc<DataCatalog>, QueryEngine) {
    let catalog = Arc::new(DataCatalog::new());
    let engine = QueryEngine::new(catalog.clone());
    (catalog, engine)
}

fn cmd_parse(options: &Options) -> CliResult<()> {
    if options.files.is_empty() {
        return Err("parse 需要至少一个文件".into());
    }
    let (catalog, _) = load_catalog();
    let mut outcomes: Vec<ParseOutcomeDto> = Vec::new();
    for file in &options.files {
        match catalog.load_file(file) {
            Ok(id) => {
                let Some(dataset) = catalog.get(id) else {
                    continue;
                };
                outcomes.push(ParseOutcomeDto {
                    file: dataset.name.clone(),
                    dataset: id,
                    test_items: dataset.test_items.iter().map(|t| t.to_dto()).collect(),
                    n_rows: dataset.n_rows(),
                    diagnostics: dataset.diagnostics.clone(),
                });
            }
            Err(err) => eprintln!("跳过 {file}: {err}"),
        }
    }
    if outcomes.is_empty() {
        return Err("没有成功解析的文件".into());
    }
    emit(&outcomes, options.output.as_deref())
}

fn cmd_aggregate(options: &Options) -> CliResult<()> {
    if options.files.is_empty() {
        return Err("aggregate 需要至少一个文件".into());
    }
    let series = collect_series(options)?;
    if series.is_empty() {
        return Err("没有可聚合的测试项".into());
    }
    emit(&series, options.output.as_deref())
}

fn collect_series(options: &Options) -> CliResult<Vec<TestItemSeriesDto>> {
    let (catalog, engine) = load_catalog();
    let mut series = Vec::new();
    for file in &options.files {
        let id = match catalog.load_file(file) {
            Ok(id) => id,
            Err(err) => {
                eprintln!("跳过 {file}: {err}");
                continue;
            }
        };
        let Some(dataset) = catalog.get(id) else {
            continue;
        };
        let target = options
            .item
            .or_else(|| dataset.test_items.first().map(|t| t.item_number));
        let Some(target) = target else {
            eprintln!("{file}: 没有测试项");
            continue;
        };
        match engine.execute(&Query::TestItemSeries {
            dataset: id,
            item: ItemId(target),
            filter: options.filter,
        }) {
            Ok(QueryResult::TestItemSeries(s)) => series.push(s),
            Ok(_) => eprintln!("{file}: 查询返回了意外的结果类型"),
            Err(err) => eprintln!("{file}: 查询失败 {err}"),
        }
    }
    Ok(series)
}

fn cmd_script(options: &Options) -> CliResult<()> {
    let Some(path) = options.files.first() else {
        return Err("script 需要脚本文件路径".into());
    };
    let source = std::fs::read_to_string(path)?;
    let catalog = Arc::new(DataCatalog::new());
    let engine = ScriptEngine::new(catalog, ScriptLimits::default());
    let output = engine.run(&source)?;
    match &options.output {
        Some(path) => std::fs::write(path, format!("{output}\n"))?,
        None => println!("{output}"),
    }
    Ok(())
}

fn cmd_export(options: &Options) -> CliResult<()> {
    let format = options
        .format
        .as_deref()
        .ok_or("export 需要 --format csv|svg|xlsx")?;
    let output = options
        .output
        .as_deref()
        .ok_or("export 需要 --output 路径")?;
    let series = collect_series(options)?;
    if series.is_empty() {
        return Err("没有可导出的序列".into());
    }

    match format.to_ascii_lowercase().as_str() {
        "csv" => {
            let headers = ["file", "row", "x", "value", "result", "group"];
            let rows = series_rows(&series);
            write_rows_csv(output, &headers, &rows)?;
        }
        "xlsx" => {
            let headers = ["file", "row", "x", "value", "result", "group"];
            let rows = series_rows(&series);
            write_rows_xlsx(output, "Series", &headers, &rows)?;
        }
        "svg" => {
            let first = &series[0];
            let view = series_view(first);
            let mut spec = ChartSpec::scatter(first.dataset, SelectionId(0));
            spec.title = format!("{} · item {}", first.test_name, first.test_item.0);
            if let Some(lo) = first.lower_limit {
                spec.annotations.push(Annotation {
                    kind: AnnotationKind::LowerLimit,
                    label: "LSL".into(),
                    value: lo,
                    color: "#e0b83c".into(),
                });
            }
            if let Some(hi) = first.upper_limit {
                spec.annotations.push(Annotation {
                    kind: AnnotationKind::UpperLimit,
                    label: "USL".into(),
                    value: hi,
                    color: "#e0b83c".into(),
                });
            }
            if let Some(mean) = first.statistics.mean {
                spec.annotations.push(Annotation {
                    kind: AnnotationKind::Mean,
                    label: "Mean".into(),
                    value: mean,
                    color: "#50aaf0".into(),
                });
            }
            write_scatter_svg(output, &spec, &view)?;
        }
        other => return Err(format!("不支持的格式：{other}（csv/svg/xlsx）").into()),
    }
    println!("已导出 {}", output.display());
    Ok(())
}

fn series_rows(series: &[TestItemSeriesDto]) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    for s in series {
        for (i, value) in s.values.iter().enumerate() {
            rows.push(vec![
                s.test_name.clone(),
                i.to_string(),
                s.x.get(i).copied().unwrap_or(i as f64).to_string(),
                value.map(|v| v.to_string()).unwrap_or_default(),
                s.results.get(i).cloned().unwrap_or_default(),
                s.groups.get(i).cloned().unwrap_or_default(),
            ]);
        }
    }
    rows
}

fn series_view(series: &TestItemSeriesDto) -> DataView {
    let mut view = DataView {
        n_rows: series.values.len(),
        ..Default::default()
    };
    let xs: Vec<f64> = series.x.iter().copied().take(series.values.len()).collect();
    let values: Vec<f64> = series
        .values
        .iter()
        .map(|v| v.unwrap_or(f64::NAN))
        .collect();
    view.labels.insert(
        "result".into(),
        series.results.iter().take(values.len()).cloned().collect(),
    );
    view.columns.insert("x".into(), xs);
    view.columns.insert("value".into(), values);
    view
}

fn emit<T: Serialize>(value: &T, output: Option<&std::path::Path>) -> CliResult<()> {
    let text = serde_json::to_string_pretty(value)?;
    match output {
        Some(path) => std::fs::write(path, format!("{text}\n"))?,
        None => println!("{text}"),
    }
    Ok(())
}
