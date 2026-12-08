<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# scp-workspace

## 1. 模块信息

| 项 | 内容 |
|---|---|
| 所属层 | 领域（Workspace / Project） |
| 责任 | 标准项目目录结构、`project.json` 清单、项目状态机、项目锁、研究方案模型与两个仓储端口 |
| 上游调用方 | `scp-kernel`（装配项目库）、`scp-application`（用例）、`scp-db-sqlite`（实现端口） |
| 下游依赖 | `async-trait`、`serde`、`serde_json`、`thiserror`、`time`、`ulid`、`uuid` |
| 状态 | 已落地（项目 = 本地目录：标准结构 + 清单 + 锁） |
| 对应规范 | `docs/实施文档.md` 第 6、7.2、8 节 |

## 2. 组成结构

```text
crates/scp-workspace/
├── Cargo.toml
└── src/
    ├── lib.rs         重导出 + 模块声明
    ├── layout.rs      ProjectLayout：标准目录结构
    ├── manifest.rs    ProjectManifest：project.json 清单
    ├── state.rs       ProjectState：项目状态机（12 态）
    ├── lock.rs        ProjectLock：文件独占锁
    ├── model.rs       AppProject（索引行）、ProtocolVersion、ProtocolInput、Framework
    ├── factory.rs     build_protocol：研究方案构造与校验
    ├── error.rs       WorkspaceError
    └── repository.rs  AppProjectRepository（应用库）+ ProtocolRepository（项目库）
```

## 3. 架构设计

**项目 = 目录。** 这不是比喻，是数据结构：`ProjectLayout` 描述目录，
`ProjectManifest`（`project.json`）描述身份，`AppProject` 只是应用库里的索引行。
索引可以重建，目录和清单不能丢。

```text
Research_Project/
├── .scp/{project.json,manifest.json,project.db,cache,logs,checkpoints,migrations,locks}
├── literature/{imported,fulltext,supplementary,metadata,annotations}
├── searches/{strategies,history,results}
├── datasets/{raw,processed,extracted,exports}
├── analyses/ figures/{interactive,publication,drafts}
├── reports/{drafts,final} plugins/ backups/
```

**清单是唯一权威。** `project.json` 采用原子替换（先写 `.tmp` 再改名），
避免进程崩溃留下半个 JSON。清单版本高于当前实现 → 报 `UnsupportedSchema`，
**绝不覆盖**用户的项目。

**项目 ID 用 UUID v4，不随改名改变。** 实施文档 12.7 明确要求：
项目名称更改不能改变项目唯一 ID。

**锁用文件独占锁（`fs2`）。** 进程退出自动释放，崩溃不留死锁，
也不需要自己判断 PID 是否存活。同一进程重复打开同一项目会被拒绝——
这正好挡住「同一项目被打开两次」的误操作。

**状态机 12 态**与实施文档 7.2 一一对应，其中只有 `ACTIVE` 可写。

## 4. 服务流程

```text
创建项目
  → layout.ensure()            生成标准目录
  → 已有 project.json？        是 → 接管（沿用原 ID）
                              否 → 新建清单并原子写入
  → 打开项目库并跑项目迁移
  → 写入 app_projects 索引

打开项目
  → 读索引 → 目录在？清单在？版本支持？
  → ProjectLock::acquire()    抢独占锁
  → 开项目库 + 项目迁移
  → 建立项目上下文（清单 + 布局 + 仓储 + 锁）

关闭项目 → 释放上下文 → 锁随析构释放
```

## 5. 边界与不做

- **不**依赖 SQLx、Tauri、数据库（只做文件与目录操作）。
- **不**执行 SQL；仓储实现放在 `scp-db-sqlite`。
- **不**把项目数据塞进应用库——项目数据只进项目库。
- **不**删除用户目录：`forget_project` 只移除索引行。
- **不**覆盖更高版本写出的项目清单。
- **不**在研究方案版本上做原地覆盖（改方案要新建版本）。

## 6. 变更记录

| 日期 | 变更 |
|---|---|
| 2026-12-08 | 按实施文档改造：项目从「数据库行」改为「本地目录」；新增标准目录结构、`project.json` 清单、12 态状态机、文件独占锁；仓储拆成应用库与项目库两个端口 |
