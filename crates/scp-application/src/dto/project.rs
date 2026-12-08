// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 项目相关 DTO。
//!
//! 项目 = 用户选定的本地目录。这里暴露的是**索引行**（应用库）与研究方案，
//! 项目本体（清单、目录结构、数据库）由内核与应用服务管理。

use scp_workspace::AppProject;

/// 项目索引 DTO。
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ProjectDTO {
    /// 项目标识（UUID v4）。
    pub id: String,
    /// 项目根目录。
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

impl From<&AppProject> for ProjectDTO {
    fn from(project: &AppProject) -> Self {
        Self {
            id: project.id.clone(),
            root_path: project.root_path.clone(),
            name: project.name.clone(),
            description: project.description.clone(),
            schema_version: project.schema_version,
            created_at: project.created_at.clone(),
            updated_at: project.updated_at.clone(),
            last_opened_at: project.last_opened_at.clone(),
            status: project.status.clone(),
        }
    }
}
