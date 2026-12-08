// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 研究执行错误。

use thiserror::Error;

/// 四表操作错误。
#[derive(Debug, Error)]
pub enum StudyError {
    /// 字段非法。
    #[error("字段非法：{field}（{reason}）")]
    Invalid {
        /// 字段名。
        field: &'static str,
        /// 原因。
        reason: &'static str,
    },

    /// 行不存在。
    #[error("记录不存在：{id}")]
    NotFound {
        /// 记录标识。
        id: String,
    },

    /// 唯一约束冲突。
    #[error("记录已存在：{context}")]
    Duplicate {
        /// 冲突说明。
        context: String,
    },

    /// 存储失败。不带 SQL 原文。
    #[error("存储失败：{context}")]
    Storage {
        /// 失败步骤。
        context: String,
    },
}
