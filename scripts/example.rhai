// 示例脚本：加载报告、读取测试项、输出序列与分布摘要。
// 运行：./scripts/build.sh run -p ft-cli -- script scripts/example.rhai
//
// 把路径改成实际报告位置；路径必须在 ScriptLimits.allowed_root 之内
// （默认未限制，CLI 使用默认值）。

let ids = load_files(["raw/sample.csv"]);
let id = ids[0];
let items = test_items(id);

let s = series(id, items[0].item_number);
let d = distribution(id, items[0].item_number);

`dataset=${id} items=${items.len()} datasets=${dataset_count()}
item=${s.test_name} n=${s.total_count} mean=${s.mean} std=${s.std}
bins=${d.bin_count} min/max=${d.values[0]}/${d.values[d.values.len() - 1]}`
