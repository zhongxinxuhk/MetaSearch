---
name: security-code-audit
description: Use when touching credentials, network, file import, plugins, or updates — audits against the project's security rules and refuses unsafe shortcuts.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 安全代码审计 / Security Code Audit

## 审计清单（对应 AGENTS.md 第 11 章）

| # | 检查项 | 判定 |
|---|---|---|
| 1 | 凭证是否只存 `credential_ref`，实际值进系统钥匙库 | 否 → 阻断 |
| 2 | 源码/测试/fixture 中是否有 API Key、密码、私钥、连接串 | 有 → 阻断 |
| 3 | 日志是否打印了全文、Prompt、令牌、完整连接串 | 有 → 阻断 |
| 4 | 外部请求是否有 timeout、重试上限、域名策略 | 缺 → 阻断 |
| 5 | 文件导入是否校验 MIME / 大小 / 路径 | 缺 → 阻断 |
| 6 | 解压是否防路径穿越（`../`、绝对路径、符号链接） | 缺 → 阻断 |
| 7 | TLS 是否默认校验证书 | 关 → 阻断 |
| 8 | 插件安装是否校验来源 / 签名 / 权限差异 | 缺 → 阻断 |
| 9 | 更新包签名私钥是否只在 CI Secret | 否 → 阻断 |
| 10 | 诊断包导出前是否脱敏并经用户确认 | 否 → 阻断 |

## 硬规则

1. **外部数据库连接默认只读**，不提供 DDL/DELETE/DROP。
2. **SQL 一律参数绑定**。
3. **不绕过登录、验证码、付费墙、访问控制**。
4. **在线全文与 AI 处理只针对开放许可或用户合法授权内容**。
5. **审计日志只追加**，不允许修改历史。

## 常查命令

```bash
grep -rniE "(api[_-]?key|secret|password|token)\s*=\s*\"" crates apps docs --include=* -l
grep -rn "danger_accept_invalid_certs\|no_verify\|InsecureSkipVerify" crates apps
grep -rn "format!(\"SELECT\|format!(\"INSERT\|format!(\"DELETE" crates
grep -rn "read_to_end\|std::fs::remove_dir_all" crates
```

## 验证

```bash
cargo audit           # 接入后
cargo deny check      # 接入后
cargo clippy --workspace --all-targets --all-features -- -D warnings
```
