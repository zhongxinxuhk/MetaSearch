---
name: scientific-visualization
description: Use for forest plots, funnel plots, PRISMA diagrams, and any publication figure — enforces data-from-Rust, reproducible export, and vector output.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 科研可视化 / Scientific Visualization

## 分工

| 场景 | 技术 |
|---|---|
| 交互式探索（筛选分布、趋势） | ECharts |
| 出版级静态图（森林图、漏斗图、PRISMA） | D3 或服务端 SVG 生成 |
| 导出格式 | SVG（首选）、PDF、PNG（300+ dpi） |

禁用同一图表混用多种渲染器。

## 硬规则

1. **图表数据由 Rust 计算并下发**（`ChartDTO`），前端只做映射与绘制。前端禁算统计量。
2. **森林图必须含**：每研究效应量 + 95% CI + 权重、合并效应菱形、异质性统计（Q / I² / τ²）、模型标注。
3. **漏斗图必须标注**：横轴效应量、纵轴标准误（上小下大）、是否含伪 95% 界。
4. **PRISMA 流程图数字必须与数据库一致**，由 SQL 统计生成，禁止手填。
5. **导出必须可复现**：同一 `analysis_run` 导出的图必须逐像素稳定（固定尺寸、字体、DPI）。
6. **字体嵌入**：PDF/SVG 用无衬线字体并嵌入，避免排版错位。
7. **无障碍**：颜色不是唯一编码手段，线型/标记同时区分。
8. **中文标签**：SVG 导出前确认字体覆盖中文字形。

## 检查清单

- [ ] 数据来自 Rust DTO
- [ ] 森林图含 CI + 权重 + 异质性
- [ ] PRISMA 数字由 SQL 生成
- [ ] 导出固定尺寸/DPI
- [ ] 矢量优先
- [ ] 中文字形正常

## 验证

```bash
cargo test -p scp-viz-schema        # 图表协议测试（实现后）
ls -lh exports/*.svg exports/*.pdf 2>/dev/null
```

## 取色基线

- 合并效应 / 主色：`#1F6FEB`
- 无效应参考线：`#8A8F99` 虚线
- 显著/不显著不做红绿对立（科研图表不用股市色规）
- 网格线 `#E5E7EB`，1px，弱于数据
