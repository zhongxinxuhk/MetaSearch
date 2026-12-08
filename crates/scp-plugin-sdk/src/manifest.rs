// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 插件 manifest：类型化模型 + 静态校验。
//!
//! 四类插件共用同一模型，`kind` + `runtime` 决定后续加载路径。
//! 与 `schemas/plugin-manifest/plugin.schema.json` 保持一致：
//! schema 供编辑器与 CI 做结构校验，本模块供运行时做语义校验（两者都要过）。

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::error::ManifestError;
use crate::kind::{Platform, PluginKind, PluginRuntime};
use crate::permission::Permission;
use crate::version::{ApiVersion, PluginVersion};

/// 入口文件声明。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntryPoint {
    /// WASM 模块相对路径（`runtime = wasm` 时必填）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wasm: Option<String>,
    /// Sidecar 可执行文件相对路径（`runtime = sidecar` 时必填）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sidecar: Option<String>,
}

/// 签名算法。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SignatureAlgorithm {
    /// Ed25519（第一版唯一支持）。
    Ed25519,
}

/// 签名信息。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignatureInfo {
    /// 算法。
    pub algorithm: SignatureAlgorithm,
    /// 公钥标识。
    pub key_id: String,
}

/// 数据源驱动类型（仅 `datasource` 插件使用）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DriverKind {
    /// 原生协议驱动。
    Native,
    /// ODBC 驱动。
    Odbc,
}

/// 数据源驱动声明。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DriverSpec {
    /// 驱动类型。
    pub kind: DriverKind,
    /// 驱动是否由用户自行安装（厂商许可限制时必为 true）。
    pub external_installation: bool,
}

/// 插件 manifest。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PluginManifest {
    /// 稳定标识，如 `scp.chart.forest`。
    pub id: String,
    /// 展示名。
    pub name: String,
    /// 语义化版本。
    pub version: PluginVersion,
    /// 插件类型。
    #[serde(rename = "type")]
    pub kind: PluginKind,
    /// 所需宿主 API 版本。
    pub api_version: ApiVersion,
    /// 运行载体。
    pub runtime: PluginRuntime,
    /// 作者或组织。
    pub author: String,
    /// 主页或仓库地址。
    pub homepage: String,
    /// 厂商标识。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vendor: Option<String>,
    /// 描述。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// 能力声明。
    #[serde(default)]
    pub capabilities: Vec<String>,
    /// 权限申请。
    #[serde(default)]
    pub permissions: Vec<Permission>,
    /// 目标平台。
    pub platforms: Vec<Platform>,
    /// 签名信息。第三方插件必填，官方内置可缺省。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signature: Option<SignatureInfo>,
    /// 驱动声明（datasource 专用）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub driver: Option<DriverSpec>,
    /// 入口声明。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry: Option<EntryPoint>,
}

impl PluginManifest {
    /// 从 JSON 文本解码并做静态校验。
    ///
    /// 这是宿主唯一的 manifest 入口：解码（含未知字段拒绝）→ 语义校验 → 返回。
    /// 宿主随后还要做签名、平台、依赖检查，但那些不属于契约层。
    pub fn from_json(raw: &str, host_api: ApiVersion) -> Result<Self, ManifestError> {
        let manifest: Self = serde_json::from_str(raw)?;
        manifest.validate(host_api)?;
        Ok(manifest)
    }

    /// 语义校验。
    pub fn validate(&self, host_api: ApiVersion) -> Result<(), ManifestError> {
        validate_id(&self.id)?;
        require_non_empty("name", &self.name)?;
        require_max_len("name", &self.name, 80)?;
        require_non_empty("author", &self.author)?;
        validate_homepage(&self.homepage)?;

        if !self.api_version.is_compatible_with(host_api) {
            return Err(ManifestError::ApiVersionMismatch {
                required: self.api_version.0,
                host: host_api.0,
            });
        }

        if !self.kind.allows_runtime(self.runtime) {
            return Err(ManifestError::RuntimeKindMismatch {
                kind: self.kind.code(),
                runtime: self.runtime.code(),
            });
        }

        if self.platforms.is_empty() {
            return Err(ManifestError::NoPlatforms);
        }

        self.validate_capabilities()?;
        self.validate_permissions()?;
        self.validate_entry()?;

        Ok(())
    }

    /// 该插件是否能在当前平台运行。
    #[must_use]
    pub fn supports_current_platform(&self) -> bool {
        match Platform::current() {
            Some(current) => self.platforms.contains(&current),
            None => false,
        }
    }

    /// 是否为高风险插件（申请了敏感权限，安装界面需显著提示）。
    #[must_use]
    pub fn has_sensitive_permissions(&self) -> bool {
        self.permissions.iter().any(Permission::is_sensitive)
    }

