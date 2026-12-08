// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 四表仓储的 SQLite 实现（`scp-study::StudyRepository` 端口适配器）。
//!
//! 校验在 `scp-study` 的 `validate()` 里完成，这里只负责持久化；
//! SQL 全部参数绑定，错误不外带 SQL 原文。

use async_trait::async_trait;
use scp_study::{
    EffectData, ScreeningCount, SearchRecord, StudyArticle, StudyError, StudyRepository,
};
use sqlx::sqlite::SqliteRow;
use sqlx::{Row, SqlitePool};

/// 四表仓储适配器。
#[derive(Debug, Clone)]
pub struct SqliteStudyRepository {
    pool: SqlitePool,
}

impl SqliteStudyRepository {
    /// 构造。
    #[must_use]
    pub const fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl StudyRepository for SqliteStudyRepository {
    async fn list_search_records(&self, project_id: &str) -> Result<Vec<SearchRecord>, StudyError> {
        let rows = sqlx::query(
            "SELECT id, project_id, database_name, query_text, year_from, year_to, language, \
                    peer_reviewed, hit_count, searched_at, source_url, note, updated_at \
             FROM search_record WHERE project_id = ? ORDER BY database_name ASC",
        )
        .bind(project_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|_| storage("列出检索记录"))?;

        rows.iter().map(row_to_search).collect()
    }

    async fn save_search_record(&self, row: &SearchRecord) -> Result<(), StudyError> {
        sqlx::query(
            "INSERT INTO search_record \
               (id, project_id, database_name, query_text, year_from, year_to, language, \
                peer_reviewed, hit_count, searched_at, source_url, note, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT(id) DO UPDATE SET \
               database_name = excluded.database_name, query_text = excluded.query_text, \
               year_from = excluded.year_from, year_to = excluded.year_to, \
               language = excluded.language, peer_reviewed = excluded.peer_reviewed, \
               hit_count = excluded.hit_count, searched_at = excluded.searched_at, \
               source_url = excluded.source_url, note = excluded.note, \
               updated_at = excluded.updated_at",
        )
        .bind(&row.id)
        .bind(&row.project_id)
        .bind(&row.database_name)
        .bind(&row.query_text)
        .bind(row.year_from)
        .bind(row.year_to)
        .bind(&row.language)
        .bind(i64::from(row.peer_reviewed))
        .bind(row.hit_count)
        .bind(&row.searched_at)
        .bind(&row.source_url)
        .bind(&row.note)
        .bind(&row.updated_at)
        .execute(&self.pool)
        .await
        .map_err(|err| save_error("保存检索记录", "同一项目的同一数据库只能有一条记录", &err))?;

        Ok(())
    }

    async fn delete_search_record(&self, id: &str) -> Result<(), StudyError> {
        let result = sqlx::query("DELETE FROM search_record WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|_| storage("删除检索记录"))?;
        ensure_affected(result.rows_affected(), id)
    }

    async fn list_screening_counts(
        &self,
        project_id: &str,
    ) -> Result<Vec<ScreeningCount>, StudyError> {
        let rows = sqlx::query(
            "SELECT id, project_id, stage, reason, count, note, updated_at \
             FROM screening_count WHERE project_id = ? ORDER BY stage ASC, reason ASC",
        )
        .bind(project_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|_| storage("列出筛选计数"))?;

        rows.iter().map(row_to_screening).collect()
    }

    async fn save_screening_count(&self, row: &ScreeningCount) -> Result<(), StudyError> {
        sqlx::query(
            "INSERT INTO screening_count (id, project_id, stage, reason, count, note, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT(id) DO UPDATE SET \
               stage = excluded.stage, reason = excluded.reason, count = excluded.count, \
               note = excluded.note, updated_at = excluded.updated_at",
        )
        .bind(&row.id)
        .bind(&row.project_id)
        .bind(&row.stage)
        .bind(&row.reason)
        .bind(row.count)
        .bind(&row.note)
        .bind(&row.updated_at)
        .execute(&self.pool)
        .await
        .map_err(|err| save_error("保存筛选计数", "同一阶段与理由的计数已存在", &err))?;

        Ok(())
    }

    async fn delete_screening_count(&self, id: &str) -> Result<(), StudyError> {
        let result = sqlx::query("DELETE FROM screening_count WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|_| storage("删除筛选计数"))?;
        ensure_affected(result.rows_affected(), id)
    }

    async fn list_articles(&self, project_id: &str) -> Result<Vec<StudyArticle>, StudyError> {
        let rows = sqlx::query(
            "SELECT id, project_id, seq, first_author, year, title, doi, exp_n, ctrl_n, \
                    education_level, subject, research_method, duration, assessment, \
                    source_index, note, created_at, updated_at \
             FROM study_article WHERE project_id = ? ORDER BY seq ASC",
        )
        .bind(project_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|_| storage("列出纳入文献"))?;

        rows.iter().map(row_to_article).collect()
    }

    async fn save_article(&self, row: &StudyArticle) -> Result<(), StudyError> {
        sqlx::query(
            "INSERT INTO study_article \
               (id, project_id, seq, first_author, year, title, doi, exp_n, ctrl_n, \
                education_level, subject, research_method, duration, assessment, \
                source_index, note, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT(id) DO UPDATE SET \
               seq = excluded.seq, first_author = excluded.first_author, year = excluded.year, \
               title = excluded.title, doi = excluded.doi, exp_n = excluded.exp_n, \
               ctrl_n = excluded.ctrl_n, education_level = excluded.education_level, \
               subject = excluded.subject, research_method = excluded.research_method, \
               duration = excluded.duration, assessment = excluded.assessment, \
               source_index = excluded.source_index, note = excluded.note, \
               updated_at = excluded.updated_at",
        )
        .bind(&row.id)
        .bind(&row.project_id)
        .bind(row.seq)
        .bind(&row.first_author)
        .bind(row.year)
        .bind(&row.title)
        .bind(&row.doi)
        .bind(row.exp_n)
        .bind(row.ctrl_n)
        .bind(&row.education_level)
        .bind(&row.subject)
        .bind(&row.research_method)
        .bind(&row.duration)
        .bind(&row.assessment)
        .bind(&row.source_index)
        .bind(&row.note)
        .bind(&row.created_at)
        .bind(&row.updated_at)
        .execute(&self.pool)
        .await
        .map_err(|err| save_error("保存纳入文献", "同一项目的序号已占用", &err))?;

        Ok(())
    }

    async fn delete_article(&self, id: &str) -> Result<(), StudyError> {
        // 先删子表再删主表，避免悬挂引用（应用层显式级联，不依赖数据库级联）。
        sqlx::query("DELETE FROM effect_data WHERE article_id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|_| storage("删除关联效应数据"))?;

        let result = sqlx::query("DELETE FROM study_article WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|_| storage("删除纳入文献"))?;
        ensure_affected(result.rows_affected(), id)
    }

    async fn list_effect_data(&self, project_id: &str) -> Result<Vec<EffectData>, StudyError> {
        let rows = sqlx::query(
            "SELECT id, project_id, article_id, outcome_label, exp_mean, exp_sd, exp_n, \
                    ctrl_mean, ctrl_sd, ctrl_n, note, updated_at \
             FROM effect_data WHERE project_id = ? ORDER BY article_id ASC, outcome_label ASC",
        )
        .bind(project_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|_| storage("列出效应数据"))?;

        rows.iter().map(row_to_effect).collect()
    }

    async fn save_effect_data(&self, row: &EffectData) -> Result<(), StudyError> {
        sqlx::query(
            "INSERT INTO effect_data \
               (id, project_id, article_id, outcome_label, exp_mean, exp_sd, exp_n, \
                ctrl_mean, ctrl_sd, ctrl_n, note, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT(id) DO UPDATE SET \
               article_id = excluded.article_id, outcome_label = excluded.outcome_label, \
               exp_mean = excluded.exp_mean, exp_sd = excluded.exp_sd, exp_n = excluded.exp_n, \
               ctrl_mean = excluded.ctrl_mean, ctrl_sd = excluded.ctrl_sd, \
               ctrl_n = excluded.ctrl_n, note = excluded.note, updated_at = excluded.updated_at",
        )
        .bind(&row.id)
        .bind(&row.project_id)
        .bind(&row.article_id)
        .bind(&row.outcome_label)
        .bind(row.exp_mean)
        .bind(row.exp_sd)
        .bind(row.exp_n)
        .bind(row.ctrl_mean)
        .bind(row.ctrl_sd)
        .bind(row.ctrl_n)
        .bind(&row.note)
        .bind(&row.updated_at)
        .execute(&self.pool)
        .await
        .map_err(|err| save_error("保存效应数据", "同一文章的同一结局已存在", &err))?;

        Ok(())
    }

    async fn delete_effect_data(&self, id: &str) -> Result<(), StudyError> {
        let result = sqlx::query("DELETE FROM effect_data WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|_| storage("删除效应数据"))?;
        ensure_affected(result.rows_affected(), id)
    }
}

fn row_to_search(row: &SqliteRow) -> Result<SearchRecord, StudyError> {
    Ok(SearchRecord {
        id: col(row, "id")?,
        project_id: col(row, "project_id")?,
        database_name: col(row, "database_name")?,
        query_text: col(row, "query_text")?,
        year_from: col(row, "year_from")?,
        year_to: col(row, "year_to")?,
        language: col(row, "language")?,
        peer_reviewed: col::<i64>(row, "peer_reviewed")? == 1,
        hit_count: col(row, "hit_count")?,
        searched_at: col(row, "searched_at")?,
        source_url: col(row, "source_url")?,
        note: col(row, "note")?,
        updated_at: col(row, "updated_at")?,
    })
}

fn row_to_screening(row: &SqliteRow) -> Result<ScreeningCount, StudyError> {
    Ok(ScreeningCount {
        id: col(row, "id")?,
        project_id: col(row, "project_id")?,
        stage: col(row, "stage")?,
        reason: col(row, "reason")?,
        count: col(row, "count")?,
        note: col(row, "note")?,
        updated_at: col(row, "updated_at")?,
    })
}

fn row_to_article(row: &SqliteRow) -> Result<StudyArticle, StudyError> {
    Ok(StudyArticle {
        id: col(row, "id")?,
        project_id: col(row, "project_id")?,
        seq: col(row, "seq")?,
        first_author: col(row, "first_author")?,
        year: col(row, "year")?,
        title: col(row, "title")?,
        doi: col(row, "doi")?,
        exp_n: col(row, "exp_n")?,
        ctrl_n: col(row, "ctrl_n")?,
        education_level: col(row, "education_level")?,
        subject: col(row, "subject")?,
        research_method: col(row, "research_method")?,
        duration: col(row, "duration")?,
        assessment: col(row, "assessment")?,
        source_index: col(row, "source_index")?,
        note: col(row, "note")?,
        created_at: col(row, "created_at")?,
        updated_at: col(row, "updated_at")?,
    })
}

fn row_to_effect(row: &SqliteRow) -> Result<EffectData, StudyError> {
    Ok(EffectData {
        id: col(row, "id")?,
        project_id: col(row, "project_id")?,
        article_id: col(row, "article_id")?,
        outcome_label: col(row, "outcome_label")?,
        exp_mean: col(row, "exp_mean")?,
        exp_sd: col(row, "exp_sd")?,
        exp_n: col(row, "exp_n")?,
        ctrl_mean: col(row, "ctrl_mean")?,
        ctrl_sd: col(row, "ctrl_sd")?,
        ctrl_n: col(row, "ctrl_n")?,
        note: col(row, "note")?,
        updated_at: col(row, "updated_at")?,
    })
}

fn col<T>(row: &SqliteRow, name: &str) -> Result<T, StudyError>
where
    T: for<'r> sqlx::Decode<'r, sqlx::Sqlite> + sqlx::Type<sqlx::Sqlite>,
{
    row.try_get(name).map_err(|_| StudyError::Storage {
        context: format!("读取列 {name} 失败"),
    })
}

fn ensure_affected(affected: u64, id: &str) -> Result<(), StudyError> {
    if affected == 0 {
        Err(StudyError::NotFound { id: id.to_owned() })
    } else {
        Ok(())
    }
}

/// 只有真正的唯一约束冲突才报 Duplicate；外键等其它错误归 Storage。
/// 早先把所有错误都当重复，会把「项目不存在」误报成「记录重复」。
fn save_error(step: &str, hint: &str, err: &sqlx::Error) -> StudyError {
    if err
        .as_database_error()
        .is_some_and(|db| db.is_unique_violation())
    {
        return StudyError::Duplicate {
            context: format!("{step}失败：{hint}"),
        };
    }
    StudyError::Storage {
        context: format!("{step}失败"),
    }
}

fn storage(step: &str) -> StudyError {
    StudyError::Storage {
        context: format!("{step}失败"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SqliteStore;
    use scp_study::{Stage, new_row_id, now_rfc3339};

    /// 建库 + 项目级迁移。
    ///
    /// 项目库不再有 `workspace` / `project` 表——项目本身是目录，
    /// `project_id` 只是列，不再有外键约束。
    async fn repo() -> (tempfile::TempDir, SqliteStudyRepository) {
        let dir = tempfile::tempdir().expect("创建临时目录");
        let store = SqliteStore::open(&dir.path().join("project.db"))
            .await
            .expect("打开数据库");
        store.migrate_project().await.expect("执行迁移");
        (dir, SqliteStudyRepository::new(store.pool().clone()))
    }

    fn search(project_id: &str, database: &str, hits: i64) -> SearchRecord {
        SearchRecord {
            id: new_row_id(),
            project_id: project_id.to_owned(),
            database_name: database.to_owned(),
            query_text: "collaborative learning AND achievement".to_owned(),
            year_from: 2017,
            year_to: 2026,
            language: "en".to_owned(),
            peer_reviewed: true,
            hit_count: hits,
            searched_at: now_rfc3339(),
            source_url: String::new(),
            note: String::new(),
            updated_at: now_rfc3339(),
        }
    }

    #[tokio::test]
    async fn search_record_crud() {
        let (_dir, repo) = repo().await;
        let mut row = search("P1", "ERIC", 1200);
        repo.save_search_record(&row).await.expect("新增");

        let listed = repo.list_search_records("P1").await.expect("列出");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].hit_count, 1200);

        row.hit_count = 1500;
        row.updated_at = now_rfc3339();
        repo.save_search_record(&row).await.expect("更新");
        assert_eq!(
            repo.list_search_records("P1").await.expect("列出")[0].hit_count,
            1500
        );

        repo.delete_search_record(&row.id).await.expect("删除");
        assert!(
            repo.list_search_records("P1")
                .await
                .expect("列出")
                .is_empty()
        );
        assert!(matches!(
            repo.delete_search_record(&row.id).await,
            Err(StudyError::NotFound { .. })
        ));
    }

    #[tokio::test]
    async fn duplicate_database_is_rejected() {
        let (_dir, repo) = repo().await;
        repo.save_search_record(&search("P1", "ERIC", 1))
            .await
            .expect("首条");
        let mut second = search("P1", "ERIC", 2);
        second.id = new_row_id();
        assert!(matches!(
            repo.save_search_record(&second).await,
            Err(StudyError::Duplicate { .. })
        ));
    }

    #[tokio::test]
    async fn article_delete_cascades_effect_data() {
        let (_dir, repo) = repo().await;
        let now = now_rfc3339();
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
            created_at: now.clone(),
            updated_at: now.clone(),
        };
        repo.save_article(&article).await.expect("保存文献");

        let effect = EffectData {
            id: new_row_id(),
            project_id: "P1".to_owned(),
            article_id: article.id.clone(),
            outcome_label: "学业成绩".to_owned(),
            exp_mean: 78.5,
            exp_sd: 9.2,
            exp_n: 45,
            ctrl_mean: 71.3,
            ctrl_sd: 10.1,
            ctrl_n: 43,
            note: String::new(),
            updated_at: now,
        };
        repo.save_effect_data(&effect).await.expect("保存效应数据");
        assert_eq!(repo.list_effect_data("P1").await.expect("列出").len(), 1);

        repo.delete_article(&article.id).await.expect("删除文献");
        assert!(
            repo.list_effect_data("P1").await.expect("列出").is_empty(),
            "删除文献应级联删除效应数据"
        );
    }

    #[tokio::test]
    async fn screening_count_roundtrip() {
        let (_dir, repo) = repo().await;
        let row = ScreeningCount {
            id: new_row_id(),
            project_id: "P1".to_owned(),
            stage: Stage::ExcludedFulltext.code().to_owned(),
            reason: "no_data".to_owned(),
            count: 12,
            note: String::new(),
            updated_at: now_rfc3339(),
        };
        repo.save_screening_count(&row).await.expect("保存");
        let listed = repo.list_screening_counts("P1").await.expect("列出");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].reason, "no_data");
    }
}
