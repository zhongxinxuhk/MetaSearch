// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 存储层错误。

use thiserror::Error;

/// SQLite 存储错误。
///
/// 错误信息只允许包含「哪一步失败」，**禁止**携带连接串、文件绝对路径中的
/// 用户目录或任何凭证（AGENTS.md 第 11 章）。
#[derive(Debug, Error)]
pub enum DbError {
    /// 连接或查询失败。
    #[error("数据库操作失败：{0}")]
    Sqlx(#[from] sqlx::Error),

    /// 迁移执行失败。
    #[error("数据库迁移失败：{0}")]
    Migrate(#[from] sqlx::migrate::MigrateError),
}

/// 存储层结果别名。
pub type DbResult<T> = Result<T, DbError>;
