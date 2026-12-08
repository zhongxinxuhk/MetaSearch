---
name: database-connector
description: Use when implementing external database connectors (PostgreSQL, MySQL, DM8, KingbaseES, ODBC) — enforces read-only default, capability declaration, and streaming.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 外部数据库连接器 / Database Connector

## 硬规则

1. **默认只读**。不提供 DDL / UPDATE / DELETE / DROP（AGENTS.md 第 10 章）。
2. **统一实现 `DataSourceConnector` trait**，禁各自发明接口。
3. **必须声明能力**：支持类型、分页方式、限流、认证、是否下推谓词。**禁止静默退化为全表扫描**。
4. **流式返回**（行批次），禁 `Vec<Row>` 无界。
5. **连接串与凭证**：只存 `credential_ref`，真值进系统钥匙库。
6. **超时与上限**：连接超时、查询超时、最大返回行数三者必配。
7. **驱动由用户自行安装**（DM8 / KingbaseES / ODBC 厂商驱动），未获再分发许可不得打包。
8. **错误转换**：厂商错误码 → 统一 `ConnectorError`，不把原始连接串带进日志。
9. **不改变源库状态**：禁止 `SET`、临时表之外的任何写操作。

## 能力声明示例

```rust
pub struct ConnectorCapability {
    pub supports_predicate_pushdown: bool,
    pub supports_streaming: bool,
    pub max_page_size: usize,
    pub requires_driver_install: bool,
}
```

## 检查清单

- [ ] 只读
- [ ] trait 一致
- [ ] 能力已声明
- [ ] 流式返回
- [ ] 凭证走 `credential_ref`
- [ ] 超时与行数上限
- [ ] 日志无连接串

## 验证

```bash
grep -rniE "INSERT|UPDATE|DELETE|DROP|ALTER" plugins/datasource-* 2>/dev/null | grep -v "read_only\|//" | head
cargo test --workspace
```

## 反例

```rust
// 反例：静默全表扫 + 无上限
sqlx::query("SELECT * FROM t").fetch_all(&pool).await?

// 正例：带谓词、分页、上限
sqlx::query("SELECT id, title FROM t WHERE year >= ? ORDER BY id LIMIT ?")
    .bind(year).bind(page_size).fetch(&pool)
```
