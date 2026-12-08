---
name: dry-principle
description: Use when the same logic appears more than twice — decides what to extract and, more importantly, what NOT to unify.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# DRY 原则 / Don't Repeat Yourself

## 何时用

- 同一段逻辑（不是长得像，而是语义相同）出现在 ≥3 处。
- 同一个常量/字面量散落多处（如 `"scp.db"`、`"install_id"`）。
- 同一个错误构造模式反复手写。

## 硬规则

1. **重复三次才抽象**。两处相似先放着，第三个出现时再合并——提前抽象会猜错变化方向。
2. **语义相同才合并**。长得像但会独立演化的两段代码合并后必然长满布尔参数。
3. **字符串常量必须集中**。表名、元信息 key、事件名一律定义成 `pub const`，禁止散落。
4. **测试代码允许重复**。测试里刻意写全流程比抽 helper 更易读，不要为了 DRY 把测试抽成框架。
5. **SQL 不跨模块复用**。相同 SQL 在不同仓储里出现，说明表边界划分有问题，改边界而不是抄 SQL。
6. **文档不追求 DRY**。README 与 AGENTS.md 允许各自陈述同一条规则，读者不该被强制跳转。

## 检查清单

- [ ] 抽出的函数有明确单一职责，不是"一堆 if 的容器"
- [ ] 抽象后调用方代码变短且更清楚
- [ ] 没有新增布尔参数
- [ ] 常量已集中到 `pub const` 或配置结构
- [ ] 测试未被过度抽象

## 验证

```bash
# 找可疑重复字面量（Rust 侧）
grep -rn '"[a-z_]\{4,\}"' crates --include=*.rs | grep -v 'const ' | head -30
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

## 已知的反模式

把 5 个数据源的"取字段"逻辑抽成一个 200 行的 `match source { ... }`——
这不是 DRY，是把 5 份独立实现塞进一个函数。正确做法是 trait + 各自实现（见 `dependency-inversion`）。
