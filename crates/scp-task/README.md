<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# scp-task

## 1. 模块信息

| 项 | 内容 |
|---|---|
| 所属层 | 应用基础设施（任务引擎） |
| 责任 | 长任务状态机、序列事件、取消令牌、任务快照查询 |
| 上游调用方 | `scp-application`（唯一公开入口） |
| 下游依赖 | `serde`、`thiserror`、`time`、`tokio`、`tracing`、`ulid`（无 DB、无 Tauri、无前端） |
| 状态 | M1 已落地（PF-13/14）：引擎 + 事件桥 + 前端任务托盘 |
| 对应规范 | 架构文档 17.3；服务流程文档 §9.2 |

## 2. 组成结构

```text
crates/scp-task/
├── Cargo.toml
└── src/
    ├── lib.rs       模块声明与重导出
    ├── model.rs     TaskStatus / TaskDTO / TaskEventType / TaskEventDTO（协议唯一真源）
    ├── error.rs     TaskError（不存在 / 终态 / 非法进度 / 锁损坏）
    └── engine.rs    TaskEngine：状态变更 + 事件广播在同一把写锁内完成
```

## 3. 架构设计

**状态与事件原子发布。** 状态更新、序号递增、事件广播在同一次写锁内完成。
若先改状态后发事件，订阅者可能读到"状态变了但序号没对上"的快照，
断线补齐就会错位。

```text
create → Created(seq=1)
start  → Running(seq=2)
progress(stage, 0..1) → Running(seq=n)
checkpoint → 阶段更新，状态不变
warn → 非致命，状态不变
succeed → Succeeded, progress=1.0
fail → Failed
cancel → 设取消标志 + Cancelled（终态不可再变更）
```

**sequence 是补齐协议的基石。** 每个任务独立递增，前端记录最后处理的序号；
收到更小或相等的序号直接丢弃。广播通道容量 256，落后太多会 `Lagged`，
此时前端必须调 `task_list` 取权威快照——事件只是刷新触发器，不是真源。

**取消是协作式的。** `cancel` 设置 `AtomicBool`，工作线程在检查点主动查
`is_cancelled()`。不强杀线程，避免留下半成品文件。

**不执行任务。** 引擎只管生命周期与通知；检索、导入、解析等业务由各自用例驱动状态。
这样新增任务类型不需要改本 crate。

## 4. 服务流程

```text
业务用例
  → AppService::create_task("search_run", "prepare")  → TaskDTO 立即返回前端
  → task_engine().start / progress / checkpoint / warn
  → 每个检查点检查 is_cancelled()
  → succeed / fail / cancel
  → TaskEventDTO 经 Tauri emit("task-event") 到前端
  → TaskTray 按 sequence 过滤 → fetchTasks() 取权威快照
```

桌面命令：`task_list` / `task_get` / `task_cancel`。
**没有 `task_create` 命令**——任务只能由业务用例创建，避免前端造出无主任务。

## 5. 边界与不做

- **不**执行业务逻辑，不认识检索/解析/统计。
- **不**持久化任务（M1 先内存；状态落库随迁移接入，不改对外协议）。
- **不**依赖数据库、Tauri、前端。
- **不**吞事件错误：广播失败只在无订阅者时忽略，有订阅者必须送达。
- **不**接受越界进度；NaN/inf 直接拒绝。
- **不**把取消做成强杀线程。

## 6. 变更记录

| 日期 | 变更 |
|---|---|
| 2026-12-08 | M1 初版：状态机 + sequence 事件 + 取消令牌 + 11 个单测；DTO 从 scp-application 迁入成为唯一真源 |
