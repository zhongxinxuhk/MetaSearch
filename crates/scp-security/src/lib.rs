// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 凭证存储（Credential Storage）。
//!
//! 职责：把"凭证引用"与"凭证明文"分离。应用侧只持有 [`CredentialRef`]，
//! 明文只在写入钥匙库的瞬间存在于内存，永不落 SQLite、日志或 IPC 返回值。
//!
//! 边界：
//! - 只做凭证存取，不做账户业务（账户在 M2 的 `scp-account`）；
//! - 不决定哪个服务需要凭证（由应用层传入 `service` / `account`）；
//! - `get` 只允许应用层调用，**禁止**通过 Tauri 命令把明文返回前端。
//!
//! 实现：
//! - [`SystemCredentialStore`]：macOS Keychain / Windows Credential Manager / Linux Secret Service；
//! - [`MemoryCredentialStore`]：单测与便携模式使用，退出即丢失。

pub mod error;
pub mod reference;
pub mod store;

pub use error::SecurityError;
pub use reference::CredentialRef;
pub use store::{CredentialStore, MemoryCredentialStore, SystemCredentialStore};
