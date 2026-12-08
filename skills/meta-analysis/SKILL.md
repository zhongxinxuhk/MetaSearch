---
name: meta-analysis
description: Use when implementing or reviewing meta-analysis methods — covers effect sizes, models, heterogeneity, and the golden-test contract before any result is shown to users.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 元分析方法学 / Meta-Analysis

## 第一阶段方法范围（AGENTS.md 8.3）

| 类别 | 方法 |
|---|---|
| 二分类 | OR / RR / RD |
| 连续型 | MD / SMD（Hedges' g） |
| 生存 | HR / log(HR) |
| 相关 | Fisher's Z |
| 固定效应 | Inverse Variance / Mantel-Haenszel |
| 随机效应 | DerSimonian-Laird / REML / Paule-Mandel |
| 异质性 | Q / I² / τ² / H² |
| 其他 | 预测区间、leave-one-out、亚组分析 |

**未列入上表的方法不得进入主线**，需先补参考数据与验证方案。

## 硬规则

1. **公式只存在于 `metastats-*`**，前端与 UI 层禁止任何统计计算。
2. **每个结果必须可复现**：输入快照 + 参数 + `algorithm_version` + 校验和落库。
3. **零事件必须显式处理**：连续性校正（如 0.5）是参数，不是隐式行为。
4. **估计算法写明**：DL / REML / PM 结果不同，必须在 DTO 与报告里标注。
5. **与外部软件不一致时先比对参数**，禁止为了"对齐"改我方算法（AGENTS.md S-05）。
6. **极端场景必测**：单研究、零事件、缺失 SD、全同质（τ²=0）、完全异质。
7. **不宣称"出版级"**而没有 golden tests 支撑。

## 参数必须落库

```
effect_measure, model_type, estimator, confidence_level,
continuity_correction, missing_data_policy,
algorithm_version, app_version, executed_at, result_checksum
```

## 检查清单

- [ ] 效应量方向一致（有利于干预 = 正/负 明确）
- [ ] 转换链（OR→logOR→SE）每步有测试
- [ ] 置信区间与效应量尺度匹配
- [ ] τ² 估计量与模型类型一致
- [ ] 零事件策略显式
- [ ] golden test 已更新
- [ ] `algorithm_version` 已递增

## 验证

```bash
cargo test -p ms-stats
cargo test -p metastats-effect -p metastats-model -p metastats-heterogeneity
```

## 反例

```rust
// 反例：零事件直接算比值比
let or = (a as f64 * d as f64) / (b as f64 * c as f64);  // c=0 → inf

// 正例：显式校正
let (a, b, c, d) = apply_continuity(a, b, c, d, Correction::Half);
```
