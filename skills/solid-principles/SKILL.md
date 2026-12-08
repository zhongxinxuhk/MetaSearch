---
name: solid-principles
description: Use when designing or reviewing module boundaries, traits, and dependencies — applies SRP/OCP/LSP/ISP/DIP to Rust crates and Tauri command layers.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# SOLID 原则

## 何时用

- 新增 crate / 新 trait / 新命令分组时。
- 一个结构体开始承担"读数据 + 算数据 + 格式化"多种职责时。
- 修改某个实现时被迫改 trait 定义，导致所有实现方都要动。

## 硬规则（映射到本项目）

| 原则 | 本项目落地 |
|---|---|
| SRP 单一职责 | 一个 crate 一句话能说清职责（见各 README 第 1 节）。`scp-kernel` 不写 SQL，`scp-application` 不写规则 |
| OCP 开闭 | 新增数据源 = 新增 `plugins/` 目录 + 实现 trait，**不改** `scp-search` |
| LSP 里氏替换 | 所有 `LiteratureSource` 实现必须支持分页与取消；不支持的不许实现该 trait |
| ISP 接口隔离 | 不做一个 30 方法的 `Repository` 巨型 trait；按用途拆 `Reader` / `Writer` |
| DIP 依赖倒置 | `scp-domain` 定义 trait，`scp-db-sqlite` 实现；domain 不 import 基础设施 |

## 检查清单

- [ ] 每个 crate 的职责能用一句话说完，且与 README 第 1 节一致
- [ ] 新增能力靠新增实现而非修改既有 `match`
- [ ] trait 方法数 ≤ 7，超出则拆分
- [ ] 抽象层不 import 具体实现 crate
- [ ] 没有为了复用而让下层依赖上层

## 验证

```bash
# 反向依赖自查：不应出现 domain -> db/tauri
cargo tree -p scp-domain
cargo tree -p scp-db-sqlite
```

## 反例

```rust
// 反例：domain 里 import 了 SQLite 实现，DIP 被破坏
use scp_db_sqlite::SqliteStore;

pub fn dedupe(store: &SqliteStore) -> ...   // 领域层被存储绑死

// 正例：domain 定义端口，实现方在基础设施层
pub trait LiteratureRepo { fn all(&self) -> Vec<Record>; }
pub fn dedupe(repo: &impl LiteratureRepo) -> ...
```
