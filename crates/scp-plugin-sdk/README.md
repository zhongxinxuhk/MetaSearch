<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# scp-plugin-sdk

## 1. 模块信息

| 项 | 内容 |
|---|---|
| 所属层 | 契约（Plugin Contracts） |
| 责任 | 定义四类插件共用的 manifest 模型、种类与运行载体、权限词汇、版本兼容判定与静态校验 |
| 上游调用方 | `scp-plugin-host`（P2）、`scp-viz-schema`（已接入） |
| 下游依赖 | `serde`、`serde_json`、`thiserror`（无 IO、无 DB、无 Tauri） |
| 状态 | **P1 契约阶段**：已落地并有单测；消费者 `scp-plugin-host` 计划在 M4 |
| 对应规范 | 架构文档 4.3、13.0–13.11；schema 见 `schemas/plugin-manifest/plugin.schema.json` |

## 2. 组成结构

```text
crates/scp-plugin-sdk/
├── Cargo.toml
└── src/
    ├── lib.rs         模块声明与统一重导出
    ├── error.rs       ManifestError（13 类，均带字段名与非法值）
    ├── kind.rs        PluginKind / PluginRuntime / Platform，含"类型 × 载体"合法矩阵
    ├── manifest.rs    PluginManifest + EntryPoint / SignatureInfo / DriverSpec + validate / from_json
    ├── permission.rs  Permission 封闭枚举（6 项），含敏感权限判定
    └── version.rs     ApiVersion（宿主 ABI）与 PluginVersion（major.minor.patch）
```

## 3. 架构设计

**一份 manifest 覆盖四类插件。** `type` 决定能力词汇与允许的载体，不为图表、算法、
连接器各造一套清单格式。宿主的校验/批准/注册表逻辑因此只有一份。

**"类型 × 载体"矩阵是代码里的单点定义**，不是散落在宿主各处的 `if`：

```text
datasource     → sidecar | in-process
chart-template → wasm    | in-process
stats-engine   → wasm    | in-process
im-connector   → in-process | sidecar
```

这个矩阵直接对应架构文档 13.8 的选档规则：需要网络/文件/驱动 → Sidecar；纯计算 → WASM；
核心一致性链路 → 进程内。写错组合在解码阶段就被拒。

**未知字段一律拒绝**（`deny_unknown_fields`）。理由很实际：插件作者把 `ability` 写成
`abiility` 时，静默忽略会表现为"我声明了能力但没生效"，无法诊断。同理 `Permission`
是封闭枚举——写了宿主不认识的权限直接失败，而不是降级成空权限。

**解码与语义校验是两个阶段。** `serde` 负责结构（类型、枚举、未知字段），
`validate()` 负责语义（id 命名规则、版本兼容、载体匹配、入口文件、重复声明）。
宿主只需调 `PluginManifest::from_json(raw, HOST_API_VERSION)`。

**版本兼容第一版是严格相等。** 半兼容的插件比装不上更难排查；将来引入次版本兼容，
规则集中在 `ApiVersion::is_compatible_with` 并补测试。

## 4. 服务流程

```text
宿主扫到 plugins/<type>/<id>/manifest.json
   → 读文件为字符串
   → PluginManifest::from_json(raw, ApiVersion::current())
        ├─ serde 解码（结构 + 未知字段 + 枚举封闭）
        └─ validate()：id / name / author / homepage / api_version / runtime / platforms
                       / capabilities / permissions / entry
   → supports_current_platform()：平台白名单
   → has_sensitive_permissions()：安装界面是否显著提示
   → 交给宿主做签名验收、权限批准、注册表登记
```

校验失败的错误形状（示例）：

```text
插件 id 非法：SCP.Engine（要求 2-5 段小写点分，每段仅含 a-z0-9-）
host API 版本不兼容：插件要求 99，宿主提供 1
运行载体 sidecar 不适用于插件类型 chart-template
WASM 插件必须声明 entry.wasm
```

## 5. 边界与不做

- **不**扫目录、**不**验签、**不**下载、**不**加载插件——那些是 `scp-plugin-host` 的职责。
- **不**认识 `ChartSpec`（属于 `scp-viz-schema`）、不认识算法参数（属于 `scp-engine-registry`）。
- **不**做权限批准决策，只描述"申请了什么"与"是否敏感"。
- **不**允许自由字符串权限或能力；新增权限必须改本 crate 的枚举并升 `HOST_API_VERSION`。
- **不**依赖任何基础设施，保证宿主与插件都能在无副作用环境下引用。

## 6. 变更记录

| 日期 | 变更 |
|---|---|
| 2026-12-08 | P1 初版：manifest 模型、四类插件 × 三档载体、6 项权限、13 类校验错误、23 个单测 |
