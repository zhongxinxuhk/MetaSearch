// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 图表协议错误。
//!
//! 每条错误都指向具体的槽位、样式键或格式，便于模板作者定位问题。

use thiserror::Error;

/// 模板与实例校验错误。
#[derive(Debug, Error)]
pub enum SpecError {
    /// 模板标识为空。
    #[error("模板 template_id 不能为空")]
    EmptyTemplateId,

    /// 模板未声明任何数据槽位。
    #[error("模板 data_slots 不能为空：模板必须声明需要哪些数据")]
    NoDataSlots,

    /// 槽位名重复。
    #[error("数据槽位重复声明：{slot}")]
    DuplicateSlot {
        /// 槽位名。
        slot: String,
    },

    /// 样式参数重复。
    #[error("样式参数重复声明：{key}")]
    DuplicateStyleParam {
        /// 样式键。
        key: String,
    },

    /// 导出预设为空。
    #[error("模板 export_presets 不能为空")]
    NoExportPresets,

    /// 协议版本不兼容。
    #[error("chart schema 版本不兼容：实例为 {found}，宿主支持 {expected}")]
    SchemaVersionMismatch {
        /// 实例声明的版本。
        found: String,
        /// 宿主支持的版本。
        expected: String,
    },

    /// 实例引用了不存在的模板。
    #[error("模板不匹配：实例 template_id={spec}，模板 template_id={template}")]
    TemplateIdMismatch {
        /// 实例中的模板标识。
        spec: String,
        /// 模板声明的标识。
        template: String,
    },

    /// 实例与模板版本不一致。
    #[error("模板版本不匹配：实例 {spec}，模板 {template}（图表必须绑定确切版本以保证可复现）")]
    TemplateVersionMismatch {
        /// 实例中的版本。
        spec: String,
        /// 模板版本。
        template: String,
    },

    /// 缺少必填槽位绑定。
    #[error("缺少必填数据槽位绑定：{slot}")]
    MissingRequiredSlot {
        /// 槽位名。
        slot: String,
    },

    /// 绑定了模板未声明的槽位。
    #[error("绑定了模板未声明的槽位：{slot}")]
    UnknownSlot {
        /// 槽位名。
        slot: String,
    },

    /// 同一槽位被重复绑定。
    #[error("槽位被重复绑定：{slot}")]
    DuplicateBinding {
        /// 槽位名。
        slot: String,
    },

    /// 绑定的来源字段为空。
    #[error("槽位 {slot} 的数据来源不完整：analysis_run_id 与 field 都不能为空")]
    EmptySlotSource {
        /// 槽位名。
        slot: String,
    },

    /// 样式键未在模板中声明。
    #[error("样式键未在模板中声明：{key}（模板声明的键：{allowed}）")]
    UnknownStyleKey {
        /// 样式键。
        key: String,
        /// 模板允许的键，逗号分隔。
        allowed: String,
    },

    /// 样式值类型与声明不符。
    #[error("样式 {key} 类型不符：模板声明 {expected}，实际 {found}")]
    StyleTypeMismatch {
        /// 样式键。
        key: String,
        /// 声明类型。
        expected: &'static str,
        /// 实际类型。
        found: &'static str,
    },

    /// 导出预设不存在。
    #[error("导出预设不存在：{preset}")]
    UnknownExportPreset {
        /// 预设名。
        preset: String,
    },

    /// 导出格式不被预设支持。
    #[error("导出格式 {format} 不被预设 {preset} 支持")]
    ExportFormatNotAllowed {
        /// 格式。
        format: String,
        /// 预设名。
        preset: String,
    },

    /// 缺少来源信息。
    #[error("缺少 provenance：图表必须带 analysis_run_id 与 input_snapshot_id 才能进入导出")]
    MissingProvenance,
}
