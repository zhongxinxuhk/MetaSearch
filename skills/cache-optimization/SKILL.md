---
name: cache-optimization
description: Use when adding or fixing a cache — decides the key, the eviction policy, the invalidation trigger, and the memory ceiling before writing code.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 缓存优化 / Cache Optimization

## 硬规则

1. **缓存前先回答四问**：key 是什么、价值多大、何时失效、上限多少。任一答不上就不要加缓存。
2. **key 必须含全部影响结果的输入**。少一个参数就是脏读。
3. **必须有失效触发点**。写操作后主动失效，不能只靠 TTL。
4. **必须有内存上限**。`moka` / `lru` 带容量，禁止 `HashMap` 无界增长。
5. **不缓存用户敏感数据**到磁盘明文：凭证、令牌一律走系统密钥库。
6. **不缓存分析结果**当"最新"用——分析结果必须可复现，`analysis_run` 落库而非缓存。
7. **前端缓存交给 TanStack Query**，不要自建全局 Map。

## 检查清单

- [ ] key 覆盖所有输入
- [ ] 有主动失效点
- [ ] 有容量上限与淘汰策略
- [ ] 无敏感数据入缓存
- [ ] 有测试覆盖"写入后读到新值"

## 验证

```bash
grep -rn "HashMap<String" crates --include=*.rs | grep -i cache | head
cargo test --workspace
```

## 本项目建议

| 对象 | 策略 |
|---|---|
| 数据源 API 响应 | 内存 LRU，容量 200，TTL 10 分钟，检索结束即失效 |
| PDF 解析结果 | 磁盘按内容 SHA-256 存，不做内存缓存 |
| 连接池 | SQLx 自带，不要再套一层 |
| 图表数据 | 不缓存，重量级重建即可（分析本身已落库） |
