// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 四表行结构与校验。
//!
//! 字段名与数据库列一一对应（snake_case），因此同一结构既是领域行也是跨端 DTO——
//! 这些表没有需要隐藏的内部字段，额外包一层 DTO 只会制造同步负担。

use serde::{Deserialize, Serialize};

use crate::error::StudyError;

/// 需求文档指定的 7 个数据库。用于界面下拉与缺库提示。
pub const KNOWN_DATABASES: [&str; 7] = [
    "ERIC",
    "Elsevier Science Direct",
    "Web of Science",
    "EBSCO",
    "ProQuest",
    "Taylor & Francis Online",
    "Springer Link",
];

/// PRISMA 阶段。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Stage {
    /// 检索命中总数。
    Identified,
    /// 去重移除。
    DuplicatesRemoved,
    /// 进入题目摘要筛选。
    Screened,
    /// 题目摘要阶段排除。
    ExcludedTitleAbstract,
    /// 进入全文评估。
    FulltextAssessed,
    /// 全文阶段排除。
    ExcludedFulltext,
    /// 最终纳入。
    Included,
}

impl Stage {
    /// 全部阶段，顺序即 PRISMA 流程顺序。
    pub const ALL: [Self; 7] = [
        Self::Identified,
        Self::DuplicatesRemoved,
        Self::Screened,
        Self::ExcludedTitleAbstract,
        Self::FulltextAssessed,
        Self::ExcludedFulltext,
        Self::Included,
    ];

    /// 稳定编码。
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Identified => "IDENTIFIED",
            Self::DuplicatesRemoved => "DUPLICATES_REMOVED",
            Self::Screened => "SCREENED",
            Self::ExcludedTitleAbstract => "EXCLUDED_TITLE_ABSTRACT",
            Self::FulltextAssessed => "FULLTEXT_ASSESSED",
            Self::ExcludedFulltext => "EXCLUDED_FULLTEXT",
            Self::Included => "INCLUDED",
        }
    }

    /// 中文名，用于导出与界面。
    #[must_use]
    pub const fn label(&self) -> &'static str {
        match self {
            Self::Identified => "检索命中",
            Self::DuplicatesRemoved => "去除重复",
            Self::Screened => "题目摘要筛选",
            Self::ExcludedTitleAbstract => "题目摘要排除",
            Self::FulltextAssessed => "全文评估",
            Self::ExcludedFulltext => "全文排除",
            Self::Included => "最终纳入",
        }
    }

    /// 是否为排除阶段（排除阶段必须填理由）。
    #[must_use]
    pub const fn is_exclusion(&self) -> bool {
        matches!(self, Self::ExcludedTitleAbstract | Self::ExcludedFulltext)
    }

    /// 解析编码。
    #[must_use]
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|stage| stage.code() == code)
    }
}

/// 表 A：检索记录。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchRecord {
    /// 行标识（ULID）。
    pub id: String,
    /// 所属项目。
    pub project_id: String,
    /// 数据库名。
    pub database_name: String,
    /// 实际提交的检索式原文。
    pub query_text: String,
    /// 起始年份。
    pub year_from: i64,
    /// 结束年份。
    pub year_to: i64,
    /// 语言，默认 `en`。
    pub language: String,
    /// 是否限同行评审。
    pub peer_reviewed: bool,
    /// 命中文章数。
    pub hit_count: i64,
    /// 实际检索时间。
    pub searched_at: String,
    /// 检索历史链接或导出文件。
    pub source_url: String,
    /// 备注。
    pub note: String,
    /// 更新时间。
    pub updated_at: String,
}

impl SearchRecord {
    /// 校验。
    pub fn validate(&self) -> Result<(), StudyError> {
        require_text("database_name", &self.database_name)?;
        require_text("query_text", &self.query_text)?;
        if self.hit_count < 0 {
            return Err(StudyError::Invalid {
                field: "hit_count",
                reason: "不能为负数",
            });
        }
        if self.year_from > self.year_to {
            return Err(StudyError::Invalid {
                field: "year_from",
                reason: "起始年份不能晚于结束年份",
            });
        }
        Ok(())
    }
}

