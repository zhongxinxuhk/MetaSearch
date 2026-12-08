---
name: function-optimization
description: Use when a function is too long, does too much, or has too many parameters — splits by responsibility and replaces boolean/flag parameters with types.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 函数优化 / Function Optimization

## 何时用

- 函数 > 40 行，或参数 > 4 个。
- 函数名里出现 `and` / `or` / `handle` / `process`。
- 返回值靠 `(bool, Option<T>)` 混着表达多种结果。

## 硬规则

1. **参数 > 4 个 → 传结构体**。`fn run(opts: RunOptions)` 比 7 个位置参数安全。
2. **布尔参数拆函数**。`fn export(path, compress: bool)` → `export` / `export_compressed`。
3. **一函数一职责**。名字里出现 `and` 就是两个函数。
4. **返回具名类型而非元组**。用 `struct RunOutcome { .. }`，别返回 `(usize, bool, String)`。
5. **纯计算与 IO 分离**。算的部分做成纯函数，IO 部分单独一层——纯函数才好测。
6. **`impl Trait` 优于泛型参数堆叠**。签名复杂度优先给调用方让路。

## 检查清单

- [ ] 最长函数 ≤ 40 行（超了必须有理由注释）
- [ ] 参数 ≤ 4 个，或已收进结构体
- [ ] 无布尔参数
- [ ] 返回类型具名
- [ ] 纯计算部分有单测

## 验证

```bash
# 找长函数
awk '/^[[:space:]]*(pub )?fn /{name=$0; start=NR} /^}/{if (NR-start>40) print FILENAME": "start": "name}' crates/**/*.rs 2>/dev/null
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

## 反例

```rust
// 反例：5 参数 + 布尔开关
fn import(path: &Path, dedupe: bool, ai: bool, strict: bool, limit: usize) {}

// 正例
pub struct ImportOptions { pub dedupe: bool, pub ai_enrich: bool, pub strict: bool, pub limit: Option<usize> }
fn import(path: &Path, options: &ImportOptions) {}
```
