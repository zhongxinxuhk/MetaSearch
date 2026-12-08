// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 应用内核（Kernel）。
//!
//! 职责：目录解析、启动装配、生命周期协调、健康检查汇总。
//! 首次启动流程依据架构文档 5.3 节，含 M1 的默认工作空间初始化（WS-01）。
//!
//! 边界：
//! - 只做**装配**，不实现业务用例（用例在 `scp-application`）；
//! - 不实现统计、检索、解析等能力；
//! - 生命周期状态机由 `scp-domain` 提供，内核只负责驱动与持久化。
//!
//! 不做什么：不注册 Tauri 命令、不启动前端。

use std::sync::Arc;

pub mod error;
pub mod paths;

pub use error::KernelError;
pub use paths::KernelPaths;

use scp_db_sqlite::store::{META_INSTALL_ID, META_LAST_LAUNCH_AT};
use scp_db_sqlite::{
    SqliteAppProjectRepository, SqliteProtocolRepository, SqliteStore, SqliteStudyRepository,
    SqliteTabRepository, SqliteWorkspaceStateRepository,
};
use scp_domain::{AppState, LifecycleEvent, LifecycleMachine};
use scp_observability::health::{ComponentHealth, HealthLevel, HealthReport};
use scp_study::StudyRepository;
use scp_workspace::{
    AppProjectRepository, ProjectLayout, ProtocolRepository, TabRepository,
    WorkspaceStateRepository,
};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use tracing::Level;

/// 应用版本，编译期取自 Workspace 版本。
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// 启动选项。
#[derive(Debug, Clone, Copy)]
pub struct BootOptions {
    /// 默认日志级别；环境变量 `RUST_LOG` 优先。
    pub log_level: Level,
}

impl Default for BootOptions {
    fn default() -> Self {
        Self {
            log_level: Level::INFO,
        }
    }
}

/// 已启动的应用内核。
///
/// 持有数据库句柄与生命周期状态，是进程内唯一的存储入口。
#[derive(Debug)]
pub struct Kernel {
    paths: KernelPaths,
    store: SqliteStore,
    lifecycle: LifecycleMachine,
    projects: Arc<dyn AppProjectRepository>,
    tabs: Arc<dyn TabRepository>,
    workspace_state: Arc<dyn WorkspaceStateRepository>,
}

/// 项目级存储句柄：项目库 + 两个项目级仓储。
#[derive(Debug)]
pub struct ProjectHandles {
    /// 项目数据库。
    pub store: SqliteStore,
    /// 研究方案仓储。
    pub protocols: Arc<dyn ProtocolRepository>,
    /// 四表仓储。
    pub studies: Arc<dyn StudyRepository>,
}

impl Kernel {
    /// 按平台标准目录启动。
    pub async fn boot(options: BootOptions) -> Result<Self, KernelError> {
        let paths = KernelPaths::resolve()?;
        Self::boot_with(paths, options).await
    }

    /// 以指定目录启动（测试、便携模式）。
    pub async fn boot_with(paths: KernelPaths, options: BootOptions) -> Result<Self, KernelError> {
        paths.ensure()?;
        scp_observability::init(options.log_level);

        tracing::info!(
            version = APP_VERSION,
            data_dir = %paths.data_dir.display(),
            "SCP 内核启动中"
        );

        let store = SqliteStore::open(&paths.db_path()).await?;
        store.migrate_app().await?;

        let now = now_rfc3339();
        let mut lifecycle = match store.get_meta(META_INSTALL_ID).await? {
            Some(install_id) => {
                tracing::debug!(install_id, "已有安装记录，复用既有初始化通道");
                LifecycleMachine::resume(AppState::Installed)
            }
            None => {
                let install_id = ulid::Ulid::new().to_string();
                store.set_meta(META_INSTALL_ID, &install_id, &now).await?;
                tracing::info!(install_id, "首次安装记录已建立");
                let mut machine = LifecycleMachine::new();
                machine.apply(LifecycleEvent::Install)?;
                machine
            }
        };

        // 状态机只有 FIRST_LAUNCH 能进入 INITIALIZING，进程重启同样走这条边。
        lifecycle.apply(LifecycleEvent::FirstLaunch)?;

        let schema_version = store.schema_version().await?;
        tracing::info!(schema_version, "数据库 schema 已就绪");

        store.set_meta(META_LAST_LAUNCH_AT, &now, &now).await?;

        // 应用级项目索引：跨项目的目录清单。
        let projects: Arc<dyn AppProjectRepository> =
            Arc::new(SqliteAppProjectRepository::new(store.pool().clone()));
        let tabs: Arc<dyn TabRepository> = Arc::new(SqliteTabRepository::new(store.pool().clone()));
        let workspace_state: Arc<dyn WorkspaceStateRepository> =
            Arc::new(SqliteWorkspaceStateRepository::new(store.pool().clone()));

        lifecycle.apply(LifecycleEvent::InitSuccess)?;
        tracing::info!(state = lifecycle.state().code(), "内核已就绪");

        Ok(Self {
            paths,
            store,
            lifecycle,
            projects,
            tabs,
            workspace_state,
        })
    }

