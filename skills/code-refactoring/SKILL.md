---
name: code-refactoring
description: Use when restructuring existing code without changing behavior — enforces small reversible steps, test-first safety net, and no mixed feature work in the same change.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 代码重构 / Code Refactoring

## 何时用

- 要加新功能但现有结构放不下（先重构再加）。
- 职责错位：业务规则写在 Tauri 命令层、SQL 写在应用层。
- 命名与实际职责不符，导致每次读代码都要重新推理。

## 硬规则

1. **重构与功能改动分开提交**。同一个 commit 里既有结构调整又有行为变化，等于无法回滚。
2. **先有测试再重构**。目标模块没有测试就先补测试，不允许"重构完再说"。
3. **每步都能编译**。移动一个函数就 `cargo check` 一次，不要攒到最后一次性修 40 个错误。
4. **不改公开 API 的语义**。改签名可以，但要同步改所有调用方并在提交信息里写明。
5. **一次只做一种手法**：提取函数、内联、搬移模块、改命名，不要在同一轮混合。
6. **不顺手升级依赖**。重构期间的 `Cargo.toml` 变更必须为零。
7. **必须更新对应模块 README**（AGENTS.md 第 20 章），否则结构变更只存在于提交历史里。

## 检查清单

- [ ] 重构前测试是绿的
- [ ] 重构后测试仍绿，断言未改
- [ ] commit 里没有功能改动
- [ ] `Cargo.toml` 无变更
- [ ] 受影响模块 README 已更新
- [ ] 没有留下被注释掉的旧实现

## 验证

```bash
git diff --stat            # 确认只动了目标文件
cargo test --workspace
bash tools/check_docs.sh
```

## 手法优先级

1. 提取函数（最长函数先拆）
2. 搬移到正确层（跨层错位优先修）
3. 重命名（与职责对齐）
4. 提取类型（参数超过 4 个 → 结构体）
5. 合并重复（见 `dry-principle`）

上一步没做完不要跳到下一步。
