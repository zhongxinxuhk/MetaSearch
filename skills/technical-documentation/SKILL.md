---
name: technical-documentation
description: Use when writing module READMEs, ADRs, or user docs — enforces the six-section module README, factual specificity, and same-commit updates.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 技术文档 / Technical Documentation

## 三类文档

| 类型 | 位置 | 读者 |
|---|---|---|
| 模块 README | 每个 crate / 目录 | 要改这个模块的人 |
| ADR | `docs/adr/` | 要做架构决策的人 |
| 用户文档 | `docs/user/`（后续） | 最终用户 |

## 模块 README 六段（AGENTS.md 第 20 章）

1. 模块信息（层、责任、上下游、状态）
2. 组成结构（目录树 + 每个文件一句话）
3. 架构设计（关键类型、数据流、取舍、ASCII 图）
4. 服务流程（编号步骤 + 输入输出）
5. 边界与不做
6. 变更记录（可选）

## 硬规则

1. **写具体事实**：类型名、函数名、文件路径、命令。禁止"提升可维护性"这类空话。
2. **不复制架构文档**。README 写本模块的实际情况。
3. **代码块必须与真实代码一致**，改代码就改示例。
4. **同提交更新**：结构/流程/依赖变化 → 同一次提交改 README。
5. **术语中英双语**：`异质性（heterogeneity）`。
6. **数字必须可追溯**：性能、规模结论要说明测量条件。
7. **禁止"待补充"**。没内容的章节就删掉整个文档，别留空壳。

## 检查清单

- [ ] 六段齐全
- [ ] 有具体文件/类型名
- [ ] 代码块与实现一致
- [ ] 无"待补充"
- [ ] `bash tools/check_docs.sh` 通过

## 验证

```bash
bash tools/check_docs.sh
```

## ADR 写作要点

- 至少两个方案并比较。
- 写清影响面：crate、迁移、DTO、文档。
- 写清回滚方式。
- 编号延续架构文档第 24 章。