/// 表 B：PRISMA 阶段计数。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScreeningCount {
    /// 行标识。
    pub id: String,
    /// 所属项目。
    pub project_id: String,
    /// 阶段编码。
    pub stage: String,
    /// 排除理由（仅排除阶段）。
    pub reason: String,
    /// 数量。
    pub count: i64,
    /// 备注。
    pub note: String,
    /// 更新时间。
    pub updated_at: String,
}

impl ScreeningCount {
    /// 校验。
    pub fn validate(&self) -> Result<(), StudyError> {
        let Some(stage) = Stage::parse(&self.stage) else {
            return Err(StudyError::Invalid {
                field: "stage",
                reason: "未知阶段编码",
            });
        };
        if stage.is_exclusion() && self.reason.trim().is_empty() {
            return Err(StudyError::Invalid {
                field: "reason",
                reason: "排除阶段必须填写理由",
            });
        }
        if self.count < 0 {
            return Err(StudyError::Invalid {
                field: "count",
                reason: "不能为负数",
            });
        }
        Ok(())
    }
}

/// 表 C：纳入文献特征（原文表 1）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudyArticle {
    /// 行标识。
    pub id: String,
    /// 所属项目。
    pub project_id: String,
    /// 项目内序号。
    pub seq: i64,
    /// 第一作者。
    pub first_author: String,
    /// 发表年份。
    pub year: i64,
    /// 标题。
    pub title: String,
    /// DOI。
    pub doi: String,
    /// 实验组人数（文章总样本）。
    pub exp_n: i64,
    /// 对照组人数（文章总样本）。
    pub ctrl_n: i64,
    /// 教育阶段。
    pub education_level: String,
    /// 学科/科目。
    pub subject: String,
    /// 研究方法。
    pub research_method: String,
    /// 实验持续时间。
    pub duration: String,
    /// 评测方法。
    pub assessment: String,
    /// 文章来源（SSCI/SCI/SCOPUS）。
    pub source_index: String,
    /// 备注。
    pub note: String,
    /// 创建时间。
    pub created_at: String,
    /// 更新时间。
    pub updated_at: String,
}

impl StudyArticle {
    /// 校验。
    pub fn validate(&self) -> Result<(), StudyError> {
        require_text("first_author", &self.first_author)?;
        if !(1800..=2100).contains(&self.year) {
            return Err(StudyError::Invalid {
                field: "year",
                reason: "年份应在 1800 到 2100 之间",
            });
        }
        if self.seq < 1 {
            return Err(StudyError::Invalid {
                field: "seq",
                reason: "序号从 1 开始",
            });
        }
        if self.exp_n < 0 || self.ctrl_n < 0 {
            return Err(StudyError::Invalid {
                field: "exp_n",
                reason: "样本量不能为负数",
            });
        }
        Ok(())
    }
}

/// 表 D：两组对比数据（原文表 2）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EffectData {
    /// 行标识。
    pub id: String,
    /// 所属项目。
    pub project_id: String,
    /// 关联的纳入文献。
    pub article_id: String,
    /// 结局名称（多结局时区分）。
    pub outcome_label: String,
    /// 实验组均值。
    pub exp_mean: f64,
    /// 实验组标准差。
    pub exp_sd: f64,
    /// 实验组人数。
    pub exp_n: i64,
    /// 对照组均值。
    pub ctrl_mean: f64,
    /// 对照组标准差。
    pub ctrl_sd: f64,
    /// 对照组人数。
    pub ctrl_n: i64,
    /// 备注。
    pub note: String,
    /// 更新时间。
    pub updated_at: String,
}

impl EffectData {
    /// 校验。均值必须有限，标准差与人数必须为正——否则效应量算不出来。
    pub fn validate(&self) -> Result<(), StudyError> {
        require_text("article_id", &self.article_id)?;

        for (field, value) in [
            ("exp_mean", self.exp_mean),
            ("exp_sd", self.exp_sd),
            ("ctrl_mean", self.ctrl_mean),
            ("ctrl_sd", self.ctrl_sd),
        ] {
            if !value.is_finite() {
                return Err(StudyError::Invalid {
                    field,
                    reason: "必须是有限数值",
                });
            }
        }

        for (field, value) in [("exp_sd", self.exp_sd), ("ctrl_sd", self.ctrl_sd)] {
            if value <= 0.0 {
                return Err(StudyError::Invalid {
                    field,
                    reason: "标准差必须大于 0",
                });
            }
        }

        for (field, value) in [("exp_n", self.exp_n), ("ctrl_n", self.ctrl_n)] {
            if value <= 0 {
                return Err(StudyError::Invalid {
                    field,
                    reason: "人数必须大于 0",
                });
            }
        }

        Ok(())
    }
}

