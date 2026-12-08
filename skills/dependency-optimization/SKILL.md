---
name: dependency-optimization
description: Use when compile time or binary size grows, or a crate pulls a heavy tree — trims features, removes duplicates, and keeps versions centralized in the workspace.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 依赖优化 / Dependency Optimization

## 硬规则

1. **版本只在 `[workspace.dependencies]` 声明**，成员 crate 一律 `{ workspace = true }`。
2. **`default-features = false` 起步**，按需打开。参考现有 `sqlx` 只在需要时开 `macros` + `migrate`。
3. **引入前查三件事**：协议（必须兼容 Apache-2.0）、维护状态、依赖树体积。
4. **重复版本即缺陷**。`cargo tree -d` 出现同一 crate 多版本，必须收敛。
5. **不引"顺手"依赖**。为一个工具函数引一个框架，写 20 行自己实现更好。
6. **死依赖立即删**（见 `dead-code-elimination`），`unused_dependencies = "deny"` 已强制。
7. **重依赖要 ADR**：数据库驱动、图渲染、状态管理框架、协议不兼容库，先记 ADR 再引。

## 检查清单

- [ ] 新依赖有协议结论（Apache-2.0 兼容）
- [ ] 未开启不必要的默认 feature
- [ ] `cargo tree -d` 无重复版本
- [ ] 无死依赖
- [ ] 重依赖已有 ADR

## 验证

```bash
cargo tree -d
cargo tree --depth 1 -p scp-kernel
cargo check --workspace 2>&1 | grep unused_dependency
cargo deny check licenses    # 接入 cargo-deny 后
```

## 本项目已知取舍

- `sqlx`：必须同时开 `migrate` + `macros`，否则 `sqlx::migrate!` 不可用。
- `tokio`：只开 `rt-multi-thread` / `macros` / `signal`，不引全量。
- `tracing-subscriber`：只开 `env-filter`，需要 JSON 输出时再开 `json`。
