// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 任务 DTO 与事件协议的**重导出**。
//!
//! 唯一真源在 `scp-task::model`。保留本模块是为了让桌面层继续从
//! `scp_application::dto::task` 引用，避免一次提交里改所有调用点。
//! 新代码建议直接用 `scp_task::{TaskDTO, TaskEventDTO, TaskStatus}`。

pub use scp_task::{TaskDTO, TaskEventDTO, TaskEventType, TaskStatus};
