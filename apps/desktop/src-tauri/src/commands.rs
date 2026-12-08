// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 桌面端命令（Tauri Commands）。
//!
//! 铁律（AGENTS.md 5.2 D-05）：命令层只做三件事——取状态、调应用服务、转 DTO。
//! 不写业务规则、不碰 SQL、不做统计。超过 10 行的命令说明逻辑放错层了。
//!
//! 命名规范（架构文档 17.1）：`<域>_<动作>`。当前只有系统域，M1 起扩展
//! `project_*`、`search_*`、`task_*` 等。
//!
//! 注：这里刻意不定义 `ServiceState` 类型别名——Tauri 的命令宏按字面类型识别
//! `State<'_, T>`，用别名会导致参数被当成普通请求体反序列化而编译失败。

use std::sync::Arc;

use scp_application::dto::task::TaskDTO;
use scp_application::{
    AppService, EffectData, HealthDTO, PrismaCheckDTO, ProjectDTO, ProtocolDTO, ProtocolInput,
    ScreeningCount, SearchRecord, StudyArticle, WorkspaceTab,
};
use tauri::State;

/// 健康检查。
///
/// 返回内核自检结果（版本、生命周期状态、各组件级别）。
/// 前端启动时调用一次，用于在侧边栏显示内核状态。
#[tauri::command]
pub async fn system_health(service: State<'_, Arc<AppService>>) -> Result<HealthDTO, String> {
    Ok(service.inner().health().await)
}

/// 当前生命周期状态编码，如 `READY`。
///
/// 单独提供而不是塞进健康检查：前端会频繁用它决定交互是否可用，
/// 不该为了一个枚举值去跑一次全量健康检查。
#[tauri::command]
pub fn system_lifecycle_state(service: State<'_, Arc<AppService>>) -> String {
    service.inner().state().code().to_owned()
}

/// 凭证是否已配置。
///
/// 只返回布尔值，**明文永不跨 IPC**（AGENTS.md 第 11 章）。
#[tauri::command]
pub fn credential_status(
    service: State<'_, Arc<AppService>>,
    account: String,
) -> Result<bool, String> {
    service
        .inner()
        .credential_status(&account)
        .map_err(|e| e.to_string())
}

/// 写入或覆盖凭证。
///
/// 明文只在这一次调用中存在；前端输入框应在成功后立即清空。
#[tauri::command]
pub fn credential_set(
    service: State<'_, Arc<AppService>>,
    account: String,
    secret: String,
) -> Result<(), String> {
    service
        .inner()
        .set_credential(&account, &secret)
        .map_err(|e| e.to_string())
}

/// 删除凭证（幂等）。
#[tauri::command]
pub fn credential_delete(
    service: State<'_, Arc<AppService>>,
    account: String,
) -> Result<(), String> {
    service
        .inner()
        .delete_credential(&account)
        .map_err(|e| e.to_string())
}

/// 全部任务快照。断线重连后用它补齐状态，不依赖瞬时事件。
#[tauri::command]
pub fn task_list(service: State<'_, Arc<AppService>>) -> Vec<TaskDTO> {
    service.inner().tasks()
}

/// 单个任务快照。
#[tauri::command]
pub fn task_get(service: State<'_, Arc<AppService>>, task_id: String) -> Option<TaskDTO> {
    service.inner().task(&task_id)
}

/// 取消任务。
#[tauri::command]
pub fn task_cancel(service: State<'_, Arc<AppService>>, task_id: String) -> Result<(), String> {
    service
        .inner()
        .cancel_task(&task_id)
        .map_err(|e| e.to_string())
}

/// 在指定目录创建项目：标准目录结构 + project.json + 项目库。
#[tauri::command]
pub async fn project_create(
    service: State<'_, Arc<AppService>>,
    root_path: String,
    name: String,
    description: String,
) -> Result<ProjectDTO, String> {
    service
        .inner()
        .create_project(&root_path, &name, &description)
        .await
        .map_err(|e| e.to_string())
}

/// 打开项目：校验清单、抢锁、开库。
#[tauri::command]
pub async fn project_open(
    service: State<'_, Arc<AppService>>,
    id: String,
) -> Result<ProjectDTO, String> {
    service
        .inner()
        .open_project(&id)
        .await
        .map_err(|e| e.to_string())
}

