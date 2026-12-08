// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 研究执行四表的 xlsx 工作簿。
//!
//! 适配 `rust_xlsxwriter` 0.9：写值接口必须带 `&Format`，且该版本没有
//! 合并单元格与冻结窗格接口。表 2 的两级表头因此用「分组行 + 细分行」表达，
//! 不做单元格合并——导出结果仍然与需求文档表 2 的结构一致。

use std::collections::HashMap;
use std::path::Path;

use rust_xlsxwriter::{Format, Workbook, Worksheet};
use scp_study::{EffectData, ScreeningCount, SearchRecord, Stage, StudyArticle};

use crate::error::ExportError;

/// 导出输入。
#[derive(Debug, Clone, Default)]
pub struct StudyExportInput {
    /// 项目标题。
    pub project_title: String,
    /// 表 A 检索记录。
    pub searches: Vec<SearchRecord>,
    /// 表 B PRISMA 计数。
    pub counts: Vec<ScreeningCount>,
    /// 表 C 纳入文献。
    pub articles: Vec<StudyArticle>,
    /// 表 D 效应数据。
    pub effects: Vec<EffectData>,
}

/// 写出四 sheet 工作簿。
pub fn write_study_workbook(path: &Path, input: &StudyExportInput) -> Result<(), ExportError> {
    let Some(parent) = path.parent() else {
        return Err(ExportError::InvalidPath("缺少父目录".to_owned()));
    };
    std::fs::create_dir_all(parent).map_err(|err| ExportError::Directory(err.to_string()))?;

    let mut workbook = Workbook::new();
    let plain = Format::new();
    let header = Format::new().set_bold();

    write_search_sheet(&mut workbook, &plain, &header, input)?;
    write_prisma_sheet(&mut workbook, &plain, &header, input)?;
    write_article_sheet(&mut workbook, &plain, &header, input)?;
    write_effect_sheet(&mut workbook, &plain, &header, input)?;

    workbook
        .save_to_path(path)
        .map_err(|err| ExportError::Workbook(err.to_string()))
}

fn write_search_sheet(
    workbook: &mut Workbook,
    plain: &Format,
    header: &Format,
    input: &StudyExportInput,
) -> Result<(), ExportError> {
    let sheet = workbook.add_worksheet();
    sheet.set_name("检索记录").map_err(workbook_err)?;

    let columns = [
        "数据库",
        "检索式",
        "起始年",
        "结束年",
        "语言",
        "同行评审",
        "命中数",
        "检索时间",
        "检索入口",
        "备注",
    ];
    header_row(sheet, &columns, header)?;

    for (index, row) in input.searches.iter().enumerate() {
        let r = row_index(index, 1);
        text(sheet, r, 0, &row.database_name, plain)?;
        text(sheet, r, 1, &row.query_text, plain)?;
        number(sheet, r, 2, row.year_from as f64, plain)?;
        number(sheet, r, 3, row.year_to as f64, plain)?;
        text(sheet, r, 4, &row.language, plain)?;
        text(
            sheet,
            r,
            5,
            if row.peer_reviewed { "是" } else { "否" },
            plain,
        )?;
        number(sheet, r, 6, row.hit_count as f64, plain)?;
        text(sheet, r, 7, &row.searched_at, plain)?;
        text(sheet, r, 8, &row.source_url, plain)?;
        text(sheet, r, 9, &row.note, plain)?;
    }

    widths(sheet, columns.len())
}

fn write_prisma_sheet(
    workbook: &mut Workbook,
    plain: &Format,
    header: &Format,
    input: &StudyExportInput,
) -> Result<(), ExportError> {
    let sheet = workbook.add_worksheet();
    sheet.set_name("PRISMA计数").map_err(workbook_err)?;

    let columns = ["阶段", "排除理由", "数量", "备注"];
    header_row(sheet, &columns, header)?;

    for (index, row) in input.counts.iter().enumerate() {
        let r = row_index(index, 1);
        let label = Stage::parse(&row.stage)
            .map_or_else(|| row.stage.clone(), |stage| stage.label().to_owned());
        text(sheet, r, 0, &label, plain)?;
        text(sheet, r, 1, &row.reason, plain)?;
        number(sheet, r, 2, row.count as f64, plain)?;
        text(sheet, r, 3, &row.note, plain)?;
    }

    widths(sheet, columns.len())
}

/// 表 C：按需求文档表 1 的 9 列渲染，样本数量合并为「实验组/对照组」。
fn write_article_sheet(
    workbook: &mut Workbook,
    plain: &Format,
    header: &Format,
    input: &StudyExportInput,
) -> Result<(), ExportError> {
    let sheet = workbook.add_worksheet();
    sheet.set_name("表1 纳入文献").map_err(workbook_err)?;

    let columns = [
        "序号",
        "文章作者（时间）",
        "样本数量（实验组人数/对照组人数）",
        "教育阶段",
        "学科/科目",
        "研究方法",
        "实验时间跨度",
        "评测方法",
        "文章来源",
    ];
    header_row(sheet, &columns, header)?;

    for (index, row) in input.articles.iter().enumerate() {
        let r = row_index(index, 1);
        number(sheet, r, 0, row.seq as f64, plain)?;
        text(
            sheet,
            r,
            1,
            &format!("{}（{}）", row.first_author, row.year),
            plain,
        )?;
        text(sheet, r, 2, &format!("{}/{}", row.exp_n, row.ctrl_n), plain)?;
        text(sheet, r, 3, &row.education_level, plain)?;
        text(sheet, r, 4, &row.subject, plain)?;
        text(sheet, r, 5, &row.research_method, plain)?;
        text(sheet, r, 6, &row.duration, plain)?;
        text(sheet, r, 7, &row.assessment, plain)?;
        text(sheet, r, 8, &row.source_index, plain)?;
    }

    widths(sheet, columns.len())
}

