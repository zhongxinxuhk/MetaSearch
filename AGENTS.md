# AGENTS.md — SCP 工程约束与软件开发规范

> **本文件是 SCP 仓库的强制规范（Normative）。任何人类开发者与 AI 编程代理（RustRover AI、Claude Code、Codex、Cursor、ZCode 等）在本仓库内的一切读写、生成、重构、提交行为，都必须遵守本文件。**
>
> 冲突处理优先级（高 → 低）：
> 1. `docs/SCP_完整软件架构与开发实施文档.md`（架构基线 v1.0.0）
> 2. 本文件（工程约束落地面）
> 3. 各 crate / 目录下的局部 `README.md` 或 `AGENTS.md`
> 4. 代码注释与个人习惯
>
> 出现冲突时停止编码，先修正文档，再改代码。禁止「代码先跑通、文档后补」的倒序做法。

---

## 0. 项目身份与治理

| 项 | 值（唯一真源） |
|---|---|
| 产品名 | SCP — 桌面科研检索与元分析平台 / Desktop Research Retrieval and Meta-Analysis Platform |
| 仓库 | `scp` |
| 仓库 URL | https://github.com/zhongxinxuhk/scientific-computing-platform |
| 开发者英文姓名 | Zhongxin Xu |
| 联系邮箱 | xuzhongxin@sec.hn.cn |
| 开源协议 | Apache License 2.0（`LICENSE`） |
| 版权年份 | 2026 |
| 技术基线 | Tauri 2 + Rust（edition 2024）+ React + TypeScript + SQLite |
| 统计计算 | Rust 自主实现（禁止调用 R / Python / 外部统计服务） |
| 分析型数据层 | DuckDB + Apache Arrow / Parquet（非业务主库） |
| 主 IDE | JetBrains RustRover |
| 目标平台 | macOS（Apple Silicon 优先）、Windows x64、Ubuntu x64 |
| 当前阶段 | M0 工程底座 |

**治理红线**：第 3 章（许可与文件头）、第 5 章（分层与依赖禁令）、第 6 章（统计契约）、第 11 章（安全）属于不可由单个任务自行放宽的条款。需要变更时必须先修改本文件并单独提交。

---

## 1. 交付前必读

任何编码任务开始前，必须按序完成：

1. 阅读 `docs/SCP_完整软件架构与开发实施文档.md` 对应章节（至少第 3、4、11、16、17、18、20、21 章）。
2. 阅读本文件全文。
3. **读 `skills/README.md` 索引，挑出本次任务要用的 skill，并在计划中写明用了哪几个**（规则见第 21 章，不声明即为违规）。
4. 确认本次改动落在哪个 crate / 哪个产品域 / 哪个里程碑；**对照 `docs/SCP_功能清单.md` 找出对应功能编号**。新增或删除功能必须同步该清单，否则视为未完成。
5. 输出「修改计划」：涉及文件、影响模块、功能编号、验收命令、风险点、调用的 skill 列表。**计划未成形不动手。**

禁止行为：凭印象猜架构、凭记忆猜字段名、看到编译报错就直接改签名、跳过 skill 直接写代码。

---

## 2. 产品约束（不可违背）

以下来自架构文档第 1.2 节「非目标」，属于产品级约束，任何任务不得突破：

1. **不做通用数据库管理工具。** 外部数据库能力止步于连接、发现、只读查询、导入、导出。
2. **外部数据库不得成为本地应用元数据的唯一存储。** SQLite 永远是业务主库。
3. **AI 不得自动覆盖人工筛选决定或原始提取数据。** AI 结果与人工结果必须分列存储、分别留痕。
4. **不承诺任意期刊格式、任意扫描件都能无损解析。** 解析失败必须可诊断为「低质量」，而不是静默产出错误数据。
5. **未通过 golden tests 验证的统计方法，不得对外宣称「出版级可靠」。**
6. **不得绕过登录、验证码、付费墙或访问控制。** 需要机构订阅的数据源只能由用户配置其合法账户。
7. **本地优先。** 断网状态下，除在线检索 / AI / 飞书同步外的核心流程必须可用。
8. **可追溯 + 可复现。** 检索式、去重规则、筛选决策、提取证据、分析参数、算法版本必须落库；分析结果绑定输入快照。

---

## 3. 开源协议与文件头规范（强制）

### 3.1 协议

- 本项目采用 **Apache License 2.0**，全文见根目录 `LICENSE`，署名见 `NOTICE`。
- 任何新增第三方依赖必须确认其协议与 Apache-2.0 兼容。**禁止引入 GPL / AGPL / SSPL 及任何强 copyleft 协议。** 引入前必须记录到 `docs/adr/` 并说明协议结论。
- 禁止移除或修改 `LICENSE`、`NOTICE` 中的版权与署名信息。

### 3.2 文件头（所有可注释源文件的硬性要求）

每个源码文件、配置脚本、SQL 脚本、样式文件的第一行起，必须包含以下三行头（顺序不可变）：

```text
Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
SPDX-License-Identifier: Apache-2.0
Repository: https://github.com/zhongxinxuhk/scientific-computing-platform
```

按语言套用注释符号：

**Rust / TypeScript / TSX / JS / JSX / SCSS / CSS**

```rust
// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform
```

**SQL**

```sql
-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
-- SPDX-License-Identifier: Apache-2.0
-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform
```

**TOML / YAML / Shell / Python**

```toml
# Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
# SPDX-License-Identifier: Apache-2.0
# Repository: https://github.com/zhongxinxuhk/scientific-computing-platform
```

**HTML**

