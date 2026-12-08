// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 项目清单 `project.json`。
//!
//! 依据 `docs/实施文档.md` 第 6 节。项目清单是「这个目录是不是一个项目、
//! 它是什么项目」的**唯一权威**；应用级数据库里的 `app_projects` 只是索引，
//! 可以重建，���个清单不能丢。

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::WorkspaceError;

/// 清单字段缺失或结构不对。
fn parse_error(reason: &str) -> WorkspaceError {
    WorkspaceError::Storage {
        context: format!("项目清单解析失败：{reason}"),
    }
}

/// 项目清单。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectManifest {
    /// 清单结构版本（不是项目数据库 schema 版本）。
    pub schema_version: u32,
    /// 项目唯一标识（UUID v4）。改名不改 ID。
    pub project_id: String,
    /// 项目名称。
    pub project_name: String,
    /// 项目描述。
    pub description: String,
    /// 创建时间（RFC3339）。
    pub created_at: String,
    /// 更新时间（RFC3339）。
    pub updated_at: String,
    /// 写入清单的应用标识。
    pub application: String,
    /// 写入清单的应用版本。
    pub application_version: String,
    /// 项目数据库相对路径。
    pub database: String,
}

impl ProjectManifest {
    /// 当前清单结构版本。
    pub const SCHEMA_VERSION: u32 = 1;

    /// 应用标识。
    pub const APPLICATION: &'static str = "SCP";

    /// 新建清单。
    #[must_use]
    pub fn new(project_name: &str, description: &str) -> Self {
        let now = crate::model::now_rfc3339();
        Self {
            schema_version: Self::SCHEMA_VERSION,
            project_id: uuid::Uuid::new_v4().to_string(),
            project_name: project_name.to_owned(),
            description: description.to_owned(),
            created_at: now.clone(),
            updated_at: now,
            application: Self::APPLICATION.to_owned(),
            application_version: env!("CARGO_PKG_VERSION").to_owned(),
            database: ".scp/project.db".to_owned(),
        }
    }

    /// 读取清单。
    pub fn read(path: &Path) -> Result<Self, WorkspaceError> {
        let text = std::fs::read_to_string(path).map_err(|err| WorkspaceError::Storage {
            context: format!("读取项目清单失败：{err}"),
        })?;
        serde_json::from_str(&text).map_err(|err| parse_error(&err.to_string()))
    }

    /// 写出清单（原子替换：先写临时文件再改名）。
    pub fn write(&self, path: &Path) -> Result<(), WorkspaceError> {
        let text = serde_json::to_string_pretty(self).map_err(|err| WorkspaceError::Storage {
            context: format!("序列化项目清单失败：{err}"),
        })?;
        let temp = path.with_extension("json.tmp");
        std::fs::write(&temp, text).map_err(|err| WorkspaceError::Storage {
            context: format!("写入项目清单失败：{err}"),
        })?;
        std::fs::rename(&temp, path).map_err(|err| WorkspaceError::Storage {
            context: format!("替换项目清单失败：{err}"),
        })
    }

    /// 清单是否需要迁移（结构版本高于当前实现）。
    #[must_use]
    pub fn needs_migration(&self) -> bool {
        self.schema_version > Self::SCHEMA_VERSION
    }

    /// 清单是否由更高版本写入（本版本无法识别）。
    #[must_use]
    pub fn is_newer_than_supported(&self) -> bool {
        self.schema_version > Self::SCHEMA_VERSION
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_write_and_read() {
        let dir = tempfile::tempdir().expect("创建临时目录");
        let path = dir.path().join("project.json");
        let manifest = ProjectManifest::new("协作学习元分析", "示例项目");
        manifest.write(&path).expect("写出清单");

        let loaded = ProjectManifest::read(&path).expect("读取清单");
        assert_eq!(loaded.project_id, manifest.project_id);
        assert_eq!(loaded.project_name, "协作学习元分析");
        assert_eq!(loaded.application, "SCP");
        assert_eq!(loaded.database, ".scp/project.db");
        assert!(!loaded.needs_migration());
    }

    #[test]
    fn newer_schema_is_flagged() {
        let mut manifest = ProjectManifest::new("x", "");
        manifest.schema_version = ProjectManifest::SCHEMA_VERSION + 1;
        assert!(manifest.is_newer_than_supported());
    }
}
