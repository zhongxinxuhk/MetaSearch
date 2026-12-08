// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 工作空间与项目领域模型。
//!
//! 项目 = 用户选定的本地目录（见 [`crate::layout::ProjectLayout`]）。
//! 应用级数据库里的 [`AppProject`] 只是**索引**，项目本体是目录 + `project.json`
//! + `.scp/project.db`。

use std::fmt;

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use ulid::Ulid;

/// ULID 强类型标识。
macro_rules! define_id {
    ($name:ident, $label:literal) => {
        #[doc = concat!($label, "（ULID 字符串）。")]
        #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            /// 生成新标识。
            #[must_use]
            pub fn new() -> Self {
                Self(Ulid::new().to_string())
            }

            /// 从已校验的字符串还原（用于读库）。
            #[must_use]
            pub const fn from_string(value: String) -> Self {
                Self(value)
            }

            /// 字符串视图。
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }
    };
}

define_id!(ProtocolId, "研究方案标识");

/// 研究方案框架。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Framework {
    /// Population / Intervention / Comparator / Outcome。
    Pico,
    /// Population / Exposure / Comparator / Outcome。
    Peco,
}

impl Framework {
    /// 稳定编码。
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Pico => "PICO",
            Self::Peco => "PECO",
        }
    }
}

impl fmt::Display for Framework {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// 研究方案版本。修改必升版本，历史版本只读。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolVersion {
    /// 方案标识。
    pub id: ProtocolId,
    /// 所属项目。
    pub project_id: String,
    /// 版本号，从 1 起。
    pub version: u32,
    /// 框架。
    pub framework: Framework,
    /// 人群。
    pub population: String,
    /// 干预（PICO 专用）。
    pub intervention: String,
    /// 暴露（PECO 专用）。
    pub exposure: String,
    /// 对照。
    pub comparator: String,
    /// 结局。
    pub outcome: String,
    /// 创建时间。
    pub created_at: String,
}

/// 新建研究方案输入。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProtocolInput {
    /// 研究框架。
    pub framework: Framework,
    /// 人群。
    pub population: String,
    /// 干预（PICO）。
    pub intervention: String,
    /// 暴露（PECO）。
    pub exposure: String,
    /// 对照。
    pub comparator: String,
    /// 结局。
    pub outcome: String,
}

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
    fn protocol_ids_are_ulids() {
        let id = ProtocolId::new();
        assert_eq!(id.as_str().len(), 26);
        assert_ne!(id, ProtocolId::new());
    }

    #[test]
    fn framework_codes() {
        assert_eq!(Framework::Pico.code(), "PICO");
        assert_eq!(Framework::Peco.code(), "PECO");
        let json = serde_json::to_string(&Framework::Pico).expect("序列化框架");
        assert_eq!(json, "\"PICO\"");
    }
}
