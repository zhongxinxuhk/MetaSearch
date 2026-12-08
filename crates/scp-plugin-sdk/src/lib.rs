// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 插件契约层（Plugin Contracts）。
//!
//! 职责：定义 manifest 的类型化模型、插件种类与运行载体、权限词汇、版本兼容判定，
//! 以及一个"解码 + 校验"入口。宿主（`scp-plugin-host`）与四类插件共用本 crate。
//!
//! 边界：
//! - 只做**契约与静态校验**，不做文件扫描、签名验签、加载、批准；
//! - 不依赖任何基础设施（数据库、网络、Tauri）；
//! - 不解析业务数据，不认识 `ChartSpec`（那属于 `scp-viz-schema`）。
//!
//! 设计取向：**未知字段直接拒绝**（`deny_unknown_fields`），而不是静默忽略。
//! 静默忽略会让作者的拼写错误变成"配置了但没生效"的不可诊断问题。

pub mod error;
pub mod kind;
pub mod manifest;
pub mod permission;
pub mod version;

pub use error::ManifestError;
pub use kind::{Platform, PluginKind, PluginRuntime};
pub use manifest::{
    DriverKind, DriverSpec, EntryPoint, PluginManifest, SignatureAlgorithm, SignatureInfo,
};
pub use permission::Permission;
pub use version::{ApiVersion, HOST_API_VERSION, PluginVersion};
