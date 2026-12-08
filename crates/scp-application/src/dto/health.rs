// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 健康检查 DTO。字段与前端 TS 类型一一对应，**前端类型由此生成，禁止手抄**。

use scp_observability::health::HealthReport;
use serde::{Deserialize, Serialize};

/// 单个组件的健康 DTO。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentDTO {
    /// 组件名。
    pub component: String,
    /// 级别编码：`OK` / `DEGRADED` / `FAILED`。
    pub level: String,
    /// 诊断信息（已脱敏）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// 健康检查 DTO。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthDTO {
    /// 应用版本。
    pub app_version: String,
    /// 生命周期状态编码。
    pub state: String,
    /// 是否可进入工作台。
    pub healthy: bool,
    /// 汇总级别编码。
    pub overall: String,
    /// 检查时间（UTC，RFC3339 字符串）。
    pub checked_at: String,
    /// 各组件结果。
    pub components: Vec<ComponentDTO>,
}

impl HealthDTO {
    /// 由领域健康报告 + 生命周期状态构造 DTO。
    ///
    /// `checked_at` 转成字符串而非结构化时间：跨语言边界上字符串最稳定，
    /// 前端按 RFC3339 解析即可。
    #[must_use]
    pub fn from_report(report: &HealthReport, lifecycle_state: &str) -> Self {
        Self {
            app_version: report.app_version.clone(),
            state: lifecycle_state.to_owned(),
            healthy: report.is_healthy(),
            overall: report.overall().code().to_owned(),
            checked_at: report.checked_at_rfc3339(),
            components: report
                .components
                .iter()
                .map(|c| ComponentDTO {
                    component: c.component.clone(),
                    level: c.level.code().to_owned(),
                    detail: c.detail.clone(),
                })
                .collect(),
        }
    }
}
