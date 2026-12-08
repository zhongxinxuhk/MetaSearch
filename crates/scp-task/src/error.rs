// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 任务引擎错误。

use thiserror::Error;

use crate::model::TaskStatus;

/// 任务操作错误。
#[derive(Debug, Error)]
pub enum TaskError {
    /// 任务不存在。
    #[error("任务不存在：{task_id}")]
    NotFound {
        /// 任务标识。
        task_id: String,
    },

    /// 对终态任务做了非法操作。
    #[error("任务 {task_id} 已处于终态 {status}，不允许再次变更")]
    TerminalState {
        /// 任务标识。
        task_id: String,
        /// 当前状态。
        status: TaskStatus,
    },

    /// 进度超出 0.0–1.0。
    #[error("进度值非法：{value}（要求 0.0 到 1.0）")]
    InvalidProgress {
        /// 实际值。
        value: f64,
    },

    /// 内部锁损坏。
    #[error("任务表锁损坏，无法继续")]
    LockPoisoned,
}