```html
<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->
```

### 3.3 文件头的例外与替代

| 文件类型 | 处理方式 |
|---|---|
| `.json`（`package.json`、`tauri.conf.json`、插件 manifest、图表 schema） | JSON 不支持注释，**禁止**为加头把文件改成 JSON5。改用等价元数据字段：`package.json` 必须含 `author` 与 `repository`；插件 manifest 必须含 `author` 与 `homepage` |
| `Cargo.toml`（工作区与各 crate） | 必须含 `license = "Apache-2.0"`、`authors = ["Zhongxin Xu <xuzhongxin@sec.hn.cn>"]`、`repository = "https://github.com/zhongxinxuhk/scientific-computing-platform"` |
| `Cargo.lock`、`pnpm-lock.yaml`、`*.lock` | 生成物，不加头，禁止手改 |
| `target/`、`node_modules/`、`dist/`、生成的 TS 类型 | 生成物，不加头，禁止提交 |
| 二进制资源（图标、字体、模板 PDF） | 不加头；来源与协议记录在 `resources/licenses/` |
| 第三方 vendored 代码 | 保留原始文件头与许可，**禁止**替换为本项目头 |
| `skills/` 下来自上游仓库的 skill | 保留上游原文与作者署名，**禁止**改写正文；来源登记在 `skills/README.md` |
| 本项目自建的 `skills/*/SKILL.md` | 必须带 HTML 注释形式的三行头 |

### 3.4 Markdown 文档头

本项目的说明文档（`README.md`、`docs/**/*.md`、ADR、`migrations/**` 说明）与源码同等对待，必须包含：

```markdown
<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->
```

例外：`skills/` 下上游同步的 skill 正文不改写；架构基线文档 `docs/SCP_完整软件架构与开发实施文档.md` 保持原貌（它是输入而非产出）。

### 3.5 校验（已落地，非建议）

| 环节 | 命令 / 配置 | 说明 |
|---|---|---|
| 本地校验 | `bash tools/check_headers.sh` | 缺头文件逐条列出，退出码 1 |
| 自动补头 | `bash tools/check_headers.sh --fix` | 只补缺失文件，幂等，不覆盖已有头 |
| 提交前钩子 | `git config core.hooksPath .githooks` | 一次性启用，跑文件头 + `cargo fmt --check` |
| CI | `.github/workflows/ci.yml` 的 `headers` job | 任何缺头直接阻断 |

- 新增文件缺少文件头 = **阻断级缺陷**，评审直接拒绝。
- 修改已有文件时不得删除或改写原有文件头；如需变更版权年份，全仓库一次性提交，禁止零散修改。
- 脚本只覆盖「支持行注释」的文本源码；新增语言类型必须同步扩展 `tools/check_headers.sh` 的 `comment_prefix()`。


---

## 4. 仓库结构与 Cargo Workspace

### 4.1 目录基线

严格遵循架构文档第 4.1 节。核心约束：

```text
scp/
├── apps/desktop/src-tauri/     # Tauri 2 入口，只做装配与命令注册
├── apps/frontend/              # React + TypeScript
├── crates/ms-*                 # 应用与领域 crate
├── crates/metastats-*          # 统计 crate，禁止依赖 UI / DB / 网络
├── plugins/                    # 数据源与外源连接器
├── migrations/{sqlite,duckdb}/ # 版本化迁移，只增不删
├── schemas/                    # plugin-manifest / chart / extraction
├── resources/                  # icons / fonts / templates / licenses
├── skills/                     # 开发规范 skill，索引见 skills/README.md
├── tests/                      # fixtures / golden / integration / performance / compatibility
├── tools/                      # 规范校验脚本
├── docs/                       # 架构文档、ADR
├── Cargo.toml                  # Workspace
├── rust-toolchain.toml
├── pnpm-workspace.yaml
├── AGENTS.md
└── README.md
```

每个目录（crate、app、能力目录）必须有 `README.md`，结构与写作要求见第 20 章。

### 4.2 Workspace 规则

- 所有 Rust 代码必须属于 Workspace 成员，禁止游离的独立 `cargo build`。
- 依赖版本统一在 `[workspace.dependencies]` 声明，成员 crate 用 `{ workspace = true }` 引用。**禁止**成员 crate 各写一份版本号。
- 共享的 `edition`、`license`、`authors`、`repository`、`rust-version` 放 `[workspace.package]`。
- 新增 crate 必须同时：注册 Workspace 成员、写 `Cargo.toml` 元信息、写 `lib.rs` 的 `//!` crate 级文档、补文件头。

### 4.3 工具链

按架构文档第 21.2 节执行，要点：

```toml
# rust-toolchain.toml
[toolchain]
channel = "stable"
components = ["rustfmt", "clippy", "rust-src"]
targets = ["aarch64-apple-darwin"]
profile = "default"
```

```toml
# rustfmt.toml
edition = "2024"
max_width = 100
use_small_heuristics = "Default"
```

```toml
# .cargo/config.toml
[build]
jobs = 6
```

工具链版本必须固定（`rust-toolchain.toml`），禁止依赖开发者本机默认 stable。以上三个文件均已落地，禁止各人本地覆盖 `rustfmt.toml` 或使用自定义 `rustfmt` 配置。

---

## 5. 分层架构与依赖禁令（强制）

### 5.1 允许的依赖方向

```text
frontend ──(Tauri Command / Event / DTO)──▶ desktop
desktop ──▶ scp-application ──▶ scp-domain
scp-application ──▶ scp-search / ms-stats / scp-extraction / ms-*
ms-* ──▶ scp-connectors / metastats-* / scp-ai
ms-* ──▶ infrastructure（scp-db-sqlite / ms-storage / HTTP / ODBC）
```

