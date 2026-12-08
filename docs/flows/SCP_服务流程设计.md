<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# SCP 服务流程设计

- 文档版本：1.0.0
- 对应清单：`docs/SCP_功能清单.md`（149 项，全部映射到本文流程）
- 对应架构：`SCP_完整软件架构与开发实施文档.md` v1.1.0
- 图的格式：Mermaid（` ```mermaid `），GitHub / 主流 Markdown 阅读器可直接渲染

---

## 0. 统一服务约定

### 0.1 分层调用链

所有功能都走同一条链，区别只在中间调用哪些能力：

```text
React 组件
  → services/<域>.ts          （唯一 invoke 出口）
  → Tauri command <域>_<动作>  （校验 + 编排 + DTO，≤10 行）
  → AppService 用例            （事务边界 + 跨模块编排）
  → 领域规则 / 引擎 / 仓储      （纯逻辑或 IO 实现）
  → SQLite / 文件 / 外部服务
  → TaskEventDTO 或 DTO 返回
```

三条铁律：

1. **长任务异步**：任何预计 > 200ms 的操作立即返回 `TaskDTO`，进度走事件；
2. **结果可复现**：分析、检索、导出必须携带输入快照 + 版本 + 参数；
3. **错误结构化**：`AppErrorDTO { code, message, trace_id }`，禁止裸字符串透传。

### 0.2 端到端总览

```mermaid
flowchart LR
    UI["React 前端<br/>Shell / 页面"]
    CMD["Tauri Commands<br/>desktop/commands.rs"]
    APP["scp-application<br/>用例编排 + DTO"]
    DOMAIN["scp-domain<br/>状态机 / 规则"]
    KERNEL["scp-kernel<br/>启动 / 目录 / 健康"]
    TASK["scp-task<br/>任务引擎"]
    DB[("SQLite<br/>业务主库")]
    ENGINE{"计算引擎"}
    STATS["内置 metastats-*"]
    WASM["scp-engine-host<br/>WASM 插件"]
    CHARTS["scp-chart-templates<br/>模板 + 渲染"]
    IM["scp-im / scp-im-feishu"]
    SEC["scp-security<br/>credential_ref"]
    KEYCHAIN["系统钥匙库"]

    UI -- "invoke" --> CMD
    CMD --> APP
    APP --> DOMAIN
    APP --> KERNEL
    APP --> TASK
    APP --> CHARTS
    APP --> IM
    APP --> SEC
    KERNEL --> DB
    TASK -- "TaskEventDTO" --> UI
    ENGINE --> STATS
    ENGINE --> WASM
    APP --> ENGINE
    CHARTS -- "ChartSpec / SVG" --> UI
    IM --> FEISHU["飞书 Bitable"]
    SEC --> KEYCHAIN
```

### 0.3 功能编号 → 流程映射

| 流程 | 覆盖功能编号 |
|---|---|
| §1 工作空间 | WS-01~08 |
| §2 检索 | SR-01~13 |
| §3 文献库与筛选 | LT-01~14 |
| §4 账户与凭证 | AC-01~09 |
| §5 全文 | FT-01~11 |
| §6 数据提取 | EX-01~12 |
| §7 分析与引擎 | AN-01~19 |
| §8 图表与交付 | DL-01~21 |
| §9 平台能力 | PF-01~22 |
| §10 IM 协同 | IM-01~10 |
| §11 非功能 | NF-01~10 |

---

## 1. 工作空间服务流程（WS-01~08）

**触发**：首次启动进入工作台 / 用户点「新建项目」。
**入口命令**：`project_create`、`project_list`、`project_open`、`project_update`、`project_archive`。

```mermaid
sequenceDiagram
    participant U as 用户
    participant F as 前端
    participant C as Tauri Command
    participant A as AppService
    participant K as Kernel
    participant D as SQLite

    U->>F: 新建项目（填写研究方案/PICO）
    F->>C: project_create(input)
    C->>C: 校验必填字段
    C->>A: create_project(input)
    A->>A: ProjectId::new()（ULID）
    A->>D: BEGIN; INSERT project + protocol; COMMIT
    A-->>C: ProjectDTO
    C-->>F: ProjectDTO
    F->>F: 切换到项目上下文
