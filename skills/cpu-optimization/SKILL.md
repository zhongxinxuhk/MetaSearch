---
name: cpu-optimization
description: Use when CPU is saturated by startup, search, or statistics — cuts redundant work, moves heavy compute off the async runtime, and adds parallelism only where measured.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# CPU 优化 / CPU Optimization

## 硬规则

1. **重计算不得占用 async 线程**。CPU 密集任务走 `spawn_blocking` 或专用线程池，否则整个运行时卡住。
2. **并行只在测量后进行**。`rayon` 引入前必须有串行基线；小数据集并行反而更慢。
3. **启动路径只做必要工作**。M0 启动应 < 1s；迁移、索引构建一律后台任务。
4. **避免重复解析**。同一 PDF、同一 SQL 结果不要在一次流程里算两遍；用缓存或提前传递。
5. **同步原语最小化**。锁的粒度按数据划分，不要用一个全局 `Mutex` 保护所有状态。
6. **release 构建才谈性能**。`--release` 与 debug 差 10 倍以上，所有性能结论必须基于 release。
7. **编译期优化留给用户**：`[profile.release]` 的 `lto` / `codegen-units` 变更必须单独提交并说明体积/时间影响。

## 检查清单

- [ ] 重计算已移出 async 上下文
- [ ] 有串行基线数字
- [ ] 无全局大锁
- [ ] 启动路径无阻塞重活
- [ ] 结论基于 `--release`

## 验证

```bash
cargo build --release
/usr/bin/time -l ./target/release/scp-desktop 2>&1 | grep -E "real|user|maximum"
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

## 本项目重点

- `scp-search`：多数据源并发抓取要独立限流，不能用全局无界并发（AGENTS.md 6.3）。
- `metastats-*`：研究数上千时的矩阵求逆是热点，优先检查算法阶数。
- `scp-document`：PDF 解析必须 `spawn_blocking`，且并发上限可配。