### 5.2 硬性禁令

| 编号 | 禁令 | 理由 |
|---|---|---|
| D-01 | `scp-domain` 不得依赖 `scp-db-sqlite`、`scp-plugin-host`、`scp-application`、Tauri、React | 领域层必须纯净可测 |
| D-02 | `metastats-*` 不得依赖 SQLite / DuckDB / HTTP / Tokio / UI | 统计核心必须离线可复算 |
| D-03 | 前端不得直接访问 SQLite、DuckDB、ODBC、外部数据库或任意 HTTP 数据源 | 所有 IO 经 Rust 受控命令 |
| D-04 | 前端不得实现任何统计公式（含效应量、权重、异质性、置信区间） | 公式只得存在于 `metastats-*` |
| D-05 | Tauri Command 层不得写业务规则，只做校验、编排、DTO 转换 | 避免逻辑泄漏到壳层 |
| D-06 | Connector 不得修改领域状态机或直接写业务表 | 连接器只做连接 / 读取 / 映射 / 错误转换 |
| D-07 | 长任务不得在 UI 命令线程内执行 | 必须走 Task Engine |
| D-08 | 禁止 `desktop` 被 `ms-*` 反向依赖 | 循环依赖即架构腐化 |

### 5.3 依赖检查

- 引入跨层调用前，先确认既有端口（trait）是否存在；不存在则新增端口，不允许为省事直接 use 下层实现。
- `cargo tree` 出现上述反向依赖即视为构建失败，必须修复而非忽略。
- 向 `scp-domain` / `metastats-*` 新增外部 crate 时必须自问：是否引入 IO、时间、随机数、线程？能注入的一律注入。

---

## 6. Rust 编码规范

### 6.1 格式化与静态检查

- `cargo fmt --all` 为唯一格式真源，禁止手工对齐绕过 rustfmt。
- `cargo clippy --workspace --all-targets --all-features -- -D warnings` 必须零告警。
- 禁止无理由 `#[allow(...)]`。允许时必须写同行理由：`#[allow(clippy::too_many_arguments)] // DTO 字段由外部 schema 固定`。
- 禁止用 `#[allow(dead_code)]` 掩盖未使用代码；要么用，要么删。

### 6.2 错误处理

- 库 crate 用 `thiserror` 定义具名错误枚举；**禁止**在公共 API 返回 `Box<dyn Error>`。
- `anyhow` 仅允许出现在二进制入口、Tauri command 边界、测试与脚本中。
- `scp-domain` / `metastats-*` 禁止使用 `anyhow`。
- 生产路径禁止 `unwrap()` / `expect()` / `panic!()` / 数组越界索引。测试允许，但 `expect` 必须带上下文。
- 错误必须携带可诊断上下文（哪个 source、哪个文件、哪个阶段），但**不得**包含凭证、完整连接串、全文内容。
- 禁止 `let _ = result;` 吞 `Result`。确需忽略时写 `result.ok();` 或显式注释原因。

### 6.3 异步与并发

- 统一 Tokio 运行时；禁止自建 runtime。
- async 上下文内禁止阻塞调用（同步文件 IO、CPU 重活、阻塞 DB 驱动）：一律 `spawn_blocking` 或专用有界线程池。
- 每个数据源独立并发上限与限流，禁止全局无界并发。
- 禁止 `MutexGuard` 跨 `.await` 存活。
- 长任务必须可取消：所有循环检查 `CancellationToken`。

### 6.4 类型与数据

- 新类型（newtype）优于裸 `String`：`ProjectId(Ulid)` 而非 `String`。
- 跨系统标识统一 ULID / UUID，禁止依赖 SQLite 自增 ID 对外。
- 时间统一 UTC 存储、RFC3339 序列化；展示层再转本地时区。
- 统计计算统一 `f64`；**禁止**用 `==` 比较浮点结果，必须用容差（`approx`）。
- 禁止 `unsafe`。确需时必须有 `// SAFETY:` 注释、最小作用域，并在 `docs/adr/` 记录理由与评审结论。
- 计数用整型，比率用 `f64` 并显式标注尺度（log / raw）。

### 6.5 组织与文档

- `lib.rs` 只做模块声明与 `pub use` 重导出，**禁止**把实现写进 `lib.rs` / `main.rs`。
- 单文件建议 ≤ 500 行；超过时按职责拆分。
- 每个 crate 必须有 `//!` crate 级文档：职责、边界、不做什么。
- 所有 `pub` 项必须有 `///` 文档注释；复杂算法必须说明公式来源与参数含义。
- 中文注释允许且常用；标识符一律英文。

### 6.6 注释规范（看得懂是硬指标）

代码是写给人读的，编译器只是顺带能过。以下为强制要求：

1. **每个模块、每个公开函数、每个结构体都要有说明**，写清「它解决什么问题、边界在哪、什么时候不该用它」。
2. 注释解释**为什么**，而不是复述**做了什么**。`// i += 1` 这类注释一律删除；把「为什么这里要 +1」写出来才有价值。
3. 复杂逻辑必须给**示例**：输入什么、输出什么、为什么这样算。统计与解析代码尤其如此，必须带一个具体数字的例子。
4. 一段代码超过 20 行且意图不能一眼看出，必须先写一段块注释说明策略，再写代码。
5. 术语中英双语对齐：`异质性（heterogeneity）`、`固定效应（fixed effect）`。中文注释用中文标点。
6. 禁止留「临时」「TODO」「先这样」「以后再说」式注释；要做的进 issue，不做的删掉。`todo!()` / `unimplemented!()` 已被 clippy 设为 deny。
7. 禁止用注释解释糟糕命名。命名不清楚就改命名，不要靠注释打补丁。
8. 禁止提交被注释掉的代码块。Git 已有历史，注释掉的代码只会制造噪音。
9. 行内注释与代码之间空两格：`let n = 3;  // 三分类任务固定为 3`。
10. 文档注释（`///`）里的 Markdown 要能正确渲染：`# Panics` / `# Errors` / `# Examples` 段落按 rustdoc 规范写。

