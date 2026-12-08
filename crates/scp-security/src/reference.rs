// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 不透明凭证引用。
//!
//! 为什么不让业务代码直接传 service/account 两个字符串？
//! 因为引用要经过校验才能进钥匙库；把校验收敛到构造期，后面所有调用点
//! 都不可能拿到一个非法的 key，错误也就能定位到"谁构造的"。

use crate::error::SecurityError;

/// 单个字段长度上限。
const MAX_FIELD_LEN: usize = 128;

/// 凭证引用：`service` 是命名空间，`account` 是具体条目。
///
/// 例：`service = "scp"`，`account = "openalex"`。
/// 本类型**不含**秘密值，`Debug` / `Serialize` 都是安全的。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CredentialRef {
    service: String,
    account: String,
}

impl CredentialRef {
    /// 构造并校验引用。
    pub fn new(service: &str, account: &str) -> Result<Self, SecurityError> {
        validate_field("service", service)?;
        validate_field("account", account)?;
        Ok(Self {
            service: service.to_owned(),
            account: account.to_owned(),
        })
    }

    /// 命名空间。
    #[must_use]
    pub fn service(&self) -> &str {
        &self.service
    }

    /// 条目名。
    #[must_use]
    pub fn account(&self) -> &str {
        &self.account
    }
}

fn validate_field(field: &'static str, value: &str) -> Result<(), SecurityError> {
    let invalid = || SecurityError::InvalidReference {
        field,
        max: MAX_FIELD_LEN,
    };

    if value.is_empty() || value.chars().count() > MAX_FIELD_LEN {
        return Err(invalid());
    }

    // 控制字符会破坏钥匙库的 key 编码，也让日志出现不可见字符，直接拒绝。
    if value.chars().any(char::is_control) {
        return Err(invalid());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_reference() {
        let reference = CredentialRef::new("scp", "openalex").expect("合法引用");
        assert_eq!(reference.service(), "scp");
        assert_eq!(reference.account(), "openalex");
    }

    #[test]
    fn rejects_empty_or_oversized_fields() {
        assert!(CredentialRef::new("", "openalex").is_err());
        assert!(CredentialRef::new("scp", "").is_err());
        assert!(CredentialRef::new("scp", &"x".repeat(129)).is_err());
    }

    #[test]
    fn rejects_control_characters() {
        assert!(CredentialRef::new("scp", "bad\naccount").is_err());
    }

    #[test]
    fn debug_output_contains_no_secret() {
        // 引用类型根本没有 secret 字段；这里锁死这个事实，防止后续有人误加。
        let reference = CredentialRef::new("scp", "openalex").expect("合法引用");
        let debug = format!("{reference:?}");
        assert!(
            !debug.contains("secret"),
            "Debug 输出不得含 secret：{debug}"
        );
        assert!(!debug.contains("token"), "Debug 输出不得含 token：{debug}");
    }
}
