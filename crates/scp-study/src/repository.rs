// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 四表仓储端口。
//!
//! 新增与更新合并为 `save_*`（`INSERT ... ON CONFLICT(id) DO UPDATE`），
//! 界面「保存」一个动作覆盖两种语义，减少一半方法与一半命令。

use std::fmt::Debug;

use async_trait::async_trait;

use crate::error::StudyError;
use crate::model::{EffectData, ScreeningCount, SearchRecord, StudyArticle};

/// 四表仓储。
#[async_trait]
pub trait StudyRepository: Send + Sync + Debug {
    /// 列出项目的检索记录（按数据库名排序）。
    async fn list_search_records(&self, project_id: &str) -> Result<Vec<SearchRecord>, StudyError>;

    /// 新增或更新一条检索记录。
    async fn save_search_record(&self, row: &SearchRecord) -> Result<(), StudyError>;

    /// 删除一条检索记录。
    async fn delete_search_record(&self, id: &str) -> Result<(), StudyError>;

    /// 列出项目的 PRISMA 计数（按阶段顺序）。
    async fn list_screening_counts(
        &self,
        project_id: &str,
    ) -> Result<Vec<ScreeningCount>, StudyError>;

    /// 新增或更新一条计数。
    async fn save_screening_count(&self, row: &ScreeningCount) -> Result<(), StudyError>;

    /// 删除一条计数。
    async fn delete_screening_count(&self, id: &str) -> Result<(), StudyError>;

    /// 列出项目的纳入文献（按序号）。
    async fn list_articles(&self, project_id: &str) -> Result<Vec<StudyArticle>, StudyError>;

    /// 新增或更新一篇纳入文献。
    async fn save_article(&self, row: &StudyArticle) -> Result<(), StudyError>;

    /// 删除一篇纳入文献（同时删除其效应数据）。
    async fn delete_article(&self, id: &str) -> Result<(), StudyError>;

    /// 列出项目的效应数据。
    async fn list_effect_data(&self, project_id: &str) -> Result<Vec<EffectData>, StudyError>;

    /// 新增或更新一条效应数据。
    async fn save_effect_data(&self, row: &EffectData) -> Result<(), StudyError>;

    /// 删除一条效应数据。
    async fn delete_effect_data(&self, id: &str) -> Result<(), StudyError>;
}
