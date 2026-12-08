// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 图表模板声明。
//!
//! 模板回答三个问题：**需要什么数据**（`data_slots`）、**用户能调什么**（`style_params`）、
//! **能导出成什么**（`export_presets`）。模板本身不含数据，也不含绘制代码。

use std::collections::BTreeSet;

use scp_plugin_sdk::PluginVersion;
use serde::{Deserialize, Serialize};

use crate::error::SpecError;
use crate::spec::ExportFormat;

/// 图表类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ChartKind {
    /// 森林图。
    Forest,
    /// 漏斗图。
    Funnel,
    /// PRISMA 流程图。
    Prisma,
    /// 散点图。
    Scatter,
    /// 柱状图。
    Bar,
    /// 热力图。
    Heatmap,
    /// 自定义图型（依赖 WASM 渲染器）。
    Custom,
}

/// 渲染通道。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RendererKind {
    /// 内置 ECharts 通道：交互探索。
    #[serde(rename = "builtin:echarts")]
    BuiltinEcharts,
    /// 内置 D3 通道：结构化科研图。
    #[serde(rename = "builtin:d3")]
    BuiltinD3,
    /// 内置纯 SVG 通道：服务端直出。
    #[serde(rename = "builtin:svg")]
    BuiltinSvg,
    /// 模板自带的 WASM 渲染器。
    #[serde(rename = "wasm")]
    Wasm,
}

impl RendererKind {
    /// 稳定编码。
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::BuiltinEcharts => "builtin:echarts",
            Self::BuiltinD3 => "builtin:d3",
            Self::BuiltinSvg => "builtin:svg",
            Self::Wasm => "wasm",
        }
    }

    /// 是否需要插件权限 `chart.render`。
    #[must_use]
    pub const fn requires_render_permission(&self) -> bool {
        matches!(self, Self::Wasm)
    }
}

/// 值类型。用于槽位声明与样式参数声明。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValueKind {
    /// 整数。
    Integer,
    /// 浮点数。
    Number,
    /// 文本。
    Text,
    /// 布尔。
    Bool,
    /// 文本数组。
    TextList,
}

impl ValueKind {
    /// 稳定名称，用于错误信息。
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Integer => "integer",
            Self::Number => "number",
            Self::Text => "text",
            Self::Bool => "bool",
            Self::TextList => "text_list",
        }
    }
}

/// 样式值。样式参数是用户可自由调节的少量标量，因此保留类型而不是裸字符串。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum StyleValue {
    /// 整数。
    Integer(i64),
    /// 浮点数。
    Number(f64),
    /// 文本。
    Text(String),
    /// 布尔。
    Bool(bool),
    /// 文本数组。
    TextList(Vec<String>),
}

impl StyleValue {
    /// 实际值类型。
    #[must_use]
    pub const fn kind(&self) -> ValueKind {
        match self {
            Self::Integer(_) => ValueKind::Integer,
            Self::Number(_) => ValueKind::Number,
            Self::Text(_) => ValueKind::Text,
            Self::Bool(_) => ValueKind::Bool,
            Self::TextList(_) => ValueKind::TextList,
        }
    }

    /// 类型是否匹配声明。
    ///
    /// 整数与浮点互通：模板声明 `number` 时允许传 `12`，声明 `integer` 时不允许传 `12.5`。
    #[must_use]
    pub fn fits(&self, expected: ValueKind) -> bool {
        matches!(
            (self, expected),
            (Self::Integer(_), ValueKind::Number | ValueKind::Integer)
                | (Self::Number(_), ValueKind::Number)
                | (Self::Text(_), ValueKind::Text)
                | (Self::Bool(_), ValueKind::Bool)
                | (Self::TextList(_), ValueKind::TextList)
        )
    }
}

/// 数据槽位声明：模板告诉宿主"我需要什么数据"。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DataSlot {
    /// 槽位名，如 `studies`、`effect`、`ci_low`。
    pub name: String,
    /// 值类型。
    pub kind: ValueKind,
    /// 是否必填。
    #[serde(default)]
    pub required: bool,
    /// 说明。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// 可调样式参数。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StyleParam {
    /// 样式键，如 `font_size`、`show_weights`。
    pub key: String,
    /// 值类型。
    pub kind: ValueKind,
    /// 默认值。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<StyleValue>,
    /// 说明。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// 导出预设（期刊单栏、双栏等）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportPreset {
    /// 预设名，如 `journal-single`。
    pub name: String,
    /// 画布宽（像素 @ dpi）。
    pub width_px: u32,
    /// 画布高。
    pub height_px: u32,
    /// 目标 DPI。
    pub dpi: u32,
    /// 允许的导出格式。
    pub formats: Vec<ExportFormat>,
}

/// 图表模板声明。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChartTemplateManifest {
    /// 模板标识，如 `scp.chart.forest`。
    pub template_id: String,
    /// 模板版本。实例必须绑定确切版本。
    pub version: PluginVersion,
    /// 图型。
    pub kind: ChartKind,
    /// 渲染通道。
    pub renderer: RendererKind,
    /// 数据槽位。
    pub data_slots: Vec<DataSlot>,
    /// 可调样式。
    #[serde(default)]
    pub style_params: Vec<StyleParam>,
    /// 导出预设。
    pub export_presets: Vec<ExportPreset>,
    /// 依赖的分析能力（如 `analysis.effect_size`）。
    #[serde(default)]
    pub requires: Vec<String>,
}