```

**步骤要点**

1. WS-01 首次启动：`Kernel::boot` 检测 `install_id`，无则生成 ULID 落库；默认工作空间属 M1，不在 M0 预埋。
2. WS-02/03 项目 CRUD：事务内写 `project` + `protocol`，ULID 对外，禁止自增 ID 暴露。
3. WS-04/05 研究方案与 PICO：结构化字段与项目同事务落库；修改产生新版本，不覆盖历史。
4. WS-07 项目设置：默认效应量/引擎/文件库位置写入项目配置；引擎不存在时拒绝保存。
5. WS-08 导出打包：清单 + SHA-256，排除凭证与全文原件。

**状态**：`NOT_INSTALLED → INSTALLED → INITIALIZING → READY`（由 `scp-domain::LifecycleMachine` 封闭管理）。

**失败与恢复**：项目创建事务失败 → 回滚并返 `project.create_failed`；从未产生半个项目。归档只改状态，不删数据。

**日志字段**：`trace_id`、`project_id`、`action`、`result`。

---

## 2. 检索服务流程（SR-01~13）

**触发**：项目内进入检索中心，写检索式并执行。
**入口命令**：`strategy_*`、`search_run`、`search_cancel`、`search_history`。

```mermaid
flowchart TD
    A[定义 PICO/PECO] --> B[编写检索式]
    B --> C{语法校验通过?}
    C -- 否 --> B
    C -- 是 --> D[保存为新版本 strategy_version]
    D --> E[选择数据源与账户]
    E --> F[search_run → TaskDTO]
    F --> G[每源独立限流 + 分页游标]
    G --> H{取消?}
    H -- 是 --> I[标记 incomplete 并保留已抓取]
    H -- 否 --> J[解析字段 + 失败行记录]
    J --> K[返回检索结果预览]
    K --> L[用户确认导入文献库]
    L --> M[落库 search_run: 检索式原文/源版本/命中数/失败页]
```

**步骤要点**

1. SR-03/04 编辑器把检索式解析成 AST 再校验，禁止只做字符串匹配。
2. SR-05 版本化：改式必升版，旧版本只读；历史检索记录引用当时的确切版本。
3. SR-07/08 执行：`TaskDTO` 立即返回；每源独立 `Semaphore`，请求带 timeout。
4. SR-09 分页：游标优先；末页探测避免多抓一页；按 DOI 去重防止跨页重复。
5. SR-10/12 可复现：实际检索式原文、源版本、分页游标、失败页、重试次数全部落库。
6. SR-11 历史：支持"用同样条件再跑一次"（读取历史检索式原文）。

**失败与恢复**：单源失败不影响其他源；失败页进 `search_run.failed_pages`，UI 明确显示；取消不回滚已抓取数据，标 `incomplete`。

---

## 3. 文献库与筛选服务流程（LT-01~14）

**触发**：检索结果导入 / 用户手动导入 RIS/BibTeX/CSV。
**入口命令**：`literature_import`、`dedupe_run`、`screening_decide`、`literature_list`。

```mermaid
flowchart TD
    A[导入文件] --> B[编码探测 + 字段映射]
    B --> C[规范化: DOI小写/标题去噪/作者拆分]
    C --> D[事务写入 literature]
    D --> E[去重任务: DOI精确 + 标题相似]
    E --> F[候选重复对 → 人工复核]
    F --> G[合并/保留]
    G --> H[标题摘要筛选]
    H --> I[全文筛选]
    I --> J[PRISMA 计数由 SQL 生成]
