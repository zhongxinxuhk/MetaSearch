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