    /// 应用目录集合。
    #[must_use]
    pub const fn paths(&self) -> &KernelPaths {
        &self.paths
    }

    /// 存储句柄。
    #[must_use]
    pub const fn store(&self) -> &SqliteStore {
        &self.store
    }

    /// 应用级项目索引仓储。
    #[must_use]
    pub fn projects(&self) -> &Arc<dyn AppProjectRepository> {
        &self.projects
    }

    /// 标签页仓储句柄（应用级库，按项目过滤）。
    #[must_use]
    pub fn tabs(&self) -> &Arc<dyn TabRepository> {
        &self.tabs
    }

    /// 工作区状态仓储句柄。
    #[must_use]
    pub fn workspace_state(&self) -> &Arc<dyn WorkspaceStateRepository> {
        &self.workspace_state
    }

    /// 打开项目级存储：建目录结构 → 开库 → 跑项目迁移 → 装配项目级仓储。
    ///
    /// 项目库与应用库完全隔离：一个项目坏了不影响其它项目。
    pub async fn open_project(
        &self,
        root: &std::path::Path,
    ) -> Result<ProjectHandles, KernelError> {
        let layout = ProjectLayout::new(root);
        let store = SqliteStore::open(&layout.project_db()).await?;
        store.migrate_project().await?;

        let pool = store.pool().clone();
        Ok(ProjectHandles {
            protocols: Arc::new(SqliteProtocolRepository::new(pool.clone())),
            studies: Arc::new(SqliteStudyRepository::new(pool)),
            store,
        })
    }

    /// 当前生命周期状态。
    #[must_use]
    pub const fn state(&self) -> AppState {
        self.lifecycle.state()
    }

    /// 汇总健康检查。
    pub async fn health(&self) -> HealthReport {
        let mut report = HealthReport::new(APP_VERSION);
        report.push(self.store.health().await);
        report.push(dirs_health(&self.paths));
        report.push(self.lifecycle_health());

        match self.store.schema_version().await {
            Ok(version) => report.push(ComponentHealth {
                component: "schema".to_owned(),
                level: HealthLevel::Ok,
                detail: Some(format!("version={version}")),
            }),
            Err(err) => report.push(ComponentHealth::failed(
                "schema",
                format!("版本读取失败：{err}"),
            )),
        }

        report
    }

    fn lifecycle_health(&self) -> ComponentHealth {
        let state = self.lifecycle.state();
        if state.accepts_user_work() {
            ComponentHealth::ok("lifecycle")
        } else {
            ComponentHealth::degraded(
                "lifecycle",
                format!("当前状态 {} 不接受用户操作", state.code()),
            )
        }
    }
}

fn dirs_health(paths: &KernelPaths) -> ComponentHealth {
    let probe = paths.data_dir.join(".health_probe");
    match std::fs::write(&probe, b"ok").and_then(|()| std::fs::remove_file(&probe)) {
        Ok(()) => ComponentHealth::ok("app_dirs"),
        Err(err) => ComponentHealth::failed("app_dirs", format!("数据目录不可写：{err}")),
    }
}

/// 当前时间，UTC + RFC3339。Rfc3339 对合法 `OffsetDateTime` 不会失败；
/// 极端情况下退化为纪元时间，保证启动不被时间格式化阻断。
fn now_rfc3339() -> String {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .unwrap_or_else(|_| String::from("1970-01-01T00:00:00Z"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_paths(dir: &tempfile::TempDir) -> KernelPaths {
        KernelPaths::from_root(dir.path())
    }

    #[tokio::test]
    async fn boot_reaches_ready_with_healthy_components() {
        let dir = tempfile::tempdir().expect("创建临时目录");
        let kernel = Kernel::boot_with(temp_paths(&dir), BootOptions::default())
            .await
            .expect("内核启动");

        assert_eq!(kernel.state(), AppState::Ready);
        assert!(dir.path().join("scp.db").is_file());

        let report = kernel.health().await;
        assert_eq!(report.app_version, APP_VERSION);
        assert_eq!(report.overall(), HealthLevel::Ok, "{report:?}");
        assert!(report.components.iter().any(|c| c.component == "sqlite"));
    }

    #[tokio::test]
    async fn second_boot_reuses_install_id() {
        let dir = tempfile::tempdir().expect("创建临时目录");
        let paths = temp_paths(&dir);

        let kernel = Kernel::boot_with(paths.clone(), BootOptions::default())
            .await
            .expect("首次启动");
        let first_id = kernel
            .store()
            .get_meta(META_INSTALL_ID)
            .await
            .expect("读取安装标识")
            .expect("安装标识必须存在");
        drop(kernel);

        let kernel = Kernel::boot_with(paths, BootOptions::default())
            .await
            .expect("二次启动");
        let second_id = kernel
            .store()
            .get_meta(META_INSTALL_ID)
            .await
            .expect("读取安装标识")
            .expect("安装标识必须存在");

        assert_eq!(first_id, second_id, "重启不得生成新的安装标识");
        assert_eq!(kernel.state(), AppState::Ready);
    }
}
