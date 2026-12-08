---
name: dead-code-elimination
description: Use after any feature work or when cargo reports unused items — removes unused dependencies, functions, fields, and modules immediately instead of leaving them for later.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 死代码清理 / Dead Code Elimination

## 何时用

- 每次功能改动的收尾阶段（AGENTS.md DoD 强制项）。
- `cargo check` 报 `unused dependency` / `never used` / `never read`。
- 发现 `#[allow(dead_code)]`、注释掉的代码块、"先留着"的模块。

## 硬规则

1. **当场删，不留到下次**。删除后需要时可以从 git 历史取回，成本远低于长年积累的噪音。
2. **依赖先删**。`Cargo.toml` 里的死依赖会拖慢编译并扩大供应链面；`unused_dependencies = "deny"` 已强制拦截。
3. **`#[allow(dead_code)]` 一律禁止**。它把"该删"变成"假装在用"。
4. **注释掉的代码一律删除**。要保留方案就写进 ADR，不要躺在源码里。
5. **空模块 / 纯 `mod` 占位文件删除**。等真需要时再建。
6. **唯一例外**：expand-contract 迁移期保留的旧字段/旧列，必须注释写明"保留到哪个版本、由哪个迁移移除"。

## 检查清单

- [ ] `cargo check --workspace` 无 unused 告警
- [ ] `grep -rn "allow(dead_code)"` 结果为空
- [ ] 无被注释掉的代码块（`^\s*//\s*(fn|let|pub|struct|impl)`）
- [ ] 无空 `mod` 文件
- [ ] `[workspace] members` 与 `[workspace.dependencies]` 与实际成员一致
- [ ] 删除后门禁全绿

## 验证

```bash
cargo check --workspace 2>&1 | grep -E "unused|never used|never read"
grep -rn "allow(dead_code)" crates apps || echo "OK: 无 allow(dead_code)"
grep -rnE "^\s*//\s*(fn |pub fn |let |struct |impl )" crates apps --include=*.rs || echo "OK: 无注释代码"
cargo test --workspace
```

## 本项目已清理记录

- `scp-desktop` 曾声明未使用的 `scp-domain` 依赖 → 已移除，并由 `unused_dependencies = "deny"` 防止复发。
- 根目录 hello-world `src/main.rs` 在 Workspace 拆分后删除，入口迁到 `apps/desktop/src-tauri`。
