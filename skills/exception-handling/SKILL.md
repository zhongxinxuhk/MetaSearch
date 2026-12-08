---
name: exception-handling
description: Use when adding error paths — maps Rust error handling to the project's thiserror/anyhow policy and forbids unwrap, panic, and swallowed Results.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 异常处理 / Error Handling

## 分层策略

| 层 | 允许 | 禁止 |
|---|---|---|
| `scp-domain` / `metastats-*` | `thiserror` 具名枚举 | `anyhow`、`unwrap`、`panic!` |
| `scp-db-sqlite` / `ms-*` 基础设施 | `thiserror` + `#[from]` | 吞掉 `Result` |
| `scp-application` | `AppError` 统一对外 | 暴露底层错误类型给前端 |
| `desktop`（main/命令） | `anyhow` 允许在此收敛 | 业务规则 |

## 硬规则

1. **生产路径禁止** `unwrap()` / `expect()` / `panic!()` / 越界索引。
2. **禁止 `let _ = result;`**。要忽略用 `result.ok();` 或注释原因。
3. **错误要带上下文**：哪个数据源、哪个文件、哪个阶段。但**不带**凭证与全文。
4. **一错误一语义**。`DbError::Migrate` 与 `DbError::Sqlx` 不能混成一个 `Other`。
5. **错误不吞**。UI 命令失败必须进入用户可见错误态并记 `trace_id`。
6. **恢复策略显式**：可重试 / 需用户介入 / 致命，三者必须有区分（用枚举变体，不用 bool）。
7. **`?` 优先**，不要手写 `match` 转错误。
8. **测试里 `expect` 允许**，但必须写清期望什么。

## 检查清单

- [ ] 生产路径无 `unwrap` / `panic!`
- [ ] 无吞错
- [ ] 错误带阶段信息
- [ ] 可恢复性有区分
- [ ] 底层错误类型未泄漏到 DTO

## 验证

```bash
grep -rn "unwrap()\|expect(\|panic!(" crates --include=*.rs | grep -v "cfg(test)" | head -20
cargo clippy --workspace --all-targets --all-features -- -D warnings
```
