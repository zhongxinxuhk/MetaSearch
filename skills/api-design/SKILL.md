---
name: api-design
description: Use when defining Tauri commands, DTOs, or plugin contracts — enforces naming, versioning, error shape, and pagination conventions.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 接口设计 / API Design

## 命名

- 命令：`<域>_<动作>`，如 `project_create`、`search_run`、`task_cancel`（架构文档 17.1）。
- DTO：`<域>DTO` / `<域>Input`。输入输出都显式，不共用同一结构体。
- 事件：`<域>.<动作>` 小写点分，如 `task.progress`。

## 返回约定

| 场景 | 返回 |
|---|---|
| 立即完成的读操作 | 直接返回 DTO |
| 任何耗时操作 | `TaskDTO`，进度走事件 |
| 失败 | `AppErrorDTO { code, message, trace_id }` |

- **禁止**返回 `Result<T, String>`；错误必须结构化。
- **禁止**返回内部实体或数据库行。

## 版本与兼容

1. 字段只能加不能删；删除必须走弃用周期（先标 `deprecated`，两个版本后删）。
2. 枚举值新增时前端必须能忽略未知值（默认分支兜底）。
3. 破坏性变更递增接口版本并记 ADR。
4. 命令名一经发布即契约。

## 分页

统一用游标：`{ cursor: Option<String>, limit: u32 }` → `{ items: Vec<DTO>, next_cursor: Option<String> }`。
禁止 offset 深分页（`OFFSET 200000`）。

## 检查清单

- [ ] 命令命名符合 `<域>_<动作>`
- [ ] 错误结构化且含 `trace_id`
- [ ] 长任务返回 `TaskDTO`
- [ ] 分页用游标
- [ ] 无内部类型泄漏
- [ ] 破坏性变更已记 ADR

## 验证

```bash
grep -rn "tauri::command" apps/desktop/src-tauri/src | awk -F'fn ' '{print $2}' | cut -d'(' -f1
cargo doc -p scp-application --no-deps
```
