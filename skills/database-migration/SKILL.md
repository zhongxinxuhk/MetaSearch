---
name: database-migration
description: Use when changing schema — enforces append-only migrations, expand-contract, checksum safety, and rollback planning.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 数据库迁移 / Database Migration

## 硬规则

1. **只增不删**。已发布的迁移文件**一个字符都不能改**——SQLx 会校验 checksum，改了老用户升级直接失败。
2. **命名固定**：`migrations/sqlite/000N_<snake_case>.sql`，版本单调递增。
3. **expand-contract**：加列 → 双写 → 回填 → 后续版本删旧列。禁止单迁移内做破坏性变更。
4. **迁移内不放业务数据初始化**（基础设施记录如 `app_meta` 除外）。
5. **每个迁移必须可重放**（在空库上从 0001 跑到最新不报错）。
6. **不可逆迁移必须提供导出备份方案**并在发布说明里写清（架构文档 5.6）。
7. **改完 SQL 必须重新编译**——`sqlx::migrate!` 是编译期嵌入。
8. **迁移失败即启动失败**，不允许降级启动。

## 标准流程

```bash
# 1. 新增迁移
$EDITOR migrations/sqlite/0002_workspace.sql
# 2. 重新编译（嵌入新迁移）
cargo check --workspace
# 3. 空库重放验证
rm -f /tmp/ms-fresh.db && SCP_DATA_DIR=/tmp/ms-fresh cargo run --bin scp-desktop
# 4. 校验版本表
sqlite3 /tmp/ms-fresh/scp.db "SELECT version, description, success FROM _sqlx_migrations;"
```

## 检查清单

- [ ] 新迁移而非改旧文件
- [ ] 版本号递增且不重复
- [ ] 空库重放通过
- [ ] 无破坏性 DDL 混杂
- [ ] 保持向前兼容（旧版本能读新库，或明确要求升级）
- [ ] `migrations/README.md` 已补说明

## 验证

```bash
sqlite3 /tmp/ms-fresh/scp.db "PRAGMA integrity_check;"
cargo test -p scp-db-sqlite
```

## 反例

```sql
-- 反例：单迁移里删列，旧版本直接崩
ALTER TABLE literature DROP COLUMN legacy_title;

-- 正例：先加后删，跨两个版本
-- 0002: ALTER TABLE literature ADD COLUMN title_norm TEXT;
-- 0005: ALTER TABLE literature DROP COLUMN legacy_title;
```