```

**步骤要点**

1. LT-01~03 导入：先映射到显式结构，失败行单独记录，不允许静默丢弃。
2. LT-04 规范化：DOI 小写、标题去标点、作者拆为姓/名；规范化前后都保留。
3. LT-05/06 去重：精确键走唯一约束；模糊相似度阈值可调，候选对逐条可复核。
4. LT-07 合并：字段级选择，保留来源溯源，支持撤销。
5. LT-09~11 双阶段筛选：每次决策落库（含排除理由）；双人模式计算 Cohen's κ。
6. LT-13/14 大库：游标分页 + FTS5；索引在后台构建，不阻塞 UI。

**失败与恢复**：导入事务按批提交；中途失败保留已导入批次并生成失败报告。筛选决策可撤销但留审计痕迹。

---

## 4. 账户与凭证服务流程（AC-01~09）

**触发**：设置账户 / 检索前需要 API Key / 同步飞书前授权。
**入口命令**：`credential_set`、`credential_status`、`credential_delete`、`account_test`。

```mermaid
flowchart LR
    U[用户输入密钥] --> C["credential_set<br/>（不回传明文）"]
    C --> A[scp-security]
    A --> R["生成 CredentialRef<br/>service + account"]
    R --> K["系统钥匙库<br/>Keychain / Credential Manager / Secret Service"]
    K --> S[(仅存 credential_ref 到 SQLite)]
    S --> T["credential_status → 已配置/未配置"]
```

**步骤要点**

1. AC-03/04 凭证：明文只在内存中短暂存在，**不写 SQLite、不写日志、不进 IPC 返回值**。
2. `CredentialRef` 是不透明句柄（service + account），前端只能拿到"是否已配置"。
3. AC-05 连接测试：用临时凭证调一次轻量接口，超时 10s，结果不缓存凭证。
4. AC-08 配额提示：从响应头/接口读取剩余额度，接近上限时前置提醒。

**失败与恢复**：钥匙库不可用 → 明确报错"系统凭证存储不可用"，**禁止**退化为明文落盘。删除账户只删凭证引用，保留历史记录。

---

## 5. 全文服务流程（FT-01~11）

**触发**：导入 PDF / 批量解析 / 点击文献查看全文。
**入口命令**：`fulltext_import`、`fulltext_parse`、`fulltext_open`。

```mermaid
flowchart TD
    A[PDF 导入] --> B[SHA-256 内容寻址]
    B --> C[写入文件库, 原文件只读]
    C --> D[文本层检测]
    D --> E{有文本层?}
    E -- 否 --> F[标记 NoTextLayer, 提示可选 OCR]
    E -- 是 --> G[spawn_blocking 分页解析]
    G --> H[段落 + 页码 + 字符偏移]
    H --> I[结构识别: 摘要/方法/结果/表格]
    I --> J[供提取与证据锚点使用]
```

**步骤要点**

1. FT-03 内容寻址：同一文件只存一份；按 SHA-256 命名，天然校验完整性。
2. FT-05 解析在 `spawn_blocking`，并发上限可配（默认 ≤ 2×CPU）。
3. FT-06 三类失败必须区分：`NoTextLayer` / `LowQuality` / `Corrupted`，禁止静默返回空串。
4. FT-07 每段带页码与偏移，供人工核对 AI 提取结果。
5. FT-10 批量任务可取消、可断点续跑（记录已解析的 hash）。

**失败与恢复**：解析失败只影响该篇；用户原文件永不修改；重跑幂等。

---

## 6. 数据提取服务流程（EX-01~12）

**触发**：进入提取工作台 / AI 批量提取 / 人工复核。
**入口命令**：`extraction_template_*`、`extraction_run`、`extraction_review`。

```mermaid
flowchart TD
    A[选择提取模板版本] --> B[按模板生成字段槽位]
    B --> C{来源: 人工 or AI?}
    C -- 人工 --> D[直接录入 + 校验规则]
    C -- AI --> E[组装 Prompt: 模板+原文片段+页码]
    E --> F[AiProvider 调用: 超时/预算]
    F --> G[JSON Schema 校验]
    G -- 失败 --> H[重试1次 → 仍失败标 LowConfidence]
    G -- 成功 --> I[绑定证据锚点]
    I --> J[置信度分级]
    J --> K[人工复核队列]
    K --> L{采纳?}
    L -- 是 --> M[写入人工列, ai_result.adopted=true]
    L -- 否 --> N[保留 AI 建议, 不覆盖人工数据]
