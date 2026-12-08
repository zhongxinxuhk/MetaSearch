// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 导出错误。

use thiserror::Error;

/// 导出失败。
#[derive(Debug, Error)]
pub enum ExportError {
    /// 目标目录不可写或创建失败。
    #[error("无法创建导出目录：{0}")]
    Directory(String),

    /// 工作簿写出失败。
    #[error("写出 xlsx 失败：{0}")]
    Workbook(String),

    /// 路径非法。
    #[error("导出路径非法：{0}")]
    InvalidPath(String),
}
