# ADR-0004：与 numpy 位级一致的统计内核

- 状态：已采纳
- 日期：2026-12-07
- 关联：`ft-stats`

## 背景

Python 原版用 numpy 计算均值、标准差、分位数、分箱与 Cp/Cpk。用户会把两版结果并排比较，任何末位差异都会被当成回归。浮点求和顺序、`ddof`、分位数插值方式、IQR 为 0 时的回退规则都会改变结果。

## 决策

`ft-stats` 复刻 numpy 的数值路径，而不是“数学等价”的另一种实现：

1. **求和**：pairwise summation，块大小 128、8 个累加器，与 numpy 的 `pairwise_sum` 对齐。
2. **标准差**：两遍算法（先均值，再平方偏差），`ddof = 0`。
3. **分位数**：线性插值，索引 `h = (n - 1) * q / 100`，取 `floor/ceil` 加权。
4. **分箱**：Freedman–Diaconis 宽度 `2 * IQR / n^(1/3)`；IQR 为 0 时回退 Scott `3.5 * σ / n^(1/3)`；箱数裁剪到 `[10, 150]`。
5. **正态曲线**：`n * bin_width * pdf(x)`，与直方图同单位。
6. **偏度/峰度**：总体矩（bias 版本），峰度为 Fisher 定义（减 3）。
7. **能力指数**：`cp = (USL - LSL) / (6σ)`；`σ = 0` 时 `cp = +∞`、`cpk = None`；越界计数可选。
8. **非有限值**：用 `StatValue` 枚举显式表达 `Undefined/Finite/PosInf/NegInf/NaN`，禁止把 `inf` 直接写进 JSON。

`NumpyCompatKernel` 是默认实现；`StreamingKernel` 用于未来增量场景，但默认路径不启用，以免改变求和顺序。

## 验证

- `ft-stats` 单测覆盖：pairwise 求和、两遍标准差、分位数插值、FD/Scott 分箱、正态曲线、偏度/峰度、σ=0 的 Cp/Cpk。
- `ft-analysis` 端到端测试断言：同一 CSV 的序列值、Pass-only 过滤、分布计数。
- 因当前环境没有 numpy/pandas，未生成 Python 黄金样本；测试使用解析后已知的精确小数（1.5/2.5/3.5 等），可被浮点精确表示。

## 风险与限制

- Rust 编译器不做 x87 扩展精度，但不同目标（MSVC/GNU、x86_64/aarch64）仍可能有末位差异；发布前应在目标平台重跑黄金用例。
- 禁止开启 `fast-math` 或 `-C target-feature=+fma` 等会改变舍入的选项。
- 大样本的 pairwise 分块边界必须与 numpy 完全一致；若 numpy 版本改变分块策略，需要重新对照。
- 当前 `StreamingKernel` 只保证统计量近似，不承诺位级一致，文档与 UI 均不应默认启用。