```

**步骤要点**

1. EX-01~03 模板版本化；模板变更不改历史提取记录。
2. EX-06 Provider 走统一 trait，配置驱动；Prompt 原文不进日志。
3. EX-08 每条 AI 结果必须有原文片段 + 页码/偏移，无锚点视为不可用。
4. EX-11 硬约束：AI 与人工分列存储，只有显式「采纳」才写入人工列。

**失败与恢复**：超预算中止并报告已消耗；低置信条目必须进复核队列，不能直接进分析。

---

## 7. 分析与引擎服务流程（AN-01~19）

**触发**：配置分析参数并运行 / 重算历史分析。
**入口命令**：`analysis_run`、`analysis_history`、`engine_list`。

```mermaid
sequenceDiagram
    participant F as 前端
    participant C as Tauri Command
    participant A as AppService
    participant R as scp-engine-registry
    participant H as 引擎 (L1/WASM)
    participant D as SQLite

    F->>C: analysis_run(params)
    C->>C: 参数结构校验
    A->>D: 读取 input_snapshot_id 对应数据
    A->>R: 按 (kind, effect_measure) 过滤引擎
    R-->>A: 候选引擎 + verified 状态
    A->>H: 运行（参数 + 容差声明）
    H-->>A: 效应量 / CI / 异质性 + warnings
    A->>D: 落库 analysis_run<br/>含 engine_id/version/algorithm_version/checksum
    A-->>F: AnalysisResultDTO
```

**步骤要点**

1. AN-01~05 效应量：每次转换（OR→logOR→SE）单测覆盖；零事件策略显式传参。
2. AN-06/07 模型：固定效应 IV/MH，随机效应 DL/REML/PM；估计器名称必须落库。
3. AN-08 异质性：Q / I² / τ² / H² 与预测区间一同计算，不允许分开取。
4. AN-16 引擎选择：默认引擎来自项目设置，可显式 `engine_id` 覆盖；`unverified` 引擎可跑但报告不得标"出版级"。
5. AN-17/18 可复现：结果校验和 + golden tests；与成熟软件不一致时先比参数，不改算法迎合。
6. AN-19 重算产生新 `analysis_run`，历史结果只读。

**失败与恢复**：输入快照缺失 → 拒绝运行；引擎不可用 → 列出候选让用户改选；NaN/±inf → 返回 `StatsError` 而非往下传。

---

## 8. 图表与交付服务流程（DL-01~21）

**触发**：分析结果需可视化 / 导出 / 同步外部。
**入口命令**：`chart_render`、`chart_export`、`data_export`、`report_generate`。

```mermaid
flowchart TD
    A[AnalysisResult] --> B[选择图表模板 template_id+version]
    B --> C[生成 ChartSpec]
    C --> D[validate_against: 槽位/样式/导出预设/provenance]
    D -- 失败 --> E[报错并列出具体不匹配项]
    D -- 通过 --> F[按 renderer 分派]
    F --> G1[builtin:echarts 交互图]
    F --> G2[builtin:d3 科研图]
    F --> G3[builtin:svg 直出]
    F --> G4[wasm 渲染器 → SVG]
    G1 --> H[Export Pipeline]
    G2 --> H
    G3 --> H
    G4 --> H
    H --> I[SVG / PDF / PNG]
    I --> J[记录 chart_schema_version + renderer_version + font_profile]
