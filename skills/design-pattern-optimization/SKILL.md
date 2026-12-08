---
name: design-pattern-optimization
description: Use when a pattern (or anti-pattern) appears in the codebase — picks the idiomatic Rust equivalent instead of translating OO patterns literally.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 设计模式优化 / Design Pattern Optimization

## Rust 惯用映射

| 经典模式 | 本项目写法 |
|---|---|
| 策略模式 | `enum` + `match`；需要开放扩展时用 `dyn Trait` |
| 工厂 | `fn new(kind: SourceKind) -> Result<Box<dyn Source>>` |
| 建造者 | `Options` 结构体 + `Default` + 链式 `with_*` |
| 观察者 | `tokio::sync::broadcast` 或 `TaskEventDTO` 事件流 |
| 装饰器 | 包装实现同一 trait 的结构体（限流、重试、日志） |
| 单例 | 组合根持有 `Arc<T>`，**不用** `static mut` / 全局 `OnceLock` 存业务对象 |
| 状态机 | `enum` + 封闭 `match`（见 `scp-domain::lifecycle`） |

## 硬规则

1. **优先用 `enum` 而不是继承**。Rust 没有继承，硬模拟只会得到一堆 trait 对象。
2. **`Box<dyn Trait>` 只在需要运行时多态时用**。编译期能定就用泛型或 `impl Trait`。
3. **禁止为模式而模式**。没有第二个实现的策略类、没有变化的工厂都不该存在。
4. **禁止全局可变单例**。
5. **模式引入必须有注释说明"如果不这样会怎样"**。

## 检查清单

- [ ] 使用了 Rust 惯用写法而非 OO 直译
- [ ] 每个 trait 对象都有明确的多态理由
- [ ] 无全局可变状态
- [ ] 新增模式有注释说明收益

## 验证

```bash
cargo clippy --workspace --all-targets --all-features -- -D warnings
grep -rn "Box<dyn" crates --include=*.rs | wc -l
```