评审口径：一段逻辑如果评审者需要作者口头解释才能看懂，判定为注释不合格。

### 6.7 死代码零滞留

未使用的东西必须**当场删除**，不允许「先留着，以后可能用」。

| 对象 | 处理 |
|---|---|
| 未使用的依赖（含 workspace 依赖） | 立即从 `Cargo.toml` 删除。`[workspace.lints.cargo] unused_dependencies = "deny"` 已强制拦截 |
| 未使用的 crate 成员 | 从 `[workspace] members` 与 `[workspace.dependencies]` 一起删除 |
| 未使用的函数 / 结构体 / 字段 / 枚举变体 | 删除；确实要保留为未来接口时，必须有调用方或 `#[cfg(test)]` 使用，否则删 |
| `#[allow(dead_code)]` | **禁止**。它把「该删」变成「假装在用」 |
| 注释掉的代码 | 删除 |
| 空模块 / 空文件 / 只有一个 `mod` 声明的占位文件 | 删除，等真需要时再建 |
| 未启用的 feature flag | 删除，不要预埋 |
| 未接线的配置项 | 删除，不要「以后可能调」 |

例外只有一种：**跨版本向前兼容所需的字段**（如 expand-contract 迁移里的旧列），必须在代码注释里写明保留到哪个版本、由哪个迁移移除。

第二种例外：**P1 契约阶段的纯契约 crate**（`scp-plugin-sdk`、`scp-viz-schema`）。它们按架构文档 13.x 的插件化顺序必须先于消费者存在，因此允许短期内没有调用方。但必须在 crate 的 `README.md` 第 1 节标注「P1 契约 / 消费者：`<未来 crate>` 与所对应里程碑」，并在消费者落地后立即解除例外。除此之外不接受任何"先建着以后用"。

执行顺序：先删依赖 → 再删模块 → 最后删函数。依赖不删，`cargo` 的 unused_dependencies 会一直红。

---

## 7. 前端（React + TypeScript）规范

### 7.1 工程约束

- TypeScript `strict: true`，并开启 `noUncheckedIndexedAccess`、`noImplicitOverride`、`exactOptionalPropertyTypes`。
- 禁止 `any`。外部数据先用 `unknown`，再经守卫函数收窄。
- DTO 类型以 **Rust 为唯一真源**，通过 `ts-rs` / `specta` 生成到 `frontend/src/types/generated/`。**禁止手工复制两份类型定义**；生成物禁止手改。
- 状态分层：服务端状态 → TanStack Query；跨页 UI 状态 → Zustand / Context；表单状态 → 局部 state 或表单库。
- **禁止**把大规模文献列表、DataFrame、查询结果集放进全局 store 或 React state。列表一律分页 / 虚拟滚动 / 游标。
- 组件一律函数组件 + hooks，禁止 class 组件（错误边界除外）。
- UI 库以 Ant Design 为基线；图表用 ECharts / Plotly / D3，按架构文档第 14 章分工，禁止同一图表混用多种渲染器。

### 7.2 前端禁令

1. 不写统计公式。
2. 不直连数据库、不直连外部 HTTP 数据源、不持有凭证明文。
3. 不在渲染层做大数据聚合；聚合必须在 Rust 侧完成。
4. 不吞错误：任何 command 失败必须进入用户可见错误态并记录 `trace_id`。
5. 不用 `dangerouslySetInnerHTML` 渲染文献元数据或 AI 输出（XSS）。

---

## 8. 统计数据契约与算法变更规范（强制）

### 8.1 契约

每条研究效应量必须持久化：原始组别数据、效应量类型与数值、标准误与方差、变换尺度、零事件处理策略、连续性校正参数、数据来源与证据定位。

每次分析运行必须持久化：`input_snapshot_id`、`model_type`、`estimator`、`confidence_level`、`effect_measure`、`continuity_correction`、`missing_data_policy`、`algorithm_version`、`app_version`、`executed_at`、`result_checksum`。

### 8.2 变更规则

| 规则 | 说明 |
|---|---|
| S-01 | 修改任何统计公式、默认参数、估计器实现 → **必须**同步新增或更新 `tests/golden/` 下的 golden test，并在同一提交内完成 |
| S-02 | `algorithm_version` 随公式或数值行为变化递增；无版本变更的数值漂移视为缺陷 |
| S-03 | 分析结果不可覆盖历史版本；重算产生新 `analysis_run` |
| S-04 | 浮点比较使用容差；禁止字符串相等比较浮点 |
| S-05 | 与外部软件（R metafor / Stata / RevMan）不一致时，先比对估计器、校正、置信区间、默认参数，**禁止**直接改我方算法迎合对方 |
| S-06 | 极端场景必须有测试：零事件、单研究、缺失 SD、极小样本、全同质、完全异质 |
| S-07 | 参考数据来源必须写进测试注释或 fixtures 元信息 |

### 8.3 第一阶段算法范围

