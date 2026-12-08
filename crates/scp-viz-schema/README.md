<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# scp-viz-schema

## 1. 模块信息

| 项 | 内容 |
|---|---|
| 所属层 | 契约（Chart Contracts） |
| 责任 | 定义图表"模板"与"实例"两种结构及其校验规则，是图表协议的唯一真源 |
| 上游调用方 | `scp-chart-templates`（P3）、前端 `charts/` 目录（类型生成源） |
| 下游依赖 | `scp-plugin-sdk`（复用 `PluginVersion`）、`serde`、`thiserror` |
| 状态 | **P1 契约阶段**：已落地并有单测；消费者 `scp-chart-templates` 计划在 M5 |
| 对应规范 | 架构文档 14.4–14.6 |

## 2. 组成结构

```text
crates/scp-viz-schema/
├── Cargo.toml
└── src/
    ├── lib.rs        模块声明与重导出
    ├── error.rs      SpecError（14 类）
    ├── template.rs   ChartTemplateManifest / ChartKind / RendererKind / DataSlot
    │                 / StyleParam / StyleValue / ValueKind / ExportPreset
    └── spec.rs       ChartSpec / SlotBinding / SlotSource / ExportConfig / Theme
                      / Provenance / CHART_SCHEMA_VERSION
```

## 3. 架构设计

**模板与实例分离。** 这是整个图表插件化的地基：

```text
ChartTemplateManifest（模板，随插件安装）
   ├─ data_slots     我需要什么数据（名称 + 类型 + 是否必填）
   ├─ style_params   用户能调什么（键 + 类型 + 默认值）
   └─ export_presets 能导出成什么（尺寸 + DPI + 允许格式）
                ▲
                │ 实例必须绑定确切版本
ChartSpec（实例，可存库、可分享、可复现）
   ├─ bindings   槽位 → (analysis_run_id, field)   ← 只存引用，不内联数据
   ├─ style      覆盖值（键必须在模板声明过）
   ├─ export     预设 + 格式 + 主题 + 字体档位
   └─ provenance analysis_run_id + input_snapshot_id + created_at
```

新增图型只需新增模板，内核不必发版；这是"用户可安装绘图模板"能成立的前提。

**不内联数据。** `ChartSpec` 只记录"取哪次运行的哪个字段"。理由：图与结果同源（改结果图跟着变，
不会出现图和数字对不上）、spec 只有几 KB（可写库、可粘贴分享）、大数组不必过 IPC。

**未知样式键直接报错，并列出允许的键。** 模板声明了 `font_size`，用户传 `fontSize` 时会得到
"样式键未在模板中声明：fontSize（模板声明的键：font_size, show_weights）"。静默忽略会让
"我调了样式但图没变"变成无法诊断的问题。

**协议版本与产品版本解耦。** `CHART_SCHEMA_VERSION` 只比较主版本：`1.x` 的实例本宿主都能渲染，
`2.x` 必须走适配层。

**整数可当浮点用，反之不行。** `ValueKind::Number` 接受 `12`；`ValueKind::Integer` 拒绝 `12.5`。
这条不对称是刻意的：用户手填字号时不该被 `9.0` 卡住，但线宽 `2.5` 也不能被悄悄截断成 `2`。

## 4. 服务流程

安装模板（P3 由 `scp-plugin-host` + `scp-chart-templates` 执行）：

1. 读 `template.json` → `ChartTemplateManifest`。
2. `validate()`：`template_id` 非空、槽位/样式键无重复、至少一个导出预设、默认值类型匹配。
3. 若 `renderer == wasm` 且模板声明了渲染器，要求插件申请 `chart.render` 权限。

渲染一张图：

1. 取 `ChartSpec`。
2. `spec.validate_against(&template)` 依次检查：协议主版本 → 模板 id → 模板版本 →
   绑定（未知槽位/重复绑定/必填缺失/来源为空）→ 样式（键存在/类型匹配）→
   导出（预设存在/格式被允许）→ provenance 完整。
3. 任一失败即中止并报错；不允许"尽力渲染"。
4. 通过后按 `router`（`builtin:d3` / `builtin:echarts` / `builtin:svg` / `wasm`）渲染，
   数据按 `bindings[].source.analysis_run_id` 取回。

## 5. 边界与不做

- **不**绘制任何东西；渲染在 `scp-chart-templates` 与前端。
- **不**取数据、不碰数据库、不认识 `analysis_run` 表结构，只存引用字符串。
- **不**做导出（PDF/PNG 转换在导出管线），只描述导出参数。
- **不**允许模板自定义任意样式键；键必须先声明再使用。
- **不**做向后兼容的宽松解析：未知字段一律拒绝。

## 6. 变更记录

| 日期 | 变更 |
|---|---|
| 2026-12-08 | P1 初版：模板/实例双结构、7 种图型、4 条渲染通道、14 类校验错误、18 个单测 |
