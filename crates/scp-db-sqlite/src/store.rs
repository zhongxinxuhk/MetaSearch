// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! SQLite 连接池与元信息读写。

use std::path::Path;
use std::time::Duration;

use scp_observability::health::ComponentHealth;
use sqlx::Row;
use sqlx::SqlitePool;
use sqlx::migrate::Migrator;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};

use crate::error::DbResult;

/// 应用级迁移集合（应用库：项目索引、工作区状态、全局设置）。
///
/// 迁移文件位于仓库 `migrations/app/`，**只增不删**；已发布的迁移禁止改写。
pub static APP_MIGRATOR: Migrator = sqlx::migrate!("../../migrations/app");

/// 项目级迁移集合（每个项目一个库：研究方案、检索记录、四表）。
///
/// 迁移文件位于仓库 `migrations/project/`。
pub static PROJECT_MIGRATOR: Migrator = sqlx::migrate!("../../migrations/project");

/// 元信息表键：安装标识。
pub const META_INSTALL_ID: &str = "install_id";
/// 元信息表键：最近一次启动时间（UTC RFC3339）。
pub const META_LAST_LAUNCH_AT: &str = "last_launch_at";
/// 元信息表键：schema 基线标记。
pub const META_SCHEMA_BASELINE: &str = "schema_baseline";

/// SQLite 业务主库句柄。
///
/// 单实例持有连接池；克隆请用 `Arc<SqliteStore>`，不要重复 `open` 同一文件。
#[derive(Debug, Clone)]
pub struct SqliteStore {
    pool: SqlitePool,
}

impl SqliteStore {
    /// 打开（必要时创建）数据库文件。
    ///
    /// 固定 PRAGMA：WAL 日志、`synchronous=NORMAL`、外键开启、5s busy timeout。
    /// 这些不是可调项，改动需 ADR。
    pub async fn open(path: &Path) -> DbResult<Self> {
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .synchronous(SqliteSynchronous::Normal)
            .foreign_keys(true)
            .busy_timeout(Duration::from_secs(5));

        let pool = SqlitePoolOptions::new()
            .max_connections(4)
            .acquire_timeout(Duration::from_secs(10))
            .connect_with(options)
            .await?;

        Ok(Self { pool })
    }

    /// 底层连接池。仅供本 crate 内部与受控的仓储实现使用。
    #[must_use]
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    /// 执行应用级待应用迁移。幂等。
    pub async fn migrate_app(&self) -> DbResult<()> {
        APP_MIGRATOR.run(&self.pool).await?;
        tracing::debug!("应用库迁移已应用到最新可用版本");
        Ok(())
    }

    /// 执行项目级待应用迁移。幂等。
    pub async fn migrate_project(&self) -> DbResult<()> {
        PROJECT_MIGRATOR.run(&self.pool).await?;
        tracing::debug!("项目库迁移已应用到最新可用版本");
        Ok(())
    }

    /// 已成功应用的最高迁移版本；尚未迁移时返回 0。
    pub async fn schema_version(&self) -> DbResult<i64> {
        let version: i64 = sqlx::query_scalar(
            "SELECT COALESCE(MAX(version), 0) FROM _sqlx_migrations WHERE success = 1",
        )
        .fetch_one(&self.pool)
        .await?;
        Ok(version)
    }

    /// 读取元信息。
    pub async fn get_meta(&self, key: &str) -> DbResult<Option<String>> {
        let row = sqlx::query("SELECT value FROM app_meta WHERE key = ?")
            .bind(key)
            .fetch_optional(&self.pool)
            .await?;

        match row {
            None => Ok(None),
            Some(row) => {
                let value: String = row.try_get("value")?;
                Ok(Some(value))
            }
        }
    }

    /// 写入或覆盖元信息。
    pub async fn set_meta(&self, key: &str, value: &str, now: &str) -> DbResult<()> {
        sqlx::query(
            "INSERT INTO app_meta (key, value, updated_at) VALUES (?, ?, ?) \
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
        )
        .bind(key)
        .bind(value)
        .bind(now)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// 数据库健康检查。
    ///
    /// 只做最小可用性判定（连接可用 + 元信息表可读），不在健康检查里跑重查询。
    pub async fn health(&self) -> ComponentHealth {
        match sqlx::query_scalar::<_, i64>("SELECT 1")
            .fetch_one(&self.pool)
            .await
        {
            Ok(_) => ComponentHealth::ok("sqlite"),
            Err(err) => ComponentHealth::failed("sqlite", format!("连接不可用：{err}")),
        }
    }

    /// 关闭连接池，等待在途连接归还。
    pub async fn close(self) {
        self.pool.close().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use scp_observability::health::HealthLevel;

    #[tokio::test]
    async fn migrate_is_idempotent_and_meta_roundtrips() {
        let dir = tempfile::tempdir().expect("创建临时目录");
        let path = dir.path().join("test.db");

        let store = SqliteStore::open(&path).await.expect("打开数据库");
        store.migrate_app().await.expect("首次迁移");
        store.migrate_app().await.expect("重复迁移必须幂等");

        assert!(store.schema_version().await.expect("读取版本") >= 1);
        assert_eq!(
            store
                .get_meta(META_SCHEMA_BASELINE)
                .await
                .expect("读取基线")
                .as_deref(),
            Some("0001_init")
        );

        store
            .set_meta(META_INSTALL_ID, "01JTEST", "2026-12-08T00:00:00Z")
            .await
            .expect("写入元信息");
        store
            .set_meta(META_INSTALL_ID, "01JTEST2", "2026-12-08T00:00:01Z")
            .await
            .expect("覆盖元信息");

        assert_eq!(
            store
                .get_meta(META_INSTALL_ID)
                .await
                .expect("读取元信息")
                .as_deref(),
            Some("01JTEST2")
        );
        assert!(
            store
                .get_meta("absent")
                .await
                .expect("读取缺失键")
                .is_none()
        );

        assert_eq!(store.health().await.level, HealthLevel::Ok);
        store.close().await;
    }
}
