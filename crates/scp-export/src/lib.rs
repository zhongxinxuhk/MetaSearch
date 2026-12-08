// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 导出层（Export）。
//!
//! 当前只实现研究执行四表的 xlsx 工作簿。表头与列顺序对齐需求文档
//! `docs/协作学习元分析需求说明文档.docx`，便于直接贴进论文附录。
//!
//! 边界：
//! - 只做文件写出，不查库、不做业务判断；
//! - 数值按原值写出，不四舍五入；
//! - 空值写空单元格，不写 0 或 "N/A"。

pub mod error;
pub mod study_workbook;

pub use error::ExportError;
pub use study_workbook::{StudyExportInput, write_study_workbook};
