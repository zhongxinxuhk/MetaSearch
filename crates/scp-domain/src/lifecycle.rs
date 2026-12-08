// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 应用生命周期状态机。
//!
//! 状态与迁移依据架构文档 5.1 节。生命周期由 `scp-kernel` 统一协调，
//! **前端不得自行拼装升级 / 初始化逻辑**。
//!
//! 状态转移是封闭的：任何未在下表列出的 `(状态, 事件)` 组合都会被拒绝，
//! 而不是静默忽略。

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::error::TransitionError;

/// 应用生命周期状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AppState {
    /// 未安装。
    NotInstalled,
    /// 已安装，尚未首次启动。
    Installed,
    /// 首次启动初始化中。
    Initializing,
    /// 就绪，可进入工作台。
    Ready,
    /// 已发现可用更新。
    UpdateAvailable,
    /// 更新包已下载并校验，待安装。
    UpdateStaged,
    /// 正在执行备份 + 迁移 + 替换。
    Updating,
    /// 更新失败，回滚中。
    Rollback,
    /// 维护模式（备份恢复、数据修复等）。
    Maintenance,
    /// 卸载中。
    Uninstalling,
    /// 已卸载。
    Uninstalled,
}

impl AppState {
    /// 稳定的对外编码，用于日志、审计与前端展示。
    ///
    /// 与数据库存储值保持一致，**禁止**随 `Debug` 输出变化。
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::NotInstalled => "NOT_INSTALLED",
            Self::Installed => "INSTALLED",
            Self::Initializing => "INITIALIZING",
            Self::Ready => "READY",
            Self::UpdateAvailable => "UPDATE_AVAILABLE",
            Self::UpdateStaged => "UPDATE_STAGED",
            Self::Updating => "UPDATING",
            Self::Rollback => "ROLLBACK",
            Self::Maintenance => "MAINTENANCE",
            Self::Uninstalling => "UNINSTALLING",
            Self::Uninstalled => "UNINSTALLED",
        }
    }

    /// 是否允许承载用户业务操作。
    #[must_use]
    pub const fn accepts_user_work(&self) -> bool {
        matches!(self, Self::Ready)
    }

    /// 从持久化编码恢复状态；未知编码返回 `None`，由调用方决定降级策略。
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "NOT_INSTALLED" => Some(Self::NotInstalled),
            "INSTALLED" => Some(Self::Installed),
            "INITIALIZING" => Some(Self::Initializing),
            "READY" => Some(Self::Ready),
            "UPDATE_AVAILABLE" => Some(Self::UpdateAvailable),
            "UPDATE_STAGED" => Some(Self::UpdateStaged),
            "UPDATING" => Some(Self::Updating),
            "ROLLBACK" => Some(Self::Rollback),
            "MAINTENANCE" => Some(Self::Maintenance),
            "UNINSTALLING" => Some(Self::Uninstalling),
            "UNINSTALLED" => Some(Self::Uninstalled),
            _ => None,
        }
    }
}

impl fmt::Display for AppState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// 生命周期事件。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LifecycleEvent {
    /// 安装完成。
    Install,
    /// 首次启动。
    FirstLaunch,
    /// 初始化成功。
    InitSuccess,
    /// 初始化失败。
    InitFailure,
    /// 发现新版本。
    UpdateFound,
    /// 更新包已校验并转入 staging。
    UpdateStaged,
    /// 开始安装更新。
    UpdateStart,
    /// 更新成功。
    UpdateSuccess,
    /// 更新失败。
    UpdateFailure,
    /// 回滚完成。
    RollbackDone,
    /// 进入维护模式。
    MaintenanceEnter,
    /// 退出维护模式。
    MaintenanceExit,
    /// 开始卸载。
    UninstallStart,
    /// 卸载完成。
    UninstallDone,
}

impl LifecycleEvent {
    /// 稳定编码。
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Install => "install",
            Self::FirstLaunch => "first_launch",
            Self::InitSuccess => "init_success",
            Self::InitFailure => "init_failure",
            Self::UpdateFound => "update_found",
            Self::UpdateStaged => "update_staged",
            Self::UpdateStart => "update_start",
            Self::UpdateSuccess => "update_success",
            Self::UpdateFailure => "update_failure",
            Self::RollbackDone => "rollback_done",
            Self::MaintenanceEnter => "maintenance_enter",
            Self::MaintenanceExit => "maintenance_exit",
            Self::UninstallStart => "uninstall_start",
            Self::UninstallDone => "uninstall_done",
        }
    }
}

