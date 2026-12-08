<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# scp-study

## 1. 模块信息

| 项 | 内容 |
|---|---|
| 所属层 | 领域（研究执行） |
| 责任 | 检索记录、PRISMA 计数、纳入文献特征、效应数据四张表的行结构与校验 |
| 上游调用方 | `scp-kernel`（装配仓储）、`scp-application`（用例）、`scp-db-sqlite`（实现端口）、`scp-export`（导出） |
| 下游依赖 | `async-trait`、`serde`、`thiserror`、`time`、`ulid` |
| 状态 | M1 已落地 |
| 对应规范 | `docs/design/协作学习元分析_数据表与流程设计.md`；需求文档 `docs/协作学习元分析需求说明文档.docx` |

## 2. 组成结构

```text
crates/scp-study/
├── Cargo.toml
└── src/
    ├── lib.rs         重导出 + new_row_id / now_rfc3339
    ├── model.rs       SearchRecord / ScreeningCount / StudyArticle / EffectData / Stage
    ├── error.rs       StudyError
    └── repository.rs  StudyRepository 端口（12 个方法）
```

## 3. 架构设计

**四张表对应需求文档的四类统计：**

| 表 | 需求来源 | 关键约束 |
|---|---|---|
| `SearchRecord` | 七个数据库各一条 + 命中数 | 唯一 `(project_id, database_name)` |
| `ScreeningCount` | PRISMA 各阶段 + 排除理由 | 排除阶段必须填理由 |
| `StudyArticle` | 原文表 1（9 列） | 样本量拆成 `exp_n` / `ctrl_n` |
| `EffectData` | 原文表 2（7 列） | 同一文章可多结局；SD > 0、n > 0 |

**样本量为什么拆两列。** 原文表 1 把「实验组人数/对照组人数」写在一格。
但元分析算效应量需要两组人数，拆开才能直接算；导出时再合并回原文格式。

**行结构即跨端 DTO。** 字段名与数据库列一一对应，也没有需要隐藏的内部字段，
所以不再包一层 DTO——多一层只会制造同步负担。

**校验在 `validate()` 里，不在仓储。** 仓储只负责持久化；这让 `scp-db-sqlite`
不需要知道「排除阶段必须填理由」这类业务规则。

**`Stage` 是枚举而不是字符串常量。** 阶段有顺序、有排除语义（决定是否要求理由），
用枚举才能让编译器帮我们覆盖全部分支。

## 4. 服务流程

```text
前端「研究数据表」页面
  → study_list_* / study_save_* / study_delete_*（桌面命令）
  → AppService（校验 + 补 id/updated_at）
  → StudyRepository（scp-db-sqlite 参数绑定 SQL）

PRISMA 校验：study_prisma_check
  → 读四表 → 校验五个等式 → 返回 issues（只提示不阻断）

导出：study_export_xlsx
  → 读四表 → scp-export 写四 sheet → 返回路径
```

## 5. 边界与不做

- **不**执行 SQL、不依赖数据库驱动。
- **不**做检索、筛选、统计的业务编排（那在 `scp-application` 与后续模块）。
- **不**自动检索 7 个数据库（需机构订阅与密钥）；本模块只记录与统计。
- **不**把 PRISMA 不一致当成错误阻断保存——研究者会分批录入。
- **不**允许 SD ≤ 0 或 n ≤ 0 的效应数据入库（那样算不出效应量）。

## 6. 变更记录

| 日期 | 变更 |
|---|---|
| 2026-12-08 | M1 初版：四表模型 + 校验 + 仓储端口，6 个单测 |
