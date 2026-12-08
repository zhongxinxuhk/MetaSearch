---
name: literature-search
description: Use when implementing retrieval strategies or source connectors — enforces reproducible queries, per-source rate limits, and full audit of what was executed.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 文献检索 / Literature Search

## 硬规则

1. **检索可复现**：每次检索落库策略版本、数据源版本、**实际执行的检索式**、执行时间、分页游标、原始响应摘要、失败页与重试记录、最终导入数。
2. **策略版本化**：改检索式产生新版本，旧版本不可改（历史记录要能引用当时的确切式子）。
3. **每个数据源独立限流**，遵守其 API 条款（OpenAlex / Crossref / Semantic Scholar 有明确速率限制）。
4. **必须支持取消**；取消后保留已抓取部分并标记为不完整。
5. **分页必须处理**：游标/offset、末页探测、重复页去重。
6. **不绕过任何访问控制**；机构订阅内容只由用户配置其合法账户。
7. **字段映射显式**：源字段 → 统一 `Record`，缺失字段留空不猜。
8. **不静默丢弃**：解析失败的行记入 `failed_records` 并在 UI 可见。

## 检索记录结构（必须落库）

```
search_run_id, strategy_version, source, source_version,
executed_query (原文), executed_at, page_cursor,
total_fetched, total_imported, failed_pages[], retry_count
```

## 检查清单

- [ ] 检索式原文落库
- [ ] 策略有版本
- [ ] 独立限流
- [ ] 可取消且标记不完整
- [ ] 分页无重复/漏页
- [ ] 失败记录可见
- [ ] 无越权访问

## 验证

```bash
cargo test -p scp-search
cargo test -p scp-connectors
```

## 常用策略要素（PICO / PECO）

| 要素 | 作用 |
|---|---|
| Population | 人群限定 |
| Intervention / Exposure | 干预或暴露 |
| Comparator | 对照 |
| Outcome | 结局 |
| Study design | 研究类型过滤（RCT / 观察性） |

检索式必须先能人工在源站点复现，再谈自动化。
