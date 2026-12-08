<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# skills — 开发规范 skill 索引

**开工前必读本文件。** 规则见 `AGENTS.md` 第 21 章：每次开发必须至少声明并调用 1 个 skill，
Rust 改动默认调用 `rust-engineering`。交付说明里必须列出实际调用的 skill。

## 1. 模块信息

| 项 | 内容 |
|---|---|
| 所属层 | 工程规范（非产品代码） |
| 责任 | 存放可执行的开发规范 skill，为人类与 AI 代理提供判定清单 |
| 上游调用方 | 开发者、AI 编程代理、评审流程 |
| 下游依赖 | 无（纯 Markdown） |
| 状态 | M0 已落地，共 64 个 |

## 2. 组成结构

```text
skills/
├── README.md                 本索引（新增 skill 必须登记）
├── <skill-name>/SKILL.md     单个 skill 定义
└── <upstream>/references/    上游 skill 附带的参考文件（保持原样）
```

来源分两类：

- **上游同步**（`frontend-design`、`apple-design`、`cache-components`、`code-reviewer`、`pr-creator`、`update-docs`）：
  正文来自开源仓库，**禁止改写**，只做登记。
- **项目自建**（其余 58 个）：由本项目维护，随规范演进修改。

## 3. 架构设计

Skill 用统一结构，便于机器与人都能快速定位：

```markdown
---
name: <skill-name>
description: Use when ...   ← 触发条件，供自动匹配
---
# 标题
## 何时用 / 硬规则 / 检查清单 / 验证 / 反例
```

- `description` 用英文，写清"什么时候该用它"，这是自动匹配的唯一依据。
- `硬规则` 是可判定的（必须 / 禁止），不是"建议尽量"。
- `验证` 必须给可执行命令。
- 上游 skill 的结构不同（各有各的写法），不做统一改造。

## 4. 服务流程

```text
任务开始
  → 读本索引，按「任务类型」挑 skill
  → 计划中声明：本次调用 skill-a、skill-b
  → 按 skill 的硬规则执行
  → 用 skill 的「验证」命令自查
  → 交付时列出实际调用的 skill
```

默认必选（AGENTS.md 21.3）：

| 任务类型 | 必选 skill |
|---|---|
| 任何 Rust 改动 | `rust-engineering` |
| 架构 / 分层 | `software-architecture`、`solid-principles` |
| React / TS | `typescript-react`、`frontend-design` |
| Tauri 命令 / 窗口 | `tauri-v2-development` |
| SQL / 迁移 | `sqlx-development`、`database-migration` |
| 统计 / 图表 | `statistical-computing`、`meta-analysis`、`scientific-visualization` |
| 提 PR 前 | `code-review`、`static-code-analysis`、`dependency-audit` |
| 删代码 / 精简 | `dead-code-elimination`、`code-simplification` |

## 5. 边界与不做

- 本目录**不**存放可执行代码，只有规范文本。
- 上游 skill 正文不改写；需要本地化时新建同主题的项目 skill，并在本索引注明差异。
- 新增 skill 必须：建 `SKILL.md` + 在下方索引登记 + `tools/check_docs.sh` 通过。
- 不做"数量凑数"：同一主题不重复建 skill，合并优于新增。

---

## 6. Skill 清单（共 64 个）

### 6.1 上游同步（6 个，正文不可改）

| Skill | 用途 | 触发场景 | 来源 |
|---|---|---|---|
| `frontend-design` | 前端视觉与交互设计方法 | 做页面、定视觉层级 | anthropics/skills |
| `apple-design` | Apple 风格设计细则（毛玻璃、动效、间距） | UI 微调、质感对齐 | emilkowalski/skills |
| `cache-components` | Next.js Cache Components 采用与优化 | 前端缓存架构 | vercel/next.js（`skills/next-cache-components-adoption`） |
| `code-reviewer` | 通用代码评审方法 | 通用评审流程 | google-gemini/gemini-cli |
| `pr-creator` | 创建 PR 的结构与描述规范 | 提 PR | google-gemini/gemini-cli |
| `update-docs` | 代码变更到文档的映射规则 | 改完代码补文档 | vercel/next.js |

> `fullstack-user` 类上游缺失说明：用户指定的 `awesome_agent_skills/fullstack-developer`
> 在 GitHub 返回 404（实际目录为 `agent_skills/`，不含该 skill），已由项目自建 `fullstack-developer` 替代。

### 6.2 代码质量与重构（18 个，项目自建）

