// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 项目级研究方案仓储（项目库 `protocol` 表）。

use async_trait::async_trait;
use scp_workspace::{ProtocolRepository, ProtocolVersion, WorkspaceError};
use sqlx::sqlite::SqliteRow;
use sqlx::{Row, SqlitePool};

/// 研究方案仓储适配器。
#[derive(Debug, Clone)]
pub struct SqliteProtocolRepository {
    pool: SqlitePool,
}

impl SqliteProtocolRepository {
    /// 构造。
    #[must_use]
    pub const fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl ProtocolRepository for SqliteProtocolRepository {
    async fn list(&self, project_id: &str) -> Result<Vec<ProtocolVersion>, WorkspaceError> {
        let rows = sqlx::query(
            "SELECT id, project_id, version, framework, population, intervention, exposure, \
                    comparator, outcome, created_at \
             FROM protocol WHERE project_id = ? ORDER BY version ASC",
        )
        .bind(project_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|err| storage("列出研究方案", &err))?;

        rows.iter().map(row_to_protocol).collect()
    }

    async fn upsert(&self, protocol: &ProtocolVersion) -> Result<(), WorkspaceError> {
        sqlx::query(
            "INSERT INTO protocol \
               (id, project_id, version, framework, population, intervention, exposure, \
                comparator, outcome, created_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT(id) DO UPDATE SET \
               version = excluded.version, framework = excluded.framework, \
               population = excluded.population, intervention = excluded.intervention, \
               exposure = excluded.exposure, comparator = excluded.comparator, \
               outcome = excluded.outcome",
        )
        .bind(protocol.id.as_str())
        .bind(&protocol.project_id)
        .bind(i64::from(protocol.version))
        .bind(protocol.framework.code())
        .bind(&protocol.population)
        .bind(&protocol.intervention)
        .bind(&protocol.exposure)
        .bind(&protocol.comparator)
        .bind(&protocol.outcome)
        .bind(&protocol.created_at)
        .execute(&self.pool)
        .await
        .map_err(|err| {
            if err
                .as_database_error()
                .is_some_and(|db| db.is_unique_violation())
            {
                WorkspaceError::Storage {
                    context: "该版本号的研究方案已存在".to_owned(),
                }
            } else {
                storage("写入研究方案", &err)
            }
        })?;
        Ok(())
    }
}

fn row_to_protocol(row: &SqliteRow) -> Result<ProtocolVersion, WorkspaceError> {
    let framework: String = row
        .try_get("framework")
        .map_err(|err| storage("读取研究框架", &err))?;
    let framework = match framework.as_str() {
        "PICO" => scp_workspace::Framework::Pico,
        "PECO" => scp_workspace::Framework::Peco,
        other => {
            return Err(WorkspaceError::Storage {
                context: format!("未知研究框架：{other}"),
            });
        }
    };
    let version: i64 = row
        .try_get("version")
        .map_err(|err| storage("读取方案版本", &err))?;
    let version = u32::try_from(version).map_err(|_| WorkspaceError::Storage {
        context: "研究方案版本号越界".to_owned(),
    })?;

    Ok(ProtocolVersion {
        id: scp_workspace::ProtocolId::from_string(
            row.try_get("id")
                .map_err(|err| storage("读取方案 id", &err))?,
        ),
        project_id: row
            .try_get("project_id")
            .map_err(|err| storage("读取项目 id", &err))?,
        version,
        framework,
        population: row
            .try_get("population")
            .map_err(|err| storage("读取人群", &err))?,
        intervention: row
            .try_get("intervention")
            .map_err(|err| storage("读取干预", &err))?,
        exposure: row
            .try_get("exposure")
            .map_err(|err| storage("读取暴露", &err))?,
        comparator: row
            .try_get("comparator")
            .map_err(|err| storage("读取对照", &err))?,
        outcome: row
            .try_get("outcome")
            .map_err(|err| storage("读取结局", &err))?,
        created_at: row
            .try_get("created_at")
            .map_err(|err| storage("读取创建时间", &err))?,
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
    use scp_workspace::{Framework, ProtocolInput, build_protocol};

    async fn repo() -> (tempfile::TempDir, SqliteProtocolRepository) {
        let dir = tempfile::tempdir().expect("创建临时目录");
        let store = SqliteStore::open(&dir.path().join("project.db"))
            .await
            .expect("打开数据库");
        store.migrate_project().await.expect("执行项目迁移");
        (dir, SqliteProtocolRepository::new(store.pool().clone()))
    }

    fn input() -> ProtocolInput {
        ProtocolInput {
            framework: Framework::Pico,
            population: "人群".to_owned(),
            intervention: "干预".to_owned(),
            exposure: String::new(),
            comparator: "对照".to_owned(),
            outcome: "结局".to_owned(),
        }
    }

    #[tokio::test]
    async fn upsert_and_list() {
        let (_dir, repo) = repo().await;
        let protocol = build_protocol(&input(), "P1").expect("构造方案");
        repo.upsert(&protocol).await.expect("写入");

        let listed = repo.list("P1").await.expect("列出");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].version, 1);
        assert_eq!(listed[0].framework, Framework::Pico);
        assert_eq!(listed[0].outcome, "结局");
    }

    #[tokio::test]
    async fn projects_are_isolated() {
        let (_dir, repo) = repo().await;
        repo.upsert(&build_protocol(&input(), "P1").expect("构造"))
            .await
            .expect("写入");
        assert!(repo.list("P2").await.expect("列出").is_empty());
    }
}
