<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# scp-observability

## 1. 模块信息

| 项 | 内容 |
|---|---|
| 所属层 | 基础设施（横切关注点） |
| 责任 | 初始化全局日志订阅者、定义健康检查数据结构 |
| 上游调用方 | 全部 crate（通过 `tracing` 宏写日志）、`scp-kernel`、`scp-application` |
| 下游依赖 | `tracing`、`tracing-subscriber`、`serde`、`time` |
| 状态 | M0 已落地 |

## 2. 组成结构

```text
crates/scp-observability/
├── Cargo.toml
└── src/
    ├── lib.rs        模块声明与重导出
    ├── logging.rs    init(Level)：装配 EnvFilter + fmt 订阅者，幂等
    └── health.rs     HealthLevel / ComponentHealth / HealthReport
```

## 3. 架构设计

**日志只有一个入口。** `init()` 调用 `try_init()`，失败（已有全局订阅者）直接忽略，
因此测试里反复初始化、嵌入式中途重启都不会炸。`RUST_LOG` 优先于默认级别：
本地排查时 `RUST_LOG=debug cargo run` 立刻生效，不需要改代码。

**健康检查是数据，不是行为。** 本 crate 只提供 `HealthReport` 结构与聚合规则
（任一 `Failed` 即整体 `Failed`，否则任一 `Degraded` 即 `Degraded`），
**具体怎么检查由各自的 crate 决定**：`scp-db-sqlite` 出 `sqlite` 项，
`scp-kernel` 出 `app_dirs` / `lifecycle` / `schema` 项。这样新增组件不需要改本 crate。

```text
ComponentHealth { component, level: OK|DEGRADED|FAILED, detail: Option<String> }
                          │
                          ▼  push()
                  HealthReport { app_version, checked_at, components }
                          │
                          ▼  overall() / is_healthy()
                  OK | DEGRADED | FAILED
```

**时间序列化为 RFC3339。** `HealthReport.checked_at` 是 `OffsetDateTime`，
序列化用 `time::serde::rfc3339`；跨语言边界需要字符串时调 `checked_at_rfc3339()`，
避免调用方各自格式化。

## 4. 服务流程

1. `Kernel::boot_with` 第一件事：`paths.ensure()` → `scp_observability::init(level)`。
2. 之后任何 crate 的 `tracing::info!` 都会输出到 stdout，带 target 与级别。
3. 健康检查：`Kernel::health()` 建 `HealthReport::new(APP_VERSION)`，依次 `push` 各组件结果。
4. `scp-application` 把 `HealthReport` 转成 `HealthDTO`（字符串级别 + RFC3339 时间）交给前端。

## 5. 边界与不做

- **不**定义业务日志语义（"检索开始"这类措辞属于各业务 crate）。
- **不**做日志文件轮转——那是桌面端的落盘策略，后续在 `scp-kernel` 或独立 crate 实现。
- **不**记录全文、Prompt 原文、令牌、完整连接串；脱敏责任在调用方（AGENTS.md 第 11 章）。
- **不**提供指标（metrics）与链路追踪后端接入；M0 只做日志与健康检查。