二分类 OR / RR / RD；连续型 MD / SMD；生存 HR / log(HR)；相关 Fisher's Z；固定效应 IV / Mantel-Haenszel；随机效应 DL / REML / Paule-Mandel；异质性 Q / I² / τ² / H²；预测区间；leave-one-out；亚组分析。

未列入本清单的方法，未经验证不得进入主线。

---

## 9. 数据库与迁移规范

- SQLite 为业务主库；DuckDB / Arrow / Parquet 只做分析，**禁止**用 DuckDB 承载事务型业务元数据。
- 一切 SQL 使用参数绑定，**禁止**字符串拼接用户输入。
- 迁移文件版本化、有序、只增不删。**禁止删除或改写已发布的迁移文件**；修正必须新增迁移。
- 迁移记录写入 `schema_migrations`（version / applied_at / checksum）。
- 迁移前检查完整性、磁盘空间、备份可用性；大表迁移分批 + 进度 + 可恢复。
- 优先 expand-contract 向前兼容。运行时不得自动删除未知字段或用户数据。
- 删除一律软删除或归档；物理删除必须受控 + 二次确认。
- 大 JSON、PDF 二进制不进业务表；走文件对象存储 + SHA-256 内容寻址。
- DOI / PMID 等标识符单独建表并加唯一约束（含规范化形式）。
- 文献标题 / 摘要使用 FTS5 索引；索引后台构建，不得阻塞 UI。
- 索引须对应真实查询模式；新增查询若全表扫描，必须补索引或说明取舍。

---

## 10. 连接器与插件规范

- 连接器统一实现 `LiteratureSource`（文献源）/ `DataSourceConnector`（外部数据库）trait，禁止各自发明接口。
- 连接器只负责：连接、能力声明、分页、字段映射、错误转换、限流。**不承载领域规则。**
- **外部数据库默认只读。** 默认不提供 DDL / UPDATE / DELETE / DROP。
- 必须声明能力与限制：支持字段、分页方式、速率限制、认证方式、全文能力、是否发生谓词下推。**禁止静默退化为全表扫描。**
- 结果必须流式返回（行批次 / Arrow RecordBatch），**禁止**一次返回无界 `Vec<Row>`。
- 厂商驱动（ODBC、DM8、KingbaseES）由用户按其许可安装，应用只检测与提示；未获再分发许可不得打包。
- 插件接口版本化：不兼容变更必须递增 `api_version` 并更新契约测试。
- 插件权限最小化，按声明 + 用户批准授予；升级不得自动扩权。
- 第一版不得把任意第三方 Rust 动态库加载进主进程（ABI 不稳定，崩溃会拖垮主程序）。外部插件走 Sidecar + JSON-RPC / IPC。
- 检索可复现性：每次检索保存策略版本、数据源版本、实际检索式、执行时间、分页游标、原始响应摘要、失败页与重试记录、最终导入数。

---

## 11. 安全与隐私（强制）

1. 凭证一律进入系统密钥库（macOS Keychain / Windows Credential Manager / Linux Secret Service）。数据库只存 `credential_ref`，**禁止**存明文 password / api_secret / token。
2. **禁止**把 API Key、密码、私钥、连接串写进源码、测试、fixture、示例配置、截图或提交历史。只允许 `.env.example` 入库。
3. 日志脱敏：不记录全文内容、Prompt 原文、密码、令牌、完整连接串；连接只记录 `connector_id`。
4. 外部请求必须配置超时、重试上限、域名策略；禁止无超时请求。
5. 文件导入必须校验 MIME、大小、路径；解压防路径穿越（`../`、绝对路径、符号链接）。
6. TLS 默认开启并校验证书，**禁止**默认接受无效证书。
7. 插件安装校验来源、签名、版本、平台、权限差异。
8. 审计记录：谁、何时、访问了哪个数据源、导入 / 导出了哪些数据。审计日志只追加。
9. 更新包必须签名；Tauri Updater 私钥只存 CI Secret 或离线密钥系统，**永不入库**。
10. 版权合规：在线全文下载与 AI 处理必须遵守许可与机构协议；仅处理开放许可或用户合法授权内容。
11. 诊断包导出前必须脱敏，且由用户确认后才允许上传。

---

## 12. 任务引擎与长任务

- 一切耗时操作（检索、导入、去重、PDF 解析、提取、分析、导出、数据源查询）返回 `TaskDTO`，事件驱动进度。
- 事件必须含 `task_id`、`event_id`、`sequence`、`type`、`stage`、`progress`、`timestamp`。
- 事件类型固定：`task.created` / `started` / `progress` / `checkpoint` / `warning` / `failed` / `cancelled` / `completed`。
- 前端断线重连后必须按 `task_id` + `sequence` 补取状态，**不得**只依赖瞬时事件。
- 任务必须支持取消与失败恢复；检查点写入 `tasks.checkpoint`。
- 导出与迁移必须「临时文件 + 校验 + 原子重命名」，禁止直接写目标路径。
- 资源档位（轻量 / 标准 / 高负载）可配置：最大并发、缓存上限、PDF 并发、DuckDB 内存上限、临时磁盘上限。

---

## 13. 日志与可观测

- 分级：`ERROR`（任务失败、连接失败、数据损坏）/ `WARN`（重试、限流、解析质量低）/ `INFO`（任务起止、更新、迁移）/ `DEBUG`（开发诊断，不含敏感数据）。
- 每条日志带 `trace_id`、`task_id`（若有）、`project_id`（若有）。
- 禁止 `println!` / `dbg!` 进入主干（示例与测试除外）。统一走 `tracing`。
- 健康检查覆盖：SQLite 可读写、文件库可用、插件加载状态、驱动状态、更新服务可达、磁盘空间、schema 版本、最近备份状态。

