// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 应用级项目索引仓储（`app_projects`）。
//!
//! 索引行只描述「这个目录是一个项目」，**不持有**项目内的任何业务数据。

use async_trait::async_trait;
use scp_workspace::{AppProject, AppProjectRepository, WorkspaceError};
use sqlx::sqlite::SqliteRow;
use sqlx::{Row, SqlitePool};

/// 项目索引仓储适配器。
#[derive(Debug, Clone)]
pub struct SqliteAppProjectRepository {
    pool: SqlitePool,
}

impl SqliteAppProjectRepository {
    /// 构造。
    #[must_use]
    pub const fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl AppProjectRepository for SqliteAppProjectRepository {
    async fn upsert(&self, project: &AppProject) -> Result<(), WorkspaceError> {
        sqlx::query(
            "INSERT INTO app_projects \
               (id, root_path, name, description, schema_version, created_at, updated_at, \
                last_opened_at, status) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT(id) DO UPDATE SET \
               root_path = excluded.root_path, name = excluded.name, \
               description = excluded.description, schema_version = excluded.schema_version, \
               updated_at = excluded.updated_at, last_opened_at = excluded.last_opened_at, \
               status = excluded.status",
        )
        .bind(&project.id)
        .bind(&project.root_path)
        .bind(&project.name)
        .bind(&project.description)
        .bind(project.schema_version)
        .bind(&project.created_at)
        .bind(&project.updated_at)
        .bind(&project.last_opened_at)
        .bind(&project.status)
        .execute(&self.pool)
        .await
        .map_err(|err| {
            if err
                .as_database_error()
                .is_some_and(|db| db.is_unique_violation())
            {
                WorkspaceError::Storage {
                    context: "该目录已被其它项目占用".to_owned(),
                }
            } else {
                storage("写入项目索引", &err)
            }
        })?;
        Ok(())
    }

    async fn list(&self) -> Result<Vec<AppProject>, WorkspaceError> {
        let rows = sqlx::query(
            "SELECT id, root_path, name, description, schema_version, created_at, updated_at, \
                    last_opened_at, status \
             FROM app_projects ORDER BY last_opened_at IS NULL, last_opened_at DESC, created_at DESC",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|err| storage("列出项目索引", &err))?;

        rows.iter().map(row_to_project).collect()
    }

    async fn get(&self, id: &str) -> Result<Option<AppProject>, WorkspaceError> {
        let row = sqlx::query(
            "SELECT id, root_path, name, description, schema_version, created_at, updated_at, \
                    last_opened_at, status \
             FROM app_projects WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|err| storage("查询项目索引", &err))?;

        row.as_ref().map(row_to_project).transpose()
    }

    async fn set_status(&self, id: &str, status: &str) -> Result<(), WorkspaceError> {
        sqlx::query("UPDATE app_projects SET status = ? WHERE id = ?")
            .bind(status)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|err| storage("更新项目状态", &err))?;
        Ok(())
    }

    async fn touch(&self, id: &str, now: &str) -> Result<(), WorkspaceError> {
        sqlx::query("UPDATE app_projects SET last_opened_at = ? WHERE id = ?")
            .bind(now)
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|err| storage("更新最近打开时间", &err))?;
        Ok(())
    }

    async fn remove(&self, id: &str) -> Result<(), WorkspaceError> {
        sqlx::query("DELETE FROM app_projects WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|err| storage("移除项目索引", &err))?;
        Ok(())
    }
}

fn row_to_project(row: &SqliteRow) -> Result<AppProject, WorkspaceError> {
    Ok(AppProject {
        id: row
            .try_get("id")
            .map_err(|err| storage("读取项目 id", &err))?,
        root_path: row
            .try_get("root_path")
            .map_err(|err| storage("读取项目目录", &err))?,
        name: row
            .try_get("name")
            .map_err(|err| storage("读取项目名", &err))?,
        description: row
            .try_get("description")
            .map_err(|err| storage("读取项目描述", &err))?,
        schema_version: row
            .try_get("schema_version")
            .map_err(|err| storage("读取 schema 版本", &err))?,
        created_at: row
            .try_get("created_at")
            .map_err(|err| storage("读取创建时间", &err))?,
        updated_at: row
            .try_get("updated_at")
            .map_err(|err| storage("读取更新时间", &err))?,
        last_opened_at: row
            .try_get("last_opened_at")
            .map_err(|err| storage("读取最近打开时间", &err))?,
        status: row
            .try_get("status")
            .map_err(|err| storage("读取项目状态", &err))?,
    })
}

fn storage(step: &str, _err: &sqlx::Error) -> WorkspaceError {
    WorkspaceError::Storage {
        context: format!("{step}失败"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SqliteStore;

    async fn repo() -> (tempfile::TempDir, SqliteAppProjectRepository) {
        let dir = tempfile::tempdir().expect("创建临时目录");
        let store = SqliteStore::open(&dir.path().join("app.db"))
            .await
            .expect("打开数据库");
        store.migrate_app().await.expect("执行应用迁移");
        (dir, SqliteAppProjectRepository::new(store.pool().clone()))
    }

    fn project(root: &str) -> AppProject {
        AppProject {
            id: "p-1".to_owned(),
            root_path: root.to_owned(),
            name: "协作学习元分析".to_owned(),
            description: String::new(),
            schema_version: 1,
            created_at: "2026-12-08T00:00:00Z".to_owned(),
            updated_at: "2026-12-08T00:00:00Z".to_owned(),
            last_opened_at: None,
            status: "DISCOVERED".to_owned(),
        }
    }

    #[tokio::test]
    async fn upsert_list_and_touch() {
        let (_dir, repo) = repo().await;
        repo.upsert(&project("/tmp/a")).await.expect("写入索引");

        let listed = repo.list().await.expect("列出");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].name, "协作学习元分析");

        repo.touch("p-1", "2026-12-08T01:00:00Z")
            .await
            .expect("更新");
        let fetched = repo.get("p-1").await.expect("查询").expect("存在");
        assert_eq!(
            fetched.last_opened_at.as_deref(),
            Some("2026-12-08T01:00:00Z")
        );

        repo.set_status("p-1", "ACTIVE").await.expect("更新状态");
        assert_eq!(
            repo.get("p-1").await.expect("查询").expect("存在").status,
            "ACTIVE"
        );

        repo.remove("p-1").await.expect("移除");
        assert!(repo.list().await.expect("列出").is_empty());
    }

    #[tokio::test]
    async fn same_root_path_is_rejected() {
        let (_dir, repo) = repo().await;
        repo.upsert(&project("/tmp/a")).await.expect("首条");
        let mut second = project("/tmp/a");
        second.id = "p-2".to_owned();
        assert!(repo.upsert(&second).await.is_err(), "同一目录只能一个项目");
    }
}
