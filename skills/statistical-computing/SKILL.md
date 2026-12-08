---
name: statistical-computing
description: Use when writing numeric Rust code — enforces tolerance comparisons, documented formulas, golden tests, and reproducibility metadata.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 统计计算 / Statistical Computing

## 硬规则

1. **浮点禁 `==`**，用容差：`(a - b).abs() < 1e-9` 或 `approx::assert_relative_eq!`。
2. **公式必须有出处注释**：作者 + 年份 + 公式形式，或直接给 LaTeX。
3. **必须给一个手算示例**：输入数字、中间量、最终值。评审者用它验证实现。
4. **NaN / ±inf 必须显式处理**：统计计算里出现 NaN 说明输入有非法组合，要返回错误而不是往下传。
5. **中间量保精度**：单精度不够，全程 `f64`；不要为了省内存降精度。
6. **每次算法改动 → golden test + `algorithm_version` 递增**（AGENTS.md S-01/S-02）。
7. **极端值必须测**：0、负数、极大值、单样本、全等值。
8. **随机化算法必须可播种**（bootstrap、置换检验），否则不可复现。

## 代码模板

```rust
/// 计算 Hedges' g 的小样本偏倚校正因子。
///
/// 公式：J = 1 - 3 / (4 * df - 1)，df = n1 + n2 - 2（Hedges, 1981）。
///
/// # Examples
/// df = 18 → J = 1 - 3/71 ≈ 0.957746
pub fn hedges_j(df: f64) -> Result<f64, StatsError> {
    if df <= 1.0 { return Err(StatsError::DegreesOfFreedom { df }); }
    Ok(1.0 - 3.0 / (4.0 * df - 1.0))
}
```

## 检查清单

- [ ] 无浮点 `==`
- [ ] 每个公式有出处
- [ ] 有手算示例
- [ ] NaN/inf 显式处理
- [ ] 全程 f64
- [ ] golden test 覆盖极端值
- [ ] `algorithm_version` 已更新

## 验证

```bash
cargo test -p ms-stats
grep -rn "== 0\.0\|== 1\.0\|!= 0\.0" crates/metastats-* --include=*.rs | head
```

## 反例

```rust
// 反例：无出处、无边界、无示例
pub fn tau2(y: &[f64], v: &[f64]) -> f64 { /* 一堆下标运算 */ }

// 正例
/// DerSimonian-Laird τ²（DerSimonian & Laird, 1986）。
/// 输入 y=[0.2,0.5], v=[0.04,0.09] → Q≈0.69, C≈..., τ²≈0.0
pub fn tau2_dl(y: &[f64], v: &[f64]) -> Result<f64, StatsError> { .. }
```
