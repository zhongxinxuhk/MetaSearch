// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 版本类型：宿主 API 版本与插件语义化版本。

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::error::ManifestError;

/// 当前宿主提供的插件 API 版本。
///
/// 每做一次**不兼容**的契约变更就要 +1，并在 `docs/adr/` 记录破坏点。
pub const HOST_API_VERSION: u16 = 1;

/// 宿主 API 版本。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ApiVersion(pub u16);

impl ApiVersion {
    /// 当前宿主版本。
    #[must_use]
    pub const fn current() -> Self {
        Self(HOST_API_VERSION)
    }

    /// 是否与本宿主兼容。
    ///
    /// 第一版采用**严格相等**：v1 契约内部不做"尽力兼容"，因为半兼容的插件
    /// 比装不上更难排查。将来若引入次版本兼容，规则写在这里并补测试。
    #[must_use]
    pub const fn is_compatible_with(&self, host: Self) -> bool {
        self.0 == host.0
    }
}

impl fmt::Display for ApiVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// 插件语义化版本 `major.minor.patch`。
///
/// 不引入 `semver` crate：宿主只需要比较大小与展示，不需要范围表达式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PluginVersion {
    /// 主版本：契约或行为不兼容变化。
    pub major: u32,
    /// 次版本：向后兼容的功能新增。
    pub minor: u32,
    /// 修订号：向后兼容的修正。
    pub patch: u32,
}

impl PluginVersion {
    /// 构造。
    #[must_use]
    pub const fn new(major: u32, minor: u32, patch: u32) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }
}

impl fmt::Display for PluginVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl FromStr for PluginVersion {
    type Err = ManifestError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let invalid = || ManifestError::InvalidVersion {
            value: value.to_owned(),
        };

        let mut parts = value.split('.');
        let major = parts.next().ok_or_else(invalid)?;
        let minor = parts.next().ok_or_else(invalid)?;
        let patch = parts.next().ok_or_else(invalid)?;
        if parts.next().is_some() {
            return Err(invalid());
        }

        let parse = |part: &str| -> Result<u32, ManifestError> {
            if part.is_empty() || !part.chars().all(|c| c.is_ascii_digit()) {
                return Err(invalid());
            }
            part.parse::<u32>().map_err(|_| invalid())
        };

        Ok(Self::new(parse(major)?, parse(minor)?, parse(patch)?))
    }
}

impl Serialize for PluginVersion {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for PluginVersion {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        raw.parse().map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_semver() {
        let version: PluginVersion = "1.2.3".parse().expect("合法版本号");
        assert_eq!(version, PluginVersion::new(1, 2, 3));
        assert_eq!(version.to_string(), "1.2.3");
    }

    #[test]
    fn rejects_bad_versions() {
        for bad in ["1.2", "1.2.3.4", "1.2.x", "", "1..3", "a.b.c", "1.2.-3"] {
            assert!(bad.parse::<PluginVersion>().is_err(), "应拒绝：{bad}");
        }
    }

    #[test]
    fn api_version_compat_is_strict() {
        assert!(ApiVersion(1).is_compatible_with(ApiVersion::current()));
        assert!(!ApiVersion(2).is_compatible_with(ApiVersion::current()));
    }
}
