<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# Scientific Computing Platform（SCP）

> An Integrated Environment for Scientific Research, Data Analysis and Computing.
> 面向科学研究、数据分析与计算的综合科研计算平台。

本地优先、跨平台、可扩展的综合科研计算与研究工作环境。
以 **Project** 为工作边界、**Dataset** 为数据基础、**Analysis** 为计算任务、
**Algorithm** 为可注册计算能力、**Figure / Report** 为成果输出。

当前已落地：项目目录体系与应用/项目两级数据库、文献检索与筛选的四张统计表、
研究方案（PICO/PECO）、凭证管理、任务引擎与事件桥、xlsx 导出。
系统综述工作流「检索 → 去重 → 双阶段筛选 → 提取 → 统计 → 导出」已可端到端跑通。

## 技术基线

| 层 | 选型 |
|---|---|
| 桌面壳 | Tauri 2 |
| 核心 | Rust（edition 2024，`unsafe_code = forbid`） |
| 前端 | React 19 + TypeScript（strict）+ Vite 7 |
| 元数据存储 | SQLite（SQLx + 版本化迁移，应用库 / 项目库两级） |
| 分析型数据层 | DuckDB + Apache Arrow / Parquet（后续阶段） |
| 统计 | Rust 自主实现（`scp-statistics`，不调用 R / Python） |
| GPU 计算 | wgpu + WGSL（后续阶段） |
| AI 推理 | ONNX Runtime 适配层（后续阶段） |
| 目标平台 | Windows / macOS / Ubuntu |

## 目录结构

```text
apps/
├── desktop/src-tauri/       Tauri 桌面壳（窗口、命令、事件桥、权限白名单）
└── frontend/                React 前端（外壳、页面、跨端服务层）
crates/
├── scp-domain/              纯领域层：ULID 标识、生命周期状态机
├── scp-observability/       tracing 初始化、健康检查数据结构
├── scp-db-sqlite/           SQLite 连接池、两套迁移、仓储适配器
├── scp-kernel/              目录解析、启动装配、健康汇总、项目库打开
├── scp-application/         用例编排与 DTO（Tauri 命令唯一入口）
├── scp-workspace/           项目目录结构、project.json 清单、项目状态机与锁
├── scp-task/                任务引擎：状态机、序列事件、取消令牌
├── scp-study/               四表领域模型与仓储端口
├── scp-security/            凭证抽象与系统钥匙库实现
├── scp-export/              xlsx 导出
├── scp-plugin-sdk/          插件契约
└── scp-viz-schema/          图表契约
migrations/
├── app/                     应用库迁移（项目索引、工作区状态、全局设置）
└── project/                 项目库迁移（研究方案、检索记录、四表）
docs/                        架构、设计、流程与更名基线
skills/                      规范 skill 库（AGENTS.md 第 21 章要求先声明再开发）
tools/                       规范校验脚本
```

## 产品与命名基线

产品正式名称 **Scientific Computing Platform**，简称 **SCP**。工程标识统一为 `scp`：

| 层 | 标识 |
|---|---|
| Rust crate | `scp-*`（`scp-application`、`scp-workspace`、`scp-task` …） |
| 前端包 | `@scp/*`（`@scp/frontend`、`@scp/desktop`） |
| 项目管理目录 | `.scp/`（内含 `project.json`、`project.db`） |
| 应用数据目录 | macOS `~/Library/Application Support/SCP`，Windows `%LOCALAPPDATA%\SCP`，Linux `~/.local/share/scp` |
| 环境变量 | `SCP_DATA_DIR` |
| Tauri 标识 | `io.github.zhongxinxuhk.scp.desktop` |

命名规范与工程迁移要求见 [`docs/实施文档.md`](docs/实施文档.md)（当前基线），
更名盘点见 [`docs/rename-inventory.md`](docs/rename-inventory.md)，
整改决策见 [`docs/架构整改说明.md`](docs/架构整改说明.md)。

## 项目模型

**项目 = 用户选定的一个本地目录。** 创建项目时自动生成标准结构：

```text
Research_Project/
├── .scp/{project.json, project.db, cache, logs, checkpoints, migrations, locks}
├── literature/{imported,fulltext,supplementary,metadata,annotations}
├── searches/{strategies,history,results}
├── datasets/{raw,processed,extracted,exports}
├── analyses/ figures/{interactive,publication,drafts}
├── reports/{drafts,final} plugins/ backups/
```

数据库分两级：**应用库**放项目索引、工作区状态与全局设置；
**项目库**（`.scp/project.db`）放研究方案、检索记录与四表数据。项目之间默认隔离。
同一项目被多进程打开时由文件独占锁协调写入。

## 快速开始

```bash
# 依赖
pnpm install                 # 前端与 Tauri CLI
cargo fetch                  # Rust 依赖

# 编译与测试
cargo check --workspace
cargo test --workspace

# 启动桌面应用
pnpm run tauri               # 无参数时自动补 dev
pnpm tauri build             # 生产打包
```

> **macOS 前置条件**：实测只有 Command Line Tools 时 `pnpm run tauri`（dev）可正常启动；
> 完整打包通常需要安装 Xcode。

前端单独验证：

```bash
pnpm --filter @scp/frontend typecheck
pnpm --filter @scp/frontend lint
pnpm --filter @scp/frontend build
```

核心库单独跑（不需要 GUI）：

```bash
cargo run --bin scp-desktop    # 内核启动 + 健康自检 + 退出码
```

首次运行会按平台标准目录创建应用数据目录与 SQLite 主库：

| 平台 | 应用数据目录 |
|---|---|
| macOS | `~/Library/Application Support/SCP/` |
| Windows | `%LOCALAPPDATA%\SCP\` |
| Linux | `~/.local/share/scp/` |

如需隔离运行（测试、便携模式），设置 `SCP_DATA_DIR=/path/to/dir`。

## 质量门禁

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
bash tools/check_headers.sh   # 文件头
bash tools/check_docs.sh      # 模块 README + skill 索引
bash tools/check_version.sh   # VERSION / Cargo.toml / package.json / tauri.conf.json 一致性
pnpm --filter @scp/frontend lint && pnpm --filter @scp/frontend typecheck
```

新克隆仓库后建议启用提交前钩子：

```bash
git config core.hooksPath .githooks
```

## 工程规范与 Skills

- 所有开发与 AI 代理协作必须遵守 [`AGENTS.md`](AGENTS.md)。
- 当前架构基线见 [`docs/实施文档.md`](docs/实施文档.md)；
  历史设计依据见 [`docs/SCP_完整软件架构与开发实施文档.md`](docs/SCP_完整软件架构与开发实施文档.md)。
- 功能范围与实现状态以 [`docs/SCP_功能清单.md`](docs/SCP_功能清单.md) 为准（149 项，带编号与里程碑）。
- 服务流程见 [`docs/flows/SCP_服务流程设计.md`](docs/flows/SCP_服务流程设计.md)（11 条域流程）。
- UI/UX 设计与实现映射见 [`docs/design/SCP_UIUX设计规范.md`](docs/design/SCP_UIUX设计规范.md)。
- 版本标记在根目录 `VERSION`，发布版本变更必须先改它，再跑 `tools/check_version.sh --fix` 同步各处声明。
- 开发前必读 [`skills/README.md`](skills/README.md)：规范 skill 索引，
  AGENTS.md 第 21 章要求每次开发必须声明并调用相关 skill。

## 许可

Apache License 2.0，见 [`LICENSE`](LICENSE) 与 [`NOTICE`](NOTICE)。

Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
