---
name: architecture-refactoring
description: Use when crate boundaries, layering, or dependency direction must change — plans the move, keeps the build green at every step, and records an ADR.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 架构重构 / Architecture Refactoring

## 何时用

- 出现反向依赖（domain 依赖 DB、Tauri 命令写规则）。
- 某个 crate 变成"什么都干"的巨型模块。
- 新增一类能力时发现没有合适的落点。

## 硬规则

1. **先写 ADR 再动结构**。`docs/adr/ADR-XXX-<slug>.md`：背景、方案、取舍、影响、回滚方式。
2. **一次只移动一层**。这周拆 crate，就不要再顺手改表结构。
3. **每一步都保持可编译**。用 re-export 过渡（`pub use`），先搬家后删旧路径。
4. **依赖方向只能指向内侧**。`desktop → application → domain`，`infra` 实现 `domain` 的端口。
5. **移动后必须更新全部模块 README**（AGENTS.md 第 20 章）。
6. **不留兼容壳**。过渡期 `pub use` 必须在同一里程碑内移除，写进 ADR 的"清理期限"。
7. **拆 crate 的唯一理由是可测性与边界**，不是"看起来更专业"。拆完依赖树更乱就回滚。

## 检查清单

- [ ] 有 ADR 且写明回滚方式
- [ ] 依赖方向符合 AGENTS.md 5.1
- [ ] `cargo tree` 无反向依赖
- [ ] 过渡 `pub use` 有清理期限
- [ ] 所有受影响 README 已更新
- [ ] 门禁全绿

## 验证

```bash
cargo tree -p scp-domain          # 必须只有 serde/thiserror/ulid
cargo check --workspace
cargo test --workspace
bash tools/check_docs.sh
```

## 本项目分层基线

```text
frontend ──(Command/Event/DTO)──▶ desktop ──▶ application ──▶ kernel ──▶ db-sqlite
                                                    │
                                              domain（被依赖，不依赖别人）
```
