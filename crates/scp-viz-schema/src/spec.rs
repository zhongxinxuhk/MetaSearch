// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 图表实例（ChartSpec）。
//!
//! 实例只记录"取哪次分析的哪个字段"，**不内联数据**。这样图与结果同源、体积小、
//! 可写进数据库、可分享给同事复现同一张图。

use std::collections::{BTreeMap, BTreeSet};

use scp_plugin_sdk::PluginVersion;
use serde::{Deserialize, Serialize};

use crate::error::SpecError;
use crate::template::{ChartTemplateManifest, StyleValue};

/// 当前图表协议版本。
///
/// 只有主版本号参与兼容判断：`1.x` 的实例都能被本宿主渲染，`2.x` 必须走适配层。
pub const CHART_SCHEMA_VERSION: &str = "1.0";

/// 导出格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    /// 矢量图，首选格式。
    Svg,
    /// PDF，投稿常用。
    Pdf,
    /// 位图，按 dpi 渲染。
    Png,
}

impl ExportFormat {
    /// 稳定编码。
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Svg => "svg",
            Self::Pdf => "pdf",
            Self::Png => "png",
        }
    }
}

/// 主题。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    /// 亮色，用于屏幕与投稿。
    Light,
    /// 暗色，仅用于屏幕。
    Dark,
}

/// 单个槽位的数据来源。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SlotSource {
    /// 分析运行标识。数据在渲染时按此 ID 取回。
    pub analysis_run_id: String,
    /// 字段路径，如 `studies[].effect`。
    pub field: String,
}

/// 槽位绑定。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SlotBinding {
    /// 槽位名，必须与模板声明一致。
    pub slot: String,
    /// 数据来源。
    pub source: SlotSource,
}

/// 导出配置。画布尺寸默认取预设，可按需覆盖。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportConfig {
    /// 预设名，必须在模板 `export_presets` 中存在。
    pub preset: String,
    /// 导出格式。
    pub format: ExportFormat,
    /// 主题。
    pub theme: Theme,
    /// 字体档位（如 `journal-serif`）。不可用时导出必须报错，禁止静默替换。
    pub font_profile: String,
    /// DPI 覆盖。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dpi_override: Option<u32>,
}

/// 来源信息。缺失即不允许进入导出流程。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Provenance {
    /// 分析运行标识。
    pub analysis_run_id: String,
    /// 输入快照标识（保证结果可复现）。
    pub input_snapshot_id: String,
    /// 创建时间（UTC，RFC3339）。
    pub created_at: String,
}

/// 图表实例。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChartSpec {
    /// 协议版本，如 `1.0`。
    pub schema_version: String,
    /// 模板标识。
    pub template_id: String,
    /// 模板版本（必须确切匹配，否则历史图可能变样）。
    pub template_version: PluginVersion,
    /// 槽位绑定。
    pub bindings: Vec<SlotBinding>,
    /// 样式覆盖。键必须在模板 `style_params` 中声明过。
    #[serde(default)]
    pub style: BTreeMap<String, StyleValue>,
    /// 导出配置。
    pub export: ExportConfig,
    /// 来源信息。
    pub provenance: Provenance,
}

impl ChartSpec {
    /// 以当前协议版本新建一个空绑定实例。
    #[must_use]
    pub fn new(
        template: &ChartTemplateManifest,
        bindings: Vec<SlotBinding>,
        export: ExportConfig,
        provenance: Provenance,
    ) -> Self {
        Self {
            schema_version: CHART_SCHEMA_VERSION.to_owned(),
            template_id: template.template_id.clone(),
            template_version: template.version,
            bindings,
            style: BTreeMap::new(),
            export,
            provenance,
        }
    }

    /// 对指定模板做完整校验。
    ///
    /// 这是渲染前的最后一道闸口：任何不匹配都必须报错，不允许"猜一下接着画"。
    pub fn validate_against(&self, template: &ChartTemplateManifest) -> Result<(), SpecError> {
        validate_schema_version(&self.schema_version)?;

        if self.template_id != template.template_id {
            return Err(SpecError::TemplateIdMismatch {
                spec: self.template_id.clone(),
                template: template.template_id.clone(),
            });
        }

        if self.template_version != template.version {
            return Err(SpecError::TemplateVersionMismatch {
                spec: self.template_version.to_string(),
                template: template.version.to_string(),
            });
        }

        self.validate_bindings(template)?;
        self.validate_style(template)?;
        self.validate_export(template)?;
        validate_provenance(&self.provenance)?;

        Ok(())
    }

