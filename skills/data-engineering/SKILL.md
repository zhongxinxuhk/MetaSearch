---
name: data-engineering
description: Use when moving data between SQLite, Parquet, Arrow, and exports — enforces schema-on-write, snapshot reproducibility, and no silent type coercion.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 数据工程 / Data Engineering

## 硬规则

1. **写入即定型（schema on write）**。导入数据先映射到显式结构体，禁止把原始行直接透传到下游。
2. **每个数据集有身份**：`input_snapshot_id` + 校验和（SHA-256），保证"昨天跑的和今天跑的一样"。
3. **禁止静默类型转换**。`"N/A"` → `f64` 必须显式判定为缺失并记录原因。
4. **缺失值与零值分开**。`Option<f64>` 而非 `0.0` 冒充缺失。
5. **编码显式**：CSV 优先 UTF-8，非 UTF-8 必须探测并记录。
6. **时区显式**：全部存 UTC；用户输入按本地时区解析后转换。
7. **幂等导入**：同一批数据重复导入不产生重复记录（按内容 hash 或唯一键）。
8. **导出必须可回读**：导出的 CSV/JSON 必须能被本程序重新导入。

## 数据流基线

```text
外部源（RIS/BibTeX/CSV/API）
  → 解析为结构化 Record（校验必填字段）
  → 规范化（DOI 小写、标题去噪、作者拆分）
  → 去重（内容 hash + 相似度）
  → 落库（事务 + 唯一约束）
  → 导出快照（Parquet/JSON + manifest + sha256）
```

## 检查清单

- [ ] 导入有显式 schema
- [ ] 缺失值用 `Option`
- [ ] 有快照 ID 与校验和
- [ ] 导入幂等
- [ ] 导出可回读
- [ ] 无隐式类型转换

## 验证

```bash
# 导出后回读一致性（有实现后）
cargo test -p scp-literature -- export_roundtrip
```

## 反例

```rust
// 反例：字符串直接当数字用
let sd: f64 = row["sd"].parse().unwrap_or(0.0);   // 缺失被伪装成 0

// 正例：缺失显式
let sd: Option<f64> = row["sd"].parse().ok();
```
