---
name: software-architecture
description: Use before structural decisions — evaluate options against the project's layering, record an ADR, and avoid speculative abstraction.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 软件架构 / Software Architecture

## 决策流程

```text
需求 → 落在哪一层？ → 有无现成端口？ → 需要新 crate 吗？
                                        ├─ 不需要 → 加类型/函数
                                        └─ 需要 → 写 ADR → 建 crate + README + 文件头
```

## 本项目不变量

1. **本地优先**：断网时除在线检索/AI/飞书同步外全流程可用。
2. **SQLite 是业务主库**，DuckDB 只做分析。
3. **可追溯可复现**：检索式、筛选决策、分析参数、算法版本全部落库。
4. **分层单向**：`desktop → application → kernel → infrastructure`，`domain` 被依赖不依赖。
5. **AI 不覆盖人工结论**，两列存储分别留痕。
6. **外部数据库只读**。

## ADR 模板

```markdown
# ADR-00X <标题>

## 背景
## 方案（≥2 个）
## 取舍（性能/复杂度/迁移成本/风险）
## 结论
## 影响面（crate、迁移、DTO、文档）
## 回滚方式
```

## 硬规则

- **不做推测性抽象**：没有第二个用例就不建 trait/泛型/插件点。
- **不提前占位**：M0 不建 M2 的表、不建空 crate。
- **一次只改一个维度**（分层 / 表结构 / 协议）。
- **结论必须可回滚**，ADR 里写清回滚方式。

## 检查清单

- [ ] 有不变量被破坏吗
- [ ] ADR 已写
- [ ] 方案至少两个且比较过
- [ ] 影响面覆盖迁移与 DTO
- [ ] 回滚方式明确

## 验证

```bash
cargo tree -p scp-domain
bash tools/check_docs.sh
```

## 已定架构决策

| 编号 | 内容 |
|---|---|
| ADR-001 | Tauri 2 + Rust（架构文档 24 章） |
| — | SQLx 作为 SQLite 驱动，迁移编译期嵌入 |
| — | 虚拟 Workspace + 统一 `[workspace.lints]` |
