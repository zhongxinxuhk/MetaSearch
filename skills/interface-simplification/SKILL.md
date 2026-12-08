---
name: interface-simplification
description: Use when a public API, trait, or Tauri command has too many things to remember — reduces surface, removes optionality, and makes the common path obvious.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 接口简化 / Interface Simplification

## 硬规则

1. **一个能力一个入口**。同一件事不要既提供 `run()` 又提供 `run_with_options()` 又提供 `run_async()`。
2. **必填参数不设 `Option`**。可选参数用 Options 结构体 + `Default`，而不是 6 个 `Option<T>`。
3. **错误类型统一**。对外只有 `AppError`，不要暴露 5 种底层错误让前端自己 match。
4. **命令名固定动词前缀**：`project_create` / `search_run` / `analysis_run`（架构文档 17.1）。
5. **返回值只给 DTO**。不返回内部实体、不返回 `sqlx::Row`。
6. **不做"万能命令"**。一个命令干三件事等于没有接口设计。
7. **破坏性变更必须成对**：改名就改完所有调用方与文档，不留旧名兼容。

## 检查清单

- [ ] 公开项数量已最小化
- [ ] 无 `Option<T>` 参数超过 2 个
- [ ] 错误类型只有一种
- [ ] 命令名符合 `<域>_<动作>`
- [ ] 无兼容旧名残留

## 验证

```bash
# 列出对外命令面（接入 Tauri 后）
grep -rn "tauri::command" apps/desktop/src-tauri/src | wc -l
cargo doc -p scp-application --no-deps
```

## 反例

```rust
// 反例：一堆可选参数，调用方永远在猜
pub async fn run(a: Option<String>, b: Option<u64>, c: Option<bool>, d: Option<Vec<String>>) {}

// 正例
#[derive(Default)]
pub struct RunOptions { pub model: Option<String>, pub seed: u64, pub parallel: bool }
pub async fn run(options: RunOptions) {}
```
