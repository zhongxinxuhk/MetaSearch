---
name: code-simplification
description: Use when code works but is harder to read than necessary — reduces nesting, removes premature abstraction, and rewrites logic into the simplest form that still passes tests.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 代码简化 / Code Simplification

## 何时用

- 函数超过 40 行或嵌套超过 3 层。
- 出现 `if let Some(x) = ... { if x.is_ok() { ... } }` 这类可被 `?` + `let-else` 压平的写法。
- 为了"将来可能扩展"引入了只有一处调用的 trait / 泛型 / 中间层。

## 硬规则

1. **早返回代替嵌套**：能用 `let ... else { return ... }` 或 `?` 提前退出，就不许再加深一层缩进。
2. **一处调用的抽象不算抽象**：只有 1 个实现的 trait、只被调用 1 次的 helper，合并回调用点。
3. **中间变量要有名字价值**：`let tmp = foo(); bar(tmp);` 这种直接内联；只有命名能解释意图时才保留变量。
4. **布尔参数拆开**：`fn render(compact: bool)` 改成两个函数，调用点自解释。
5. **简化不得改变行为**：重构前后 `cargo test --workspace` 必须全绿，且不得修改断言。
6. **简化后行数减少不是目标**：可读性提升才是。为了少 2 行把逻辑塞进一行链式调用属于倒退。

## 检查清单

- [ ] 最深层嵌套 ≤ 3
- [ ] 没有单实现 trait、单调用 helper
- [ ] 没有 `unwrap` 换皮成 `if let Some`
- [ ] 没有为"参数对齐"而写的多余中间变量
- [ ] `cargo clippy` 无新告警
- [ ] 测试断言未被修改

## 验证

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
```

## 反例

```rust
// 反例：三层嵌套 + 无意义中间量
if let Some(store) = self.store.as_ref() {
    if store.is_ready() {
        let result = store.query(sql);
        if result.is_ok() {
            return result.unwrap();
        }
    }
}
None

// 正例
let store = self.store.as_ref()?;
if !store.is_ready() {
    return None;
}
store.query(sql).ok()
```
