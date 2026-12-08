// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 应用服务：用例编排的唯一入口。
//!
//! 桌面壳只持有 `AppService`，不直接接触内核、存储或领域类型。
//!
//! **项目模型（实施文档第 6 节）**：项目 = 用户选定的一个本地目录。
//! 应用层负责目录骨架、清单、锁与项目上下文；项目数据全部落在项目库里，
//! 与应用库隔离。
//!
//! 凭证边界（AGENTS.md 第 11 章）：
//! - 本层对外提供 `credential_status` / `set_credential` / `delete_credential`；
//! - **不提供**读取明文的公开方法——明文只允许连接器在本 crate 内部消费。

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

use scp_domain::AppState;
use scp_export::{StudyExportInput, write_study_workbook};
use scp_kernel::{BootOptions, Kernel, KernelPaths};
use scp_security::{CredentialRef, CredentialStore, SystemCredentialStore};
use scp_study::{
    EffectData, ScreeningCount, SearchRecord, Stage, StudyArticle, StudyRepository, new_row_id,
};
use scp_task::{TaskDTO, TaskEngine, TaskEventDTO};
use scp_workspace::{
    AppProject, ProjectLayout, ProjectLock, ProjectManifest, ProjectState, ProtocolInput,
    ProtocolRepository, WorkspaceError, WorkspaceTab, build_protocol, now_rfc3339,
};
use tokio::sync::broadcast;

use crate::dto::health::HealthDTO;
use crate::dto::project::{ProjectDTO, ProtocolDTO};
use crate::dto::study::PrismaCheckDTO;
use crate::error::AppError;

/// 凭证命名空间。所有连接器账户都挂在这个前缀下。
pub const CREDENTIAL_SERVICE: &str = "scp";

/// 项目句柄：清单 + 目录结构 + 项目级仓储。可克隆，便于在用例间传递。
#[derive(Clone)]
pub struct ProjectHandles {
    /// 项目清单。
    pub manifest: ProjectManifest,
    /// 项目目录布局。
    pub layout: ProjectLayout,
    /// 研究方案仓储。
    pub protocols: Arc<dyn ProtocolRepository>,
    /// 四表仓储。
    pub studies: Arc<dyn StudyRepository>,
}

impl std::fmt::Debug for ProjectHandles {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProjectHandles")
            .field("project_id", &self.manifest.project_id)
            .field("root", &self.layout.root())
            .finish()
    }
}

/// 一个已打开的项目：句柄 + 独占锁。
///
/// 锁随上下文存活而持有，关闭项目时释放；进程崩溃时由文件系统自动释放。
#[derive(Debug)]
struct ProjectContext {
    handles: ProjectHandles,
    _lock: ProjectLock,
}

/// 应用门面。
#[derive(Debug)]
pub struct AppService {
    kernel: Kernel,
    credential_store: Arc<dyn CredentialStore>,
    tasks: Arc<TaskEngine>,
    contexts: RwLock<HashMap<String, ProjectContext>>,
}

impl AppService {
    /// 按平台标准目录启动应用，使用系统钥匙库。
    pub async fn start(options: BootOptions) -> Result<Self, AppError> {
        let kernel = Kernel::boot(options).await?;
        Self::wrap(kernel, Arc::new(SystemCredentialStore::new()))
    }

    /// 以指定目录启动（测试、便携模式），使用系统钥匙库。
    pub async fn start_with(paths: KernelPaths, options: BootOptions) -> Result<Self, AppError> {
        let kernel = Kernel::boot_with(paths, options).await?;
        Self::wrap(kernel, Arc::new(SystemCredentialStore::new()))
    }

    /// 注入自定义凭证存储启动（单测使用内存实现）。
    pub async fn start_with_store(
        paths: KernelPaths,
        options: BootOptions,
        credential_store: Arc<dyn CredentialStore>,
    ) -> Result<Self, AppError> {
        let kernel = Kernel::boot_with(paths, options).await?;
        Self::wrap(kernel, credential_store)
    }

