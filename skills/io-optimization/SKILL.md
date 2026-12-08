---
name: io-optimization
description: Use when file or network IO dominates runtime — applies buffering, batching, atomic writes, and bounded parallelism.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# IO 优化 / IO Optimization

## 硬规则

1. **必须缓冲**：`BufReader` / `BufWriter`，禁止逐字节读写。
2. **大文件流式处理**，不 `read_to_end` 整个 PDF。
3. **写文件必须原子**：写临时文件 → 校验 → `rename`。禁止直接写目标路径（AGENTS.md 第 12 章）。
4. **IO 放 `spawn_blocking`**，不占 async 线程。
5. **网络请求必带 timeout + 重试上限**，禁止无超时调用（AGENTS.md 第 11 章）。
6. **并发 IO 设上限**，PDF 解析、全文下载、数据源抓取各自独立配额。
7. **文件内容寻址**：以 SHA-256 命名对象，天然去重且可校验。

## 检查清单

- [ ] 无 `read_to_end` 处理大文件
- [ ] 写出走临时文件 + rename
- [ ] 网络调用有 timeout
- [ ] IO 在 blocking 线程池
- [ ] 并发有上限

## 验证

```bash
grep -rn "read_to_end\|std::fs::write" crates --include=*.rs | head
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

## 反例

```rust
// 反例：直接写目标文件，中途失败留下半个文件
std::fs::write(&target, bytes)?;

// 正例：临时文件 + 原子替换
let tmp = target.with_extension("tmp");
std::fs::write(&tmp, bytes)?;
std::fs::rename(&tmp, &target)?;
```
