// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! manifest 校验错误。
//!
//! 错误信息要能直接告诉插件作者"改哪个字段"，因此每条都带字段名与非法值。
//! 但不携带文件绝对路径（宿主侧再补上下文），避免日志泄漏用户目录结构。

use thiserror::Error;

/// manifest 解码与静态校验错误。
#[derive(Debug, Error)]
pub enum ManifestError {
    /// 插件 id 不符合命名规则。
    #[error("插件 id 非法：{value}（要求 2-5 段小写点分，每段仅含 a-z0-9-）")]
    InvalidId {
        /// 原始值。
        value: String,
    },

    /// 必填字段为空。
    #[error("字段为空：{field}")]
    EmptyField {
        /// 字段名。
        field: &'static str,
    },

    /// 字段超长。
    #[error("字段过长：{field}（{len} 字符，上限 {max}）")]
    FieldTooLong {
        /// 字段名。
        field: &'static str,
        /// 实际长度。
        len: usize,
        /// 允许上限。
        max: usize,
    },

    /// 主页不是 http(s) URL。
    #[error("homepage 必须是 http(s) URL：{value}")]
    InvalidHomepage {
        /// 原始值。
        value: String,
    },

    /// 版本号格式非法。
    #[error("版本号格式非法：{value}（要求 major.minor.patch）")]
    InvalidVersion {
        /// 原始值。
        value: String,
    },

    /// 宿主 API 版本不兼容。
    #[error("host API 版本不兼容：插件要求 {required}，宿主提供 {host}")]
    ApiVersionMismatch {
        /// 插件声明的版本。
        required: u16,
        /// 宿主提供的版本。
        host: u16,
    },

    /// 运行载体与插件类型不匹配。
    #[error("运行载体 {runtime} 不适用于插件类型 {kind}")]
    RuntimeKindMismatch {
        /// 插件类型编码。
        kind: &'static str,
        /// 运行载体编码。
        runtime: &'static str,
    },

    /// 权限重复。
    #[error("权限重复声明：{permission}")]
    DuplicatePermission {
        /// 权限编码。
        permission: String,
    },

    /// 能力名重复。
    #[error("能力名重复声明：{capability}")]
    DuplicateCapability {
        /// 能力名。
        capability: String,
    },

    /// 能力名不符合 snake_case。
    #[error("能力名非法：{value}（要求 snake_case，字母开头）")]
    InvalidCapability {
        /// 原始值。
        value: String,
    },

    /// 平台列表为空。
    #[error("platforms 不能为空：至少声明一个目标平台")]
    NoPlatforms,

    /// WASM 插件缺少入口。
    #[error("WASM 插件必须声明 entry.wasm")]
    MissingWasmEntry,

    /// Sidecar 插件缺少入口。
    #[error("Sidecar 插件必须声明 entry.sidecar")]
    MissingSidecarEntry,

    /// 进程内插件声明了入口。
    #[error("进程内插件不允许声明 entry（由内核直接提供实现）")]
    UnexpectedEntry,

    /// JSON 解码失败。
    #[error("manifest 解析失败：{0}")]
    Decode(#[from] serde_json::Error),
}
