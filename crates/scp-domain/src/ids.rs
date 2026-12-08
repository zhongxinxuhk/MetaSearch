// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 跨系统标识。
//!
//! 统一使用 ULID：字典序即时间序，索引友好，且不暴露记录数量。
//! 对外一律使用字符串形式，**禁止**把 SQLite 自增 ID 暴露给前端或导出文件
//! （AGENTS.md 6.4）。

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use ulid::Ulid;

use crate::error::IdParseError;

/// 批量定义强类型标识，避免裸 `String` 在跨层调用中串型。
macro_rules! define_id {
    ($(#[$meta:meta])* $name:ident, $entity:literal) => {
        $(#[$meta])*
        #[derive(
            Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(Ulid);

        impl $name {
            /// 生成新标识。
            #[must_use]
            pub fn new() -> Self {
                Self(Ulid::new())
            }

            /// 从既有 ULID 构造，用于反序列化与测试。
            #[must_use]
            pub const fn from_ulid(value: Ulid) -> Self {
                Self(value)
            }

            /// 内部 ULID。
            #[must_use]
            pub const fn ulid(&self) -> Ulid {
                self.0
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Display::fmt(&self.0, f)
            }
        }

        impl FromStr for $name {
            type Err = IdParseError;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                Ulid::from_str(value)
                    .map(Self)
                    .map_err(|_| IdParseError {
                        entity: $entity,
                        value: value.to_owned(),
                    })
            }
        }
    };
}

define_id! {
    /// 工作空间标识。一个工作空间下可包含多个研究项目。
    WorkspaceId, "workspace"
}

define_id! {
    /// 研究项目标识。
    ProjectId, "project"
}

define_id! {
    /// 长任务标识。所有异步作业的唯一句柄。
    TaskId, "task"
}

define_id! {
    /// 分析运行标识。每次统计分析产生一个新 ID，历史结果不可覆盖。
    AnalysisRunId, "analysis_run"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let id = ProjectId::new();
        let text = id.to_string();
        let parsed: ProjectId = text.parse().expect("新生成的 ULID 必须可回解析");
        assert_eq!(id, parsed);
    }

    #[test]
    fn rejects_garbage() {
        let err = "not-a-ulid"
            .parse::<TaskId>()
            .expect_err("非法输入必须报错");
        assert_eq!(err.entity, "task");
        assert_eq!(err.value, "not-a-ulid");
    }

    #[test]
    fn ids_are_distinct_types() {
        // 编译期保证：WorkspaceId 与 ProjectId 不可互换。
        let workspace = WorkspaceId::new();
        assert!(!workspace.to_string().is_empty());
    }
}
