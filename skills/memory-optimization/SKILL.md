---
name: memory-optimization
description: Use when the app's RSS is too high or datasets are large — reduces clones, uses columnar formats, and sets explicit memory ceilings.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 内存优化 / Memory Optimization

## 何时用

- 导入大批文献 / 解析批量 PDF 时内存飙升。
- 前端把大数组放进 state 导致卡顿。
- DuckDB 查询占满内存。

## 硬规则

1. **禁止无界 `Vec`**。流式处理用批次（`Vec::with_capacity(1024)` + 逐批落库/落盘）。
2. **`&str` / `&[u8]` 优先于 `String` / `Vec<u8>`**。所有权能不转移就不转移。
3. **`Arc<T>` 共享只读大对象**，不要 clone 整份。
4. **大表不进前端内存**。分页/游标/虚拟滚动，禁止一次 `SELECT *` 灌 state。
5. **分析型数据走 Parquet + Arrow**，不要先解析成 JSON 再转。
6. **必须显式设上限**：DuckDB `memory_limit`、缓存条目数、PDF 并发数，全部可配且有默认值。
7. **用 `with_capacity` 预分配**已知规模的集合。
8. **及时 `drop`**：解析完的大 buffer 在处理下一批前释放。

## 检查清单

- [ ] 热路径无 `clone()` / `to_string()` 无谓调用
- [ ] 集合有 `with_capacity` 或分批上限
- [ ] 大对象用 `Arc` 共享
- [ ] 前端无全量列表进 store
- [ ] 有内存上限配置项

## 验证

```bash
cargo test --release
# macOS 粗测峰值内存
/usr/bin/time -l cargo run --release --bin scp-desktop 2>&1 | grep "maximum resident"
```

## 反例

```rust
// 反例：一次性读全部
let all: Vec<Row> = sqlx::query("SELECT * FROM literature").fetch_all(&pool).await?;

// 正例：游标分批
let mut rows = sqlx::query("SELECT * FROM literature ORDER BY id LIMIT ?").bind(BATCH).fetch(&pool);
```
