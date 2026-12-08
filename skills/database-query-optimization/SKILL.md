---
name: database-query-optimization
description: Use when a query is slow or scans a full table — enforces parameter binding, index alignment, EXPLAIN verification, and pagination for large result sets.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 数据库查询优化 / Query Optimization

## 硬规则

1. **参数绑定，永不拼串**。`sqlx::query(".. WHERE id = ?").bind(id)`。
2. **新查询必须 `EXPLAIN QUERY PLAN` 确认走索引**，出现 `SCAN TABLE` 就要补索引或说明取舍。
3. **索引对应真实查询模式**：`WHERE a = ? AND b = ?` 建 `(a, b)`，顺序按选择性与等值条件排。
4. **禁止 `SELECT *`**。字段显式列出，避免 schema 变化带来的隐性耦合。
5. **大结果集必须分页**：`LIMIT ? OFFSET ?` 或游标（`WHERE id > ? ORDER BY id LIMIT ?`）。深分页优先游标。
6. **FTS5 用于标题/摘要检索**，不要在 `LIKE '%kw%'` 上做全文搜索。
7. **批量写入用事务**。100 条单插入 = 100 次 fsync；包在一个事务里。
8. **`ANALYZE` 后排查询**：SQLite 统计信息过期会让优化器选错索引。

## 检查清单

- [ ] 无字符串拼接 SQL
- [ ] 无 `SELECT *`
- [ ] 查询计划已检查
- [ ] 大结果集有 LIMIT
- [ ] 批量写在一个事务内

## 验证

```bash
# 看查询计划（以 app_meta 为例）
sqlite3 /tmp/ms/scp.db "EXPLAIN QUERY PLAN SELECT value FROM app_meta WHERE key = 'install_id';"
# 可用索引清单
sqlite3 /tmp/ms/scp.db "SELECT name, tbl_name FROM sqlite_master WHERE type='index';"
```

## 反例

```rust
// 反例：深分页 + 全表扫
sqlx::query("SELECT * FROM literature ORDER BY created_at LIMIT 50 OFFSET 200000")

// 正例：游标分页
sqlx::query("SELECT id, title FROM literature WHERE created_at < ? ORDER BY created_at DESC LIMIT 50")
```
