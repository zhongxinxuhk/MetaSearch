// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 凭证错误。
//!
//! 错误信息里**不得**出现凭证明文、密钥片段或用户主目录完整路径。

use thiserror::Error;

/// 凭证存储错误。
#[derive(Debug, Error)]
pub enum SecurityError {
    /// 引用字段非法。
    #[error("凭证引用非法：{field} 不能为空且不能超过 {max} 字符")]
    InvalidReference {
        /// 字段名。
        field: &'static str,
        /// 长度上限。
        max: usize,
    },

    /// 明文为空。
    #[error("凭证内容为空，拒绝写入")]
    EmptySecret,

    /// 系统钥匙库不可用或操作失败。
    #[error("系统凭证存储失败：{context}")]
    Backend {
        /// 失败步骤，不含凭证明文。
        context: String,
    },
}