---

## 14. 测试与质量门禁

### 14.1 测试层级

| 层级 | 覆盖内容 |
|---|---|
| Unit | 领域规则、效应量、去重、字段映射、校验器 |
| Integration | SQLite、DuckDB、连接器、PDF 管线 |
| Contract | 插件 API、数据源 trait、图表 schema、DTO |
| Golden | 统计参考结果、图表快照、导出快照 |
| Performance | 十万级文献、批量 PDF、Parquet 查询 |
| Security | 凭证脱敏、SQL 只读限制、插件权限、路径穿越 |
| E2E | 建项目 → 检索 → 筛选 → 提取 → 分析 → 导出 全链路 |
| Platform | 三平台安装、升级、降级恢复 |

### 14.2 门禁（缺一不可，全绿才算完成）

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
pnpm lint
pnpm typecheck
pnpm test
pnpm build
```

- 统计相关改动额外跑 `cargo test -p ms-stats` 与全部 `metastats-*`。
- 测试禁止依赖真实用户目录、真实网络、真实凭证。使用 `tempfile` 与固定 fixture。
- 禁止为让测试通过而放宽断言、删用例、`#[ignore]` 掉失败测试。修失败测试就是修缺陷。
- 性能指标必须在明确硬件、样本规模、数据类型后测量给出，**不得**承诺未测量的吞吐量。

---

## 15. Git 与提交规范

- 默认分支 `master`（历史原因）。新分支一律从 `master` 切出：`feat/<milestone>-<topic>`、`fix/<topic>`、`docs/<topic>`、`refactor/<topic>`、`perf/<topic>`、`test/<topic>`、`chore/<topic>`。
- 提交信息：`<type>(<scope>): <subject>`，type ∈ `feat|fix|docs|style|refactor|perf|test|build|ci|chore|revert`；subject 说明「做了什么」，正文说明「为什么」。
- 一个提交只做一件事。禁止把格式化、重命名、功能改动混在同一提交。
- 禁止提交：`target/`、`node_modules/`、构建产物、大体积二进制、密钥、`.env`、本地数据库、用户数据。
- 禁止 `git commit --no-verify`；钩子失败就修问题，不绕钩子。
- 禁止 `git push --force` 到共享分支；禁止改写已推送历史。
- 破坏性操作（`reset --hard`、批量删除、批量重命名）必须先说明影响范围并获确认。
- 文件清理走回收站 / `git restore`，禁止 `rm -rf` 一批了之。

---

## 16. AI 编程代理作业流程

### 16.1 标准流程

1. **读**：架构文档相关章节 + 本文件 + `skills/README.md` 索引 + 目标模块代码与模块 README。
2. **选 skill**：按第 21 章挑出本次任务必用的 skill（至少 1 个，涉及 Rust 必选 `rust-engineering`），在计划里写明名称。
3. **计划**：列出改动文件、影响模块、调用的 skill、验收命令、风险。复杂任务先给计划再动手。
4. **小步**：一次只推进一个可验证单元；能编译、能测就提交。
5. **清理**：删掉本次产生的死代码、临时文件、被注释掉的旧实现（第 6.7 节）。
6. **验证**：跑 14.2 门禁，贴出命令与结果。
7. **补文档**：模块结构或流程变化时，同步更新该模块 README（第 20 章）。
8. **交付**：说明改了什么、为什么、如何验收、用了哪些 skill、遗留风险。

### 16.2 明确禁止

- 不读架构文档就改结构、改接口、改表结构。
- 跳过 `skills/README.md` 直接开工，或声称「用了 skill」但实际未读该 skill 内容。
- 跨层调用（前端直连 DB、domain 依赖 infra、Tauri 命令写业务规则）。
- 在前端实现统计公式。
- 修改统计算法却不更新 golden tests。
- 删除、重写已发布的迁移文件。
- 把密钥、令牌写入代码、测试、快照、示例。
- 未经 ADR 引入重大依赖（数据库驱动、图渲染库、状态管理框架、协议不兼容库）。
- 为通过编译而放宽 `strict` / `clippy` / 类型定义，或把 `any` / `unwrap` 当逃生通道。
- 顺手重构无关模块、顺手改无关格式、顺手升级无关依赖。
- 修改 `LICENSE`、`NOTICE`、本文件治理章节而不单独确认。
- 留下死代码、注释掉的代码、未接线的配置（第 6.7 节）。
- 声称「已完成」但门禁未跑、测试未过。

### 16.3 重大变更需先记 ADR

新增 / 替换数据库驱动、插件运行模型、图表渲染器、状态管理方案、统计估计器默认值、更新与签名方案、IPC 协议 —— 必须先在 `docs/adr/ADR-XXX-<slug>.md` 记录背景、方案、取舍、影响，再动代码。ADR 编号延续架构文档第 24 章。

---

## 17. 里程碑与当前优先级

