// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 项目仓储端口。
//!
//! 两个端口分属两个数据库：
//! - [`AppProjectRepository`]：应用级库，项目索引；
//! - [`ProtocolRepository`]：项目级库，研究方案。
//!
//! 端口定义在领域层，实现放在基础设施层（`scp-db-sqlite`）。

use std::fmt::Debug;

use async_trait::async_trait;

use crate::error::WorkspaceError;
use crate::model::{AppProject, ProtocolVersion};

/// 应用级项目索引仓储。
#[async_trait]
pub trait AppProjectRepository: Send + Sync + Debug {
    /// 新增或更新索引行。
    async fn upsert(&self, project: &AppProject) -> Result<(), WorkspaceError>;

    /// 列出全部项目（按最近打开时间倒序，其次按创建时间）。
    async fn list(&self) -> Result<Vec<AppProject>, WorkspaceError>;

    /// 查询单个项目。
    async fn get(&self, id: &str) -> Result<Option<AppProject>, WorkspaceError>;

    /// 更新项目状态。
    async fn set_status(&self, id: &str, status: &str) -> Result<(), WorkspaceError>;

    /// 更新最近打开时间。
    async fn touch(&self, id: &str, now: &str) -> Result<(), WorkspaceError>;

    /// 从索引移除（**不**删除用户目录）。
    async fn remove(&self, id: &str) -> Result<(), WorkspaceError>;
}

/// 项目级研究方案仓储。
#[async_trait]
pub trait ProtocolRepository: Send + Sync + Debug {
    /// 列出项目的全部方案版本（版本升序）。
    async fn list(&self, project_id: &str) -> Result<Vec<ProtocolVersion>, WorkspaceError>;

    /// 新增或更新一个方案版本。
    async fn upsert(&self, protocol: &ProtocolVersion) -> Result<(), WorkspaceError>;
}
