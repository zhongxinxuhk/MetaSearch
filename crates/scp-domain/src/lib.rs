// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 领域层（Domain Layer）。
//!
//! 职责：承载跨系统标识、应用生命周期状态机与不依赖外部世界的规则。
//!
//! 边界（硬约束，见 AGENTS.md 第 5 章 D-01）：
//! - **不**依赖 SQLite / Tauri / HTTP / 文件系统；
//! - **不**依赖 `scp-db-sqlite`、`scp-kernel`、`scp-application`；
//! - 不读环境变量、不取当前时间，时间与外部输入一律由调用方注入。
//!
//! 不做什么：不做持久化、不做编排、不做日志初始化。

pub mod error;
pub mod ids;
pub mod lifecycle;

pub use error::{DomainError, IdParseError, TransitionError};
pub use ids::{AnalysisRunId, ProjectId, TaskId, WorkspaceId};
pub use lifecycle::{AppState, LifecycleEvent, LifecycleMachine};
