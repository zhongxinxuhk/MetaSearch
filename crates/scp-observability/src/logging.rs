// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 全局日志初始化。
//!
//! 约定（AGENTS.md 第 13 章）：
//! - 统一 `tracing`，主干禁止 `println!` / `dbg!`；
//! - 默认级别由调用方决定，环境变量 `RUST_LOG` 优先；
//! - 脱敏责任在使用方：日志中不得出现全文、Prompt 原文、令牌与完整连接串。

use tracing::Level;
use tracing_subscriber::EnvFilter;

/// 初始化全局日志订阅者。
///
/// 幂等：已存在全局订阅者时直接返回，不报错。这样多次 `Kernel::boot`
/// （测试、嵌入式重启）不会因重复初始化而失败。
pub fn init(default_level: Level) {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(default_level.as_str()));

    // try_init 失败说明已有订阅者，属预期情况，忽略即可。
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(true)
        .with_level(true)
        .try_init();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_is_idempotent() {
        init(Level::INFO);
        init(Level::DEBUG);
    }
}
