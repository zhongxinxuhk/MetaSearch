// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 凭证存储实现。
//!
//! trait 故意保持同步：钥匙库操作是少量本地 IPC，耗时可控；
//! 上层若在 async 上下文调用，请用 `spawn_blocking` 包一层。

use std::collections::HashMap;
use std::fmt::Debug;
use std::sync::Mutex;

use keyring::Entry;

use crate::error::SecurityError;
use crate::reference::CredentialRef;

/// 存储后端类型，用于健康检查和诊断（不含任何凭证信息）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialBackend {
    /// 系统钥匙库（生产）。
    System,
    /// 进程内存（测试与便携模式）。
    Memory,
}

/// 凭证存储端口。
///
/// 安全约束：
/// - `get` 返回的明文**只允许**应用层内部消费（构造 API 客户端等），
///   **禁止**作为 Tauri 命令返回值、日志字段或 DTO 字段；
/// - 只有 `set` 接收明文，且调用方必须保证来源可信（用户输入或导入）。
pub trait CredentialStore: Send + Sync + Debug {
    /// 读取凭证；不存在返回 `Ok(None)`。
    fn get(&self, reference: &CredentialRef) -> Result<Option<String>, SecurityError>;

    /// 写入或覆盖凭证。
    fn set(&self, reference: &CredentialRef, secret: &str) -> Result<(), SecurityError>;

    /// 删除凭证；不存在视为成功（幂等）。
    fn delete(&self, reference: &CredentialRef) -> Result<(), SecurityError>;

    /// 后端类型。
    fn backend(&self) -> CredentialBackend;
}

/// 系统钥匙库实现。
///
/// macOS → Keychain，Windows → Credential Manager，Linux → Secret Service。
/// 驱动由 `keyring` 按平台自动选择；本项目不自行实现加密。
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemCredentialStore;

impl SystemCredentialStore {
    /// 构造。
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl CredentialStore for SystemCredentialStore {
    fn get(&self, reference: &CredentialRef) -> Result<Option<String>, SecurityError> {
        let entry = build_entry(reference)?;
        match entry.get_password() {
            Ok(secret) => Ok(Some(secret)),
            Err(keyring::Error::NoEntry) => Ok(None),
            // 刻意不把底层错误原文带出去：第三方错误信息可能包含账户名或路径。
            Err(_) => Err(SecurityError::Backend {
                context: format!("读取账户 {} 的凭证失败", reference.account()),
            }),
        }
    }

    fn set(&self, reference: &CredentialRef, secret: &str) -> Result<(), SecurityError> {
        if secret.trim().is_empty() {
            return Err(SecurityError::EmptySecret);
        }
        let entry = build_entry(reference)?;
        entry
            .set_password(secret)
            .map_err(|_| SecurityError::Backend {
                context: format!("写入账户 {} 的凭证失败", reference.account()),
            })
    }

    fn delete(&self, reference: &CredentialRef) -> Result<(), SecurityError> {
        let entry = build_entry(reference)?;
        match entry.delete_credential() {
            Ok(()) => Ok(()),
            Err(keyring::Error::NoEntry) => Ok(()),
            Err(_) => Err(SecurityError::Backend {
                context: format!("删除账户 {} 的凭证失败", reference.account()),
            }),
        }
    }

    fn backend(&self) -> CredentialBackend {
        CredentialBackend::System
    }
}

fn build_entry(reference: &CredentialRef) -> Result<Entry, SecurityError> {
    Entry::new(reference.service(), reference.account()).map_err(|_| SecurityError::Backend {
        context: "无法打开系统钥匙库".to_owned(),
    })
}

/// 内存实现，用于单测与便携模式。
///
/// 退出即丢失；**禁止**在生产启动路径使用。
#[derive(Debug, Default, Clone)]
pub struct MemoryCredentialStore {
    values: std::sync::Arc<Mutex<HashMap<CredentialRef, String>>>,
}

impl MemoryCredentialStore {
    /// 构造空存储。
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl CredentialStore for MemoryCredentialStore {
    fn get(&self, reference: &CredentialRef) -> Result<Option<String>, SecurityError> {
        let guard = self.values.lock().map_err(|_| SecurityError::Backend {
            context: "内存凭证存储锁损坏".to_owned(),
        })?;
        Ok(guard.get(reference).cloned())
    }

    fn set(&self, reference: &CredentialRef, secret: &str) -> Result<(), SecurityError> {
        if secret.trim().is_empty() {
            return Err(SecurityError::EmptySecret);
        }
        let mut guard = self.values.lock().map_err(|_| SecurityError::Backend {
            context: "内存凭证存储锁损坏".to_owned(),
        })?;
        guard.insert(reference.clone(), secret.to_owned());
        Ok(())
    }

    fn delete(&self, reference: &CredentialRef) -> Result<(), SecurityError> {
        let mut guard = self.values.lock().map_err(|_| SecurityError::Backend {
            context: "内存凭证存储锁损坏".to_owned(),
        })?;
        guard.remove(reference);
        Ok(())
    }

    fn backend(&self) -> CredentialBackend {
        CredentialBackend::Memory
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference(account: &str) -> CredentialRef {
        CredentialRef::new("scp", account).expect("合法引用")
    }

    #[test]
    fn memory_store_roundtrip() {
        let store = MemoryCredentialStore::new();
        let key = reference("openalex");
        assert_eq!(store.backend(), CredentialBackend::Memory);
        assert_eq!(store.get(&key).expect("读取").as_deref(), None);

        store.set(&key, "secret-token").expect("写入");
        assert_eq!(
            store.get(&key).expect("读取").as_deref(),
            Some("secret-token")
        );

        store.delete(&key).expect("删除");
        assert_eq!(store.get(&key).expect("读取").as_deref(), None);
        // 幂等删除
        store.delete(&key).expect("重复删除应成功");
    }

    #[test]
    fn overwrite_credential() {
        let store = MemoryCredentialStore::new();
        let key = reference("feishu");
        store.set(&key, "old").expect("首次写入");
        store.set(&key, "new").expect("覆盖写入");
        assert_eq!(store.get(&key).expect("读取").as_deref(), Some("new"));
    }

    #[test]
    fn separate_accounts_do_not_collide() {
        let store = MemoryCredentialStore::new();
        store.set(&reference("openalex"), "a").expect("写入 A");
        store.set(&reference("crossref"), "b").expect("写入 B");
        assert_eq!(
            store.get(&reference("openalex")).expect("读取").as_deref(),
            Some("a")
        );
        assert_eq!(
            store.get(&reference("crossref")).expect("读取").as_deref(),
            Some("b")
        );
    }

    #[test]
    fn rejects_empty_secret() {
        let store = MemoryCredentialStore::new();
        let key = reference("openalex");
        assert!(matches!(
            store.set(&key, "   "),
            Err(SecurityError::EmptySecret)
        ));
    }

    #[test]
    fn backend_error_has_no_secret() {
        let err = SecurityError::Backend {
            context: "写入账户 openalex 的凭证失败".to_owned(),
        };
        assert!(!err.to_string().contains("secret"));
    }
}
