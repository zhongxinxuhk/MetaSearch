---
name: type-safety
description: Use when data crosses a boundary (DB, JSON, IPC, CSV) — enforces newtypes, explicit parsing, and forbids any/unknown leaks and stringly-typed fields.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 类型安全 / Type Safety

## 硬规则

1. **边界数据必须先解析成类型**。外部 JSON/CSV/DB 行 → `serde` 结构体或显式 `parse`，禁止裸 `serde_json::Value` 在业务层流动。
2. **ID 用 newtype**（`ProjectId`），禁止 `String`。
3. **枚举优于 bool 与字符串**。`AppState::Ready` 而非 `"ready"`；对外编码用 `code()`。
4. **TS 侧禁 `any`**，外部数据先 `unknown` 再收窄；开启 `strict` / `noUncheckedIndexedAccess`。
5. **DTO 类型以 Rust 为唯一真源**，前端由 `ts-rs`/`specta` 生成，禁止手抄。
6. **时间用 `OffsetDateTime`（UTC）**，序列化 RFC3339；不要把时间当字符串在业务层拼。
7. **数值尺度进类型或字段名**：`timeout_ms`、`progress`（0..1）。
8. **SQLite 列用 STRICT 表**，让类型错误在写入时报出来。

## 检查清单

- [ ] 边界处有显式解析
- [ ] 无 `String` 充当 ID
- [ ] 无 `bool` 表达三态以上
- [ ] 前端无 `any`
- [ ] DTO 类型未手抄

## 验证

```bash
grep -rn ": any" apps/frontend/src 2>/dev/null | head
grep -rn "serde_json::Value" crates --include=*.rs | head
cargo clippy --workspace --all-targets --all-features -- -D warnings
pnpm typecheck   # 前端接入后
```

## 反例

```rust
// 反例：字符串承载语义
fn set_state(s: String) { if s == "ready" { .. } }

// 正例：枚举 + 稳定编码
fn set_state(s: AppState) { if s.accepts_user_work() { .. } }
```