/// 关闭项目：释放锁与项目级资源。
#[tauri::command]
pub async fn project_close(service: State<'_, Arc<AppService>>, id: String) -> Result<(), String> {
    service
        .inner()
        .close_project(&id)
        .await
        .map_err(|e| e.to_string())
}

/// 列出全部项目索引。
#[tauri::command]
pub async fn project_list(service: State<'_, Arc<AppService>>) -> Result<Vec<ProjectDTO>, String> {
    service
        .inner()
        .list_projects()
        .await
        .map_err(|e| e.to_string())
}

/// 重命名项目（不改项目 ID）。
#[tauri::command]
pub async fn project_rename(
    service: State<'_, Arc<AppService>>,
    id: String,
    name: String,
) -> Result<ProjectDTO, String> {
    service
        .inner()
        .rename_project(&id, &name)
        .await
        .map_err(|e| e.to_string())
}

/// 从索引移除项目（不删除用户目录）。
#[tauri::command]
pub async fn project_forget(service: State<'_, Arc<AppService>>, id: String) -> Result<(), String> {
    service
        .inner()
        .forget_project(&id)
        .await
        .map_err(|e| e.to_string())
}

/// 列出项目的研究方案版本。
#[tauri::command]
pub async fn protocol_list(
    service: State<'_, Arc<AppService>>,
    project_id: String,
) -> Result<Vec<ProtocolDTO>, String> {
    service
        .inner()
        .list_protocols(&project_id)
        .await
        .map_err(|e| e.to_string())
}

/// 新增研究方案版本。
#[tauri::command]
pub async fn protocol_save(
    service: State<'_, Arc<AppService>>,
    project_id: String,
    input: ProtocolInput,
) -> Result<ProtocolDTO, String> {
    service
        .inner()
        .save_protocol(&project_id, input)
        .await
        .map_err(|e| e.to_string())
}

// ---- 四表 CRUD ----

/// 列出检索记录。
#[tauri::command]
pub async fn study_list_search_records(
    service: State<'_, Arc<AppService>>,
    project_id: String,
) -> Result<Vec<SearchRecord>, String> {
    service
        .inner()
        .list_search_records(&project_id)
        .await
        .map_err(|e| e.to_string())
}

/// 新增或更新检索记录。
#[tauri::command]
pub async fn study_save_search_record(
    service: State<'_, Arc<AppService>>,
    row: SearchRecord,
) -> Result<SearchRecord, String> {
    service
        .inner()
        .save_search_record(row)
        .await
        .map_err(|e| e.to_string())
}

/// 删除检索记录。
#[tauri::command]
pub async fn study_delete_search_record(
    service: State<'_, Arc<AppService>>,
    id: String,
) -> Result<(), String> {
    service
        .inner()
        .delete_search_record(&id)
        .await
        .map_err(|e| e.to_string())
}

/// 列出 PRISMA 计数。
#[tauri::command]
pub async fn study_list_screening_counts(
    service: State<'_, Arc<AppService>>,
    project_id: String,
) -> Result<Vec<ScreeningCount>, String> {
    service
        .inner()
        .list_screening_counts(&project_id)
        .await
        .map_err(|e| e.to_string())
}

/// 新增或更新计数。
#[tauri::command]
pub async fn study_save_screening_count(
    service: State<'_, Arc<AppService>>,
    row: ScreeningCount,
) -> Result<ScreeningCount, String> {
    service
        .inner()
        .save_screening_count(row)
        .await
        .map_err(|e| e.to_string())
}

/// 删除计数。
#[tauri::command]
pub async fn study_delete_screening_count(
    service: State<'_, Arc<AppService>>,
    id: String,
) -> Result<(), String> {
    service
        .inner()
        .delete_screening_count(&id)
        .await
        .map_err(|e| e.to_string())
}

/// 列出纳入文献。
#[tauri::command]
pub async fn study_list_articles(
    service: State<'_, Arc<AppService>>,
    project_id: String,
) -> Result<Vec<StudyArticle>, String> {
    service
        .inner()
        .list_articles(&project_id)
        .await
        .map_err(|e| e.to_string())
}