    fn wrap(kernel: Kernel, credential_store: Arc<dyn CredentialStore>) -> Result<Self, AppError> {
        tracing::info!(
            version = scp_kernel::APP_VERSION,
            state = kernel.state().code(),
            credential_backend = ?credential_store.backend(),
            "应用服务就绪"
        );
        Ok(Self {
            kernel,
            credential_store,
            tasks: Arc::new(TaskEngine::new()),
            contexts: RwLock::new(HashMap::new()),
        })
    }

    /// 当前生命周期状态。
    #[must_use]
    pub const fn state(&self) -> AppState {
        self.kernel.state()
    }

    /// 健康检查。
    pub async fn health(&self) -> HealthDTO {
        let report = self.kernel.health().await;
        HealthDTO::from_report(&report, self.kernel.state().code())
    }

    // ---- 项目（目录） ----

    /// 在指定目录创建项目：生成标准目录结构、写 `project.json`、建项目库、登记索引。
    ///
    /// 目录里已有项目清单时**接管**该项目（沿用原 ID），不覆盖。
    pub async fn create_project(
        &self,
        root_path: &str,
        name: &str,
        description: &str,
    ) -> Result<ProjectDTO, AppError> {
        let root = PathBuf::from(root_path.trim());
        if root.as_os_str().is_empty() {
            return Err(WorkspaceError::InvalidInput {
                field: "root_path",
                reason: "不能为空",
            }
            .into());
        }
        if !root.is_dir() {
            return Err(WorkspaceError::InvalidInput {
                field: "root_path",
                reason: "目录不存在",
            }
            .into());
        }
        if name.trim().is_empty() {
            return Err(WorkspaceError::InvalidInput {
                field: "name",
                reason: "不能为空",
            }
            .into());
        }

        let layout = ProjectLayout::new(&root);
        layout.ensure().map_err(|err| WorkspaceError::Storage {
            context: format!("创建项目目录结构失败：{err}"),
        })?;

        let manifest = if layout.is_project() {
            let existing = ProjectManifest::read(&layout.project_json())?;
            if existing.is_newer_than_supported() {
                return Err(WorkspaceError::UnsupportedSchema {
                    found: existing.schema_version,
                    supported: ProjectManifest::SCHEMA_VERSION,
                }
                .into());
            }
            existing
        } else {
            let manifest = ProjectManifest::new(name.trim(), description.trim());
            manifest.write(&layout.project_json())?;
            manifest
        };

        // 建项目库并跑项目迁移。
        self.kernel.open_project(&root).await?;

        let now = now_rfc3339();
        let index = AppProject {
            id: manifest.project_id.clone(),
            root_path: root.to_string_lossy().into_owned(),
            name: manifest.project_name.clone(),
            description: manifest.description.clone(),
            schema_version: i64::from(ProjectManifest::SCHEMA_VERSION),
            created_at: manifest.created_at.clone(),
            updated_at: now.clone(),
            last_opened_at: Some(now.clone()),
            status: ProjectState::Discovered.code().to_owned(),
        };
        self.kernel.projects().upsert(&index).await?;

        tracing::info!(project_id = %index.id, root = %index.root_path, "项目已创建");
        Ok(ProjectDTO::from(&index))
    }

