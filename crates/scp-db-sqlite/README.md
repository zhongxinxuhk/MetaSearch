<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# scp-db-sqlite

## 1. 模块信息

| 项 | 内容 |
|---|---|
| 所属层 | 基础设施（存储） |
| 责任 | SQLite 连接池、版本化迁移执行、`app_meta` 读写、数据库健康检查 |
| 上游调用方 | `scp-kernel`（其余 crate 通过 kernel 间接使用） |
| 下游依赖 | `sqlx`(sqlite)、`scp-observability`、`thiserror`、`tracing` |
| 状态 | 已落地：应用库与项目库两个迁移集合 + 三个仓储适配器 |

## 2. 组成结构

```text
crates/scp-db-sqlite/
├── Cargo.toml
└── src/
    ├── lib.rs     模块声明与重导出
    ├── error.rs   DbError（Sqlx / Migrate 两类）
    └── store.rs   MIGRATOR、SqliteStore（open/migrate/schema_version/get_meta/set_meta/health/close）
migrations/sqlite/0001_init.sql   基础设施表 app_meta
```

## 3. 架构设计

**迁移编译期嵌入。** `sqlx::migrate!("../../migrations/sqlite")` 把 SQL 编进二进制，
装机后不依赖外部目录，也不会出现"安装目录被改就迁移失败"。注意该宏需要
`sqlx` 同时开启 `migrate` 与 `macros` 两个 feature，只开前者会报
`cannot find migrate in sqlx`。

**PRAGMA 固定，不做成配置项。** `journal_mode=WAL`、`synchronous=NORMAL`、
`foreign_keys=ON`、`busy_timeout=5s`。这些直接影响数据安全与并发行为，
可调就意味着线上出现不一致的风险，要改必须走 ADR。

**连接池上限 4。** 桌面单用户场景下 4 条足够，且能限制写竞争；
`acquire_timeout` 10s 防止 UI 线程永久等待。

**表用 STRICT。** SQLite 默认动态类型会把 `"abc"` 塞进 INTEGER 列。
`STRICT` 让类型错误在写入时就报出来，符合 AGENTS.md 6.4 的类型严格取向。

## 4. 服务流程

启动链路（`Kernel::boot_with` 内）：

1. `SqliteStore::open(&paths.db_path())` — 文件不存在则创建，套用固定 PRAGMA。
2. `store.migrate()` — `MIGRATOR.run(&pool)`，幂等；已应用的版本不会重跑。
3. `store.schema_version()` — 读 `_sqlx_migrations` 最大值，写入启动日志。
4. `store.get_meta("install_id")` — 判断首次安装还是重启。
5. 运行期通过 `get_meta` / `set_meta` 读写元信息（安装 ID、最近启动时间、schema 基线）。

健康检查：`health()` 执行 `SELECT 1`，成功即 `sqlite=OK`，失败带错误信息标 `FAILED`。

## 5. 边界与不做

- **不**决定数据库放哪——路径由 `scp-kernel::KernelPaths` 给出。
- **不**实现业务仓储：文献、筛选、提取的 SQL 属于各业务 crate 的仓储层，
  本 crate 只提供连接与基础设施表。
- **不**做业务规则决策：项目输入合法性由 `scp-workspace::build_new_project` 在构造期保证，仓储只负责持久化。
- **不**用 DuckDB 承载事务数据（AGENTS.md 第 9 章），分析型查询走 `scp-analytics`。
- **不**拼接用户输入到 SQL；所有值必须 `.bind()`。
