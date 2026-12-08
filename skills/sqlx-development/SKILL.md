---
name: sqlx-development
description: Use when writing SQLx queries or migrations — covers pool options, runtime queries vs macros, migration embedding, and the macros+migrate feature trap.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# SQLx 开发 / SQLx Development

## 硬规则

1. **用运行时查询 API**（`sqlx::query` / `query_scalar` / `query_as`），
   **不用** `query!` 编译期宏——后者需要 `DATABASE_URL` 与在线 schema，
   会让"干净 clone 就能编译"这条底线失守。
2. **feature 组合**：`["runtime-tokio", "sqlite", "migrate", "macros"]`。
   `migrate!` 宏属于 `macros`，只开 `migrate` 会报 `cannot find migrate in sqlx`。
3. **一律 `.bind()`**，禁字符串拼 SQL。
4. **`fetch_all` 只用于确认有界的结果集**；大结果用 `fetch` 游标或 `LIMIT`。
5. **`try_get` 而非 `get`**（后者 panic）。
6. **批量写在事务内**：`let mut tx = pool.begin().await?; ... tx.commit().await?;`
7. **迁移编译期嵌入**：`sqlx::migrate!("../../migrations/sqlite")`，改 SQL 必须重编译。

## 连接池基线（本项目）

```rust
SqliteConnectOptions::new()
    .filename(path)
    .create_if_missing(true)
    .journal_mode(SqliteJournalMode::Wal)
    .synchronous(SqliteSynchronous::Normal)
    .foreign_keys(true)
    .busy_timeout(Duration::from_secs(5));

SqlitePoolOptions::new().max_connections(4).acquire_timeout(Duration::from_secs(10))
```

改动这些参数需要 ADR。

## 检查清单

- [ ] 无 `query!` 宏
- [ ] 全部参数绑定
- [ ] 无 `get()`（用 `try_get`）
- [ ] 大结果有 LIMIT
- [ ] 批量写在事务内
- [ ] 迁移改动后重新编译验证

## 验证

```bash
cargo check --workspace
grep -rn "query!" crates --include=*.rs | grep -v "query_as\|query_scalar" | head
sqlite3 /tmp/ms/scp.db "SELECT version, description, success FROM _sqlx_migrations;"
```

## 常见坑

| 现象 | 原因 |
|---|---|
| `cannot find migrate in sqlx` | 缺 `macros` feature |
| migration checksum mismatch | 改了已发布的迁移文件 |
| `database is locked` | 未开 WAL 或未设 busy_timeout，或长事务 |
| 改了 SQL 但行为不变 | `sqlx::migrate!` 是编译期嵌入，没重编译 |