| 里程碑 | 交付重点 |
|---|---|
| M0（当前） | Rust Workspace、Tauri 2 壳、React/TS、SQLite 初始化与迁移、日志/配置/凭证、生命周期状态机、三平台 CI |
| M1 | 工作空间/项目/研究主题、PICO-PECO、检索策略版本、OpenAlex/Crossref 连接器、检索历史、任务中心 |
| M2 | RIS/BibTeX/CSV 导入、去重、筛选、PDF 与在线全文、解析与证据定位、PRISMA |
| M3 | 提取模板、AI Provider、结构化提取、证据锚点、人工复核、质量校验 |
| M4 | 效应量、固定/随机效应、异质性、亚组、敏感性、golden tests |
| M5 | 森林图、漏斗图、PRISMA 图、SVG/PDF/PNG、CSV/XLSX/JSON/Parquet、报告 |
| M6 | DuckDB/Arrow/Parquet、PostgreSQL / MySQL 连接器、ODBC Adapter、DM8 / KingbaseES 驱动检测 |
| M7 | 插件签名与权限、签名更新、备份恢复、三平台签名与安装包、升级卸载验收 |

**当前只做 M0 范围内的事。** 不得提前为 M2+ 做界面或表结构占位，占位即负债。

### 17.1 M0 进度（随提交更新）

| 项 | 状态 |
|---|---|
| Cargo Workspace + `[workspace.package]` / `dependencies` / `lints` | 已落地 |
| `scp-domain`（ULID 标识、生命周期状态机） | 已落地，含单测 |
| `scp-observability`（tracing 初始化、健康检查结构） | 已落地，含单测 |
| `scp-db-sqlite`（连接池、迁移、元信息、健康检查） | 已落地，含单测 |
| `scp-kernel`（目录解析、启动装配、健康汇总） | 已落地，含单测 |
| `scp-application`（AppService + 健康/任务 DTO） | 已落地，含单测 |
| `migrations/sqlite/0001_init.sql` | 已落地（仅 `app_meta`） |
| 桌面入口：Tauri 2 窗口 + 2 个系统命令 + 权限白名单 + CSP | 已落地 |
| 模块 README（19 个目录，六段结构） | 已落地 |
| `skills/` 规范库（64 个 skill + 索引） | 已落地 |
| `tools/check_docs.sh`（README + skill 索引校验） | 已落地，已进 CI 与 pre-commit |
| 死依赖拦截（`unused_dependencies = "deny"`） | 已落地 |
| **P1 契约：`scp-plugin-sdk`**（manifest / 四类插件 × 三档载体 / 6 项权限） | 已落地，23 单测 |
| **P1 契约：`scp-viz-schema`**（模板 / ChartSpec / 校验） | 已落地，18 单测 |
| **P1 契约：`schemas/plugin-manifest/plugin.schema.json`** | 已落地，CI 校验 JSON 语法 |
| Tauri 2 窗口 + 命令注册 + 前端脚手架（React 19 / TS strict / Vite 7） | 已落地 |
| `VERSION` 版本标记 + `tools/check_version.sh` 四端一致性校验 | 已落地，已进 CI 与 pre-commit |
| UI/UX 设计规范（`docs/design/`） | 已落地 v1.0 |
| 凭证存储（`scp-security` + 3 个命令 + 设置页） | 已落地（PF-10） |
| 任务引擎（`scp-task` + Tauri 事件桥 + 底部任务托盘） | 已落地（PF-13/14） |
| 项目模型重构：项目 = 本地目录、标准目录结构、`project.json`、文件锁 | 已落地 |
| 应用库 / 项目库分离（两套迁移 + 三个仓储适配器 + 多项目上下文） | 已落地 |
| 以项目为导向的交互框架（Launcher + 项目工作区 + 多标签页 + hash 路由） | 已落地 |
| 研究四表（`scp-study` + 迁移 0003 + 数据表页面 + PRISMA 校验） | 已落地 |
| 四表 xlsx 导出（`scp-export`） | 已落地 |
| UI/UX 设计规范 + 服务流程设计（11 条域流程） | 已落地 |
| 更名基线（`docs/实施文档.md`）+ Phase 0 盘点（`docs/rename-inventory.md`） | 已落地 |
| 审计日志（`ms-audit`） | 待办 |
| 默认工作空间创建（M1） | 待办 |
| P2 宿主：`scp-plugin-host` / `scp-engine-host` / `scp-engine-registry` | 待办（M4） |
| P3 生态：`scp-chart-templates` + 内置模板迁模板形态 | 待办（M5） |
| P4 协同：`scp-im` + `scp-im-feishu` | 待办（M6–M7） |

模块边界一旦在本轮固定，后续只允许通过 ADR 调整。


---

## 18. 完成定义（Definition of Done）

一个任务只有全部满足才算完成：

- [ ] 改动落在正确层，无反向依赖
- [ ] 所有新增 / 修改文件含标准文件头（或符合 3.3 例外条款）
- [ ] `cargo check` 通过（含 `unused_dependencies = deny`，无死依赖）
- [ ] `cargo fmt` / `clippy -D warnings` / `cargo test` 全绿
- [ ] `pnpm lint` / `typecheck` / `test` / `build` 全绿（涉及前端时）
- [ ] 统计相关改动已更新 golden tests 并递增 `algorithm_version`
- [ ] 数据库变更通过新增迁移实现，未修改历史迁移
- [ ] 无 `unwrap` / `panic!` / `any` / 明文凭证 / 敏感日志
- [ ] 日志含 `trace_id`，错误可诊断
- [ ] **无死代码**：无未使用依赖 / crate 成员 / 函数 / `#[allow(dead_code)]` / 注释掉的代码（6.7 节）
- [ ] **注释可读**：公开项有文档注释，复杂逻辑有示例，无复述代码的废话注释（6.6 节）
- [ ] **模块 README 已更新**：结构、流程、依赖面发生变化即同步（第 20 章）
- [ ] **已声明并实际调用相关 skill**，交付说明里列出 skill 名（第 21 章）
- [ ] 文档同步：受影响章节、ADR、README 已更新
- [ ] 提交信息符合规范，一个提交一个目的

