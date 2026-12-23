# Site Bar Chart Payload Cache (方案 A)

> 补充 `docs/superpowers/specs/2026-12-16-site-bar-chart-design.md`。  
> 目的：把 `siteBarJson` 的“每次刷新都重读所有文件”改为“文件/项变更时重读一次，标记变化时纯内存集合交集”，解决上百份文件场景下标记拖动的卡顿。

## 问题

`site_bar_payload()` 在每次 `refresh()` 里对全部已加载文件执行 `Query::SiteSeries`，每次都从 `.ftc` 缓存做全段 IO 并建立 `BTreeMap<site, Vec<value/result/row>>`。

量化（2 文件，约 6.7 万行，合计 ~37 MB CSV）：

| 指标 | 数值 |
|------|------|
| `site_bar_payload()` 平均（10 次） | ~48 ms |
| 单文件 `SiteSeries` 平均 | ~17 ms |
| 推算：100 文件单次刷新 | ~1.5–2 s |

每次标记拖动 / 框选 / 清选都会触发 `refresh()` → 重算全部文件，GUI 线程阻塞，大数据场景不可接受。

## 方案：后端内存缓存 `(dataset_id, item_id) → Site 聚合`

在 `ft-app-qt` 后端（`AppState` 持有，GUI 线程单访问，无需锁）维护一个只读缓存：

```rust
struct SiteAgg {
    total: usize,            // 该 site 有限值样本总数
    fail: usize,             // 该 site 超限样本数（按该文件该项的 LSL/USL）
    all_rows: Vec<usize>,    // 该 site 所有有限值样本的行号（dataset 内）
    fail_rows: Vec<usize>,   // 该 site 超限样本的行号（dataset 内）
}

struct ItemSiteAgg {
    total: usize,
    fail: usize,
    has_limits: bool,
    sites: BTreeMap<i32, SiteAgg>,
}

AppState.site_bar_cache: HashMap<(DatasetId, ItemId), Arc<ItemSiteAgg>>
```

- `all_rows` / `fail_rows` 用行号集合，使 `marked` / `markedFail` 可通过 `selected_rows` 做集合交集算出，**不依赖值再读文件**。
- `has_limits`、`total`、`fail` 直接从缓存取，QML payload 形状不变。
- 只缓存当前 `active_item` 的聚合；切换测试项时清空缓存，内存可控（百份文件 × 1 项 × 8 site × 几千行 ≈ 几十 MB，上限可接受）。

### 命中与构建（在 `compute_view` / `site_bar_payload` 路径）

对每个 `dataset_id`：

1. key = `(dataset_id, active_item)`。
2. 命中：直接用缓存的 `ItemSiteAgg` 作为 base counts。
3. 未命中：执行一次 `Query::SiteSeries { filter: Filter::All }`，聚合出 `ItemSiteAgg`，写入缓存。

### `site_bar_payload()` 改造（QML 侧可见形状不变）

- `item` / `itemName` / `datasets[].{id, file, active, total, fail, hasLimits}`：从缓存取 base。
- `sites[].{id, total, fail}`：从缓存取。
- `sites[].{marked, markedFail}`：仅对 `is_active` 的数据集计算：
  - `marked = |all_rows ∩ selected_rows|`
  - `markedFail = |fail_rows ∩ selected_rows|`
- 非 active 数据集：`marked = 0, markedFail = 0`（不变）。
- 缺少 active 项或查询失败的文件：`sites: []`, `hasLimits: false`（不变）。

### 缓存失效

| 事件 | 失效动作 |
|------|----------|
| `apply_loaded`（重新打开文件集） | 清空整个缓存 |
| `remove_dataset`（移除单个文件） | 移除该 `dataset_id` 项下的全部缓存 |
| `clear_datasets` | 清空整个缓存 |
| `select_item`（切换测试项） | 清空整个缓存（`item_id` 变化，旧项不再命中） |
| `set_active_dataset` | 不清空（缓存按 item 划分，active 只改 `marked` 计算，不改 base） |
| `set_filter` / `select_rows` / `clear_selection` | 不清空（base counts 始终用 `Filter::All`；标记变化仅做内存交集） |

### 性能预期

| 场景 | 改造前 | 改造后 |
|------|--------|--------|
| 文件加载 / 切换 item / 重载 | 重读全部文件 | 重读全部文件（一次，必需） |
| 标记拖动 / 框选 / 清选 | 重读全部文件 (~1.5–2 s @100 文件) | 纯内存集合交集（<5 ms） |

### 不变约束

- 不改 `.ftc` v2、statistics、numpy、query、import 语义。
- `ft-domain` 保持 leaf；`ft-app-core` 无 GUI 依赖；`ft-cli` 不链 GUI。
- Fail 语义仍按当前测试项的 LSL/USL，`Filter::All` 做分母。
- QML `siteBarJson` 形状、页面行为、默认 pan 工具、 inspector 控件均不变。