    /// 打开项目：校验清单、抢锁、开库、登记上下文。
    pub async fn open_project(&self, id: &str) -> Result<ProjectDTO, AppError> {
        if self.contexts.read().map_err(lock_error)?.contains_key(id) {
            // 已打开：直接返回当前状态，不重复抢锁。
            let index =
                self.kernel
                    .projects()
                    .get(id)
                    .await?
                    .ok_or_else(|| WorkspaceError::NotFound {
                        project_id: id.to_owned(),
                    })?;
            return Ok(ProjectDTO::from(&index));
        }

        let index =
            self.kernel
                .projects()
                .get(id)
                .await?
                .ok_or_else(|| WorkspaceError::NotFound {
                    project_id: id.to_owned(),
                })?;

        let layout = ProjectLayout::new(&index.root_path);
        if !layout.is_project() {
            return Err(WorkspaceError::MissingDirectory {
                path: index.root_path.clone(),
            }
            .into());
        }

        let manifest = ProjectManifest::read(&layout.project_json())?;
        if manifest.is_newer_than_supported() {
            return Err(WorkspaceError::UnsupportedSchema {
                found: manifest.schema_version,
                supported: ProjectManifest::SCHEMA_VERSION,
            }
            .into());
        }

        let lock = ProjectLock::acquire(&layout.locks_dir())?;
        let handles = self.kernel.open_project(layout.root()).await?;

        {
            let mut contexts = self.contexts.write().map_err(lock_error)?;
            contexts.insert(
                id.to_owned(),
                ProjectContext {
                    handles: ProjectHandles {
                        manifest,
                        layout,
                        protocols: handles.protocols,
                        studies: handles.studies,
                    },
                    _lock: lock,
                },
            );
        }

        let now = now_rfc3339();
        self.kernel.projects().touch(id, &now).await?;
        self.kernel
            .projects()
            .set_status(id, ProjectState::Active.code())
            .await?;

        let mut updated = index;
        updated.status = ProjectState::Active.code().to_owned();
        updated.last_opened_at = Some(now);
        tracing::info!(project_id = id, "项目已打开");
        Ok(ProjectDTO::from(&updated))
    }

    /// 关闭项目：释放锁与项目级资源。
    pub async fn close_project(&self, id: &str) -> Result<(), AppError> {
        let removed = self
            .contexts
            .write()
            .map_err(lock_error)?
            .remove(id)
            .is_some();
        if removed {
            self.kernel
                .projects()
                .set_status(id, ProjectState::Closed.code())
                .await?;
            tracing::info!(project_id = id, "项目已关闭");
        }
        Ok(())
    }

    /// 列出全部项目索引。
    pub async fn list_projects(&self) -> Result<Vec<ProjectDTO>, AppError> {
        let projects = self.kernel.projects().list().await?;
        Ok(projects.iter().map(ProjectDTO::from).collect())
    }

