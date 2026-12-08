// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 内核错误。

use scp_db_sqlite::DbError;
use scp_domain::TransitionError;
use scp_workspace::WorkspaceError;
use thiserror::Error;

/// 启动与运行时错误。
#[derive(Debug, Error)]
pub enum KernelError {
    /// 缺少必需的环境变量（无法定位用户目录）。
    #[error("缺少必需的环境变量：{key}")]
    MissingEnv {
        /// 变量名。
        key: &'static str,
    },

    /// 文件系统操作失败。路径只保留目录语义，不携带用户隐私文件名。
    #[error("文件操作失败（{path}）：{source}")]
    Io {
        /// 出错路径。
        path: String,
        /// 底层错误。
        source: std::io::Error,
    },

    /// 存储层错误。
    #[error(transparent)]
    Db(#[from] DbError),

    /// 生命周期迁移非法。
    #[error(transparent)]
    Lifecycle(#[from] TransitionError),

    /// 工作空间初始化失败。
    #[error(transparent)]
    Workspace(#[from] WorkspaceError),
}
