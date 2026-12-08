// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 项目状态机（实施文档 7.2）。
//!
//! 状态只描述「这个项目目录现在能不能用」，不描述项目里的业务进度。

use serde::{Deserialize, Serialize};

/// 项目状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProjectState {
    /// 已在索引中发现，尚未校验。
    Discovered,
    /// 正在校验目录、清单与数据库。
    Validating,
    /// 正在打开数据库与资源。
    Opening,
    /// 可读写。
    Active,
    /// 只读（数据库可读但被锁或处于恢复模式）。
    ReadOnly,
    /// 被其它进程锁定。
    Locked,
    /// 目录缺失。
    Missing,
    /// 需要数据库迁移。
    MigrationRequired,
    /// 数据库或文件损坏。
    Corrupted,
    /// 需要人工恢复。
    RecoveryRequired,
    /// 正在关闭。
    Closing,
    /// 已关闭。
    Closed,
}

impl ProjectState {
    /// 全部状态。
    pub const ALL: [Self; 12] = [
        Self::Discovered,
        Self::Validating,
        Self::Opening,
        Self::Active,
        Self::ReadOnly,
        Self::Locked,
        Self::Missing,
        Self::MigrationRequired,
        Self::Corrupted,
        Self::RecoveryRequired,
        Self::Closing,
        Self::Closed,
    ];

    /// 稳定编码，与数据库列一致。
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Discovered => "DISCOVERED",
            Self::Validating => "VALIDATING",
            Self::Opening => "OPENING",
            Self::Active => "ACTIVE",
            Self::ReadOnly => "READ_ONLY",
            Self::Locked => "LOCKED",
            Self::Missing => "MISSING",
            Self::MigrationRequired => "MIGRATION_REQUIRED",
            Self::Corrupted => "CORRUPTED",
            Self::RecoveryRequired => "RECOVERY_REQUIRED",
            Self::Closing => "CLOSING",
            Self::Closed => "CLOSED",
        }
    }

    /// 是否允许写入。
    #[must_use]
    pub const fn is_writable(&self) -> bool {
        matches!(self, Self::Active)
    }

    /// 解析编码。
    #[must_use]
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|state| state.code() == code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_roundtrip() {
        for state in ProjectState::ALL {
            assert_eq!(ProjectState::parse(state.code()), Some(state));
        }
        assert!(ProjectState::Active.is_writable());
        assert!(!ProjectState::ReadOnly.is_writable());
        assert!(!ProjectState::Locked.is_writable());
    }
}
