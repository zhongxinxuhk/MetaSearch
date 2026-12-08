// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 工作空间与项目错误。

use thiserror::Error;

/// 工作空间错误。
#[derive(Debug, Error)]
pub enum WorkspaceError {
    /// 输入字段非法。
    #[error("字段非法：{field}（{reason}）")]
    InvalidInput {
        /// 字段名。
        field: &'static str,
        /// 原因。
        reason: &'static str,
    },

    /// 项目不存在。
    #[error("项目不存在：{project_id}")]
    NotFound {
        /// 项目标识。
        project_id: String,
    },

    /// 项目目录缺失。
    #[error("项目目录不存在：{path}")]
    MissingDirectory {
        /// 目录路径。
        path: String,
    },

    /// 项目被其它进程锁定。
    #[error("项目已被其它进程锁定（PID {pid}）")]
    Locked {
        /// 持有锁的进程号。
        pid: u32,
    },

    /// 清单结构版本高于当前实现，无法识别。
    #[error("项目由更高版本创建（清单版本 {found}，当前支持 {supported}），请升级应用")]
    UnsupportedSchema {
        /// 清单里的版本。
        found: u32,
        /// 当前支持的版本。
        supported: u32,
    },

    /// 存储失败。错误原文由基础设施层提供，不含凭证。
    #[error("项目存储失败：{context}")]
    Storage {
        /// 失败步骤。
        context: String,
    },
}
