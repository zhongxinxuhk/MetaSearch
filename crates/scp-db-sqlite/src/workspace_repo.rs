// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 工作区标签页与状态仓储（应用级库）。
//!
//! 标签页是**页面实例**的工作状态，路由只负责定位资源——两者分开存，
//! 否则「切换路由」会连带丢掉页面内未保存的状态。

use async_trait::async_trait;
use scp_workspace::{TabRepository, WorkspaceError, WorkspaceStateRepository, WorkspaceTab};
use sqlx::sqlite::SqliteRow;
use sqlx::{Row, SqlitePool};

/// 标签页仓储适配器。
#[derive(Debug, Clone)]
pub struct SqliteTabRepository {
    pool: SqlitePool,
}

impl SqliteTabRepository {
    /// 构造。
    #[must_use]
    pub const fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TabRepository for SqliteTabRepository {
    async fn list_by_project(&self, project_id: &str) -> Result<Vec<WorkspaceTab>, WorkspaceError> {
        let rows = sqlx::query(
            "SELECT id, project_id, type, title, route, resource_id, dirty, pinned, \
                    serialized_state, opened_at, last_active_at \
             FROM app_recent_tabs WHERE project_id = ? \
             ORDER BY pinned DESC, last_active_at DESC",
        )
        .bind(project_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|err| storage("列出标签页", &err))?;

        rows.iter().map(row_to_tab).collect()
    }

    async fn upsert(&self, tab: &WorkspaceTab) -> Result<(), WorkspaceError> {
        sqlx::query(
            "INSERT INTO app_recent_tabs \
               (id, project_id, type, title, route, resource_id, dirty, pinned, \
                serialized_state, opened_at, last_active_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT(id) DO UPDATE SET \
               title = excluded.title, route = excluded.route, \
               resource_id = excluded.resource_id, dirty = excluded.dirty, \
               pinned = excluded.pinned, serialized_state = excluded.serialized_state, \
               last_active_at = excluded.last_active_at",
        )
        .bind(&tab.tab_id)
        .bind(&tab.project_id)
        .bind(&tab.tab_type)
        .bind(&tab.title)
        .bind(&tab.route)
        .bind(&tab.resource_id)
        .bind(i64::from(tab.dirty))
        .bind(i64::from(tab.pinned))
        .bind(&tab.serialized_state)
        .bind(&tab.opened_at)
        .bind(&tab.last_active_at)
        .execute(&self.pool)
        .await
        .map_err(|err| storage("写入标签页", &err))?;
        Ok(())
    }

    async fn close(&self, tab_id: &str) -> Result<(), WorkspaceError> {
        sqlx::query("DELETE FROM app_recent_tabs WHERE id = ?")
            .bind(tab_id)
            .execute(&self.pool)
            .await
            .map_err(|err| storage("关闭标签页", &err))?;
        Ok(())
    }

    async fn touch(&self, tab_id: &str, now: &str) -> Result<(), WorkspaceError> {
        sqlx::query("UPDATE app_recent_tabs SET last_active_at = ? WHERE id = ?")
            .bind(now)
            .bind(tab_id)
            .execute(&self.pool)
            .await
            .map_err(|err| storage("更新标签页激活时间", &err))?;
        Ok(())
    }
}

/// 工作区状态仓储适配器。
#[derive(Debug, Clone)]
pub struct SqliteWorkspaceStateRepository {
    pool: SqlitePool,
}

impl SqliteWorkspaceStateRepository {
    /// 构造。
    #[must_use]
    pub const fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl WorkspaceStateRepository for SqliteWorkspaceStateRepository {
    async fn get(&self, key: &str) -> Result<Option<String>, WorkspaceError> {
        sqlx::query("SELECT value FROM app_workspace_state WHERE key = ?")
            .bind(key)
            .fetch_optional(&self.pool)
            .await
            .map(|row| row.map(|row| row.get::<String, _>("value")))
            .map_err(|err| storage("读取工作区状态", &err))
    }

    async fn set(&self, key: &str, value: &str) -> Result<(), WorkspaceError> {
        sqlx::query(
            "INSERT INTO app_workspace_state (key, value, updated_at) \
             VALUES (?, ?, strftime('%Y-%m-%dT%H:%M:%SZ', 'now')) \
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, \
             updated_at = excluded.updated_at",
        )
        .bind(key)
        .bind(value)
        .execute(&self.pool)
        .await
        .map_err(|err| storage("写入工作区状态", &err))?;
        Ok(())
    }
}

fn row_to_tab(row: &SqliteRow) -> Result<WorkspaceTab, WorkspaceError> {
    Ok(WorkspaceTab {
        tab_id: row
            .try_get("id")
            .map_err(|err| storage("读取标签页 id", &err))?,
        project_id: row
            .try_get("project_id")
            .map_err(|err| storage("读取所属项目", &err))?,
        tab_type: row
            .try_get("type")
            .map_err(|err| storage("读取标签页类型", &err))?,
        title: row
            .try_get("title")
            .map_err(|err| storage("读取标签页标题", &err))?,
        route: row
            .try_get("route")
            .map_err(|err| storage("读取标签页路由", &err))?,
        resource_id: row
            .try_get("resource_id")
            .map_err(|err| storage("读取关联资源", &err))?,
        dirty: row
            .try_get::<i64, _>("dirty")
            .map_err(|err| storage("读取脏标记", &err))?
            == 1,
        pinned: row
            .try_get::<i64, _>("pinned")
            .map_err(|err| storage("读取固定标记", &err))?
            == 1,
        serialized_state: row
            .try_get("serialized_state")
            .map_err(|err| storage("读取序列化状态", &err))?,
        opened_at: row
            .try_get("opened_at")
            .map_err(|err| storage("读取打开时间", &err))?,
        last_active_at: row
            .try_get("last_active_at")
            .map_err(|err| storage("读取激活时间", &err))?,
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
    use scp_workspace::now_rfc3339;

    async fn repo() -> (
        tempfile::TempDir,
        SqliteTabRepository,
        SqliteWorkspaceStateRepository,
    ) {
        let dir = tempfile::tempdir().expect("创建临时目录");
        let store = SqliteStore::open(&dir.path().join("app.db"))
            .await
            .expect("打开数据库");
        store.migrate_app().await.expect("执行应用迁移");
        let pool = store.pool().clone();
        (
            dir,
            SqliteTabRepository::new(pool.clone()),
            SqliteWorkspaceStateRepository::new(pool),
        )
    }

    fn tab(id: &str, title: &str) -> WorkspaceTab {
        let now = now_rfc3339();
        WorkspaceTab {
            tab_id: id.to_owned(),
            project_id: "P1".to_owned(),
            tab_type: "overview".to_owned(),
            title: title.to_owned(),
            route: "/p/P1/overview".to_owned(),
            resource_id: None,
            dirty: false,
            pinned: false,
            serialized_state: "{}".to_owned(),
            opened_at: now.clone(),
            last_active_at: now,
        }
    }

    #[tokio::test]
    async fn tab_crud_and_isolation() {
        let (_dir, tabs, _state) = repo().await;
        tabs.upsert(&tab("t1", "概览")).await.expect("写入");
        tabs.upsert(&tab("t2", "检索")).await.expect("写入");

        let listed = tabs.list_by_project("P1").await.expect("列出");
        assert_eq!(listed.len(), 2);
        assert!(tabs.list_by_project("P2").await.expect("列出").is_empty());

        // 用一个明确晚于创建时间的戳，否则排序结果取决于创建时刻
        tabs.touch("t1", "2099-01-01T00:00:00Z")
            .await
            .expect("更新");
        let listed = tabs.list_by_project("P1").await.expect("列出");
        assert_eq!(listed[0].tab_id, "t1", "最近激活的排前面");

        tabs.close("t2").await.expect("关闭");
        assert_eq!(tabs.list_by_project("P1").await.expect("列出").len(), 1);
    }

    #[tokio::test]
    async fn workspace_state_roundtrip() {
        let (_dir, _tabs, state) = repo().await;
        assert!(state.get("active_project").await.expect("读取").is_none());
        state.set("active_project", "P1").await.expect("写入");
        assert_eq!(
            state.get("active_project").await.expect("读取").as_deref(),
            Some("P1")
        );
    }
}