```

**步骤要点**

1. DL-01/02 模板：模板决定数据槽位与可调样式；`ChartSpec` 只存引用，不内联数组。
2. DL-03~08 科研图：森林图必须含效应量、CI、权重、合并菱形、异质性统计。
3. DL-06 PRISMA 数字由 SQL 统计生成，禁止手填。
4. DL-12 `ChartSpec` 可保存/分享，同一 spec 渲染同一张图。
5. DL-13~17 导出：固定尺寸/DPI/字体档位；字体缺失直接报错，不静默替换。
6. DL-21 外部数据库只读：参数化查询 + 流式返回，禁止 DDL/DML。

**失败与恢复**：模板版本不匹配 → 拒绝渲染（历史图不能悄悄变样）；导出中断 → 临时文件删除，不留半成品。

---

## 9. 平台能力服务流程（PF-01~22）

### 9.1 启动与健康（PF-01~06、08）

```mermaid
flowchart TD
    A[进程启动] --> B[解析平台目录]
    B --> C[建目录]
    C --> D[初始化 tracing]
    D --> E[打开 SQLite + 迁移]
    E --> F{有 install_id?}
    F -- 否 --> G[生成 ULID, apply Install]
    F -- 是 --> H[resume Installed]
    G --> I[apply FirstLaunch]
    H --> I
    I --> J[apply InitSuccess → READY]
    J --> K[注入 Arc&lt;AppService&gt; 到 Tauri]
    K --> L[前端调 system_health 显示状态]
```

迁移失败即启动失败，不允许带病启动。健康判定取最差组件（任一 Failed → 整体 Failed）。

### 9.2 长任务（PF-13、14）

```mermaid
stateDiagram-v2
    [*] --> CREATED: 命令返回 TaskDTO
    CREATED --> RUNNING: Worker 领取
    RUNNING --> WAITING: 需要用户确认
    WAITING --> RUNNING: 用户确认
    RUNNING --> SUCCEEDED: 完成
    RUNNING --> FAILED: 不可恢复错误
    RUNNING --> CANCELLED: 用户取消
    FAILED --> RUNNING: 重试
```

每个状态变化发 `TaskEventDTO(task_id, sequence, type, stage, progress)`；前端按 `sequence` 补帧。

### 9.3 插件与引擎（PF-15~18）

```mermaid
flowchart TD
    A[扫描 plugins/&lt;type&gt;/&lt;id&gt;/manifest.json] --> B[schema + 语义校验]
    B --> C[签名/api_version/平台/依赖]
    C --> D[计算权限差异]
    D --> E{用户批准?}
    E -- 否 --> F[拒绝安装]
    E -- 是 --> G[staging → 原子替换 → 注册表]
    G --> H[默认禁用]
    H --> I[用户显式启用 → 健康检查]
    I --> J[运行: L1 进程内 / L2 WASM / L3 Sidecar]
    J --> K[仅经 HostCall 访问宿主能力]
```

### 9.4 更新与备份（PF-19~22）

更新 11 步：取元数据 → 比版本 → 查兼容 → 下载 staging → 校验签名/哈希/平台 → 查磁盘 → 备份 → 安装 → 迁移 → 健康检查 → 清理或回滚。
回滚不等于降级：不可逆迁移只能靠备份恢复或前向修复。卸载三选项：仅卸载 / 保留文献库 / 全删（二次确认）。

---

## 10. IM 协同服务流程（IM-01~10）

**触发**：设置里授权飞书 → 选择 Bitable → 配置字段映射 → 手动/定时同步。
**入口命令**：`im_connect`、`im_mapping`、`im_sync`、`im_conflict_resolve`。

```mermaid
flowchart TD
    A[飞书授权] --> B[凭证进钥匙库, 仅存 credential_ref]
    B --> C[选择 Bitable 与数据表]
    C --> D[配置字段映射模板]
    D --> E{首次同步?}
    E -- 是 --> F[全量推送 + 记录 record_id]
    E -- 否 --> G[按 updated_at 增量 + 游标水位]
    F --> H[幂等键 (project_id, entity_type, entity_id)]
    G --> H
    H --> I{远端被改?}
    I -- 是 --> J[进入冲突队列, 不覆盖]
    I -- 否 --> K[成功, 更新 SyncJournal]
    H --> L{失败?}
    L -- 是 --> M[指数退避 ≤5 次 → 失败队列]
