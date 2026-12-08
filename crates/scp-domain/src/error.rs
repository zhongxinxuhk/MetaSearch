// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 领域错误类型。库层错误必须具名，禁止 `Box<dyn Error>`。

use thiserror::Error;

use crate::lifecycle::{AppState, LifecycleEvent};

/// 标识解析失败。
#[derive(Debug, Error)]
#[error("标识解析失败（{entity}）：{value}")]
pub struct IdParseError {
    /// 实体名称，用于定位是哪个 ID 解析失败。
    pub entity: &'static str,
    /// 原始输入值。
    pub value: String,
}

/// 生命周期迁移非法。
#[derive(Debug, Error)]
#[error("非法生命周期迁移：{from} --{event}--> 不允许")]
pub struct TransitionError {
    /// 迁移前状态。
    pub from: AppState,
    /// 触发事件。
    pub event: LifecycleEvent,
}

/// 领域层错误集合。
///
/// 目前只有标识与状态机两类；随领域扩展在**本枚举**追加变体，
/// 禁止在各模块另造错误类型再向下传递。
#[derive(Debug, Error)]
pub enum DomainError {
    /// 标识格式非法。
    #[error(transparent)]
    InvalidId(#[from] IdParseError),

    /// 状态机迁移非法。
    #[error(transparent)]
    IllegalTransition(#[from] TransitionError),
}

/// 领域层结果别名。
pub type DomainResult<T> = Result<T, DomainError>;
