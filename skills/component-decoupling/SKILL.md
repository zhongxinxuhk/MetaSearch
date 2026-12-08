---
name: component-decoupling
description: Use when changing one module forces edits in unrelated ones — breaks the coupling via events, ports, or explicit parameters.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 组件解耦 / Component Decoupling

## 何时用

- 改 A 模块导致 B、C 模块编译失败。
- 前端组件直接读全局 store 的深层字段。
- 任务引擎直接调用检索模块的具体函数。

## 硬规则

1. **模块之间只通过公开 API 通信**，不共享内部可变状态。
2. **跨模块通知用事件**，不直接调用。任务进度通过 `TaskEventDTO` 传播（`task_id` + `sequence`）。
3. **前端组件 props 下传，事件上抛**。禁止组件直接 import 全局 store 的写方法。
4. **数据不共享，传快照**。传 `&Snapshot` 而不是 `Arc<RwLock<Live>>`。
5. **依赖单向**。A 依赖 B 后，B 不得反向依赖 A（AGENTS.md D-08）。
6. **共享状态只放组合根**。`Kernel` 持有 store，其他模块拿引用。

## 检查清单

- [ ] 无循环依赖（`cargo tree` 自查）
- [ ] 跨模块通过 API 或事件
- [ ] 前端组件无 store 直写
- [ ] 无共享可变全局状态
- [ ] 改一个模块不需要改无关模块

## 验证

```bash
cargo tree -p scp-application
grep -rn "static mut\|lazy_static\|OnceLock" crates --include=*.rs | head
```

## 反例

```rust
// 反例：领域函数直接吃具体进程全局
pub fn dedupe() { GLOBAL_STORE.lock().unwrap().delete_dupes(); }

// 正例：显式传参，可测且解耦
pub fn dedupe(repo: &mut impl LiteratureRepo) -> DedupReport { .. }
```
