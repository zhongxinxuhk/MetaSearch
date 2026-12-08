// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 权限词汇表。
//!
//! 权限是**封闭枚举**而不是自由字符串：manifest 里出现未登记的权限会直接解码失败。
//! 这样"写了权限但宿主不认识"不会变成静默降级，也不会给插件留下试探空间。

use std::fmt;

use serde::{Deserialize, Serialize};

/// 插件可申请的权限。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Permission {
    /// 发起网络连接（宿主仍需按域名白名单放行）。
    #[serde(rename = "net.connect")]
    NetConnect,
    /// 读取自己的插件目录。
    #[serde(rename = "fs.read.plugin")]
    FsReadPlugin,
    /// 写入自己的插件目录。
    #[serde(rename = "fs.write.plugin")]
    FsWritePlugin,
    /// 获取宿主发放的临时凭证句柄（不是明文密钥）。
    #[serde(rename = "credential.read")]
    CredentialRead,
    /// 申请宿主渲染通道（仅 WASM 渲染器需要）。
    #[serde(rename = "chart.render")]
    ChartRender,
    /// 向 IM 目标推送数据。
    #[serde(rename = "im.sync")]
    ImSync,
}

impl Permission {
    /// 稳定编码，与 manifest 字面量一致。
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::NetConnect => "net.connect",
            Self::FsReadPlugin => "fs.read.plugin",
            Self::FsWritePlugin => "fs.write.plugin",
            Self::CredentialRead => "credential.read",
            Self::ChartRender => "chart.render",
            Self::ImSync => "im.sync",
        }
    }

    /// 是否属于高风险权限（安装界面必须显著提示）。
    ///
    /// 判定口径：能触达用户数据或外部世界的权限。
    #[must_use]
    pub const fn is_sensitive(&self) -> bool {
        matches!(
            self,
            Self::NetConnect | Self::CredentialRead | Self::ImSync | Self::FsWritePlugin
        )
    }
}

impl fmt::Display for Permission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_match_serde() {
        for permission in [
            Permission::NetConnect,
            Permission::CredentialRead,
            Permission::ChartRender,
        ] {
            let json = serde_json::to_string(&permission).expect("序列化权限");
            assert_eq!(json, format!("\"{}\"", permission.code()));
        }
    }

    #[test]
    fn unknown_permission_is_rejected() {
        let result = serde_json::from_str::<Permission>("\"fs.read.all\"");
        assert!(result.is_err(), "未登记的权限必须解码失败");
    }

    #[test]
    fn sensitivity_flags() {
        assert!(Permission::CredentialRead.is_sensitive());
        assert!(!Permission::ChartRender.is_sensitive());
    }
}