/// 表 D：两级表头。第 0 行是分组名，第 1 行是细分列名。
fn write_effect_sheet(
    workbook: &mut Workbook,
    plain: &Format,
    header: &Format,
    input: &StudyExportInput,
) -> Result<(), ExportError> {
    let sheet = workbook.add_worksheet();
    sheet.set_name("表2 对比数据").map_err(workbook_err)?;

    // 第一级：研究文章 / 实验组 / 对照组（控制组）
    let groups = ["研究文章", "实验组", "", "", "对照组（控制组）", "", ""];
    for (col, title) in groups.iter().enumerate() {
        if !title.is_empty() {
            text(sheet, 0, col as u16, title, header)?;
        }
    }
    // 第二级：细分列
    let detail = [
        "研究文章",
        "Mean",
        "SD",
        "Total（样本人数）",
        "Mean",
        "SD",
        "Total（样本人数）",
    ];
    for (col, title) in detail.iter().enumerate() {
        text(sheet, 1, col as u16, title, header)?;
    }

    let mut labels = HashMap::new();
    for article in &input.articles {
        labels.insert(
            article.id.as_str(),
            format!("{}（{}）", article.first_author, article.year),
        );
    }

    for (index, row) in input.effects.iter().enumerate() {
        let r = row_index(index, 2);
        let label = labels
            .get(row.article_id.as_str())
            .cloned()
            .unwrap_or_else(|| row.article_id.clone());
        text(sheet, r, 0, &label, plain)?;
        number(sheet, r, 1, row.exp_mean, plain)?;
        number(sheet, r, 2, row.exp_sd, plain)?;
        number(sheet, r, 3, row.exp_n as f64, plain)?;
        number(sheet, r, 4, row.ctrl_mean, plain)?;
        number(sheet, r, 5, row.ctrl_sd, plain)?;
        number(sheet, r, 6, row.ctrl_n as f64, plain)?;
    }

    widths(sheet, detail.len())
}

fn header_row(sheet: &mut Worksheet, columns: &[&str], header: &Format) -> Result<(), ExportError> {
    for (col, title) in columns.iter().enumerate() {
        text(sheet, 0, col as u16, title, header)?;
    }
    Ok(())
}

fn text(
    sheet: &mut Worksheet,
    row: u32,
    col: u16,
    value: &str,
    format: &Format,
) -> Result<(), ExportError> {
    sheet
        .write_string(row, col, value, format)
        .map(|_| ())
        .map_err(workbook_err)
}

fn number(
    sheet: &mut Worksheet,
    row: u32,
    col: u16,
    value: f64,
    format: &Format,
) -> Result<(), ExportError> {
    sheet
        .write_number(row, col, value, format)
        .map(|_| ())
        .map_err(workbook_err)
}

fn widths(sheet: &mut Worksheet, columns: usize) -> Result<(), ExportError> {
    for col in 0..columns as u16 {
        sheet.set_column_width(col, 18.0).map_err(workbook_err)?;
    }
    Ok(())
}

/// 数据行起始行号。`offset` 是表头占用的行数。
fn row_index(index: usize, offset: u32) -> u32 {
    u32::try_from(index)
        .unwrap_or(u32::MAX)
        .saturating_add(offset)
}

fn workbook_err(err: rust_xlsxwriter::XlsxError) -> ExportError {
    ExportError::Workbook(err.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use scp_study::new_row_id;

    fn input() -> StudyExportInput {
        let article = StudyArticle {
            id: new_row_id(),
            project_id: "P1".to_owned(),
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
        StudyExportInput {
            project_title: "协作学习元分析".to_owned(),
            searches: Vec::new(),
            counts: Vec::new(),
            articles: vec![article.clone()],
            effects: vec![EffectData {
                id: new_row_id(),
                project_id: "P1".to_owned(),
                article_id: article.id,
                outcome_label: "学业成绩".to_owned(),
                exp_mean: 78.5,
                exp_sd: 9.2,
                exp_n: 45,
                ctrl_mean: 71.3,
                ctrl_sd: 10.1,
                ctrl_n: 43,
                note: String::new(),
                updated_at: "2026-12-08T00:00:00Z".to_owned(),
            }],
        }
    }

    #[test]
    fn writes_workbook_and_creates_directory() {
        let dir = tempfile::tempdir().expect("创建临时目录");
        let path = dir.path().join("exports").join("study.xlsx");
        write_study_workbook(&path, &input()).expect("写出工作簿");
        assert!(path.is_file(), "应生成 xlsx 文件");
        assert!(std::fs::metadata(&path).expect("读取元数据").len() > 0);
    }
}
