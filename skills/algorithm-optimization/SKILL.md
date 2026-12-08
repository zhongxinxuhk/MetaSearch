---
name: algorithm-optimization
description: Use when a hot path is measurably slow or has bad complexity — measures first, then replaces data structures or reduces algorithmic order.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 算法优化 / Algorithm Optimization

## 何时用

- 处理 10 万级文献元数据、批量 PDF、Parquet 扫描时出现可感知卡顿。
- 代码里有嵌套循环且内层做查找。
- 去重、匹配、排序相关逻辑。

## 硬规则

1. **先测量再优化**。没有 before/after 数字的"优化"不予接受。用 `std::time::Instant` 或 criterion。
2. **先降阶再抠常数**。O(n²) → O(n log n) 的收益远大于少一次 clone。
3. **用哈希集合换查找**：

```rust
// 反例：O(n*m)
for a in &left  { if right.contains(a) { .. } }
// 正例：O(n+m)
let set: HashSet<_> = right.iter().collect();
for a in &left { if set.contains(a) { .. } }
```

4. **排序前先问要不要排序**。Top-K 用 `select_nth_unstable`，不要全排序。
5. **去重先规范化再比较**：DOI 小写化、标题去标点、作者名归一。**算法正确性优先于速度**。
6. **不要在循环里 `format!` 拼日志**；用结构化字段 `tracing::info!(count = n, ...)`。
7. **优化后必须保留原测试**，并补一个大规模用例证明复杂度确实下降。

## 检查清单

- [ ] 有性能基线数字（样本量、耗时）
- [ ] 复杂度已下降，或已说明为何不能降
- [ ] 无 `clone()` 在热循环内
- [ ] 无循环内字符串拼接
- [ ] 测试全绿，断言未改

## 验证

```bash
cargo test --workspace --release
cargo bench   # 有基准时
```

## 本项目重点区域

`scp-dedup`（重复文献识别）、`scp-literature`（批量导入）、
`scp-analytics`（Parquet 扫描）、`metastats-*`（研究数量大时的矩阵运算）。
