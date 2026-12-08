// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 应用层（Application Layer）。
//!
//! 职责：用例编排、DTO 转换、跨端契约定义。桌面壳（Tauri 命令）只允许调用本层。
//!
//! 边界（AGENTS.md 5.2 D-05）：
//! - **不**写业务规则（规则在 `scp-domain`）；
//! - **不**直接拼 SQL（存储原语在 `scp-db-sqlite`）；
//! - **不**实现统计公式（公式在 `metastats-*`）；
//! - DTO 是本层唯一的对外数据结构，**禁止**把领域实体或数据库行直接抛给前端。
//!
//! 不做什么：不初始化日志、不做平台判断、不持有 UI 状态。

pub mod dto;
pub mod error;
pub mod service;

pub use dto::health::{ComponentDTO, HealthDTO};
pub use dto::project::{ProjectDTO, ProtocolDTO};
pub use dto::study::PrismaCheckDTO;
pub use dto::task::{TaskDTO, TaskEventDTO, TaskStatus};
pub use error::AppError;
pub use scp_study::{EffectData, ScreeningCount, SearchRecord, StudyArticle};
pub use scp_workspace::{ProtocolInput, WorkspaceTab};
pub use service::AppService;