```

**硬约束**：IM 不是数据源，不得反向覆盖本地筛选/提取结论；图表只同步链接；断网时本地功能完全可用。

---

## 11. 非功能流程（NF-01~10）

非功能不单独成流程，而是横切到上面每条流程的约束：

| 编号 | 注入点 | 实现手段 |
|---|---|---|
| NF-01 本地优先 | 启动、检索、分析 | 除在线检索/AI/IM 外不触网；离线只禁用对应入口 |
| NF-02 可追溯 | 所有写操作 | 每次决策/导入/分析落库，保留输入原文 |
| NF-03 可复现 | 检索、分析、导出 | 快照 + 版本 + 参数 + checksum |
| NF-04 安全 | 凭证、导入、插件、更新 | 系统钥匙库、TLS 校验、路径穿越检查、只读外部库 |
| NF-05/06 性能 | 大库浏览、解析、分析 | 游标分页、有界并发、DuckDB 内存上限 |
| NF-07 三平台 | 构建与安装 | 目录差异收敛在 KernelPaths；CI 覆盖 |
| NF-08 冷启动 | 启动 | 重活不进启动路径 |
| NF-09 无障碍 | 所有界面 | 键盘可达、状态不只靠颜色 |
| NF-10 术语 | 文档与 UI | 统一术语表 |

---

## 12. 跨切面机制

### 12.1 错误传播

```text
底层错误 (DbError / ConnectorError / StatsError)
  → #[from] 转入上层具名错误
  → AppError 统一出口
  → AppErrorDTO { code, message, trace_id }
  → 前端 services/<域>.ts 归一化 → 用户可见错误态
```

禁止：裸 `String` 透传（过渡期命令除外）、静默吞错、把连接串/凭证/Prompt 原文写进错误。

### 12.2 可复现指纹

| 场景 | 必存字段 |
|---|---|
| 检索 | strategy_version、executed_query、source_version、page_cursor、failed_pages |
| 分析 | input_snapshot_id、engine_id、engine_version、algorithm_version、params、checksum |
| 图表 | chart_schema_version、template_id/version、renderer_version、analysis_run_id、font_profile |
| 同步 | sync_run_id、direction、item_count、failed_count、cursor |

### 12.3 事件与通知

| 事件 | 携带 | 消费者 |
|---|---|---|
| `task.progress` | task_id、sequence、stage、progress | 任务托盘 |
| `analysis.completed` | analysis_run_id | 图表中心 |
| `import.completed` | imported、failed | 文献库 |
| `im.sync.failed` | sync_run_id、failed_count | 设置页 |

---

## 13. 代码落地映射

| 流程 | 已有 crate / 文件 | 待建 |
|---|---|---|
| 启动健康 | `scp-kernel`、`scp-application`、desktop commands | — |
| 凭证 | `scp-security`、`scp-application` 凭证用例、desktop 3 个命令、设置页 | — |
| 工作空间/项目 | `scp-workspace`、`scp-db-sqlite` 仓储实现、desktop 5 个命令、项目中心页面 | — |
| 检索 | 表 A 检索记录已可录入（`scp-study`） | `scp-search`、`scp-connectors`、各数据源插件 |
| 文献与筛选 | 表 B PRISMA 计数 + 五条等式校验已可录入 | `scp-literature`、`scp-dedup`、`scp-screening` |
| 全文 | — | `scp-document` |
| 提取 | 表 C / 表 D 手工录入已可用 | `scp-ai`、`scp-extraction` |
| 分析 | `scp-plugin-sdk`、`scp-viz-schema` | `metastats-*`、`scp-engine-host`、`scp-engine-registry` |
| 图表交付 | `scp-viz-schema`、`scp-export`（四表 xlsx） | `scp-chart-templates` |
| 任务 | `scp-task`（状态机/事件/取消）、desktop 3 个命令、前端任务托盘 | — |
| IM | — | `scp-im`、`scp-im-feishu` |

**开发顺序不可跳**：M1 任务引擎 → 项目 → 检索 → 文献 → 全文 → 提取 → 统计 → 图表 → 插件宿主 → IM。

---

## 14. 变更记录

| 日期 | 变更 |
|---|---|
| 2026-12-08 | v1.0：149 项功能归入 11 条服务流程；补充事件、失败恢复、可复现字段与代码映射 |
