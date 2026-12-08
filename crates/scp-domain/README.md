<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# scp-domain

## 1. 模块信息

| 项 | 内容 |
|---|---|
| 所属层 | 领域层（Domain） |
| 责任 | 只承载跨系统标识与应用生命周期状态机，不含任何 IO |
| 上游调用方 | `scp-kernel`、`scp-application` |
| 下游依赖 | `serde`、`thiserror`、`ulid`（无数据库、无 Tokio、无 Tauri） |
| 状态 | M0 已落地 |

## 2. 组成结构

```text
crates/scp-domain/
├── Cargo.toml
└── src/
    ├── lib.rs        模块声明与统一重导出；写明领域层边界
    ├── error.rs      IdParseError / TransitionError / DomainError 三级错误
    ├── ids.rs        ULID 强类型标识（WorkspaceId / ProjectId / TaskId / AnalysisRunId）
    └── lifecycle.rs  11 个状态、14 个事件、封闭迁移表
```

## 3. 架构设计

**标识用 newtype，不用裸 `String`。** `define_id!` 宏一次生成 `new` / `from_ulid` /
`ulid` / `Display` / `FromStr` / `Serialize`，四个 ID 类型在编译期互不兼容，
传错参数直接编译失败。选择 ULID 而不是自增 ID：字典序即时间序（索引友好），
且不暴露记录数量。

**状态机是封闭的。** `next_state(from, event) -> Option<AppState>` 是纯函数，
未登记的 `(状态, 事件)` 组合返回 `None`，由 `apply` 转成 `TransitionError` 并
保持原状态。这样"漏了一个非法路径"会体现为运行时报错，而不是静默跳转。

```text
NOT_INSTALLED --install--> INSTALLED --first_launch--> INITIALIZING --init_success--> READY
                                                                     └--init_failure--> INSTALLED
READY --update_found--> UPDATE_AVAILABLE --update_staged--> UPDATE_STAGED --update_start--> UPDATING
UPDATING --update_success--> READY
UPDATING --update_failure--> ROLLBACK --rollback_done--> READY
READY --maintenance_enter--> MAINTENANCE --maintenance_exit--> READY
READY|MAINTENANCE|INSTALLED --uninstall_start--> UNINSTALLING --uninstall_done--> UNINSTALLED
```

**不做时间取值。** 领域层不调 `now()`，时间由调用方传入。这样状态机测试可以在
任意时刻重放，不依赖系统时钟。

## 4. 服务流程

主链路（由 `scp-kernel` 驱动，领域层只提供规则）：

1. `Kernel::boot` 读 `app_meta.install_id`。
2. 无记录 → `LifecycleMachine::new()` → `apply(Install)` → 状态 `INSTALLED`。
3. 有记录 → `LifecycleMachine::resume(Installed)`（进程重启走同一条边）。
4. `apply(FirstLaunch)` → `INITIALIZING`。
5. 迁移与配置完成后 `apply(InitSuccess)` → `READY`，此时 `accepts_user_work()` 为真。

标识生成链路：`ProjectId::new()` → `Ulid::new()` → 落库为 26 字符字符串 →
读取时 `"...".parse::<ProjectId>()` 还原。

## 5. 边界与不做

- **不**依赖 `scp-db-sqlite` / `scp-application` / `scp-kernel` / Tauri（AGENTS.md D-01）。
- **不**读环境变量、不读文件、不写日志。
- **不**做持久化：状态码由 `scp-kernel` 写入 `app_meta`。
- **不**出现业务规则（筛选、提取、统计）——那些随对应 crate 落地，落地后仍放各自 crate 的领域模块。
- 本 crate **不**提供 `Default` 之外的空壳类型；新增类型必须有调用方，否则视为死代码。
