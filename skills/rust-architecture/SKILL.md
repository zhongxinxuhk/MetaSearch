---
name: rust-architecture
description: Use when designing crate layout, traits, or feature boundaries in Rust — covers workspace composition, newtype discipline, and trait object trade-offs.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# Rust 架构 / Rust Architecture

## Workspace 组织

- 虚拟 manifest（`[workspace]` + members），根目录不放包。
- `[workspace.package]` 统一 `version` / `edition` / `license` / `authors` / `repository` / `rust-version`。
- `[workspace.dependencies]` 统一版本；成员一律 `{ workspace = true }`。
- `[workspace.lints]` 统一 lint；成员 `[lints] workspace = true`。

## crate 拆分原则

| 原则 | 落地 |
|---|---|
| 按变更原因拆 | `scp-domain` / `scp-db-sqlite` / `scp-kernel` 改动原因不同 |
| 按依赖方向拆 | 内侧不依赖外侧 |
| 按可测性拆 | 统计核心必须能脱离 DB/UI 单测 |
| 不为拆而拆 | 拆完 `cargo tree` 更乱就回滚 |

## 泛型 vs trait object

```text
编译期已知实现 → impl Trait / 泛型（零成本，单态化）
运行期才定实现 → Box<dyn Trait> / Arc<dyn Trait>（数据源插件、AI Provider）
```

禁用 trait object 的场景：热路径、需要 `const` 泛型、需要返回值类型推断。

## newtype 纪律

- 每个对外 ID 一个 newtype（`WorkspaceId` / `ProjectId` / `TaskId` / `AnalysisRunId`）。
- 单位进 newtype：`Millis(u64)` 而非裸 `u64`。
- 校验在构造时完成：`Email::parse` 返回 `Result`，之后结构体里不存非法值。

## 模块可见性

- `pub` 只在真需要跨 crate 时用；跨 crate 内部共享用 `pub(crate)`。
- 禁止 `pub use` 整模块重导出（`pub use foo::*`），会破坏依赖可见性。

## 检查清单

- [ ] 依赖方向单向且符合 AGENTS.md 5.1
- [ ] 新增 crate 有 README + `//!` 文档 + 元信息
- [ ] 泛型 / trait object 选择有理由
- [ ] ID 全部 newtype
- [ ] 无 `pub use x::*`

## 验证

```bash
cargo tree -p scp-domain
cargo tree -d
grep -rn "pub use .*::\*" crates --include=*.rs
```

## 本项目 crate 蓝图

已落地 6 个（domain / observability / db-sqlite / kernel / application / desktop）。
其余 30+ crate（search / dedup / extraction / metastats-* 等）按里程碑逐个建，
**禁止提前创建空壳**（AGENTS.md 6.7）。