    fn validate_bindings(&self, template: &ChartTemplateManifest) -> Result<(), SpecError> {
        let mut bound = BTreeSet::new();

        for binding in &self.bindings {
            if template.slot(&binding.slot).is_none() {
                return Err(SpecError::UnknownSlot {
                    slot: binding.slot.clone(),
                });
            }
            if !bound.insert(binding.slot.as_str()) {
                return Err(SpecError::DuplicateBinding {
                    slot: binding.slot.clone(),
                });
            }
            if binding.source.analysis_run_id.trim().is_empty()
                || binding.source.field.trim().is_empty()
            {
                return Err(SpecError::EmptySlotSource {
                    slot: binding.slot.clone(),
                });
            }
        }

        for slot in &template.data_slots {
            if slot.required && !bound.contains(slot.name.as_str()) {
                return Err(SpecError::MissingRequiredSlot {
                    slot: slot.name.clone(),
                });
            }
        }

        Ok(())
    }

    fn validate_style(&self, template: &ChartTemplateManifest) -> Result<(), SpecError> {
        for (key, value) in &self.style {
            let Some(param) = template.style_param(key) else {
                return Err(SpecError::UnknownStyleKey {
                    key: key.clone(),
                    allowed: template.style_keys().join(", "),
                });
            };
            if !value.fits(param.kind) {
                return Err(SpecError::StyleTypeMismatch {
                    key: key.clone(),
                    expected: param.kind.code(),
                    found: value.kind().code(),
                });
            }
        }
        Ok(())
    }

    fn validate_export(&self, template: &ChartTemplateManifest) -> Result<(), SpecError> {
        let Some(preset) = template.export_preset(&self.export.preset) else {
            return Err(SpecError::UnknownExportPreset {
                preset: self.export.preset.clone(),
            });
        };
        if !preset.formats.contains(&self.export.format) {
            return Err(SpecError::ExportFormatNotAllowed {
                format: self.export.format.code().to_owned(),
                preset: preset.name.clone(),
            });
        }
        Ok(())
    }
}

fn validate_schema_version(version: &str) -> Result<(), SpecError> {
    let major = |value: &str| value.split('.').next().unwrap_or_default().to_owned();
    if major(version) != major(CHART_SCHEMA_VERSION) {
        return Err(SpecError::SchemaVersionMismatch {
            found: version.to_owned(),
            expected: CHART_SCHEMA_VERSION.to_owned(),
        });
    }
    Ok(())
}

