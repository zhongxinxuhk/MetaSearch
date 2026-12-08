---
name: static-code-analysis
description: Use before every commit and in CI — runs fmt/clippy/header/docs checks and interprets findings instead of suppressing them.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 静态代码分析 / Static Code Analysis

## 门禁命令（缺一不可）

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo check --workspace                        # 含 unused_dependencies = deny
bash tools/check_headers.sh
bash tools/check_docs.sh
```

## 硬规则

1. **`-D warnings` 是底线**。允许告警等于允许腐化。
2. **禁止无理由 `#[allow(...)]`**。必须同行写理由，例如
   `#[allow(clippy::too_many_arguments)] // DTO 字段由外部 schema 固定`。
3. **禁止关掉整个 lint 组**（如 `#![allow(clippy::all)]`）。
4. **告警要读，不要搜"如何消除"**。clippy 说的通常是真的。
5. **可选工具（接入后必跑）**：`cargo deny check licenses`、`cargo audit`、`cargo udeps`。

## 结果解读顺序

1. `error` → 必修。
2. `unused_dependencies` → 删依赖（见 `dead-code-elimination`）。
3. `clippy::` 逻辑类（`needless_range_loop`、`ptr_arg`、`redundant_clone`）→ 按建议改。
4. `clippy::style` → 按建议改。
5. 实在不宜改 → 局部 `allow` + 理由注释。

## 检查清单

- [ ] 五条门禁全绿
- [ ] 新增 `allow` 都有理由
- [ ] 没有 `--cap-lints`、`-A warnings` 之类绕过
- [ ] CI 与本机结果一致

## 验证

```bash
cargo clippy --workspace --all-targets --all-features -- -D warnings 2>&1 | tail -5
bash tools/check_headers.sh && bash tools/check_docs.sh
```
