// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 图表协议层（Chart Contracts）。
//!
//! 职责：定义"模板"与"实例"两种结构及其校验规则：
//! - [`ChartTemplateManifest`]：模板声明需要什么数据、暴露哪些样式、支持哪些导出预设；
//! - [`ChartSpec`]：一次具体图表的实例，绑定某次分析的字段、指定样式与导出参数。
//!
//! 边界：
//! - 只定义**结构与校验**，不含任何绘制逻辑（渲染在 `scp-chart-templates` 与前端）；
//! - **不内联数据**：`ChartSpec` 只记录"取哪次运行的哪个字段"，数据按 `analysis_run_id` 取回；
//! - 不依赖数据库、网络、UI。
//!
//! 设计取舍：
//! 1. 模板与实例分离，新增图型只需新增模板，不必发版内核；
//! 2. 未知样式键直接报错，不静默忽略——否则"调了样式没生效"无法诊断；
//! 3. `schema_version` 独立于 `app_version`，协议演进不强迫用户升级。

pub mod error;
pub mod spec;
pub mod template;

pub use error::SpecError;
pub use spec::{
    CHART_SCHEMA_VERSION, ChartSpec, ExportConfig, ExportFormat, Provenance, SlotBinding,
    SlotSource, Theme,
};
pub use template::{
    ChartKind, ChartTemplateManifest, DataSlot, ExportPreset, RendererKind, StyleParam, StyleValue,
    ValueKind,
};
