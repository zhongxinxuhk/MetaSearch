---
name: dependency-inversion
description: Use when a high-level policy depends on a low-level detail — defines a port (trait) in the inner layer and implements it in the infrastructure layer.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 依赖倒置 / Dependency Inversion

## 硬规则

1. **端口定义在内侧**：`scp-domain` / `scp-application` 定义 trait，`scp-db-sqlite` / `plugins/*` 实现。
2. **内侧不 import 外侧**。`scp-domain` 的依赖树里出现 `sqlx` 就是违规。
3. **注入在组合根**：`scp-kernel` 决定用哪个实现，业务代码只拿到 `&impl Trait` 或 `Arc<dyn Trait>`。
4. **trait 只出现在真有第二个实现或需要测试替身时**。单实现且无 mock 需求的 trait 是噪音。
5. **trait 方法 ≤ 7 个**，超出按用途拆分（ISP）。
6. **异步 trait 明确写法**：Rust 1.75+ 原生支持 `async fn in trait`，但 `dyn` 场景需要 `#[async_trait]`，二选一全项目统一。

## 检查清单

- [ ] 端口在内侧定义
- [ ] 内侧依赖树无基础设施 crate
- [ ] 实现在组合根注入
- [ ] trait 有第二个实现或测试替身
- [ ] 方法数 ≤ 7

## 验证

```bash
cargo tree -p scp-domain
cargo tree -p scp-application | grep -E "sqlx|tauri" && echo "违规：应用层不该依赖具体驱动" || echo "OK"
```

## 本项目示例

```rust
// scp-domain/src/ports.rs（内侧）
pub trait LiteratureRepo {
    fn count(&self) -> Result<usize, DomainError>;
}

// scp-db-sqlite（外侧实现）
impl LiteratureRepo for SqliteStore { .. }

// scp-kernel（组合根注入）
let kernel = Kernel { repo: Arc::new(store), .. };
```