impl fmt::Display for LifecycleEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// 迁移表。新增状态或事件时必须在此显式登记。
const fn next_state(from: AppState, event: LifecycleEvent) -> Option<AppState> {
    use AppState as S;
    use LifecycleEvent as E;

    match (from, event) {
        (S::NotInstalled, E::Install) => Some(S::Installed),
        (S::Installed, E::FirstLaunch) => Some(S::Initializing),
        (S::Initializing, E::InitSuccess) => Some(S::Ready),
        (S::Initializing, E::InitFailure) => Some(S::Installed),
        (S::Ready, E::UpdateFound) => Some(S::UpdateAvailable),
        (S::UpdateAvailable, E::UpdateStaged) => Some(S::UpdateStaged),
        (S::UpdateStaged, E::UpdateStart) => Some(S::Updating),
        (S::Updating, E::UpdateSuccess) => Some(S::Ready),
        (S::Updating, E::UpdateFailure) => Some(S::Rollback),
        (S::Rollback, E::RollbackDone) => Some(S::Ready),
        (S::Ready, E::MaintenanceEnter) => Some(S::Maintenance),
        (S::Maintenance, E::MaintenanceExit) => Some(S::Ready),
        (S::Ready, E::UninstallStart) => Some(S::Uninstalling),
        (S::Maintenance, E::UninstallStart) => Some(S::Uninstalling),
        (S::Installed, E::UninstallStart) => Some(S::Uninstalling),
        (S::Uninstalling, E::UninstallDone) => Some(S::Uninstalled),
        _ => None,
    }
}

/// 生命周期状态机。
#[derive(Debug, Clone)]
pub struct LifecycleMachine {
    state: AppState,
}

impl LifecycleMachine {
    /// 从「未安装」开始。
    #[must_use]
    pub const fn new() -> Self {
        Self {
            state: AppState::NotInstalled,
        }
    }

    /// 以指定状态恢复（用于进程重启后从数据库读回状态）。
    #[must_use]
    pub const fn resume(state: AppState) -> Self {
        Self { state }
    }

    /// 当前状态。
    #[must_use]
    pub const fn state(&self) -> AppState {
        self.state
    }

    /// 应用事件并推进状态。非法组合返回 `TransitionError`，状态保持不变。
    pub fn apply(&mut self, event: LifecycleEvent) -> Result<AppState, TransitionError> {
        match next_state(self.state, event) {
            Some(next) => {
                self.state = next;
                Ok(next)
            }
            None => Err(TransitionError {
                from: self.state,
                event,
            }),
        }
    }
}

impl Default for LifecycleMachine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drive(events: &[LifecycleEvent]) -> LifecycleMachine {
        let mut machine = LifecycleMachine::new();
        for event in events {
            machine.apply(*event).expect("合法路径不应失败");
        }
        machine
    }

    #[test]
    fn fresh_install_reaches_ready() {
        let machine = drive(&[
            LifecycleEvent::Install,
            LifecycleEvent::FirstLaunch,
            LifecycleEvent::InitSuccess,
        ]);
        assert_eq!(machine.state(), AppState::Ready);
        assert!(machine.state().accepts_user_work());
    }

    #[test]
    fn update_happy_path_returns_to_ready() {
        let machine = drive(&[
            LifecycleEvent::Install,
            LifecycleEvent::FirstLaunch,
            LifecycleEvent::InitSuccess,
            LifecycleEvent::UpdateFound,
            LifecycleEvent::UpdateStaged,
            LifecycleEvent::UpdateStart,
            LifecycleEvent::UpdateSuccess,
        ]);
        assert_eq!(machine.state(), AppState::Ready);
    }

    #[test]
    fn failed_update_rolls_back() {
        let machine = drive(&[
            LifecycleEvent::Install,
            LifecycleEvent::FirstLaunch,
            LifecycleEvent::InitSuccess,
            LifecycleEvent::UpdateFound,
            LifecycleEvent::UpdateStaged,
            LifecycleEvent::UpdateStart,
            LifecycleEvent::UpdateFailure,
            LifecycleEvent::RollbackDone,
        ]);
        assert_eq!(machine.state(), AppState::Ready);
    }

    #[test]
    fn rejects_illegal_transition_and_keeps_state() {
        let mut machine = LifecycleMachine::new();
        let err = machine
            .apply(LifecycleEvent::UpdateStart)
            .expect_err("未安装状态不得直接开始更新");
        assert_eq!(err.from, AppState::NotInstalled);
        assert_eq!(machine.state(), AppState::NotInstalled);
    }

    #[test]
    fn uninstall_from_ready() {
        let machine = drive(&[
            LifecycleEvent::Install,
            LifecycleEvent::FirstLaunch,
            LifecycleEvent::InitSuccess,
            LifecycleEvent::UninstallStart,
            LifecycleEvent::UninstallDone,
        ]);
        assert_eq!(machine.state(), AppState::Uninstalled);
        assert!(!machine.state().accepts_user_work());
    }

    #[test]
    fn init_failure_returns_to_installed() {
        let machine = drive(&[
            LifecycleEvent::Install,
            LifecycleEvent::FirstLaunch,
            LifecycleEvent::InitFailure,
        ]);
        assert_eq!(machine.state(), AppState::Installed);
    }

    #[test]
    fn code_roundtrips() {
        for state in [
            AppState::NotInstalled,
            AppState::Ready,
            AppState::UpdateStaged,
            AppState::Uninstalled,
        ] {
            assert_eq!(AppState::from_code(state.code()), Some(state));
        }
        assert_eq!(AppState::from_code("BOGUS"), None);
    }
}