fn require_text(field: &'static str, value: &str) -> Result<(), StudyError> {
    if value.trim().is_empty() {
        Err(StudyError::Invalid {
            field,
            reason: "不能为空",
        })
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record() -> SearchRecord {
        SearchRecord {
            id: "01J".to_owned(),
            project_id: "01P".to_owned(),
            database_name: "ERIC".to_owned(),
            query_text: "(collaborative learning OR cooperative learning) AND (achievement OR outcomes OR effects)".to_owned(),
            year_from: 2017,
            year_to: 2026,
            language: "en".to_owned(),
            peer_reviewed: true,
            hit_count: 1200,
            searched_at: "2026-12-08T00:00:00Z".to_owned(),
            source_url: String::new(),
            note: String::new(),
            updated_at: "2026-12-08T00:00:00Z".to_owned(),
        }
    }

    #[test]
    fn search_record_validates() {
        assert!(record().validate().is_ok());

        let mut bad = record();
        bad.hit_count = -1;
        assert!(bad.validate().is_err());

        let mut bad = record();
        bad.year_from = 2027;
        assert!(bad.validate().is_err());

        let mut bad = record();
        bad.query_text.clear();
        assert!(bad.validate().is_err());
    }

    #[test]
    fn stage_codes_roundtrip() {
        for stage in Stage::ALL {
            assert_eq!(Stage::parse(stage.code()), Some(stage));
        }
        assert_eq!(Stage::parse("UNKNOWN"), None);
        assert!(Stage::ExcludedFulltext.is_exclusion());
        assert!(!Stage::Included.is_exclusion());
    }

    #[test]
    fn exclusion_stage_requires_reason() {
        let mut row = ScreeningCount {
            id: "01J".to_owned(),
            project_id: "01P".to_owned(),
            stage: Stage::ExcludedFulltext.code().to_owned(),
            reason: String::new(),
            count: 3,
            note: String::new(),
            updated_at: "2026-12-08T00:00:00Z".to_owned(),
        };
        assert!(row.validate().is_err());

        row.reason = "no_comparison".to_owned();
        assert!(row.validate().is_ok());

        row.stage = Stage::Included.code().to_owned();
        row.reason.clear();
        assert!(row.validate().is_ok(), "非排除阶段不要求理由");
    }

    fn effect() -> EffectData {
        EffectData {
            id: "01J".to_owned(),
            project_id: "01P".to_owned(),
            article_id: "01A".to_owned(),
            outcome_label: "学业成绩".to_owned(),
            exp_mean: 78.5,
            exp_sd: 9.2,
            exp_n: 45,
            ctrl_mean: 71.3,
            ctrl_sd: 10.1,
            ctrl_n: 43,
            note: String::new(),
            updated_at: "2026-12-08T00:00:00Z".to_owned(),
        }
    }

    #[test]
    fn effect_data_validates() {
        assert!(effect().validate().is_ok());

        let mut bad = effect();
        bad.exp_sd = 0.0;
        assert!(bad.validate().is_err());

        let mut bad = effect();
        bad.ctrl_n = 0;
        assert!(bad.validate().is_err());

        let mut bad = effect();
        bad.ctrl_mean = f64::NAN;
        assert!(bad.validate().is_err());
    }

    #[test]
    fn article_validates() {
        let mut row = StudyArticle {
            id: "01J".to_owned(),
            project_id: "01P".to_owned(),
            seq: 1,
            first_author: "Zhang".to_owned(),
            year: 2021,
            title: String::new(),
            doi: String::new(),
            exp_n: 45,
            ctrl_n: 43,
            education_level: "高教".to_owned(),
            subject: "数学".to_owned(),
            research_method: "准实验".to_owned(),
            duration: "一学期".to_owned(),
            assessment: "前后测".to_owned(),
            source_index: "SSCI".to_owned(),
            note: String::new(),
            created_at: "2026-12-08T00:00:00Z".to_owned(),
            updated_at: "2026-12-08T00:00:00Z".to_owned(),
        };
        assert!(row.validate().is_ok());

        row.year = 1500;
        assert!(row.validate().is_err());
    }
}
