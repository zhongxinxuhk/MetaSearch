// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! SQLite 业务主库。
//!
//! 职责：连接池装配、版本化迁移执行、元信息读写、数据库健康检查。
//!
//! 边界（AGENTS.md 第 9 章）：
//! - SQLite 是业务元数据的**唯一**主库；DuckDB / Parquet 只做分析，禁止承载事务数据；
//! - 一切 SQL 使用参数绑定，禁止字符串拼接用户输入；
//! - 只提供存储原语，**不**实现业务规则（业务规则在 `scp-domain`）。
//!
//! 不做什么：不决定应用目录、不初始化日志、不做 schema 设计决策。

pub mod app_project_repo;
pub mod error;
pub mod protocol_repo;
pub mod store;
pub mod study_repo;
pub mod workspace_repo;

pub use app_project_repo::SqliteAppProjectRepository;
pub use error::DbError;
pub use protocol_repo::SqliteProtocolRepository;
pub use store::{APP_MIGRATOR, PROJECT_MIGRATOR, SqliteStore};
pub use study_repo::SqliteStudyRepository;
pub use workspace_repo::{SqliteTabRepository, SqliteWorkspaceStateRepository};