    fn validate_capabilities(&self) -> Result<(), ManifestError> {
        let mut seen = BTreeSet::new();
        for capability in &self.capabilities {
            if !is_snake_case(capability) {
                return Err(ManifestError::InvalidCapability {
                    value: capability.clone(),
                });
            }
            if !seen.insert(capability.as_str()) {
                return Err(ManifestError::DuplicateCapability {
                    capability: capability.clone(),
                });
            }
        }
        Ok(())
    }

    fn validate_permissions(&self) -> Result<(), ManifestError> {
        let mut seen = BTreeSet::new();
        for permission in &self.permissions {
            // 权限是枚举，重复声明说明作者复制粘贴没检查，直接拒绝而不是去重。
            if !seen.insert(*permission) {
                return Err(ManifestError::DuplicatePermission {
                    permission: permission.code().to_owned(),
                });
            }
        }
        Ok(())
    }

    fn validate_entry(&self) -> Result<(), ManifestError> {
        match self.runtime {
            PluginRuntime::InProcess => {
                if self.entry.is_some() {
                    return Err(ManifestError::UnexpectedEntry);
                }
            }
            PluginRuntime::Wasm => match &self.entry {
                Some(entry) if entry.wasm.is_some() => {}
                _ => return Err(ManifestError::MissingWasmEntry),
            },
            PluginRuntime::Sidecar => match &self.entry {
                Some(entry) if entry.sidecar.is_some() => {}
                _ => return Err(ManifestError::MissingSidecarEntry),
            },
        }
        Ok(())
    }
}

fn require_non_empty(field: &'static str, value: &str) -> Result<(), ManifestError> {
    if value.trim().is_empty() {
        return Err(ManifestError::EmptyField { field });
    }
    Ok(())
}

fn require_max_len(field: &'static str, value: &str, max: usize) -> Result<(), ManifestError> {
    let len = value.chars().count();
    if len > max {
        return Err(ManifestError::FieldTooLong { field, len, max });
    }
    Ok(())
}

fn validate_homepage(value: &str) -> Result<(), ManifestError> {
    if value.starts_with("http://") || value.starts_with("https://") {
        Ok(())
    } else {
        Err(ManifestError::InvalidHomepage {
            value: value.to_owned(),
        })
    }
}

/// 插件 id：2-5 段小写点分，每段仅 `[a-z0-9-]` 且不以 `-` 开头或结尾。
fn validate_id(value: &str) -> Result<(), ManifestError> {
    let invalid = || ManifestError::InvalidId {
        value: value.to_owned(),
    };

    let segments: Vec<&str> = value.split('.').collect();
    if !(2..=5).contains(&segments.len()) {
        return Err(invalid());
    }

    for segment in segments {
        if segment.is_empty() || segment.starts_with('-') || segment.ends_with('-') {
            return Err(invalid());
        }
        if !segment
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        {
            return Err(invalid());
        }
    }

    Ok(())
}

