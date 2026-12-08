---
name: duplicate-code-detection
description: Use when auditing a module for near-identical blocks — provides concrete detection commands and a decision tree for merge vs keep separate.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 重复代码检测 / Duplicate Code Detection

## 何时用

- 模块代码量增长后定期体检。
- 评审时感觉"这段好像在哪见过"。
- 重构前的现状摸底。

## 检测手法（按成本排序）

1. **肉眼 + grep 关键行**：把可疑函数体第一行去掉缩进后 grep，出现 ≥2 次即可疑。
2. **结构相似度**：同一文件里参数名不同、逻辑相同的函数。
3. **jscpd（可选，跨语言）**：

```bash
npx jscpd --min-lines 8 --min-tokens 60 --format "rust,typescript" crates apps 2>/dev/null
```

4. **clippy 近似重复**：`cargo clippy -- -W clippy::if_same_then_else`。

## 决策树

```text
两段代码语义完全一致？
├─ 是 → 抽公共函数 / 常量（DRY）
└─ 否 → 未来会一起变吗？
     ├─ 会 → 抽 trait + 各自实现（不是把分支塞进一个函数）
     └─ 不会 → 保持独立，各自演化
```

## 硬规则

1. **合并前先问"会一起变吗"**。答案是否，合并就是负债。
2. **不把 5 个数据源的选择逻辑塞进一个 200 行 `match`**，那是把重复伪装成复用。
3. **测试里的重复不要合并**。
4. **SQL 重复意味着表边界问题**，改边界，不抄 SQL。

## 检查清单

- [ ] 可疑重复已逐条归类（合并 / 保持）
- [ ] 合并后没有产生布尔参数或巨型 match
- [ ] 合并后行数减少且可读性提升
- [ ] 门禁全绿

## 验证

```bash
grep -rnE "fn [a-z_]+\(" crates --include=*.rs | awk -F: '{print $3}' | sort | uniq -d | head
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
```
