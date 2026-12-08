---
name: async-optimization
description: Use when writing Tokio async code — prevents blocking the runtime, lock-across-await, unbounded concurrency, and uncancellable long tasks.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 异步优化 / Async Optimization

## 硬规则

1. **async 里禁止阻塞**：同步文件 IO、CPU 重活、阻塞型 DB 驱动一律 `spawn_blocking`。
2. **`MutexGuard` 不得跨 `.await`**。需要跨 await 时用 `tokio::sync::Mutex`，并思考是否真需要。
3. **并发必须设上限**。每个数据源独立信号量 + 限流，禁止 `futures::future::join_all` 无界展开。
4. **长任务必须可取消**：所有循环检查 `CancellationToken`，收到即 `return`，不留半成品。
5. **不 `.await` 一个永不返回的 future**。所有外部调用必须带 `tokio::time::timeout`。
6. **禁止自建 runtime**。全项目统一 `#[tokio::main]` 或 `Builder::new_multi_thread`。
7. **`select!` 分支必须穷尽后果**：被取消的那一支要能安全丢弃（幂等或可回滚）。

## 检查清单

- [ ] async fn 内无 `std::fs` / CPU 密集循环
- [ ] 无 `MutexGuard` 跨 await
- [ ] 并发有 `Semaphore` 或 `buffer_unordered(n)`
- [ ] 外部 IO 有 timeout
- [ ] 长任务检查取消信号

## 验证

```bash
cargo clippy --workspace --all-targets --all-features -- -D warnings
grep -rn "join_all\|block_on\|std::fs::" crates --include=*.rs | head
```

## 反例

```rust
// 反例：无界并发 + 无超时
let futs = urls.iter().map(|u| fetch(u));
join_all(futs).await;

// 正例：限流 + 超时
let permits = Arc::new(Semaphore::new(4));
stream::iter(urls)
    .map(|u| { let p = permits.clone(); async move {
        let _g = p.acquire().await?;
        timeout(Duration::from_secs(20), fetch(u)).await?
    }})
    .buffer_unordered(4)
    .collect::<Vec<_>>()
    .await;
```