| Skill | 用途 |
|---|---|
| `code-simplification` | 压平嵌套、去掉单调用抽象 |
| `code-refactoring` | 结构重构的安全流程 |
| `architecture-refactoring` | 跨 crate 边界调整 + ADR |
| `dry-principle` | 何时合并重复、何时别合 |
| `duplicate-code-detection` | 重复代码检测手法与决策树 |
| `dead-code-elimination` | 死代码/死依赖当场删除 |
| `solid-principles` | SOLID 到 Rust 的映射 |
| `function-optimization` | 函数拆分、参数收敛 |
| `naming-conventions` | Rust/TS/SQL 命名规则 |
| `code-formatting` | rustfmt/Prettier 唯一真源 |
| `algorithm-optimization` | 先测量再降阶 |
| `memory-optimization` | 分批、Arc 共享、内存上限 |
| `cpu-optimization` | 重计算移出 async、并行有据 |
| `async-optimization` | 禁阻塞、禁跨 await 持锁、限流 |
| `io-optimization` | 缓冲、原子写、超时 |
| `cache-optimization` | key/失效/上限四问 |
| `dependency-optimization` | feature 收敛、版本统一 |
| `technical-debt-cleanup` | 技术债盘点与分批偿还 |

### 6.3 质量门禁（13 个，项目自建）

| Skill | 用途 |
|---|---|
| `static-code-analysis` | fmt/clippy/header/docs 五条门禁 |
| `code-review` | 本项目评审清单（阻断项） |
| `security-code-audit` | 凭证、网络、导入、插件、更新审计 |
| `bug-detection` | 复现优先的排查流程 + 高频缺陷模式 |
| `exception-handling` | thiserror/anyhow 分层与禁 unwrap |
| `type-safety` | newtype、枚举、边界解析、禁 any |
| `test-coverage` | 每层最低测试要求 |
| `regression-testing` | 先红后绿的回归护栏 |
| `modularization` | 按变更原因拆模块 |
| `dependency-inversion` | 端口在内侧、实现在外侧 |
| `interface-simplification` | 收敛公开接口与命令面 |
| `component-decoupling` | 去循环依赖、事件解耦 |
| `design-pattern-optimization` | 设计模式的 Rust 惯用写法 |
| `configuration-centralization` | 常量与环境变量白名单 |

### 6.4 技术栈（7 个，项目自建）

| Skill | 用途 |
|---|---|
| `rust-engineering` | **Rust 改动默认必选**：错误、异步、类型、门禁 |
| `rust-architecture` | Workspace 组织、泛型 vs trait object |
| `tauri-v2-development` | 命令层极薄、capacity 最小权限 |
| `typescript-react` | strict、状态分层、DTO 生成 |
| `software-architecture` | 不变量、ADR 模板、拒绝推测性抽象 |
| `sqlx-development` | 连接池、运行时查询、feature 坑 |
| `sqlite-engineering` | WAL/STRICT/FTS5/索引/批量 |

### 6.5 数据与存储（5 个，项目自建）

| Skill | 用途 |
|---|---|
| `database-query-optimization` | 参数绑定、EXPLAIN、游标分页 |
| `database-migration` | 只增不删、expand-contract |
| `database-connector` | 外部库只读、能力声明、流式 |
| `duckdb-analytics` | 分析层定位与内存上限 |
| `data-engineering` | schema on write、快照、幂等导入 |

### 6.6 科研领域（6 个，项目自建）

| Skill | 用途 |
|---|---|
| `meta-analysis` | 效应量/模型/异质性与 golden 契约 |
| `statistical-computing` | 浮点容差、公式出处、手算示例 |
| `scientific-visualization` | 森林图/漏斗图/PRISMA、矢量导出 |
| `literature-search` | 检索可复现、独立限流、失败可见 |
| `pdf-document-processing` | 三类失败分类、证据定位 |
| `ai-data-extraction` | 不覆盖人工数据、证据锚点、预算 |

### 6.7 工程流程与发布（7 个，项目自建）

| Skill | 用途 |
|---|---|
| `git-workflow` | 分支、Conventional Commits、禁强推 |
| `api-design` | 命令命名、DTO、游标分页、版本兼容 |
| `technical-documentation` | 模块 README 六段、ADR 写法 |
| `dependency-audit` | 协议/CVE/重复版本/维护状态 |
| `plugin-system-engineering` | sidecar 隔离、manifest、权限 |
| `cross-platform-build` | Path 处理、三平台 cfg、CI 覆盖 |
| `desktop-release-engineering` | 打包、签名、更新 11 步、回滚 |
| `fullstack-developer` | 端到端切片的固定顺序（替代缺失上游） |

---

**新增 skill 检查**：`bash tools/check_docs.sh` 必须通过（校验 SKILL.md 存在且已在本文档登记）。
