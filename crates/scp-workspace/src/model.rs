// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 工作空间与项目领域模型。
//!
//! 项目 = 用户选定的本地目录（见 [`crate::layout::ProjectLayout`]）。
//! 应用级数据库里的 [`AppProject`] 只是**索引**，项目本体是目录 + `project.json`
//! + `.scp/project.db`。

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use ulid::Ulid;

/// 应用级项目索引行。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppProject {
    /// 项目标识（UUID v4，来自 `project.json`）。
    pub id: String,
    /// 项目根目录（绝对路径）。
    pub root_path: String,
    /// 项目名称。
    pub name: String,
    /// 项目描述。
    pub description: String,
    /// 项目数据库 schema 版本。
    pub schema_version: i64,
    /// 创建时间。
    pub created_at: String,
    /// 更新时间。
    pub updated_at: String,
    /// 最近打开时间。
    pub last_opened_at: Option<String>,
    /// 项目状态编码。
    pub status: String,
}

/// 工作区标签页。
///
/// 字段集与实施文档 4.4 一致：标签页保存**页面实例**及其工作状态，
/// 与「路由负责定位资源」严格分开——路由变了不改变标签页身份。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceTab {
    /// 标签页标识（ULID）。
    pub tab_id: String,
    /// 所属项目。
    pub project_id: String,
    /// 标签页类型，如 `overview`、`data`。
    pub tab_type: String,
    /// 显示标题。
    pub title: String,
    /// 页面路由。
    pub route: String,
    /// 关联资源标识（文献、分析等）。
    pub resource_id: Option<String>,
    /// 是否有未保存修改。
    pub dirty: bool,
    /// 是否固定。
    pub pinned: bool,
    /// 序列化的工作状态（JSON 字符串）。
    pub serialized_state: String,
    /// 打开时间。
    pub opened_at: String,
    /// 最近激活时间。
    pub last_active_at: String,
}

/// 标签页状态（实施文档 7.3）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TabState {
    /// 已创建。
    Created,
    /// 加载中。
    Loading,
    /// 就绪。
    Ready,
    /// 有未保存修改。
    Dirty,
    /// 保存中。
    Saving,
    /// 关闭中。
    Closing,
    /// 已关闭。
    Closed,
    /// 加载失败。
    LoadFailed,
    /// 保存失败。
    SaveFailed,
    /// 关联资源缺失。
    ResourceMissing,
}

impl TabState {
    /// 全部状态。
    pub const ALL: [Self; 10] = [
        Self::Created,
        Self::Loading,
        Self::Ready,
        Self::Dirty,
        Self::Saving,
        Self::Closing,
        Self::Closed,
        Self::LoadFailed,
        Self::SaveFailed,
        Self::ResourceMissing,
    ];

    /// 稳定编码。
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Created => "CREATED",
            Self::Loading => "LOADING",
            Self::Ready => "READY",
            Self::Dirty => "DIRTY",
            Self::Saving => "SAVING",
            Self::Closing => "CLOSING",
            Self::Closed => "CLOSED",
            Self::LoadFailed => "LOAD_FAILED",
            Self::SaveFailed => "SAVE_FAILED",
            Self::ResourceMissing => "RESOURCE_MISSING",
        }
    }
}

/// 生成行标识（ULID）。
#[must_use]
pub fn new_row_id() -> String {
    Ulid::new().to_string()
}

/// 统一取 UTC 时间字符串；格式化失败退到固定值，不让时间戳拖垮写库。
#[must_use]
pub fn now_rfc3339() -> String {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .unwrap_or_else(|_| "1970-01-01T00:00:00Z".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_ids_are_ulids() {
        let id = new_row_id();
        assert_eq!(id.len(), 26);
        assert_ne!(id, new_row_id());
    }
}
