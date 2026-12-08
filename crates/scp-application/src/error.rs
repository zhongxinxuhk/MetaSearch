// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 应用层错误。

use scp_export::ExportError;
use scp_kernel::KernelError;
use scp_security::SecurityError;
use scp_study::StudyError;
use scp_task::TaskError;
use scp_workspace::WorkspaceError;
use thiserror::Error;

/// 应用层错误。所有对外命令统一返回该类型。
#[derive(Debug, Error)]
pub enum AppError {
    /// 启动或内核错误。
    #[error(transparent)]
    Kernel(#[from] KernelError),

    /// 凭证存储错误。
    #[error(transparent)]
    Security(#[from] SecurityError),

    /// 任务引擎错误。
    #[error(transparent)]
    Task(#[from] TaskError),

    /// 工作空间与项目错误。
    #[error(transparent)]
    Workspace(#[from] WorkspaceError),

    /// 研究执行四表错误。
    #[error(transparent)]
    Study(#[from] StudyError),

    /// 导出错误。
    #[error(transparent)]
    Export(#[from] ExportError),
}
