// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 健康检查数据结构。
//!
//! 覆盖范围见架构文档：SQLite 可读写、文件库可用、插件加载状态、驱动状态、
//! 更新服务可达、磁盘空间、schema 版本、最近备份状态。M0 只实现 SQLite 与
//! 应用目录两项，其余随里程碑补齐。

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

/// 单个组件的健康级别。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum HealthLevel {
    /// 正常。
    Ok,
    /// 可用但降级（重试中、限流、解析质量低等）。
    Degraded,
    /// 不可用，阻断核心流程。
    Failed,
}

impl HealthLevel {
    /// 稳定编码，用于日志与前端展示。
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Ok => "OK",
            Self::Degraded => "DEGRADED",
            Self::Failed => "FAILED",
        }
    }
}

/// 单个组件的健康结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentHealth {
    /// 组件名，如 `sqlite`、`app_dirs`。
    pub component: String,
    /// 健康级别。
    pub level: HealthLevel,
    /// 诊断信息。**不得**包含凭证或全文内容。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

impl ComponentHealth {
    /// 正常。
    #[must_use]
    pub fn ok(component: impl Into<String>) -> Self {
        Self {
            component: component.into(),
            level: HealthLevel::Ok,
            detail: None,
        }
    }

    /// 降级。
    #[must_use]
    pub fn degraded(component: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            component: component.into(),
            level: HealthLevel::Degraded,
            detail: Some(detail.into()),
        }
    }

    /// 失败。
    #[must_use]
    pub fn failed(component: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            component: component.into(),
            level: HealthLevel::Failed,
            detail: Some(detail.into()),
        }
    }
}

/// 一次完整健康检查的结果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthReport {
    /// 应用版本。
    pub app_version: String,
    /// 检查时间（UTC，RFC3339）。
    #[serde(with = "time::serde::rfc3339")]
    pub checked_at: OffsetDateTime,
    /// 各组件结果。
    pub components: Vec<ComponentHealth>,
}

impl HealthReport {
    /// 以当前时间创建空报告。
    #[must_use]
    pub fn new(app_version: impl Into<String>) -> Self {
        Self {
            app_version: app_version.into(),
            checked_at: OffsetDateTime::now_utc(),
            components: Vec::new(),
        }
    }

    /// 追加一个组件结果。
    pub fn push(&mut self, component: ComponentHealth) {
        self.components.push(component);
    }

    /// 汇总级别：任一 Failed 即 Failed；否则任一 Degraded 即 Degraded。
    #[must_use]
    pub fn overall(&self) -> HealthLevel {
        if self
            .components
            .iter()
            .any(|c| c.level == HealthLevel::Failed)
        {
            return HealthLevel::Failed;
        }
        if self
            .components
            .iter()
            .any(|c| c.level == HealthLevel::Degraded)
        {
            return HealthLevel::Degraded;
        }
        HealthLevel::Ok
    }

    /// 是否可进入工作台（无 Failed 组件）。
    #[must_use]
    pub fn is_healthy(&self) -> bool {
        self.overall() != HealthLevel::Failed
    }

    /// 检查时间的 RFC3339 字符串，供 DTO 与日志使用。
    #[must_use]
    pub fn checked_at_rfc3339(&self) -> String {
        self.checked_at.format(&Rfc3339).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overall_follows_worst_component() {
        let mut report = HealthReport::new("0.1.0");
        assert_eq!(report.overall(), HealthLevel::Ok);
        assert!(report.is_healthy());

        report.push(ComponentHealth::degraded("http", "限流中"));
        assert_eq!(report.overall(), HealthLevel::Degraded);
        assert!(report.is_healthy());

        report.push(ComponentHealth::failed("sqlite", "无法打开"));
        assert_eq!(report.overall(), HealthLevel::Failed);
        assert!(!report.is_healthy());
    }
}