---

## 19. 快速命令

```bash
# 工程
cargo check --workspace
cargo fmt --all
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace

# 规范自检
bash tools/check_headers.sh          # 文件头校验
bash tools/check_headers.sh --fix    # 自动补头
bash tools/check_docs.sh             # 模块 README 与 skill 索引校验
git config core.hooksPath .githooks  # 一次性启用提交前钩子

# 死代码排查
cargo check --workspace 2>&1 | grep unused_dependency   # 死依赖
cargo udeps --workspace --all-targets                   # 可选：更细的依赖分析

# 统计
cargo test -p ms-stats

# 前端
pnpm install
pnpm lint
pnpm typecheck
pnpm test
pnpm build

# 桌面
pnpm tauri dev
pnpm tauri build
```

---

## 20. 模块 README 规范（强制）

### 20.1 哪些目录必须有 README

**每一个模块目录**都必须有 `README.md`，包括：

- 每个 crate：`crates/ms-*/README.md`
- 每个应用：`apps/*/README.md`、`apps/desktop/src-tauri/README.md`
- 每个顶层能力目录：`migrations/`、`tools/`、`tests/`、`schemas/`、`plugins/`、`skills/`
- 每个插件子目录：`plugins/source-*/README.md`

新建目录时同一次提交内必须建 README，不允许「先建目录后补文档」。

### 20.2 README 固定结构（六段，顺序不可变）

```markdown
# <模块名>

<!-- 三行版权头 -->

## 1. 模块信息
- 所属层：领域 / 应用 / 基础设施 / 界面 / 工具
- 责任一句话：<这个模块只负责什么>
- 上游调用方：<谁依赖我>
- 下游依赖：<我依赖谁>
- 状态：M0 已落地 / M1 计划中

## 2. 组成结构
目录树 + 每个文件的职责一句话。文件超过 5 个时必须分组说明。

## 3. 架构设计
关键类型、trait、数据流方向；为什么这样分层；有哪些明确的取舍。
涉及状态机 / 协议的必须画 ASCII 图。

## 4. 服务流程
按主链路写清调用顺序（编号步骤 + 关键输入输出）。
必要时给出一次真实调用的时序图。

## 5. 边界与不做
明确写出本模块**不做什么**，以及禁止出现的东西（防止后续被塞进业务逻辑）。

## 6. 变更记录（可选）
结构性变更按日期记录一行：做了什么、为什么、对应 ADR 编号。
```

### 20.3 写作要求

- 面向「第一次读这个仓库的人」：读完后应能判断该改哪个文件。
- 禁止复制架构文档原文充数；README 要写**本模块的具体事实**（类型名、文件路径、函数名）。
- 结构变化（新增/删除文件、改变依赖方向、改对外接口）必须同提交更新 README。
- README 里出现代码块时，必须与实际代码一致；改动代码就要改示例。
- 校验：`tools/check_docs.sh` 会检查每个模块目录是否有 README 且含六个标题。

---

## 21. Skills 强制调用规范（强制）

### 21.1 Skills 位置与来源

- 全部 skill 存放于仓库 `skills/<skill-name>/SKILL.md`，索引为 `skills/README.md`。
- 一部分来自上游开源仓库（`frontend-design`、`apple-design`、`code-reviewer`、`pr-creator`、`update-docs`、`cache-components`、`fullstack-developer`），**正文禁止改写**，只允许在索引里登记来源。
- 一部分是本项目自建的工程规范 skill（`rust-engineering`、`meta-analysis`、`sqlx-development` 等），由本项目维护，可随规范演进修改。
- 新增 skill 必须在 `skills/README.md` 索引里登记：名称、用途、触发场景、来源。

### 21.2 强制流程

| 阶段 | 动作 |
|---|---|
| 开工前 | 读 `skills/README.md`，按任务列出候选 skill（不少于 1 个） |
| 计划中 | 显式写出「本次调用：`skill-a`、`skill-b`」，并说明各自解决什么问题 |
| 执行中 | 按 skill 里的规则做；与 AGENTS.md 冲突时以 AGENTS.md 为准，并在交付说明里记录冲突点 |
| 交付时 | 列出实际调用的 skill；未调用任何 skill 的交付不予接受 |

### 21.3 默认必选 skill（不得跳过）

| 任务类型 | 必选 skill |
|---|---|
| 任何 Rust 代码改动 | `rust-engineering` |
| 涉及架构 / 分层 / 模块边界 | `software-architecture` + `solid-principles` |
| 涉及 React / TS 前端 | `typescript-react` + `frontend-design` |
| 涉及 Tauri 命令、窗口、IPC | `tauri-v2-development` |
| 涉及 SQL / 迁移 | `sqlx-development` + `database-migration` |
| 涉及统计公式或结果 | `statistical-computing` + `meta-analysis` + `scientific-visualization` |
| 涉及图表 | `scientific-visualization` |
| 提交 PR 前 | `code-review` + `static-code-analysis` + `dependency-audit` |
| 删除/精简代码 | `dead-code-elimination` + `code-simplification` |

### 21.4 违规判定

以下任一情况视为违反规范，评审可直接打回：

- 计划里没有任何 skill。
- 声称用了某个 skill，但代码与该 skill 的硬规则明显矛盾。
- 任务是 Rust 改动却没走 `rust-engineering` 的检查清单。
- 引入上游 skill 后改写其正文（破坏来源可追溯性）。

---

**本文件修改需单独提交，并同步通知协作者与所有 AI 代理入口配置。**