/// 能力名：字母开头，仅小写字母、数字与下划线。
fn is_snake_case(value: &str) -> bool {
    let mut chars = value.chars();
    match chars.next() {
        Some(first) if first.is_ascii_lowercase() => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID_WASM_ENGINE: &str = r#"{
        "id": "scp.engine.dl",
        "name": "DerSimonian-Laird τ²",
        "version": "1.0.0",
        "type": "stats-engine",
        "api_version": 1,
        "runtime": "wasm",
        "author": "Zhongxin Xu",
        "homepage": "https://github.com/zhongxinxuhk/scientific-computing-platform",
        "capabilities": ["heterogeneity_q"],
        "permissions": [],
        "platforms": ["macos-aarch64", "windows-x64"],
        "signature": { "algorithm": "ed25519", "key_id": "release-2026" },
        "entry": { "wasm": "engine.wasm" }
    }"#;

    fn host() -> ApiVersion {
        ApiVersion::current()
    }

    #[test]
    fn accepts_valid_wasm_engine() {
        let manifest = PluginManifest::from_json(VALID_WASM_ENGINE, host()).expect("合法 manifest");
        assert_eq!(manifest.kind, PluginKind::StatsEngine);
        assert_eq!(manifest.runtime, PluginRuntime::Wasm);
        assert_eq!(manifest.version, PluginVersion::new(1, 0, 0));
        assert!(!manifest.has_sensitive_permissions());
        assert!(manifest.supports_current_platform());
    }

    #[test]
    fn rejects_unknown_field() {
        let raw = VALID_WASM_ENGINE.replace(r#""name":"#, r#""nickname": "x", "name":"#);
        let err = PluginManifest::from_json(&raw, host()).expect_err("未知字段必须拒绝");
        assert!(matches!(err, ManifestError::Decode(_)), "实际：{err}");
    }

    #[test]
    fn rejects_bad_id() {
        let raw = VALID_WASM_ENGINE.replace("scp.engine.dl", "SCP.Engine");
        let err = PluginManifest::from_json(&raw, host()).expect_err("大写 id 必须拒绝");
        assert!(
            matches!(err, ManifestError::InvalidId { .. }),
            "实际：{err}"
        );
    }

    #[test]
    fn rejects_single_segment_id() {
        let raw = VALID_WASM_ENGINE.replace("scp.engine.dl", "engine");
        assert!(PluginManifest::from_json(&raw, host()).is_err());
    }

    #[test]
    fn rejects_api_version_mismatch() {
        let raw = VALID_WASM_ENGINE.replace(r#""api_version": 1"#, r#""api_version": 99"#);
        let err = PluginManifest::from_json(&raw, host()).expect_err("版本不符必须拒绝");
        assert!(
            matches!(err, ManifestError::ApiVersionMismatch { required: 99, .. }),
            "实际：{err}"
        );
    }

    #[test]
    fn rejects_runtime_kind_mismatch() {
        // 绘图模板不允许 Sidecar。
        let raw = VALID_WASM_ENGINE
            .replace(r#""type": "stats-engine""#, r#""type": "chart-template""#)
            .replace(r#""runtime": "wasm""#, r#""runtime": "sidecar""#)
            .replace(
                r#""entry": { "wasm": "engine.wasm" }"#,
                r#""entry": { "sidecar": "run" }"#,
            );
        let err = PluginManifest::from_json(&raw, host()).expect_err("载体不匹配必须拒绝");
        assert!(
            matches!(err, ManifestError::RuntimeKindMismatch { .. }),
            "实际：{err}"
        );
    }

    #[test]
    fn rejects_duplicate_permission() {
        let raw = VALID_WASM_ENGINE.replace(
            r#""permissions": []"#,
            r#""permissions": ["net.connect", "net.connect"]"#,
        );
        let err = PluginManifest::from_json(&raw, host()).expect_err("重复权限必须拒绝");
        assert!(
            matches!(err, ManifestError::DuplicatePermission { .. }),
            "实际：{err}"
        );
    }

    #[test]
    fn rejects_unknown_permission() {
        let raw =
            VALID_WASM_ENGINE.replace(r#""permissions": []"#, r#""permissions": ["fs.read.all"]"#);
        assert!(PluginManifest::from_json(&raw, host()).is_err());
    }

    #[test]
    fn rejects_wasm_without_entry() {
        let raw = VALID_WASM_ENGINE.replace(
            r#",
        "entry": { "wasm": "engine.wasm" }"#,
            "",
        );
        let err = PluginManifest::from_json(&raw, host()).expect_err("缺入口必须拒绝");
        assert!(
            matches!(err, ManifestError::MissingWasmEntry),
            "实际：{err}"
        );
    }

    #[test]
    fn rejects_in_process_with_entry() {
        // 进程内插件由内核直接提供实现，不允许声明入口文件。
        let raw = VALID_WASM_ENGINE.replace(r#""runtime": "wasm""#, r#""runtime": "in-process""#);
        let err = PluginManifest::from_json(&raw, host()).expect_err("进程内插件不应有入口");
        assert!(matches!(err, ManifestError::UnexpectedEntry), "实际：{err}");
    }

    #[test]
    fn rejects_empty_platforms() {
        let raw = VALID_WASM_ENGINE.replace(
            r#""platforms": ["macos-aarch64", "windows-x64"]"#,
            r#""platforms": []"#,
        );
        let err = PluginManifest::from_json(&raw, host()).expect_err("空平台必须拒绝");
        assert!(matches!(err, ManifestError::NoPlatforms), "实际：{err}");
    }

    #[test]
    fn rejects_bad_homepage() {
        let raw = VALID_WASM_ENGINE.replace(
            "https://github.com/zhongxinxuhk/scientific-computing-platform",
            "github.com/zhongxinxuhk",
        );
        let err = PluginManifest::from_json(&raw, host()).expect_err("非 http(s) 主页必须拒绝");
        assert!(
            matches!(err, ManifestError::InvalidHomepage { .. }),
            "实际：{err}"
        );
    }

    #[test]
    fn flags_sensitive_permissions() {
        let raw = VALID_WASM_ENGINE.replace(
            r#""permissions": []"#,
            r#""permissions": ["net.connect", "credential.read"]"#,
        );
        let manifest = PluginManifest::from_json(&raw, host()).expect("合法权限组合");
        assert!(manifest.has_sensitive_permissions());
    }

    #[test]
    fn rejects_bad_capability_name() {
        let raw = VALID_WASM_ENGINE.replace("heterogeneity_q", "Heterogeneity-Q");
        let err = PluginManifest::from_json(&raw, host()).expect_err("非 snake_case 能力必须拒绝");
        assert!(
            matches!(err, ManifestError::InvalidCapability { .. }),
            "实际：{err}"
        );
    }
}