/// 新增或更新纳入文献。
#[tauri::command]
pub async fn study_save_article(
    service: State<'_, Arc<AppService>>,
    row: StudyArticle,
) -> Result<StudyArticle, String> {
    service
        .inner()
        .save_article(row)
        .await
        .map_err(|e| e.to_string())
}

/// 删除纳入文献（级联删除效应数据）。
#[tauri::command]
pub async fn study_delete_article(
    service: State<'_, Arc<AppService>>,
    id: String,
) -> Result<(), String> {
    service
        .inner()
        .delete_article(&id)
        .await
        .map_err(|e| e.to_string())
}

/// 列出效应数据。
#[tauri::command]
pub async fn study_list_effect_data(
    service: State<'_, Arc<AppService>>,
    project_id: String,
) -> Result<Vec<EffectData>, String> {
    service
        .inner()
        .list_effect_data(&project_id)
        .await
        .map_err(|e| e.to_string())
}

/// 新增或更新效应数据。
#[tauri::command]
pub async fn study_save_effect_data(
    service: State<'_, Arc<AppService>>,
    row: EffectData,
) -> Result<EffectData, String> {
    service
        .inner()
        .save_effect_data(row)
        .await
        .map_err(|e| e.to_string())
}

/// 删除效应数据。
#[tauri::command]
pub async fn study_delete_effect_data(
    service: State<'_, Arc<AppService>>,
    id: String,
) -> Result<(), String> {
    service
        .inner()
        .delete_effect_data(&id)
        .await
        .map_err(|e| e.to_string())
}

/// PRISMA 计数一致性校验。
#[tauri::command]
pub async fn study_prisma_check(
    service: State<'_, Arc<AppService>>,
    project_id: String,
) -> Result<PrismaCheckDTO, String> {
    service
        .inner()
        .prisma_check(&project_id)
        .await
        .map_err(|e| e.to_string())
}

/// 导出四表为 xlsx，返回写出路径。
#[tauri::command]
pub async fn study_export_xlsx(
    service: State<'_, Arc<AppService>>,
    project_id: String,
) -> Result<String, String> {
    service
        .inner()
        .export_study_workbook(&project_id)
        .await
        .map_err(|e| e.to_string())
}

/// 列出项目的标签页。
#[tauri::command]
pub async fn workspace_tabs(
    service: State<'_, Arc<AppService>>,
    project_id: String,
) -> Result<Vec<WorkspaceTab>, String> {
    service
        .inner()
        .list_tabs(&project_id)
        .await
        .map_err(|e| e.to_string())
}

/// 打开（或复用）一个标签页。
#[tauri::command]
pub async fn workspace_tab_open(
    service: State<'_, Arc<AppService>>,
    tab: WorkspaceTab,
) -> Result<WorkspaceTab, String> {
    service
        .inner()
        .open_tab(tab)
        .await
        .map_err(|e| e.to_string())
}

/// 关闭标签页。
#[tauri::command]
pub async fn workspace_tab_close(
    service: State<'_, Arc<AppService>>,
    tab_id: String,
) -> Result<(), String> {
    service
        .inner()
        .close_tab(&tab_id)
        .await
        .map_err(|e| e.to_string())
}

/// 更新标签页最近激活时间。
#[tauri::command]
pub async fn workspace_tab_touch(
    service: State<'_, Arc<AppService>>,
    tab_id: String,
) -> Result<(), String> {
    service
        .inner()
        .touch_tab(&tab_id)
        .await
        .map_err(|e| e.to_string())
}

/// 读取工作区状态。
#[tauri::command]
pub async fn workspace_state_get(
    service: State<'_, Arc<AppService>>,
    key: String,
) -> Result<Option<String>, String> {
    service
        .inner()
        .workspace_state(&key)
        .await
        .map_err(|e| e.to_string())
}

/// 写入工作区状态。
#[tauri::command]
pub async fn workspace_state_set(
    service: State<'_, Arc<AppService>>,
    key: String,
    value: String,
) -> Result<(), String> {
    service
        .inner()
        .set_workspace_state(&key, &value)
        .await
        .map_err(|e| e.to_string())
}
