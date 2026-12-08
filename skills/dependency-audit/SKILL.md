---
name: dependency-audit
description: Use before merging dependencies or on a schedule — checks licenses against Apache-2.0, known CVEs, duplicate versions, and abandoned crates.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 依赖审计 / Dependency Audit

## 审计四项

| 项 | 工具 | 判定 |
|---|---|---|
| 协议 | `cargo deny check licenses` | 必须 Apache-2.0 兼容 |
| 漏洞 | `cargo audit` | 有已知 CVE → 升级或替换 |
| 重复版本 | `cargo tree -d` | 同一 crate 多版本 → 收敛 |
| 维护状态 | 人工 | 一年无提交 / 单维护者 → 评估替代 |

## 协议红线

**禁止引入** GPL / AGPL / SSPL 及任何强 copyleft 协议。
弱 copyleft（MPL / LGPL）需评估动态链接方式与分发义务后由 ADR 记录结论。

## 硬规则

1. 新依赖入库前必须给出协议结论，写进提交信息或 ADR。
2. 有 CVE 的依赖不得进入 `master`，除非有书面缓解方案。
3. 拒绝为一个小功能引入大依赖（见 `dependency-optimization`）。
4. 依赖版本只在 `[workspace.dependencies]` 声明。
5. 审计结果定期归档，不靠记忆。

## 首次接入步骤

```bash
cargo install cargo-deny cargo-audit
cat > deny.toml <<'EOF'
[licenses]
allow = ["Apache-2.0", "MIT", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Unicode-3.0", "Zlib"]
EOF
cargo deny check licenses
cargo audit
cargo tree -d
```

## 检查清单

- [ ] 全部依赖协议合规
- [ ] 无已知 CVE
- [ ] 无重复版本
- [ ] 无维护停滞的孤立依赖
- [ ] 审计结论有记录

## 验证

```bash
cargo deny check licenses 2>/dev/null || echo "cargo-deny 未安装"
cargo audit 2>/dev/null || echo "cargo-audit 未安装"
cargo tree -d
cargo check --workspace 2>&1 | grep unused_dependency
```
