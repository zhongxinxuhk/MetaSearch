<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# schemas

## 1. 模块信息

| 项 | 内容 |
|---|---|
| 所属层 | 契约（数据格式定义） |
| 责任 | 存放对外发布的 JSON Schema，供插件作者、编辑器与 CI 做结构校验 |
| 上游调用方 | 插件作者、IDE（JSON Schema 联想）、CI lint、`scp-plugin-host` 安装校验 |
| 下游依赖 | 无（纯 JSON） |
| 状态 | P1 已落地：`plugin-manifest/plugin.schema.json` |

## 2. 组成结构

```text
schemas/
├── plugin-manifest/
│   └── plugin.schema.json    统一插件清单（四类插件共用）
├── chart/                    （P3：ChartSpec / ChartTemplate 的 JSON Schema）
└── extraction/               （M3：提取模板 schema）
```

## 3. 架构设计

**Schema 与 Rust 类型双轨，但只有一份语义。** `plugin.schema.json` 负责结构（字段名、枚举、
正则、必填），`scp-plugin-sdk` 负责语义（版本兼容、载体匹配、入口规则）。两者都要过：

- 作者在编辑器里靠 schema 拿到补全与即时报错；
- 运行时靠 Rust 类型拿到可测试的校验与错误信息；
- CI 可以对 `plugins/**/manifest.json` 跑 schema 校验，把错误挡在合并前。

**DTO 草案不要在这里手写。** 这里的 schema 是**对外发布**的格式契约，Rust DTO 是内部类型，
两者字段必须一致；不一致时以 Rust 为准并同步 schema（AGENTS.md 第 3 章同款原则）。

**四类插件共用一份 schema。** 用 `allOf` + `if/then` 表达"类型 × 载体"约束，避免四份几乎相同的
schema 各自漂移。

## 4. 服务流程

```text
作者写 manifest.json
   ├─ 编辑器读 $schema / 目录约定 → 即时校验
   ├─ CI：ajv / check-jsonschema 对 plugins/**/manifest.json 跑结构校验
   └─ 安装：scp-plugin-host → scp-plugin-sdk::PluginManifest::from_json
          ├─ serde：结构 + 未知字段 + 枚举封闭
          └─ validate()：语义规则
```

结构校验通过但语义不通过是正常分工（例如字段齐全但 `api_version: 99`）。

## 5. 边界与不做

- **不**承载业务数据样例；示例放 `docs/` 或各 crate 的测试里。
- **不**定义数据库表结构（那是 `migrations/`）。
- **不**做版本迁移：schema 不兼容变更 = 新版 `api_version` + ADR。
- **不**把 schema 当运行时唯一校验手段；语义校验必须在 Rust 侧可测。

## 6. 变更记录

| 日期 | 变更 |
|---|---|
| 2026-12-08 | 新增 `plugin-manifest/plugin.schema.json`（draft 2020-12，四类插件 + 载体约束） |