fn validate_provenance(provenance: &Provenance) -> Result<(), SpecError> {
    if provenance.analysis_run_id.trim().is_empty()
        || provenance.input_snapshot_id.trim().is_empty()
        || provenance.created_at.trim().is_empty()
    {
        return Err(SpecError::MissingProvenance);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::template::tests::forest_template;

    fn source() -> SlotSource {
        SlotSource {
            analysis_run_id: "01JANALYSIS".to_owned(),
            field: "studies[]".to_owned(),
        }
    }

    fn bindings() -> Vec<SlotBinding> {
        ["studies", "effect", "ci_low", "ci_high"]
            .iter()
            .map(|slot| SlotBinding {
                slot: (*slot).to_owned(),
                source: source(),
            })
            .collect()
    }

    fn export() -> ExportConfig {
        ExportConfig {
            preset: "journal-single".to_owned(),
            format: ExportFormat::Svg,
            theme: Theme::Light,
            font_profile: "journal-serif".to_owned(),
            dpi_override: None,
        }
    }

    fn provenance() -> Provenance {
        Provenance {
            analysis_run_id: "01JANALYSIS".to_owned(),
            input_snapshot_id: "01JSNAPSHOT".to_owned(),
            created_at: "2026-12-08T00:00:00Z".to_owned(),
        }
    }

    fn spec(template: &ChartTemplateManifest) -> ChartSpec {
        ChartSpec::new(template, bindings(), export(), provenance())
    }

    #[test]
    fn valid_spec_passes() {
        let template = forest_template();
        assert!(spec(&template).validate_against(&template).is_ok());
    }

    #[test]
    fn rejects_missing_required_slot() {
        let template = forest_template();
        let mut spec = spec(&template);
        spec.bindings.retain(|binding| binding.slot != "ci_high");
        assert!(matches!(
            spec.validate_against(&template),
            Err(SpecError::MissingRequiredSlot { .. })
        ));
    }

    #[test]
    fn rejects_unknown_slot() {
        let template = forest_template();
        let mut spec = spec(&template);
        spec.bindings.push(SlotBinding {
            slot: "weight".to_owned(),
            source: source(),
        });
        assert!(matches!(
            spec.validate_against(&template),
            Err(SpecError::UnknownSlot { .. })
        ));
    }

    #[test]
    fn rejects_duplicate_binding() {
        let template = forest_template();
        let mut spec = spec(&template);
        spec.bindings.push(SlotBinding {
            slot: "effect".to_owned(),
            source: source(),
        });
        assert!(matches!(
            spec.validate_against(&template),
            Err(SpecError::DuplicateBinding { .. })
        ));
    }

    #[test]
    fn rejects_unknown_style_key() {
        let template = forest_template();
        let mut spec = spec(&template);
        spec.style
            .insert("grid_color".to_owned(), StyleValue::Text("#eee".to_owned()));
        match spec.validate_against(&template) {
            Err(SpecError::UnknownStyleKey { allowed, .. }) => {
                assert!(allowed.contains("font_size"), "应列出允许的键：{allowed}");
            }
            other => panic!("应拒绝未声明样式键，实际：{other:?}"),
        }
    }

    #[test]
    fn rejects_style_type_mismatch() {
        let template = forest_template();
        let mut spec = spec(&template);
        // font_size 声明为 integer，传浮点必须拒绝。
        spec.style
            .insert("font_size".to_owned(), StyleValue::Number(9.5));
        assert!(matches!(
            spec.validate_against(&template),
            Err(SpecError::StyleTypeMismatch { .. })
        ));
    }

    #[test]
    fn accepts_integer_for_number_param() {
        let mut template = forest_template();
        template.style_params.push(crate::template::StyleParam {
            key: "line_width".to_owned(),
            kind: crate::template::ValueKind::Number,
            default: None,
            description: None,
        });
        // spec 先建再改模板版本会不匹配，因此重建 spec。
        let mut spec = spec(&template);
        spec.style
            .insert("line_width".to_owned(), StyleValue::Integer(2));
        assert!(spec.validate_against(&template).is_ok());
    }

    #[test]
    fn rejects_unknown_export_preset_and_format() {
        let template = forest_template();

        let mut unknown_preset = spec(&template);
        unknown_preset.export.preset = "poster".to_owned();
        assert!(matches!(
            unknown_preset.validate_against(&template),
            Err(SpecError::UnknownExportPreset { .. })
        ));

        let mut narrow = forest_template();
        narrow.export_presets[0].formats = vec![ExportFormat::Svg];
        let mut bad_format = spec(&narrow);
        bad_format.export.format = ExportFormat::Png;
        assert!(matches!(
            bad_format.validate_against(&narrow),
            Err(SpecError::ExportFormatNotAllowed { .. })
        ));
    }

    #[test]
    fn rejects_template_version_mismatch() {
        let template = forest_template();
        let mut spec = spec(&template);
        spec.template_version = PluginVersion::new(2, 0, 0);
        assert!(matches!(
            spec.validate_against(&template),
            Err(SpecError::TemplateVersionMismatch { .. })
        ));
    }

    #[test]
    fn rejects_major_schema_version_mismatch() {
        let template = forest_template();
        let mut spec = spec(&template);
        spec.schema_version = "2.0".to_owned();
        assert!(matches!(
            spec.validate_against(&template),
            Err(SpecError::SchemaVersionMismatch { .. })
        ));

        spec.schema_version = "1.7".to_owned();
        assert!(
            spec.validate_against(&template).is_ok(),
            "同主版本的小版本必须兼容"
        );
    }

    #[test]
    fn rejects_missing_provenance() {
        let template = forest_template();
        let mut spec = spec(&template);
        spec.provenance.input_snapshot_id = String::new();
        assert!(matches!(
            spec.validate_against(&template),
            Err(SpecError::MissingProvenance)
        ));
    }

    #[test]
    fn json_roundtrip() {
        let template = forest_template();
        let spec = spec(&template);
        let json = serde_json::to_string(&spec).expect("序列化 ChartSpec");
        let back: ChartSpec = serde_json::from_str(&json).expect("反序列化 ChartSpec");
        assert_eq!(spec, back);
    }
}
