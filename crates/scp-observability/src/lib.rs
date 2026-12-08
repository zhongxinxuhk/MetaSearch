// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 可观测性：日志、追踪与健康检查。
//!
//! 职责：初始化全局 `tracing` 订阅者，提供统一健康检查数据结构。
//!
//! 边界：
//! - 只做输出端的装配，**不**定义业务日志语义；
//! - **不**记录全文内容、Prompt 原文、密码、令牌、完整连接串（AGENTS.md 第 11 章）；
//! - 不依赖 `scp-domain` 以外的任何业务 crate。

pub mod health;
pub mod logging;

pub use health::{ComponentHealth, HealthLevel, HealthReport};
pub use logging::init;
