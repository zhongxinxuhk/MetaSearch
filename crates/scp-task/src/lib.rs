// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 任务引擎（Task Engine）。
//!
//! 职责：长任务的状态机、序列号事件、取消令牌与查询接口。
//! 检索、导入、解析、提取、分析、导出全部通过它返回 `TaskDTO`，
//! 前端按 `(task_id, sequence)` 合并事件，因此断线重连不会丢进度。
//!
//! 边界：
//! - 只管任务的"生命周期与通知"，不执行任何业务任务；
//! - 不依赖数据库、Tauri、前端；状态暂存在内存，持久化随 M1 后续迁移接入；
//! - `broadcast` 容量有限，落后太多会返回 `Lagged`——订阅方必须按 `task_list` 补齐，
//!   不能假设事件流无丢失。

pub mod engine;
pub mod error;
pub mod model;

pub use engine::TaskEngine;
pub use error::TaskError;
pub use model::{TaskDTO, TaskEventDTO, TaskEventType, TaskStatus};
