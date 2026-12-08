// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 研究执行四表（Study Tables）。
//!
//! 对应需求文档 `docs/协作学习元分析需求说明文档.docx`：
//! - [`SearchRecord`]：表 A 检索记录（7 个数据库各一条）
//! - [`ScreeningCount`]：表 B PRISMA 各阶段计数
//! - [`StudyArticle`]：表 C 纳入文献特征（原文表 1）
//! - [`EffectData`]：表 D 两组对比数据（原文表 2）
//!
//! 设计依据：`docs/design/协作学习元分析_数据表与流程设计.md`。
//!
//! 边界：
//! - 只定义行结构与校验，不执行 SQL；
//! - 仓储端口 [`StudyRepository`] 由 `scp-db-sqlite` 实现；
//! - 不做检索、筛选、分析的业务编排。

pub mod error;
pub mod model;
pub mod repository;

pub use error::StudyError;
pub use model::{EffectData, KNOWN_DATABASES, ScreeningCount, SearchRecord, Stage, StudyArticle};
pub use repository::StudyRepository;

use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use ulid::Ulid;

/// 生成行标识。四张表的主键统一走这里，避免各层各写一套。
#[must_use]
pub fn new_row_id() -> String {
    Ulid::new().to_string()
}

/// 当前时间（RFC3339 UTC）。格式化失败退到纪元时间，不让时间戳拖垮写库。
#[must_use]
pub fn now_rfc3339() -> String {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .unwrap_or_else(|_| "1970-01-01T00:00:00Z".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_and_timestamps() {
        let first = new_row_id();
        let second = new_row_id();
        assert_ne!(first, second);
        assert_eq!(first.len(), 26);
        assert!(now_rfc3339().ends_with('Z'));
    }
}
