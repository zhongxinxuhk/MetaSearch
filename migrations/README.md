<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# migrations

## 1. 模块信息

| 项 | 内容 |
|---|---|
| 所属层 | 基础设施（数据库 schema） |
| 责任 | 存放版本化迁移脚本；只增不删，按版本顺序应用 |
| 上游调用方 | `scp-db-sqlite`（`sqlx::migrate!` 编译期嵌入） |
| 下游依赖 | 无（纯 SQL） |
| 状态 | 已落地：`app/0001_init`（应用库）与 `project/0001_init`（项目库） |

## 2. 组成结构

```text
migrations/
├── sqlite/
│   └── 0001_init.sql      基础设施表 app_meta（STRICT）
├── 0002_workspace.sql     M1：workspace / project / protocol
├── 0003_study_tables.sql  M1：检索记录 / PRISMA 计数 / 纳入文献 / 效应数据
└── duckdb/                （M6 分析层迁移，暂未创建）
```

命名规则：`<4 位版本>_<snake_case_描述>.sql`，例如 `0002_workspace_project.sql`。

## 3. 架构设计

**迁移在编译期嵌入。** `sqlx::migrate!("../../migrations/sqlite")` 把目录内容编进二进制，
运行时不需要外部 SQL 文件。副作用：**改了 SQL 必须重新编译**，`cargo run` 会自动处理，
但直接替换二进制不会生效。

**版本表由 SQLx 维护。** `_sqlx_migrations`（version / description / checksum / success），
不要手工往里写。Checksum 校验意味着：**已发布的迁移文件一个字符都不能改**，
否则老用户升级时直接报 checksum mismatch。

**只增不删 + expand-contract。** 删列/改类型必须拆成"新增列 → 双写 → 回填 → 后续版本删除旧列"，
不允许在单个迁移里做破坏性变更（架构文档 5.6 节）。

**时间统一 TEXT + RFC3339（UTC）。** SQLite 没有原生时间类型，用字符串保证跨语言一致；
`strftime('%Y-%m-%dT%H:%M:%SZ','now')` 是唯一允许的取时写法。

**表用 `STRICT`。** 强制列类型检查，防止把字符串塞进 INTEGER 列。

## 4. 服务流程

1. 开发者新增 `migrations/sqlite/000N_xxx.sql`。
2. `cargo build` 时 `sqlx::migrate!` 读目录并生成 `Migrator` 静态量。
3. 运行时 `SqliteStore::migrate()` 调 `MIGRATOR.run(&pool)`。
4. SQLx 比对 `_sqlx_migrations`：未应用的按版本升序执行，已应用的校验 checksum。
5. 任一迁移失败 → 整个启动中止（`KernelError::Db`），不允许带病启动。

当前内容分两级（实施文档 8.1）：

- **应用库** `app/`：只放跨项目的东西——安装元信息、项目索引、工作区状态、最近标签页、全局设置。
- **项目库** `project/`：每个项目一个库，放研究方案、检索记录与四表数据。

两个迁移集合在代码里分别编译进 `APP_MIGRATOR` 与 `PROJECT_MIGRATOR`。
项目库**不再有** `workspace` / `project` 表——项目本身是目录。

## 5. 边界与不做

- **禁止**修改已发布迁移的任何一个字符；修正必须新增迁移。
- **禁止**在迁移里写业务数据初始化（除 `app_meta` 这类基础设施记录）。
- **不**用 DuckDB 迁移承载业务表。
- **不**在迁移里做不可逆操作而不提供导出备份方案（架构文档 5.6 节）。
- 迁移脚本不加 `BEGIN/COMMIT`——SQLx 已在事务内执行。
