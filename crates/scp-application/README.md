<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# scp-application

## 1. 模块信息

| 项 | 内容 |
|---|---|
| 所属层 | 应用层（Use Case / DTO） |
| 责任 | 用例编排与跨端 DTO，是桌面壳（Tauri 命令）唯一允许调用的层 |
| 上游调用方 | `scp-desktop` |
| 下游依赖 | `scp-kernel`、`scp-domain`、`scp-observability`、`scp-security`、`scp-task`、`serde`、`thiserror`、`tokio`、`tracing` |
| 状态 | 已落地：健康检查、凭证、任务、项目（目录）上下文、研究四表、导出用例 |

## 2. 组成结构

```text
crates/scp-application/
├── Cargo.toml
└── src/
    ├── lib.rs         模块声明与重导出
    ├── error.rs       AppError（当前仅包装 KernelError）
    ├── service.rs     AppService：start / start_with / state / health
    └── dto/
        ├── mod.rs
        ├── health.rs  HealthDTO / ComponentDTO（由 HealthReport 转换）
        ├── project.rs ProjectDTO / ProjectDetailDTO / ProtocolDTO
        ├── study.rs   PrismaCheckDTO
        └── task.rs    TaskDTO / TaskEventDTO / TaskStatus / TaskEventType（重导出）
```

## 3. 架构设计

**DTO 是唯一跨端契约。** 领域实体与数据库行都不得出现在返回值里：前端只认
`scp-application::dto::*`。将来接入 `ts-rs` / `specta` 生成 TS 类型时，
生成源就是这一层，所以字段名一旦发布就不要随手改（改了就是破坏性变更）。

**DTO 用字符串承载枚举与时间。** `level: "OK"`、`state: "READY"`、`checked_at: "2026-..."`。
跨语言边界上字符串最稳，前端按 RFC3339 解析。枚举的 `code()` 是稳定编码，
`Debug` 输出不算契约，禁止拿 `{:?}` 当序列化用。

**任务协议先定，实现后补。** `TaskDTO` / `TaskEventDTO` 已经从架构文档 17.3 节抄成类型，
因为所有长任务的对外形状必须先统一；`sequence` 字段存在的原因很实际——
前端断线重连后要靠 `(task_id, sequence)` 补齐，只靠瞬时事件会丢进度。

```text
桌面命令 ──▶ AppService::xxx() ──▶ Kernel / 领域服务 ──▶ DTO
                    │
                    └─ AppError（对外统一错误类型）
```

## 4. 服务流程

四表用例：`list_*` / `save_*`（校验 + 补 id 与 updated_at）/ `delete_*`；
`prisma_check` 校验五条等式并只提示不阻断；`export_study_workbook` 读四表写 xlsx。

项目用例（项目 = 目录）：`create_project(root, name, desc)` → 生成标准目录 →
写 `project.json` → 开项目库 → 登记应用库索引；`open_project` 校验清单、抢文件锁、
建项目上下文；`close_project` 释放；`forget_project` 只移除索引，不删目录；
`rename_project` 改清单与索引，**不改项目 ID**。

健康检查（M0 首个用例）：

1. `AppService::start(BootOptions::default())` → `Kernel::boot` → 状态 `READY`。
2. `service.health()` → `kernel.health()` 得 `HealthReport`。
3. `HealthDTO::from_report(&report, state.code())` 转 DTO。
4. 桌面入口读 `health.healthy` 决定退出码；前端将来读 `components` 渲染诊断面板。

任务链路（M1 接线）：命令返回 `TaskDTO` → 后台任务推进 → 发 `TaskEventDTO`
→ 前端按 `sequence` 合并。

任务链路（PF-13/14，已落地）：`create_task` → `TaskDTO` 立即返回 → 用例驱动
`start/progress/checkpoint/succeed/fail/cancel` → `TaskEventDTO` 由桌面壳转发前端。
前端按 `sequence` 过滤，事件只作刷新触发器，状态以 `task_list` 为准。
DTO 真源在 `scp-task::model`，本 crate 的 `dto::task` 只做重导出。

凭证链路（PF-10，已落地）：`credential_status` / `set_credential` / `delete_credential`
→ `CredentialRef::new("scp", account)` → `scp-security` → 系统钥匙库。
**只返回布尔状态，明文永不进入 DTO 或 IPC 返回值。**

## 5. 边界与不做

- **不**写业务规则（规则在 `scp-domain` 与各领域 crate）。
- **不**拼 SQL、不碰 `SqlitePool`、不直接 import `scp-db-sqlite`。
- **不**实现统计公式。
- **不**向上暴露 `Kernel`：`kernel()` 是 `const fn` 且私有用途，桌面壳只能拿到 DTO。
- **不**持有 UI 状态（当前选中项目之类属于前端）。