impl ChartTemplateManifest {
    /// 静态校验。安装模板与加载模板时都要执行。
    pub fn validate(&self) -> Result<(), SpecError> {
        if self.template_id.trim().is_empty() {
            return Err(SpecError::EmptyTemplateId);
        }
        if self.data_slots.is_empty() {
            return Err(SpecError::NoDataSlots);
        }
        if self.export_presets.is_empty() {
            return Err(SpecError::NoExportPresets);
        }

        let mut slot_names = BTreeSet::new();
        for slot in &self.data_slots {
            if !slot_names.insert(slot.name.as_str()) {
                return Err(SpecError::DuplicateSlot {
                    slot: slot.name.clone(),
                });
            }
        }

        let mut style_keys = BTreeSet::new();
        for param in &self.style_params {
            if !style_keys.insert(param.key.as_str()) {
                return Err(SpecError::DuplicateStyleParam {
                    key: param.key.clone(),
                });
            }
            if let Some(default) = &param.default {
                if !default.fits(param.kind) {
                    return Err(SpecError::StyleTypeMismatch {
                        key: param.key.clone(),
                        expected: param.kind.code(),
                        found: default.kind().code(),
                    });
                }
            }
        }

        Ok(())
    }

    /// 查找槽位声明。
    #[must_use]
    pub fn slot(&self, name: &str) -> Option<&DataSlot> {
        self.data_slots.iter().find(|slot| slot.name == name)
    }

    /// 查找样式参数声明。
    #[must_use]
    pub fn style_param(&self, key: &str) -> Option<&StyleParam> {
        self.style_params.iter().find(|param| param.key == key)
    }

    /// 查找导出预设。
    #[must_use]
    pub fn export_preset(&self, name: &str) -> Option<&ExportPreset> {
        self.export_presets
            .iter()
            .find(|preset| preset.name == name)
    }

    /// 所有已声明的样式键，用于错误提示。
    #[must_use]
    pub fn style_keys(&self) -> Vec<&str> {
        self.style_params
            .iter()
            .map(|param| param.key.as_str())
            .collect()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn forest_template() -> ChartTemplateManifest {
        ChartTemplateManifest {
            template_id: "scp.chart.forest".to_owned(),
            version: PluginVersion::new(1, 0, 0),
            kind: ChartKind::Forest,
            renderer: RendererKind::BuiltinD3,
            data_slots: vec![
                DataSlot {
                    name: "studies".to_owned(),
                    kind: ValueKind::TextList,
                    required: true,
                    description: Some("研究标签".to_owned()),
                },
                DataSlot {
                    name: "effect".to_owned(),
                    kind: ValueKind::Number,
                    required: true,
                    description: Some("点估计".to_owned()),
                },
                DataSlot {
                    name: "ci_low".to_owned(),
                    kind: ValueKind::Number,
                    required: true,
                    description: None,
                },
                DataSlot {
                    name: "ci_high".to_owned(),
                    kind: ValueKind::Number,
                    required: true,
                    description: None,
                },
            ],
            style_params: vec![
                StyleParam {
                    key: "font_size".to_owned(),
                    kind: ValueKind::Integer,
                    default: Some(StyleValue::Integer(9)),
                    description: None,
                },
                StyleParam {
                    key: "show_weights".to_owned(),
                    kind: ValueKind::Bool,
                    default: Some(StyleValue::Bool(true)),
                    description: None,
                },
            ],
            export_presets: vec![ExportPreset {
                name: "journal-single".to_owned(),
                width_px: 1200,
                height_px: 1600,
                dpi: 300,
                formats: vec![ExportFormat::Svg, ExportFormat::Pdf, ExportFormat::Png],
            }],
            requires: vec!["analysis.effect_size".to_owned()],
        }
    }

    #[test]
    fn valid_template_passes() {
        assert!(forest_template().validate().is_ok());
    }

    #[test]
    fn rejects_duplicate_slot() {
        let mut template = forest_template();
        template.data_slots.push(DataSlot {
            name: "effect".to_owned(),
            kind: ValueKind::Number,
            required: false,
            description: None,
        });
        assert!(matches!(
            template.validate(),
            Err(SpecError::DuplicateSlot { .. })
        ));
    }

    #[test]
    fn rejects_style_default_type_mismatch() {
        let mut template = forest_template();
        template.style_params[0].default = Some(StyleValue::Text("large".to_owned()));
        assert!(matches!(
            template.validate(),
            Err(SpecError::StyleTypeMismatch { .. })
        ));
    }

    #[test]
    fn rejects_empty_slots_or_presets() {
        let mut template = forest_template();
        template.data_slots.clear();
        assert!(matches!(template.validate(), Err(SpecError::NoDataSlots)));

        let mut template = forest_template();
        template.export_presets.clear();
        assert!(matches!(
            template.validate(),
            Err(SpecError::NoExportPresets)
        ));
    }

    #[test]
    fn renderer_codes_roundtrip() {
        for renderer in [
            RendererKind::BuiltinEcharts,
            RendererKind::BuiltinD3,
            RendererKind::BuiltinSvg,
            RendererKind::Wasm,
        ] {
            let json = serde_json::to_string(&renderer).expect("序列化渲染通道");
            assert_eq!(json, format!("\"{}\"", renderer.code()));
        }
    }

    #[test]
    fn wasm_renderer_needs_permission() {
        assert!(RendererKind::Wasm.requires_render_permission());
        assert!(!RendererKind::BuiltinD3.requires_render_permission());
    }
}
