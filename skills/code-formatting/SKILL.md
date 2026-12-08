---
name: code-formatting
description: Use before every commit and when formatting disputes arise — rustfmt and prettier are the only sources of truth, no manual alignment.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 代码格式化 / Code Formatting

## 硬规则

1. **rustfmt 是唯一真源**。`rustfmt.toml` 固定 `edition = "2024"`、`max_width = 100`、`use_small_heuristics = "Default"`。禁止个人本地覆盖。
2. **Prettier 是前端唯一真源**（接入前端后）。禁止手动对齐、禁止用 ESLint 管缩进。
3. **禁止为对齐手工加空格**：

```rust
// 禁止
let a    = 1;
let bbbb = 2;

// 正确：让 rustfmt 决定
let a = 1;
let bbbb = 2;
```

4. **禁止在 `rustfmt.toml` 里加 `skip_children` / `ignore` 绕过格式化**。
5. **生成物豁免**：`target/`、`node_modules/`、`dist/`、`*.generated.ts` 不参与格式化。
6. **格式化提交单独成 commit**。和功能改动混在一起会让 diff 无法阅读。

## 检查清单

- [ ] `cargo fmt --all -- --check` 通过
- [ ] 提交里没有"纯对齐空格"的 diff
- [ ] 没有改动 `rustfmt.toml`
- [ ] 前端已配 Prettier 且 `pnpm lint` 通过（前端接入后）

## 验证

```bash
cargo fmt --all -- --check
cargo fmt --all -- --check || cargo fmt --all   # 需要修时统一跑一次
pnpm prettier --check "apps/frontend/**/*.{ts,tsx,css}"   # 前端接入后
```

## 说明

格式化冲突唯一允许的解法：改 `rustfmt.toml` 并单独提交，说明为什么默认样式不适合。
不接受"某段代码格式化后变难看所以手写"。