    /// 重命名项目：改清单与索引，**不改**项目 ID。
    pub async fn rename_project(&self, id: &str, name: &str) -> Result<ProjectDTO, AppError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(WorkspaceError::InvalidInput {
                field: "name",
                reason: "不能为空",
            }
            .into());
        }
        let mut index =
            self.kernel
                .projects()
                .get(id)
                .await?
                .ok_or_else(|| WorkspaceError::NotFound {
                    project_id: id.to_owned(),
                })?;

        let layout = ProjectLayout::new(&index.root_path);
        if layout.is_project() {
            let mut manifest = ProjectManifest::read(&layout.project_json())?;
            manifest.project_name = name.to_owned();
            manifest.updated_at = now_rfc3339();
            manifest.write(&layout.project_json())?;
        }

        index.name = name.to_owned();
        index.updated_at = now_rfc3339();
        self.kernel.projects().upsert(&index).await?;
        Ok(ProjectDTO::from(&index))
    }

    /// 从索引移除项目（**不**删除用户目录）。
    pub async fn forget_project(&self, id: &str) -> Result<(), AppError> {
        self.close_project(id).await?;
        self.kernel.projects().remove(id).await?;
        tracing::info!(project_id = id, "项目已从索引移除");
        Ok(())
    }

    // ---- 研究方案（项目库） ----

    /// 列出项目的研究方案版本。
    pub async fn list_protocols(&self, project_id: &str) -> Result<Vec<ProtocolDTO>, AppError> {
        let context = self.ensure_open(project_id).await?;
        let protocols = context.protocols.list(project_id).await?;
        Ok(protocols.iter().map(ProtocolDTO::from).collect())
    }

    /// 新增研究方案版本（v1）。
    pub async fn save_protocol(
        &self,
        project_id: &str,
        input: ProtocolInput,
    ) -> Result<ProtocolDTO, AppError> {
        let context = self.ensure_open(project_id).await?;
        let protocol = build_protocol(&input, project_id)?;
        context.protocols.upsert(&protocol).await?;
        tracing::info!(project_id, version = protocol.version, "研究方案已保存");
        Ok(ProtocolDTO::from(&protocol))
    }

    // ---- 四表（项目库） ----

    /// 列出检索记录。
    pub async fn list_search_records(
        &self,
        project_id: &str,
    ) -> Result<Vec<SearchRecord>, AppError> {
        let context = self.ensure_open(project_id).await?;
        Ok(context.studies.list_search_records(project_id).await?)
    }

    /// 新增或更新检索记录。服务端统一刷新 `updated_at`。
    pub async fn save_search_record(
        &self,
        mut row: SearchRecord,
    ) -> Result<SearchRecord, AppError> {
        row.validate()?;
        if row.id.trim().is_empty() {
            row.id = new_row_id();
        }
        row.updated_at = now_rfc3339();
        let context = self.ensure_open(&row.project_id).await?;
        context.studies.save_search_record(&row).await?;
        Ok(row)
    }

    /// 删除检索记录。
    pub async fn delete_search_record(&self, id: &str) -> Result<(), AppError> {
        let context = self.first_open_context().await?;
        context.studies.delete_search_record(id).await?;
        Ok(())
    }

    /// 列出 PRISMA 计数。
    pub async fn list_screening_counts(
        &self,
        project_id: &str,
    ) -> Result<Vec<ScreeningCount>, AppError> {
        let context = self.ensure_open(project_id).await?;
        Ok(context.studies.list_screening_counts(project_id).await?)
    }

    /// 新增或更新一条计数。
    pub async fn save_screening_count(
        &self,
        mut row: ScreeningCount,
    ) -> Result<ScreeningCount, AppError> {
        row.validate()?;
        if row.id.trim().is_empty() {
            row.id = new_row_id();
        }
        row.updated_at = now_rfc3339();
        let context = self.ensure_open(&row.project_id).await?;
        context.studies.save_screening_count(&row).await?;
        Ok(row)
    }

    /// 删除一条计数。
    pub async fn delete_screening_count(&self, id: &str) -> Result<(), AppError> {
        let context = self.first_open_context().await?;
        context.studies.delete_screening_count(id).await?;
        Ok(())
    }

    /// 列出纳入文献。
    pub async fn list_articles(&self, project_id: &str) -> Result<Vec<StudyArticle>, AppError> {
        let context = self.ensure_open(project_id).await?;
        Ok(context.studies.list_articles(project_id).await?)
    }

    /// 新增或更新一篇纳入文献。
    pub async fn save_article(&self, mut row: StudyArticle) -> Result<StudyArticle, AppError> {
        row.validate()?;
        if row.id.trim().is_empty() {
            row.id = new_row_id();
        }
        let now = now_rfc3339();
        if row.created_at.trim().is_empty() {
            row.created_at = now.clone();
        }
        row.updated_at = now;
        let context = self.ensure_open(&row.project_id).await?;
        context.studies.save_article(&row).await?;
        Ok(row)
    }

    /// 删除一篇纳入文献（级联删除其效应数据）。
    pub async fn delete_article(&self, id: &str) -> Result<(), AppError> {
        let context = self.first_open_context().await?;
        context.studies.delete_article(id).await?;
        Ok(())
    }

    /// 列出效应数据。
    pub async fn list_effect_data(&self, project_id: &str) -> Result<Vec<EffectData>, AppError> {
        let context = self.ensure_open(project_id).await?;
        Ok(context.studies.list_effect_data(project_id).await?)
    }

    /// 新增或更新一条效应数据。
    pub async fn save_effect_data(&self, mut row: EffectData) -> Result<EffectData, AppError> {
        row.validate()?;
        if row.id.trim().is_empty() {
            row.id = new_row_id();
        }
        row.updated_at = now_rfc3339();
        let context = self.ensure_open(&row.project_id).await?;
        context.studies.save_effect_data(&row).await?;
        Ok(row)
    }

    /// 删除一条效应数据。
    pub async fn delete_effect_data(&self, id: &str) -> Result<(), AppError> {
        let context = self.first_open_context().await?;
        context.studies.delete_effect_data(id).await?;
        Ok(())
    }

    /// PRISMA 计数一致性校验。
    ///
    /// 只提示不阻断：研究者可能分批录入，强行拦截会让人无法保存中间状态。
    pub async fn prisma_check(&self, project_id: &str) -> Result<PrismaCheckDTO, AppError> {
        let context = self.ensure_open(project_id).await?;
        let records = context.studies.list_search_records(project_id).await?;
        let counts = context.studies.list_screening_counts(project_id).await?;
        let articles = context.studies.list_articles(project_id).await?;

        let hits_total: i64 = records.iter().map(|row| row.hit_count).sum();
        let sum_stage = |stage: Stage| -> i64 {
            counts
                .iter()
                .filter(|row| row.stage == stage.code())
                .map(|row| row.count)
                .sum()
        };

        let identified = sum_stage(Stage::Identified);
        let duplicates_removed = sum_stage(Stage::DuplicatesRemoved);
        let screened = sum_stage(Stage::Screened);
        let excluded_title_abstract = sum_stage(Stage::ExcludedTitleAbstract);
        let fulltext_assessed = sum_stage(Stage::FulltextAssessed);
        let excluded_fulltext = sum_stage(Stage::ExcludedFulltext);
        let included = sum_stage(Stage::Included);
        let article_count = i64::try_from(articles.len()).unwrap_or(0);

        let mut issues = Vec::new();
        if identified != hits_total {
            issues.push(format!(
                "检索命中合计 {hits_total} 与 IDENTIFIED 阶段 {identified} 不一致"
            ));
        }
        let expected_screened = identified - duplicates_removed;
        if screened != expected_screened {
            issues.push(format!(
                "题目摘要筛选 {screened} 应等于 命中 − 去重 = {expected_screened}"
            ));
        }
        let expected_fulltext = screened - excluded_title_abstract;
        if fulltext_assessed != expected_fulltext {
            issues.push(format!(
                "全文评估 {fulltext_assessed} 应等于 筛选 − 题目摘要排除 = {expected_fulltext}"
            ));
        }
        let expected_included = fulltext_assessed - excluded_fulltext;
        if included != expected_included {
            issues.push(format!(
                "最终纳入 {included} 应等于 全文评估 − 全文排除 = {expected_included}"
            ));
        }
        if included != article_count {
            issues.push(format!(
                "最终纳入 {included} 与纳入文献表实际 {article_count} 篇不一致"
            ));
        }

        Ok(PrismaCheckDTO {
            hits_total,
            identified,
            duplicates_removed,
            screened,
            excluded_title_abstract,
            fulltext_assessed,
            excluded_fulltext,
            included,
            articles: article_count,
            issues,
        })
    }

    /// 导出四表为 xlsx，返回写出路径。
    ///
    /// 落点：项目目录下的 `exports/`。
    pub async fn export_study_workbook(&self, project_id: &str) -> Result<String, AppError> {
        let context = self.ensure_open(project_id).await?;
        let input = StudyExportInput {
            project_title: context.manifest.project_name.clone(),
            searches: context.studies.list_search_records(project_id).await?,
            counts: context.studies.list_screening_counts(project_id).await?,
            articles: context.studies.list_articles(project_id).await?,
            effects: context.studies.list_effect_data(project_id).await?,
        };

        // 文件名里的冒号在 Windows 非法，统一去掉。
        let stamp = now_rfc3339().replace([':', '.'], "");
        let file_name = format!("{}_{stamp}.xlsx", sanitized(&context.manifest.project_name));
        let path = context.layout.root().join("exports").join(file_name);

        write_study_workbook(&path, &input)?;
        tracing::info!(path = %path.display(), "四表已导出为 xlsx");
        Ok(path.to_string_lossy().into_owned())
    }

    // ---- 标签页与工作区状态（应用级，按项目过滤） ----

    /// 列出项目的标签页（按最近激活排序，固定页在前）。
    pub async fn list_tabs(&self, project_id: &str) -> Result<Vec<WorkspaceTab>, AppError> {
        Ok(self.kernel.tabs().list_by_project(project_id).await?)
    }

    /// 打开（或更新）一个标签页。
    ///
    /// 标签页身份由 `route` + `resource_id` 决定：同一页面再次打开时
    /// 复用已有标签页，不重复创建。
    pub async fn open_tab(&self, mut tab: WorkspaceTab) -> Result<WorkspaceTab, AppError> {
        let existing = self.kernel.tabs().list_by_project(&tab.project_id).await?;
        let now = now_rfc3339();
        if tab.tab_id.trim().is_empty() {
            let matched = existing
                .into_iter()
                .find(|item| item.route == tab.route && item.resource_id == tab.resource_id);
            tab.tab_id = match matched {
                Some(item) => item.tab_id,
                None => new_row_id(),
            };
            tab.opened_at = now.clone();
        }
        tab.last_active_at = now;
        self.kernel.tabs().upsert(&tab).await?;
        Ok(tab)
    }

    /// 关闭标签页。
    pub async fn close_tab(&self, tab_id: &str) -> Result<(), AppError> {
        self.kernel.tabs().close(tab_id).await?;
        Ok(())
    }

    /// 更新标签页的最近激活时间。
    pub async fn touch_tab(&self, tab_id: &str) -> Result<(), AppError> {
        self.kernel.tabs().touch(tab_id, &now_rfc3339()).await?;
        Ok(())
    }

    /// 读取工作区状态（如当前项目、最后路由）。
    pub async fn workspace_state(&self, key: &str) -> Result<Option<String>, AppError> {
        Ok(self.kernel.workspace_state().get(key).await?)
    }

    /// 写入工作区状态。
    pub async fn set_workspace_state(&self, key: &str, value: &str) -> Result<(), AppError> {
        self.kernel.workspace_state().set(key, value).await?;
        Ok(())
    }

    // ---- 凭证 ----

    /// 某账户是否已配置凭证。
    ///
    /// 只返回布尔值：前端永远拿不到明文，也不需要知道凭证内容。
    pub fn credential_status(&self, account: &str) -> Result<bool, AppError> {
        let reference = CredentialRef::new(CREDENTIAL_SERVICE, account)?;
        Ok(self.credential_store.get(&reference)?.is_some())
    }

    /// 写入或覆盖凭证。明文来自前端的一次性输入，用完即丢。
    pub fn set_credential(&self, account: &str, secret: &str) -> Result<(), AppError> {
        let reference = CredentialRef::new(CREDENTIAL_SERVICE, account)?;
        self.credential_store.set(&reference, secret)?;
        tracing::info!(account, "凭证已写入系统钥匙库");
        Ok(())
    }

    /// 删除凭证（幂等）。
    pub fn delete_credential(&self, account: &str) -> Result<(), AppError> {
        let reference = CredentialRef::new(CREDENTIAL_SERVICE, account)?;
        self.credential_store.delete(&reference)?;
        tracing::info!(account, "凭证已删除");
        Ok(())
    }

    // ---- 任务 ----

    /// 创建长任务。所有耗时入口必须返回 `TaskDTO`，禁止同步阻塞。
    pub fn create_task(&self, task_type: &str, stage: &str) -> Result<TaskDTO, AppError> {
        Ok(self.tasks.create(task_type, stage)?)
    }

    /// 单个任务快照。
    #[must_use]
    pub fn task(&self, task_id: &str) -> Option<TaskDTO> {
        self.tasks.get(task_id)
    }

    /// 全部任务，供前端断线重连后补齐状态。
    #[must_use]
    pub fn tasks(&self) -> Vec<TaskDTO> {
        self.tasks.list()
    }

    /// 取消任务。
    pub fn cancel_task(&self, task_id: &str) -> Result<(), AppError> {
        self.tasks.cancel(task_id)?;
        Ok(())
    }

    /// 订阅任务事件。桌面壳负责把事件转发给前端。
    #[must_use]
    pub fn subscribe_tasks(&self) -> broadcast::Receiver<TaskEventDTO> {
        self.tasks.subscribe()
    }

    // ---- 内部 ----

    /// 确保项目已打开，未打开则打开。返回项目句柄。
    async fn ensure_open(&self, project_id: &str) -> Result<ProjectHandles, AppError> {
        if let Some(context) = self.contexts.read().map_err(lock_error)?.get(project_id) {
            return Ok(context.handles.clone());
        }

        self.open_project(project_id).await?;
        let contexts = self.contexts.read().map_err(lock_error)?;
        let context = contexts
            .get(project_id)
            .ok_or_else(|| WorkspaceError::NotFound {
                project_id: project_id.to_owned(),
            })?;
        Ok(context.handles.clone())
    }

    /// 第一个已打开项目（删除类操作按 ID 找不到归属时的兜底）。
    async fn first_open_context(&self) -> Result<ProjectHandles, AppError> {
        let contexts = self.contexts.read().map_err(lock_error)?;
        let context = contexts
            .values()
            .next()
            .ok_or_else(|| WorkspaceError::NotFound {
                project_id: "<未打开的项目>".to_owned(),
            })?;
        Ok(context.handles.clone())
    }
}

