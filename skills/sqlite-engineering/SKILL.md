---
name: sqlite-engineering
description: Use when designing SQLite schema, pragmas, or concurrency — covers WAL, STRICT tables, FTS5, indexing, and safe bulk operations.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# SQLite 工程 / SQLite Engineering

## 固定配置（改动需 ADR）

| 项 | 值 | 理由 |
|---|---|---|
| `journal_mode` | WAL | 读写并发，桌面单用户也受益 |
| `synchronous` | NORMAL | WAL 下足够安全，写入更快 |
| `foreign_keys` | ON | 默认是关的，必须显式打开 |
| `busy_timeout` | 5000 ms | 避免瞬时锁冲突直接报错 |
| 连接池 | 4 | 限制写竞争 |

## 表设计

1. **一律 `STRICT` 表**。默认动态类型会把 `"abc"` 塞进 INTEGER 列。
2. **主键用 TEXT（ULID）**，不用 `INTEGER PRIMARY KEY` 作为对外标识。
3. **时间存 TEXT（RFC3339, UTC）**，唯一取时写法 `strftime('%Y-%m-%dT%H:%M:%SZ','now')`。
4. **JSON 用 TEXT 存**，需要查询时用 `json_extract`；高频查询字段抽成真列。
5. **标识符单独建表 + 唯一约束**（DOI 规范化后小写）。
6. **软删除**：`deleted_at TEXT NULL`，禁止物理删除用户数据。

## 检索

- 标题/摘要用 **FTS5** 外部内容表，`content=''` 手动同步，避免双写不一致。
- 禁止 `LIKE '%kw%'` 做全文检索。
- FTS 索引构建放后台任务，不阻塞 UI。

## 并发与批量

- 批量插入包在单事务内（1000 条/批）。
- 长事务会阻塞 checkpoint，控制事务时长。
- 大表结构变更走"新建表 → 复制 → 重命名"。

## 检查清单

- [ ] 表是 STRICT
- [ ] 主键为 TEXT ULID
- [ ] 外键列有索引
- [ ] 全文查询走 FTS5
- [ ] 无物理删除用户数据
- [ ] 批量写在事务内

## 验证

```bash
sqlite3 /tmp/ms/scp.db "PRAGMA journal_mode; PRAGMA foreign_keys;"
sqlite3 /tmp/ms/scp.db "PRAGMA integrity_check;"
sqlite3 /tmp/ms/scp.db "SELECT name, sql FROM sqlite_master WHERE type='table';"
```
