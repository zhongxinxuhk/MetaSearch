---
name: duckdb-analytics
description: Use for columnar analytics over literature data — keeps DuckDB out of the transactional path and bounds memory explicitly.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# DuckDB 分析层 / DuckDB Analytics

## 定位

DuckDB + Arrow/Parquet 是**分析型**数据层，**不是**业务主库（AGENTS.md 第 9 章）。

```text
SQLite（事务/元数据） ──导出快照──▶ Parquet ──▶ DuckDB 查询 ──▶ Arrow RecordBatch ──▶ 图表
```

## 硬规则

1. **禁止**用 DuckDB 存业务元数据（筛选决策、提取记录）。
2. **必须设 `memory_limit`**，默认不超过物理内存 1/4，可配。
3. **必须设临时目录上限**，避免 `out of memory` 连带系统卡死。
4. **结果流式返回**（RecordBatch 批次），禁止一次 `fetchall` 到内存。
5. **分析输入必须是快照**（`input_snapshot_id`），保证结果可复现。
6. **查询超时**：长查询必须可取消。
7. **Parquet 按内容分片**（如按项目/年份），避免单文件过大。

## 检查清单

- [ ] DuckDB 只出现在 `scp-analytics`
- [ ] `memory_limit` 已设置
- [ ] 结果流式
- [ ] 输入绑定快照 ID
- [ ] 查询可取消

## 验证

```bash
cargo tree -p scp-analytics | grep -E "duckdb|arrow"   # 其他 crate 不应出现
```

## 典型用法

| 场景 | 做法 |
|---|---|
| 10 万文献统计分布 | SQLite 导出 Parquet 分片 → DuckDB `GROUP BY` |
| 图表数据准备 | DuckDB 聚合 → 小结果集 → `ChartDTO` |
| 大数据导出 | Arrow 流式写 Parquet，不经过内存全量 |