/// 把项目标题清洗成安全文件名：只保留字母数字、下划线、连字符与中日韩文字。
fn sanitized(title: &str) -> String {
    let cleaned: String = title
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('_').to_owned();
    if trimmed.is_empty() {
        "study".to_owned()
    } else {
        trimmed
    }
}

fn lock_error<T>(_: std::sync::PoisonError<T>) -> AppError {
    AppError::Workspace(WorkspaceError::Storage {
        context: "项目上下文锁损坏".to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use scp_security::MemoryCredentialStore;
    use scp_workspace::Framework;

    async fn service_with_memory_store(
        dir: &tempfile::TempDir,
    ) -> (AppService, Arc<MemoryCredentialStore>) {
        let store = Arc::new(MemoryCredentialStore::new());
        let service = AppService::start_with_store(
            KernelPaths::from_root(dir.path()),
            BootOptions::default(),
            store.clone(),
        )
        .await
        .expect("启动应用服务");
        (service, store)
    }

    #[tokio::test]
    async fn health_dto_reports_ready() {
        let dir = tempfile::tempdir().expect("创建临时目录");
        let service =
            AppService::start_with(KernelPaths::from_root(dir.path()), BootOptions::default())
                .await
                .expect("启动应用服务");

        assert_eq!(service.state(), AppState::Ready);

        let health = service.health().await;
        assert_eq!(health.state, "READY");
        assert!(health.healthy);
        assert_eq!(health.overall, "OK");
        assert!(health.components.iter().any(|c| c.component == "sqlite"));
    }

    #[tokio::test]
    async fn create_open_and_list_project() {
        let app_dir = tempfile::tempdir().expect("创建应用目录");
        let project_dir = tempfile::tempdir().expect("创建项目目录");
        let (service, _) = service_with_memory_store(&app_dir).await;

        let created = service
            .create_project(
                project_dir.path().to_string_lossy().as_ref(),
                "协作学习元分析",
                "示例项目",
            )
            .await
            .expect("创建项目");

        assert_eq!(created.name, "协作学习元分析");
        assert!(!created.id.is_empty());

        // 标准目录结构与清单已生成
        assert!(
            project_dir
                .path()
                .join(".scp")
                .join("project.json")
                .is_file()
        );
        assert!(project_dir.path().join(".scp").join("project.db").is_file());
        assert!(project_dir.path().join("literature").is_dir());
        assert!(project_dir.path().join("datasets").is_dir());

        let opened = service.open_project(&created.id).await.expect("打开项目");
        assert_eq!(opened.status, ProjectState::Active.code());

        let listed = service.list_projects().await.expect("列出项目");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, created.id);
    }

    #[tokio::test]
    async fn protocol_and_study_tables_live_in_project_db() {
        let app_dir = tempfile::tempdir().expect("创建应用目录");
        let project_dir = tempfile::tempdir().expect("创建项目目录");
        let (service, _) = service_with_memory_store(&app_dir).await;

        let project = service
            .create_project(
                project_dir.path().to_string_lossy().as_ref(),
                "四表项目",
                "",
            )
            .await
            .expect("创建项目");

        let protocol = service
            .save_protocol(
                &project.id,
                ProtocolInput {
                    framework: Framework::Pico,
                    population: "学生".to_owned(),
                    intervention: "协作学习".to_owned(),
                    exposure: String::new(),
                    comparator: "传统教学".to_owned(),
                    outcome: "学业成绩".to_owned(),
                },
            )
            .await
            .expect("保存方案");
        assert_eq!(protocol.version, 1);
        assert_eq!(
            service
                .list_protocols(&project.id)
                .await
                .expect("列出")
                .len(),
            1
        );

        let record = SearchRecord {
            id: String::new(),
            project_id: project.id.clone(),
            database_name: "ERIC".to_owned(),
            query_text: "collaborative learning AND achievement".to_owned(),
            year_from: 2017,
            year_to: 2026,
            language: "en".to_owned(),
            peer_reviewed: true,
            hit_count: 120,
            searched_at: now_rfc3339(),
            source_url: String::new(),
            note: String::new(),
            updated_at: String::new(),
        };
        service
            .save_search_record(record)
            .await
            .expect("保存检索记录");
        assert_eq!(
            service
                .list_search_records(&project.id)
                .await
                .expect("列出")
                .len(),
            1
        );

        let check = service.prisma_check(&project.id).await.expect("校验");
        assert_eq!(check.hits_total, 120);
        assert!(!check.issues.is_empty(), "计数未登记时应提示不一致");

        let path = service
            .export_study_workbook(&project.id)
            .await
            .expect("导出");
        assert!(std::path::Path::new(&path).is_file(), "应生成 xlsx：{path}");
    }

    #[tokio::test]
    async fn tab_lifecycle_is_persisted_per_project() {
        let app_dir = tempfile::tempdir().expect("创建应用目录");
        let project_dir = tempfile::tempdir().expect("创建项目目录");
        let (service, _) = service_with_memory_store(&app_dir).await;

        let project = service
            .create_project(
                project_dir.path().to_string_lossy().as_ref(),
                "标签页项目",
                "",
            )
            .await
            .expect("创建项目");

        let make_tab = |page: &str, route: &str| WorkspaceTab {
            tab_id: String::new(),
            project_id: project.id.clone(),
            tab_type: page.to_owned(),
            title: page.to_owned(),
            route: route.to_owned(),
            resource_id: None,
            dirty: false,
            pinned: false,
            serialized_state: "{}".to_owned(),
            opened_at: now_rfc3339(),
            last_active_at: now_rfc3339(),
        };

        let opened = service
            .open_tab(make_tab("overview", "/p/x/overview"))
            .await
            .expect("打开标签页");
        assert!(!opened.tab_id.is_empty());

        // 同路由再次打开：复用同一标签页，不重复创建
        let again = service
            .open_tab(make_tab("overview", "/p/x/overview"))
            .await
            .expect("再次打开");
        assert_eq!(again.tab_id, opened.tab_id);
        assert_eq!(service.list_tabs(&project.id).await.expect("列出").len(), 1);

        // 不同路由：新建标签页
        service
            .open_tab(make_tab("data", "/p/x/data"))
            .await
            .expect("打开第二个标签页");
        assert_eq!(service.list_tabs(&project.id).await.expect("列出").len(), 2);

        service.close_tab(&opened.tab_id).await.expect("关闭");
        assert_eq!(service.list_tabs(&project.id).await.expect("列出").len(), 1);

        // 工作区状态（当前项目等）持久化
        service
            .set_workspace_state("active_project", &project.id)
            .await
            .expect("写入状态");
        assert_eq!(
            service
                .workspace_state("active_project")
                .await
                .expect("读取状态")
                .as_deref(),
            Some(project.id.as_str())
        );
    }

    #[tokio::test]
    async fn credentials_never_expose_secret() {
        let dir = tempfile::tempdir().expect("创建临时目录");
        let (service, _) = service_with_memory_store(&dir).await;

        assert!(!service.credential_status("openalex").expect("查询状态"));
        service
            .set_credential("openalex", "super-secret-token")
            .expect("写入凭证");
        assert!(service.credential_status("openalex").expect("查询状态"));

        service.delete_credential("openalex").expect("删除凭证");
        assert!(!service.credential_status("openalex").expect("查询状态"));
    }
}
