// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 工作空间与项目领域。
//!
//! **项目 = 用户选定的一个本地目录**（实施文档第 6 节）。本 crate 定义：
//! - [`layout::ProjectLayout`]：标准目录结构；
//! - [`manifest::ProjectManifest`]：项目清单 `project.json`；
//! - [`state::ProjectState`]：项目状态机；
//! - [`lock::ProjectLock`]：进程级项目锁；
//! - 研究方案（PICO/PECO）模型、构造规则与两个仓储端口。
//!
//! 边界：
//! - 只定义**领域事实与规则**，不执行 SQL、不依赖数据库驱动；
//! - 仓储端口由 `scp-db-sqlite` 实现；
//! - 用例编排在 `scp-application`。

pub mod error;
pub mod factory;
pub mod layout;
pub mod lock;
pub mod manifest;
pub mod model;
pub mod repository;
pub mod state;

pub use error::WorkspaceError;
pub use factory::build_protocol;
pub use layout::ProjectLayout;
pub use lock::ProjectLock;
pub use manifest::ProjectManifest;
pub use model::{
    AppProject, Framework, ProtocolId, ProtocolInput, ProtocolVersion, TabState, WorkspaceTab,
    new_row_id, now_rfc3339,
};
pub use repository::{
    AppProjectRepository, ProtocolRepository, TabRepository, WorkspaceStateRepository,
};
pub use state::ProjectState;
