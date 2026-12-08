---
name: rust-engineering
description: MUST be used for any Rust change in SCP — the baseline playbook for error handling, async, types, formatting, clippy, and test gates.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# Rust 工程规范 / Rust Engineering

**任何 Rust 改动默认触发本 skill。** 以下条目违反任一即为阻断。

## 强制基线

```toml
edition = "2024"
resolver = "3"
[workspace.lints.rust]  unsafe_code = "forbid"
[workspace.lints.clippy] dbg_macro/todo/unimplemented = "deny"
[workspace.lints.cargo]  unused_dependencies = "deny"
```

## 错误处理

- 库层 `thiserror` 具名枚举；公共 API 禁止 `Box<dyn Error>`。
- `anyhow` 只在二进制入口、Tauri 命令边界、测试中使用。
- 生产路径禁 `unwrap` / `expect` / `panic!` / 越界索引。
- 禁 `let _ = result;` 吞错。

## 异步

- 统一 Tokio，禁自建 runtime。
- async 内禁阻塞：`spawn_blocking`。
- 禁 `MutexGuard` 跨 `.await`。
- 并发必须有界；长任务必须可取消。

## 类型与数据

- ID 用 newtype（`ProjectId`），ULID 生成。
- 时间统一 UTC + RFC3339，展示层转本地。
- 统计用 `f64` + 容差比较，禁 `==`。
- 禁 `unsafe`（`forbid` 已拦截）。

## 组织

- `lib.rs` 只做声明与 `pub use`。
- 单文件 ≤ 500 行，单函数 ≤ 40 行。
- crate 级 `//!` 文档必须写明职责 / 边界 / 不做什么。
- `pub` 项必须有 `///`；复杂逻辑必须有具体示例。

## 门禁

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo check --workspace
cargo test --workspace
bash tools/check_headers.sh && bash tools/check_docs.sh
```

## 评审必查

- [ ] 无 `unwrap` / `panic!`
- [ ] 依赖方向未破坏
- [ ] 无死依赖（`unused_dependencies` 已绿）
- [ ] 注释解释"为什么"，公开项有文档
- [ ] 模块 README 已同步
- [ ] 门禁全绿

## 常见误区

| 误区 | 事实 |
|---|---|
| "测试里 unwrap 无所谓" | 测试里可以，但 `expect` 必须写清期望 |
| "先 allow 掉回头再修" | 回头不会来，`allow` 就是删除决策 |
| "泛型越多越灵活" | 单实现泛型只增加编译时间与阅读负担 |
