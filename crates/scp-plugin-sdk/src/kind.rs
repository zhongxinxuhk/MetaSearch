// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 插件种类与运行载体。
//!
//! 种类决定"能做什么"，载体决定"在哪里跑、隔离到什么程度"。
//! 两者的合法组合由 [`PluginKind::allowed_runtimes`] 单点定义，宿主与 schema 共用同一份规则。

use serde::{Deserialize, Serialize};

/// 插件类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PluginKind {
    /// 数据源连接器：文献源与外部数据库。
    Datasource,
    /// 绘图模板：森林图、漏斗图、PRISMA、散点图等。
    ChartTemplate,
    /// 统计算法引擎：效应量、模型、异质性、亚组、敏感性、偏倚。
    StatsEngine,
    /// IM 连接器：当前只有飞书 Bitable。
    ImConnector,
}

impl PluginKind {
    /// 稳定的字符串编码，用于日志、注册表与 UI。
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Datasource => "datasource",
            Self::ChartTemplate => "chart-template",
            Self::StatsEngine => "stats-engine",
            Self::ImConnector => "im-connector",
        }
    }

    /// 该类型允许的运行载体。
    ///
    /// 依据架构文档 13.8 节的选档规则：
    /// - 需要网络/文件/驱动的连接器走 Sidecar；
    /// - 纯计算的引擎与模板走 WASM；
    /// - 官方内置实现走进程内。
    #[must_use]
    pub const fn allowed_runtimes(&self) -> &'static [PluginRuntime] {
        match self {
            Self::Datasource => &[PluginRuntime::Sidecar, PluginRuntime::InProcess],
            Self::ChartTemplate => &[PluginRuntime::Wasm, PluginRuntime::InProcess],
            Self::StatsEngine => &[PluginRuntime::Wasm, PluginRuntime::InProcess],
            Self::ImConnector => &[PluginRuntime::InProcess, PluginRuntime::Sidecar],
        }
    }

    /// 是否允许该运行载体。
    #[must_use]
    pub fn allows_runtime(&self, runtime: PluginRuntime) -> bool {
        self.allowed_runtimes().contains(&runtime)
    }
}

/// 插件运行载体。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PluginRuntime {
    /// 进程内（官方内置，版本化 Rust trait）。
    InProcess,
    /// WASM 沙箱（wasmtime）：纯计算，受 fuel/内存/时间限制。
    Wasm,
    /// 子进程 + JSON-RPC：需要网络、文件或厂商驱动。
    Sidecar,
}

impl PluginRuntime {
    /// 稳定编码。
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InProcess => "in-process",
            Self::Wasm => "wasm",
            Self::Sidecar => "sidecar",
        }
    }
}

/// 目标平台标识。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Platform {
    /// Windows x64。
    #[serde(rename = "windows-x64")]
    WindowsX64,
    /// macOS Apple Silicon。
    #[serde(rename = "macos-aarch64")]
    MacosAarch64,
    /// macOS Intel。
    #[serde(rename = "macos-x64")]
    MacosX64,
    /// Linux x64。
    #[serde(rename = "linux-x64")]
    LinuxX64,
}

impl Platform {
    /// 当前进程所处的平台标识；未知平台返回 `None`。
    ///
    /// 用 `cfg!` 而不是 `env::consts` 的字符串匹配，便于编译期裁剪。
    #[must_use]
    pub const fn current() -> Option<Self> {
        if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
            Some(Self::MacosAarch64)
        } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
            Some(Self::MacosX64)
        } else if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
            Some(Self::WindowsX64)
        } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
            Some(Self::LinuxX64)
        } else {
            None
        }
    }

    /// 稳定编码（与 manifest 中的字面量一致）。
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::WindowsX64 => "windows-x64",
            Self::MacosAarch64 => "macos-aarch64",
            Self::MacosX64 => "macos-x64",
            Self::LinuxX64 => "linux-x64",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_code_matches_serde_encoding() {
        for kind in [
            PluginKind::Datasource,
            PluginKind::ChartTemplate,
            PluginKind::StatsEngine,
            PluginKind::ImConnector,
        ] {
            let json = serde_json::to_string(&kind).expect("序列化插件类型");
            assert_eq!(json, format!("\"{}\"", kind.code()));
        }
    }

    #[test]
    fn runtime_rules_reject_impossible_combos() {
        // 绘图模板不需要网络与文件，禁止走 Sidecar（避免无谓的进程开销）。
        assert!(!PluginKind::ChartTemplate.allows_runtime(PluginRuntime::Sidecar));
        // 算法引擎是纯计算，禁止进程内加载第三方实现。
        assert!(PluginKind::StatsEngine.allows_runtime(PluginRuntime::Wasm));
        // 数据源需要驱动与网络，Sidecar 是首选。
        assert!(PluginKind::Datasource.allows_runtime(PluginRuntime::Sidecar));
        // IM 连接器需要凭证与网络。
        assert!(PluginKind::ImConnector.allows_runtime(PluginRuntime::Sidecar));
    }

    #[test]
    fn current_platform_is_known() {
        assert!(Platform::current().is_some(), "本机平台应在支持列表内");
    }
}
