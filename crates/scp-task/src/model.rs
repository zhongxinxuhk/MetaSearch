// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 任务 DTO 与事件协议（架构文档 17.3）。
//!
//! 本文件是任务协议的唯一真源；`scp-application::dto::task` 只做重导出。
//! 事件必须携带单调递增的 `sequence`，前端断线重连后按 `(task_id, sequence)`
//! 补齐状态，**不得**只依赖瞬时事件。

use std::fmt;

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

/// 任务状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TaskStatus {
    /// 已创建，排队中。
    Created,
    /// 执行中。
    Running,
    /// 等待用户输入（如确认覆盖）。
    Waiting,
    /// 成功。
    Succeeded,
    /// 失败。
    Failed,
    /// 已取消。
    Cancelled,
}

impl TaskStatus {
    /// 稳定编码。
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Created => "CREATED",
            Self::Running => "RUNNING",
            Self::Waiting => "WAITING",
            Self::Succeeded => "SUCCEEDED",
            Self::Failed => "FAILED",
            Self::Cancelled => "CANCELLED",
        }
    }

    /// 是否已进入终态。
    #[must_use]
    pub const fn is_terminal(&self) -> bool {
        matches!(self, Self::Succeeded | Self::Failed | Self::Cancelled)
    }
}

impl fmt::Display for TaskStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// 长任务 DTO。所有耗时操作（检索、导入、去重、解析、提取、分析、导出）
/// 都只返回该结构，禁止同步阻塞返回结果集。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskDTO {
    /// 任务标识（ULID 字符串）。
    pub task_id: String,
    /// 任务类型，如 `search_run`、`analysis_run`。
    pub task_type: String,
    /// 当前状态。
    pub status: TaskStatus,
    /// 当前阶段，如 `pdf_parse`。
    pub stage: String,
    /// 进度 0.0–1.0。
    pub progress: f64,
    /// 最近一条人类可读消息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// 创建时间（RFC3339）。
    pub created_at: String,
    /// 最近更新时间（RFC3339）。
    pub updated_at: String,
}

/// 任务事件类型，与架构文档 17.3 节一一对应。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskEventType {
    /// 任务创建。
    Created,
    /// 开始执行。
    Started,
    /// 进度更新。
    Progress,
    /// 检查点已落盘。
    Checkpoint,
    /// 警告（不中断）。
    Warning,
    /// 失败。
    Failed,
    /// 取消。
    Cancelled,
    /// 完成。
    Completed,
}

/// 任务事件 DTO。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskEventDTO {
    /// 任务标识。
    pub task_id: String,
    /// 事件标识（ULID）。
    pub event_id: String,
    /// 单调递增序号，用于断线重连补齐。
    pub sequence: u64,
    /// 事件类型。
    #[serde(rename = "type")]
    pub event_type: TaskEventType,
    /// 阶段。
    pub stage: String,
    /// 进度 0.0–1.0。
    pub progress: f64,
    /// 消息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// 事件时间（RFC3339）。
    pub timestamp: String,
}

/// 统一取 UTC 时间字符串。失败时退回固定值而不是 panic——
/// 任务事件的时间戳不能成为让整个任务崩掉的理由。
#[must_use]
pub(crate) fn now_rfc3339() -> String {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .unwrap_or_else(|_| "1970-01-01T00:00:00Z".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_states() {
        assert!(TaskStatus::Succeeded.is_terminal());
        assert!(TaskStatus::Failed.is_terminal());
        assert!(TaskStatus::Cancelled.is_terminal());
        assert!(!TaskStatus::Running.is_terminal());
        assert_eq!(TaskStatus::Cancelled.code(), "CANCELLED");
    }

    #[test]
    fn event_type_serializes_lowercase() {
        let json = serde_json::to_string(&TaskEventType::Checkpoint).expect("序列化事件类型");
        assert_eq!(json, "\"checkpoint\"");
    }

    #[test]
    fn status_serializes_screaming_snake() {
        let json = serde_json::to_string(&TaskStatus::Running).expect("序列化任务状态");
        assert_eq!(json, "\"RUNNING\"");
    }

    #[test]
    fn timestamp_is_rfc3339() {
        let value = now_rfc3339();
        assert!(value.contains('T') && value.ends_with('Z'), "实际：{value}");
    }
}
