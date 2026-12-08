---
name: ai-data-extraction
description: Use when wiring LLM extraction — enforces provider abstraction, evidence anchoring, no silent overwrite of human data, and cost/latency bounds.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# AI 数据提取 / AI Data Extraction

## 硬规则

1. **AI 结果不覆盖人工数据**（AGENTS.md 2.3）。两列存储、分别留痕、显式选择"采用 AI 建议"。
2. **每条 AI 产出必须带证据锚点**：原文片段 + 页码/偏移。无锚点视为不可用。
3. **Provider 抽象**：统一 `AiProvider` trait，禁止业务代码直连某家 SDK。
4. **Prompt 版本化**：prompt 变更即版本变更，落库以便复现。
5. **结构化输出**：强制 JSON schema 校验；解析失败重试一次后标 `LowConfidence`，不猜。
6. **成本与延迟上限**：每次运行必须有 token/费用预算与超时，超限中止并报告已消耗。
7. **不记录 Prompt 原文到日志**（AGENTS.md 第 11 章）。
8. **人工复核队列**：低置信度条目必须进入待复核列表，不能直接进分析。

## 提取链路

```text
研究记录 → 提取模板（字段定义）
   → 组装 prompt（模板 + 原文片段 + 页码）
   → Provider 调用（超时/预算/重试）
   → JSON 校验 → 字段映射
   → 证据锚点绑定
   → 置信度分级 → 人工复核 → 采纳
```

## 检查清单

- [ ] 人工数据未被覆盖
- [ ] 每条结果有锚点
- [ ] provider 走 trait
- [ ] prompt 有版本
- [ ] schema 校验
- [ ] 预算与超时
- [ ] 日志无 prompt 原文
- [ ] 低置信度入复核队列

## 验证

```bash
cargo test -p scp-ai
grep -rn "api_key\|Authorization" crates/scp-ai --include=*.rs | grep -v "credential_ref" | head
```

## 反例

```rust
// 反例：AI 直接写回人工字段
record.sample_size = llm_result.sample_size;

// 正例：分列 + 待采纳
record.ai_sample_size = Some(AiValue { value, anchor, confidence, adopted: false });
```
