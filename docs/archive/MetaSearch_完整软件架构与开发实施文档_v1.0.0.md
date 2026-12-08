# MetaSearch 桌面科研检索与元分析平台
## 产品需求、软件架构与工程实施规范

- 文档版本：1.0.0
- 文档状态：架构基线 / 可进入工程实施
- 目标平台：macOS（Apple Silicon 优先）、Windows x64、Ubuntu x64
- 主 IDE：JetBrains RustRover
- 技术基线：Tauri 2 + Rust + React + TypeScript + SQLite
- 统计计算：Rust 自主实现
- 可视化：交互式图表 + 出版级静态图表
- 外部数据源：PostgreSQL 19、DM8、KingbaseES、MySQL 5.7
- 本地分析：DuckDB + Apache Arrow/Parquet（分析型数据层，非业务主库）

---

# 1. 项目定位与设计目标

MetaSearch 是一个面向系统综述、证据综合和元分析研究的跨平台桌面客户端。软件覆盖从研究主题定义、检索策略管理、多数据库检索、文献去重、双阶段筛选、全文管理、数据提取、统计分析、科研绘图到数据/报告导出的完整流程。

产品采用本地优先（Local-first）架构：项目元数据、文献索引、筛选决策、提取记录和分析版本默认保存在本机；PDF 可保存在本地，也可引用在线全文；外部数据库和飞书作为可选连接器，不构成软件启动或核心分析的强制依赖。

## 1.1 设计目标

1. 跨平台：Windows、macOS、Ubuntu 具备一致的核心功能。
2. 可追溯：检索式、检索时间、来源、去重规则、筛选决策、提取证据和分析参数均可追踪。
3. 可复现：统计分析绑定输入快照、算法版本、模型参数和运行环境信息。
4. 可扩展：数据源、全文来源、AI 服务、导入导出和外部数据库采用插件/适配器扩展。
5. 大数据能力：支持大量文献元数据、批量全文处理、Parquet 数据集和列式分析。
6. 生命周期规范：安装、初始化、更新、迁移、插件升级、备份、恢复、卸载均有明确流程。
7. 人机协同：AI 可辅助检索、筛选和提取，但人工决策与原始证据必须独立保存。
8. 安全：凭证进入系统安全存储；外部数据库默认只读；网络请求、文件访问和插件权限可审计。

## 1.2 非目标

- 不将 MetaSearch 定位为通用数据库管理工具。
- 不将外部数据库作为本地应用元数据的唯一存储。
- 不允许 AI 自动覆盖人工筛选决定或原始提取数据。
- 不承诺任意期刊格式、任意 PDF 扫描件都能无误解析。
- 不在未验证算法的情况下宣称所有统计方法均达到出版级可靠性。

---

# 2. 产品功能域与层级划分

系统划分为 8 个产品域、多个独立子模块。

| 产品域 | 一级模块 | 二级模块 | 主要职责 |
|---|---|---|---|
| 工作空间 | 项目中心 | 项目、研究方案、成员/角色 | 管理研究项目和工作状态 |
| 检索管理 | 检索主题 | PICO/PECO、主题词、检索式、检索历史 | 定义并执行检索策略 |
| 文献管理 | 文献库 | 导入、去重、标签、集合、筛选 | 管理文献元数据与筛选状态 |
| 账户与来源 | 机构账户 | 数据库账户、机构代理、API Key | 管理合法访问配置和认证 |
| 全文管理 | PDF 文献 | 本地文件、在线链接、缓存、解析 | 管理全文来源和证据定位 |
| 数据提取 | 提取工作台 | 字段模板、AI 提取、人工复核 | 结构化研究数据 |
| 分析与绘图 | 分析中心 | 统计模型、敏感性、亚组、Meta 回归 | 执行统计计算和结果验证 |
| 数据交付 | 导出中心 | 图片、数据、报告、飞书同步 | 输出研究成果 |

建议主导航：

- 工作台
- 研究项目
- 检索中心
- 文献库
- 全文中心
- 数据提取
- 统计分析
- 图表中心
- 数据集与外部数据源
- 插件中心
- 账户与机构
- 任务中心
- 设置与软件更新

每个项目内部采用项目级导航，跨项目的账户、插件、系统更新和全局任务放在系统级导航。

---

# 3. 总体软件架构

## 3.1 分层架构

```text
┌─────────────────────────────────────────────────────────────┐
│                    MetaSearch Desktop                       │
│                 Tauri 2 / Windows / macOS / Ubuntu          │
├─────────────────────────────────────────────────────────────┤
│ Presentation Layer                                          │
│ React + TypeScript + Ant Design                              │
│ 工作台 / 检索 / 文献库 / PDF / 提取 / 分析 / 图表 / 导出      │
├─────────────────────────────────────────────────────────────┤
│ Application Layer                                           │
│ Use Cases / Commands / DTO / Validation / Workflow          │
│ 项目用例、检索用例、筛选用例、提取用例、分析用例、导出用例    │
├─────────────────────────────────────────────────────────────┤
│ Domain Layer                                                 │
│ Project / Literature / Screening / Extraction / Analysis     │
│ 核心实体、领域规则、状态机、统计模型定义                      │
├─────────────────────────────────────────────────────────────┤
│ Infrastructure Layer                                         │
│ SQLite / DuckDB / FileStore / HTTP / PDF / AI / Feishu       │
│ Connector SDK / Plugin Host / Logging / Secret Store         │
├─────────────────────────────────────────────────────────────┤
│ Compute Layer                                                │
│ Rust MetaStats / Dedup / Parsing / Batch / Arrow / Parquet    │
│ 统计计算、去重、批处理、列式数据处理                          │
├─────────────────────────────────────────────────────────────┤
│ External Adapters                                            │
│ OpenAlex / Crossref / ERIC / WOS* / Scopus* / DB / Feishu    │
│ PostgreSQL / DM8 / KingbaseES / MySQL                         │
└─────────────────────────────────────────────────────────────┘
```

`*` 表示需要遵守相应平台的 API、许可、机构订阅和自动化访问条款；不得把网页可访问性等同于允许批量抓取。

## 3.2 架构原则

- 前端不直接访问 SQLite、DuckDB、ODBC 或外部数据库。
- 前端只通过受控 Tauri Commands、事件订阅和 DTO 与 Rust 通信。
- Domain 层不得依赖 Tauri、React、具体数据库驱动。
- `metastats` 统计 crate 不依赖 UI、数据库和网络。
- Connector 只负责连接、读取、分页、字段映射和错误转换，不直接改变核心领域规则。
- 长任务必须由 Task Engine 管理，不在 UI 命令线程中执行。
- 所有外部连接默认最小权限，数据库连接默认只读。
- 插件接口必须版本化；插件崩溃或超时不能拖垮主应用。

## 3.3 进程与线程模型

第一阶段采用单桌面进程 + Tokio 异步运行时 + 有界 Worker Pool。PDF OCR、复杂解析、批量转换等高内存/高 CPU 工作可在后续拆分为独立 Sidecar Worker 进程。

| 工作类型 | 执行方式 | 资源策略 |
|---|---|---|
| UI 命令 | Tauri command | 快速返回，不执行长任务 |
| 网络检索 | Tokio async | 每数据源独立并发限制 |
| PDF 文本解析 | 有界 blocking pool | 限制并发和单文件内存 |
| OCR | Sidecar/外部引擎 | 可选安装、独立资源配额 |
| 去重 | Rust CPU Worker | 分块处理、索引加速 |
| 统计计算 | Rust CPU Worker | 任务隔离、记录算法版本 |
| 大数据分析 | DuckDB/Arrow Worker | 列式执行、内存上限、临时目录 |
| 文件导出 | Export Worker | 临时文件 + 原子提交 |

---

# 4. 软件组件与 Cargo Workspace

## 4.1 推荐仓库结构

```text
metasearch/
├── apps/
│   ├── desktop/                     # Tauri 2 桌面入口
│   │   └── src-tauri/
│   └── frontend/                    # React + TypeScript
├── crates/
│   ├── ms-kernel/                   # 应用内核、生命周期
│   ├── ms-domain/                   # 领域实体和规则
│   ├── ms-application/              # 用例、DTO、命令编排
│   ├── ms-project/                  # 项目与研究方案
│   ├── ms-search/                   # 检索编排
│   ├── ms-connectors/               # 数据源连接器接口
│   ├── ms-literature/               # 文献元数据与导入
│   ├── ms-dedup/                    # 去重算法
│   ├── ms-screening/                # 标题摘要/全文筛选
│   ├── ms-document/                 # PDF 与全文管理
│   ├── ms-extraction/               # 数据提取与证据
│   ├── ms-ai/                       # AI Provider 统一接口
│   ├── ms-stats/                    # 统计核心门面
│   ├── metastats-effect/            # 效应量
│   ├── metastats-model/             # 固定/随机效应模型
│   ├── metastats-heterogeneity/     # 异质性
│   ├── metastats-bias/              # 发表偏倚
│   ├── metastats-sensitivity/       # 敏感性分析
│   ├── metastats-subgroup/          # 亚组分析
│   ├── metastats-regression/        # Meta 回归
│   ├── metastats-network/           # 网络 Meta 分析（后续阶段）
│   ├── ms-viz-schema/               # 图表数据协议
│   ├── ms-export/                   # 图片/数据/报告导出
│   ├── ms-storage/                  # 本地文件存储
│   ├── ms-db-sqlite/                # SQLite 元数据存储
│   ├── ms-analytics/                # DuckDB/Arrow 大数据分析
│   ├── ms-task/                     # 任务调度
│   ├── ms-plugin-host/              # 插件发现、加载、权限
│   ├── ms-plugin-sdk/               # 插件 ABI/API 契约
│   ├── ms-feishu/                   # 飞书 Bitable 适配器
│   ├── ms-security/                 # 凭证、加密、权限
│   ├── ms-audit/                    # 审计日志
│   └── ms-observability/            # 日志、指标、诊断
├── plugins/
│   ├── datasource-postgres/
│   ├── datasource-mysql/
│   ├── datasource-odbc/
│   ├── datasource-dm8/
│   ├── datasource-kingbase/
│   ├── source-openalex/
│   ├── source-crossref/
│   ├── source-semantic-scholar/
│   └── storage-s3-compatible/
├── frontend/
│   └── src/
│       ├── app/
│       ├── pages/
│       ├── features/
│       ├── components/
│       ├── charts/
│       ├── services/
│       └── types/
├── migrations/
│   ├── sqlite/
│   └── duckdb/
├── schemas/
│   ├── plugin-manifest/
│   ├── chart/
│   └── extraction/
├── resources/
│   ├── icons/
│   ├── fonts/
│   ├── templates/
│   └── licenses/
├── tests/
│   ├── fixtures/
│   ├── golden/
│   ├── integration/
│   ├── performance/
│   └── compatibility/
├── docs/
├── Cargo.toml
├── pnpm-workspace.yaml
├── rust-toolchain.toml
├── AGENTS.md
└── README.md
```

## 4.2 crate 依赖方向

```text
frontend
   │ Tauri Commands / Events / DTO
   ▼
desktop ── ms-application ── ms-domain
                  │
       ┌──────────┼─────────────┐
       ▼          ▼             ▼
  ms-search   ms-stats      ms-extraction
       │          │             │
       ▼          ▼             ▼
 connectors   metastats-*    ms-ai
       │
       ▼
 infrastructure: SQLite / HTTP / ODBC / FileStore
```

禁止反向依赖：`ms-domain` 不得依赖 `ms-db-sqlite`、`ms-plugin-host` 或 Tauri。

---

# 5. 软件生命周期管理（安装、更新、迁移、卸载）

## 5.1 生命周期状态

```text
NOT_INSTALLED
   ↓ install
INSTALLED
   ↓ first_launch
INITIALIZING
   ↓ init_success
READY
   ├── UPDATE_AVAILABLE
   │      ↓ download + verify
   │   UPDATE_STAGED
   │      ↓ backup + migrate
   │   UPDATING
   │      ├── SUCCESS → READY
   │      └── FAILURE → ROLLBACK
   ├── MAINTENANCE
   └── UNINSTALLING
          ↓
       UNINSTALLED
```

生命周期管理由 `ms-kernel` 统一协调，不能由前端页面自行拼装升级逻辑。

## 5.2 安装包策略

| 平台 | 分发格式 | 说明 |
|---|---|---|
| Windows x64 | MSI / NSIS EXE | 安装目录、快捷方式、卸载注册 |
| macOS ARM64 | DMG / APP | Developer ID 签名、公证 |
| macOS x64 | DMG / APP（可选） | 如需要支持 Intel Mac |
| Ubuntu x64 | DEB / AppImage | 处理 WebKitGTK 运行依赖 |

安装包包含：桌面主程序、前端静态资源、内置核心 Rust 模块、默认配置、迁移脚本和内置插件清单。大型 OCR 模型、可选语言包和厂商数据库驱动不建议默认塞入主安装包。

## 5.3 首次启动初始化

1. 检测操作系统、CPU 架构、可用磁盘空间和应用版本。
2. 创建应用数据目录、日志目录、缓存目录和插件目录。
3. 初始化 SQLite 主数据库。
4. 检查 schema 版本并执行迁移。
5. 创建默认工作空间。
6. 初始化默认文献来源连接器。
7. 初始化文件存储策略。
8. 引导用户配置 AI Provider、机构账户和可选飞书连接。
9. 运行本地健康检查。
10. 进入工作台。

首次启动不应强制配置外部数据库、AI API 或飞书账户。

## 5.4 应用目录规范

遵循各平台标准应用数据目录，不把数据库和 PDF 放在安装目录。

| 内容 | macOS | Windows | Ubuntu |
|---|---|---|---|
| 应用数据 | `~/Library/Application Support/MetaSearch/` | `%LOCALAPPDATA%/MetaSearch/` | `~/.local/share/metasearch/` |
| 配置 | `~/Library/Preferences/` 或应用配置目录 | `%APPDATA%/MetaSearch/` | `~/.config/metasearch/` |
| 缓存 | `~/Library/Caches/MetaSearch/` | `%LOCALAPPDATA%/MetaSearch/Cache/` | `~/.cache/metasearch/` |
| 日志 | 应用支持目录下 logs | 应用数据 logs | 应用数据 logs |
| 插件 | 应用数据 plugins | 应用数据 plugins | 应用数据 plugins |

用户可在设置中变更文献文件库位置。变更必须执行空间检查、文件校验、迁移进度记录和失败回滚。

## 5.5 更新机制

更新流程：

1. 从配置的更新源获取签名元数据。
2. 比较当前版本、目标版本、平台和架构。
3. 检查最低支持版本、强制更新标记和更新说明。
4. 下载更新包至 staging 目录。
5. 校验签名、哈希、包大小和平台标识。
6. 检查磁盘空间。
7. 关闭任务写入并建立一致性备份。
8. 安装新版本。
9. 执行数据库迁移。
10. 启动健康检查。
11. 成功后清理 staging；失败则恢复应用版本和数据库备份。

更新包必须签名。Tauri Updater 的签名私钥必须保存在 CI Secret 或离线密钥管理系统中，不得放入仓库、安装包或普通 `.env` 文件。更新公钥随客户端发布。密钥丢失会影响已安装客户端后续更新，因此需要离线备份和密钥轮换预案。

## 5.6 数据库迁移策略

- 每次应用发布包含有序、版本化迁移。
- 迁移记录写入 `schema_migrations`。
- 迁移前检查数据库完整性、磁盘空间和备份可用性。
- 优先采用向前兼容的 expand-contract 迁移。
- 不在应用运行时自动删除未知字段或用户数据。
- 大表迁移使用分批处理、进度记录和可恢复任务。
- 对不可逆迁移必须提供导出备份和明确确认。
- 应用版本回滚不等于数据库可自动降级；若迁移不可逆，必须通过备份恢复或前向修复。

## 5.7 插件更新

插件独立版本化，支持：
- 插件元数据检查；
- 依赖与 API 版本检查；
- 签名验证；
- 权限差异展示；
- 下载与 staging；
- 禁用旧插件；
- 原子替换；
- 健康检查；
- 失败恢复。

主程序更新和插件更新分开执行。插件升级不能自动扩大权限。

## 5.8 备份、恢复与卸载

备份至少包含：
- SQLite 数据库；
- 项目配置与研究方案；
- 文献元数据和筛选/提取数据；
- 分析输入快照与结果；
- 用户选择纳入备份的本地 PDF；
- 插件配置（不包含明文密钥）；
- 版本和迁移信息。

支持完整备份、项目级备份和增量文件备份。备份需有 manifest、文件大小、SHA-256、创建版本和校验状态。

卸载选项：
1. 仅卸载应用，保留数据；
2. 卸载应用并保留文献库；
3. 卸载应用并删除全部本地数据（必须二次确认）。

不得默认删除用户 PDF、导出文件或数据库。

---

# 6. 检索主题与检索策略管理

## 6.1 检索主题层级

```text
Research Workspace
└── Project
    └── Research Topic
        ├── Research Question
        ├── PICO / PECO / SPIDER
        ├── Inclusion Criteria
        ├── Exclusion Criteria
        ├── Concepts
        ├── Controlled Vocabulary
        ├── Search Strategy
        │   ├── Source-specific Query
        │   ├── Date Range
        │   ├── Language
        │   ├── Publication Type
        │   └── Search Run
        └── Search History
```

一个项目可包含多个检索主题；一个检索主题可拥有多个检索策略版本。检索式修改必须产生新版本，不覆盖历史检索记录。

## 6.2 检索策略字段

- 主题名称、研究问题、研究类型；
- PICO/PECO/SPIDER 结构；
- 自由关键词、同义词、主题词；
- AND/OR/NOT 逻辑组；
- 数据源专用字段映射；
- 时间范围、语言、文献类型；
- 同行评审筛选条件（若数据源支持）；
- 检索执行时间、时区、数据源版本；
- 原始检索式、转换后检索式；
- 返回总量、成功量、失败量；
- API 请求 ID、错误和限流信息。

## 6.3 检索连接器接口

```rust
#[async_trait::async_trait]
pub trait LiteratureSource: Send + Sync {
    fn source_id(&self) -> &'static str;
    fn capabilities(&self) -> SourceCapabilities;

    async fn validate_query(
        &self,
        query: &SearchQuery
    ) -> Result<ValidatedQuery, ConnectorError>;

    async fn search(
        &self,
        query: ValidatedQuery,
        page: PageRequest
    ) -> Result<SearchPage, ConnectorError>;

    async fn fetch_record(
        &self,
        external_id: &str
    ) -> Result<Option<ExternalRecord>, ConnectorError>;
}
```

每个来源必须声明：支持的检索字段、分页方式、速率限制、认证方式、全文能力、导出格式和许可限制。

## 6.4 初始数据源

建议按可用 API 和授权分级：
- OpenAlex；
- Crossref；
- Semantic Scholar；
- PubMed / Europe PMC（如研究领域需要）；
- ERIC（教育研究）；
- 用户合法订阅的 Web of Science、Scopus、EBSCO、ProQuest、ScienceDirect、SpringerLink 等。

对于需要机构订阅、API Key 或特定许可的数据源，必须由用户配置合法账户。软件不能绕过登录、验证码、付费墙或访问控制。

## 6.5 检索可复现性

每次检索保存：
- 主题 ID 和策略版本；
- 数据源 ID、数据源版本；
- 实际执行检索式；
- 执行时间；
- 分页游标；
- 每页返回数量；
- 原始响应文件或必要摘要；
- 失败页、重试记录；
- 最终导入记录数。

---

# 7. 文献库管理

## 7.1 文献实体与状态

文献元数据与文件实体分离。一个文献可关联多个 PDF 版本、补充材料和在线链接。

主要字段：
- title、abstract、authors、year；
- journal、publisher、volume、issue、pages；
- DOI、PMID、ISBN、ISSN、arXiv ID；
- language、publication_type；
- keywords、affiliations；
- source provenance；
- created_at、updated_at。

文献状态建议：
`DISCOVERED → IMPORTED → DEDUP_REVIEW → SCREENING → INCLUDED / EXCLUDED / UNCERTAIN`

状态变化记录 actor、时间、理由和前后值。

## 7.2 去重策略

多级去重：
1. DOI / PMID 等强标识精确匹配；
2. 标题规范化精确匹配；
3. 作者、年份、期刊、卷页组合；
4. 标题相似度候选匹配；
5. 人工确认合并。

合并时保留全部来源记录和原始元数据，不物理删除重复记录。主记录可选择优先字段，同时保留字段来源。

## 7.3 筛选机制

支持：
- 标题摘要筛选；
- 全文筛选；
- 纳入、排除、不确定；
- 多位审阅者独立筛选；
- 冲突检测与仲裁；
- 排除理由标准词表；
- AI 建议与人工决定分离；
- PRISMA 数量自动汇总。

筛选记录应按“审阅者 + 文献 + 阶段”唯一标识。AI 输出不能覆盖人工决定。项目可配置单人、双人独立筛选或仲裁流程。

## 7.4 大文献库能力

- 分页和虚拟滚动；
- SQLite FTS5 全文索引；
- 批量导入、批量标签和批量状态变更；
- 后台索引构建；
- 导入任务可暂停/恢复；
- 去重分块执行；
- 大批量操作采用事务分批提交；
- 搜索结果采用游标分页或稳定排序分页。

---

# 8. 机构账户与认证管理

## 8.1 账户分类

1. 机构数据库账户：Web of Science、Scopus、EBSCO 等；
2. API 账户：OpenAlex、Semantic Scholar、Crossref 等；
3. 机构代理配置：机构 VPN、图书馆代理或合法 OpenURL Resolver；
4. AI Provider：模型 API Key、Base URL、模型名称；
5. 飞书账户：应用凭证、用户授权、租户信息；
6. 外部数据库账户：PostgreSQL、DM8、KingbaseES、MySQL。

## 8.2 账户管理原则

- 账户信息与项目数据分离；
- 凭证不写入普通 SQLite 明文列；
- macOS Keychain、Windows Credential Manager、Linux Secret Service 优先；
- 无可用系统密钥服务时，要求用户设置主密码并使用经审查的加密方案；
- 日志自动脱敏；
- 支持测试连接、禁用、轮换、过期提醒；
- 账户与连接器权限最小化；
- 机构代理只保存用户明确配置的合法代理信息。

账户数据模型只保存 credential_ref，不保存 password/api_secret 明文。

---

# 9. PDF 全文与本地/在线存储

## 9.1 文档来源类型

```text
DocumentAsset
├── LOCAL_IMPORTED
├── LOCAL_MANAGED_COPY
├── REMOTE_OPEN_ACCESS
├── REMOTE_INSTITUTIONAL
├── REMOTE_USER_URL
└── SUPPLEMENTARY_FILE
```

本地文件与在线引用使用统一 DocumentAsset 接口，但存储行为不同。

## 9.2 存储策略

| 模式 | 说明 | 适用情况 |
|---|---|---|
| 本地托管 | 文件复制到 MetaSearch 文献库 | 需要离线和长期归档 |
| 外部引用 | 保存原路径，不复制 | 用户已有集中 PDF 目录 |
| 在线引用 | 保存 URL、来源和访问状态 | 开放获取或机构授权全文 |
| 混合缓存 | 在线引用 + 用户授权缓存 | 网络不稳定、需离线阅读 |

在线 URL 不等于全文永久可用。保存访问日期、许可信息、HTTP 状态和来源；仅在许可允许时下载或缓存。

## 9.3 文件完整性与去重

- SHA-256 内容哈希；
- MIME 类型检测；
- 文件大小与页数；
- DOI/标题与文件关联；
- 同一 PDF 只存一份物理对象，多条文献关系引用；
- 文件迁移后校验哈希；
- 文件损坏状态单独记录。

建议采用内容寻址存储：

`documents/sha256/ab/cd/<full_hash>.pdf`

数据库保存逻辑文档、物理文件对象、来源和关联关系。

## 9.4 PDF 解析管线

```text
PDF Import
   ↓
File Validation
   ↓
Metadata Extraction
   ↓
Text Extraction
   ├── success → Page Segmentation
   └── poor text → OCR Optional
   ↓
Section / Table Detection
   ↓
Evidence Anchoring
   ↓
Extraction Workspace
```

证据定位至少包含 document_id、page_number、text_range 或 bounding_box、原文片段和解析器版本。OCR 结果需标记为机器识别文本，不得与原生文本混淆。

---

# 10. 数据提取与 AI 协作

## 10.1 提取模板

每个研究项目可配置 Extraction Schema：
- 基本文献信息；
- 研究设计；
- 样本量；
- 人群与教育阶段；
- 干预/暴露；
- 对照组；
- 结局指标；
- Mean、SD、Total；
- OR、RR、HR、CI、P 值；
- 随访时间；
- 偏倚风险字段；
- 研究质量字段。

字段定义包含类型、单位、允许值、必填规则、校验规则和证据要求。

## 10.2 AI 提取结果

AI 提取记录必须包含：
- provider/model/model_version；
- prompt_template_version；
- 输入文档和页码；
- 原始模型响应；
- 结构化候选值；
- 字段置信信息（如模型提供）；
- 引用证据；
- 校验状态；
- 人工确认状态。

AI 置信度不是统计意义上的概率保证。所有关键统计字段应支持人工复核，并保留修订历史。

## 10.3 数据质量检查

- 实验组和对照组样本量是否为正整数；
- Mean、SD 是否符合数值范围；
- SD 是否为负；
- CI 上下限是否顺序正确；
- 事件数是否超过总人数；
- 单位是否一致；
- 同一研究多个效应量是否存在依赖；
- 缺失数据是否有明确原因；
- 证据页码是否存在。

---

# 11. 统计分析引擎（Rust 全实现）

## 11.1 统计模块边界

`ms-stats` 是门面 crate，具体算法分散在独立 crate：
- effect：效应量；
- model：固定效应和随机效应；
- heterogeneity：Q、I²、τ²、H²；
- subgroup：亚组；
- sensitivity：逐一排除、影响分析；
- bias：Egger、Begg 等；
- regression：Meta 回归；
- network：网络 Meta 分析（独立里程碑）。

统计核心不得依赖数据库、前端或网络。

## 11.2 第一阶段算法

- 二分类：OR、RR、RD；
- 连续型：MD、SMD；
- 生存结局：HR / log(HR)；
- 相关系数：Fisher's Z；
- 固定效应：Inverse Variance、Mantel-Haenszel；
- 随机效应：DL、REML、Paule-Mandel；
- 异质性：Q、I²、τ²、H²；
- 预测区间；
- Leave-one-out；
- 亚组分析。

第二阶段：Meta 回归、影响诊断、发表偏倚方法扩展。第三阶段：网络 Meta 分析、多变量模型和高级模型。

## 11.3 统计数据契约

每条研究效应量必须保留：
- 原始组别数据；
- 效应量类型；
- 效应量数值；
- 标准误和方差；
- 变换尺度；
- 零事件处理策略；
- 连续性校正参数；
- 数据来源和证据定位。

每次分析必须保存：
- input_snapshot_id；
- model_type；
- estimator；
- confidence_level；
- effect_measure；
- continuity_correction；
- missing_data_policy；
- algorithm_version；
- app_version；
- executed_at；
- result_checksum。

## 11.4 统计验证

每种算法建立 golden tests：
1. 与公开参考数据集比较；
2. 与成熟统计软件结果交叉核验；
3. 对默认参数差异做显式记录；
4. 验证极端值、零事件、单研究、缺失值和小样本；
5. 使用容差比较数值，不以字符串相等判断浮点结果；
6. 每次算法升级执行全量回归。

不得仅凭“与某软件结果不同”判定自身错误；必须先比较估计器、校正、置信区间和默认参数。

---

# 12. 大数据分析架构

大数据能力必须区分两类数据：

1. 文献研究数据：研究级、效应量级、筛选和提取记录，属于统计元分析数据。
2. 外部业务/科研数据集：大型 CSV、Parquet、数据库表、实验观测数据，属于通用分析数据。

## 12.1 存储分工

| 组件 | 用途 | 是否主库 |
|---|---|---|
| SQLite | 项目、文献、任务、配置、元数据 | 是，业务主库 |
| DuckDB | 本地 OLAP、聚合、关联、探索分析 | 否，分析引擎 |
| Apache Arrow | 内存列式交换格式 | 否 |
| Parquet | 大型分析数据集持久化 | 否，分析文件 |
| 本地文件对象库 | PDF、附件、导出文件 | 文件存储 |
| 外部数据库 | 用户授权的数据源 | 否，外部数据源 |

DuckDB 不取代 SQLite。SQLite 负责事务型应用元数据；DuckDB 负责分析型查询和批量聚合。

## 12.2 大数据处理能力

- CSV/TSV 流式导入；
- Parquet 读写；
- Arrow RecordBatch；
- 分区数据集；
- 列裁剪和谓词下推；
- 分批扫描；
- 聚合、连接和统计摘要；
- 大表分页；
- 查询取消；
- 内存与临时磁盘配额；
- 任务进度与执行计划记录。

不把整张大表一次性读入 React 状态或 SQLite。前端只接收分页结果、聚合结果和可视化抽样数据。

## 12.3 外部数据源的大数据查询

外部数据库查询应支持：
- 只读连接；
- Schema/Table 浏览；
- 字段类型发现；
- LIMIT/分页；
- 时间/主键范围分片；
- 过滤条件下推；
- 列选择；
- 流式读取；
- 断点续传（以稳定主键或游标为前提）；
- 数据集快照；
- 查询超时和取消；
- 连接池与并发配额。

对超大数据表优先执行数据库端过滤、聚合和投影，避免把全量数据拉到客户端。连接器必须说明某种查询是否发生下推，不能静默退化为全表扫描。

## 12.4 性能分级

建议建立可配置资源档位，而不是写死机器规格：

- 轻量：少量文献、低并发、较小内存预算；
- 标准：常规系统综述、批量 PDF、常规分析；
- 高负载：大规模元数据、Parquet、复杂聚合和批量解析。

每个档位配置最大并发、缓存上限、PDF 并发、DuckDB 内存限制、临时磁盘上限。默认自动检测，用户可手动调整。

---

# 13. 外部数据库插件系统

## 13.1 插件能力范围

数据库插件不是把 MetaSearch 的内部主库迁移到外部数据库，而是提供外部数据源连接、浏览、查询、导入和分析能力。

统一支持：
- 测试连接；
- 发现 Catalog/Schema/Table；
- 读取列元数据；
- 只读 SQL 查询；
- 参数化查询；
- 游标/分页读取；
- 导入为本地数据集；
- 导出到 CSV/Parquet；
- 任务监控；
- 断开连接。

默认不提供外部数据库 DDL、UPDATE、DELETE、DROP。未来如确需写入，必须作为独立高权限能力，逐次授权并显示影响范围。

## 13.2 统一 Connector Trait

```rust
#[async_trait::async_trait]
pub trait DataSourceConnector: Send + Sync {
    fn descriptor(&self) -> ConnectorDescriptor;

    async fn test_connection(
        &self,
        config: ConnectionConfig
    ) -> Result<ConnectionTest, ConnectorError>;

    async fn list_catalogs(&self) -> Result<Vec<CatalogInfo>, ConnectorError>;

    async fn list_schemas(
        &self,
        catalog: Option<&str>
    ) -> Result<Vec<SchemaInfo>, ConnectorError>;

    async fn list_tables(
        &self,
        schema: &str
    ) -> Result<Vec<TableInfo>, ConnectorError>;

    async fn describe_table(
        &self,
        table: TableRef
    ) -> Result<TableSchema, ConnectorError>;

    async fn query_readonly(
        &self,
        query: ReadOnlyQuery
    ) -> Result<QueryStream, ConnectorError>;
}
```

`QueryStream` 应采用流式行批次或 Arrow RecordBatch，不能一次返回无限量 Vec<Row>。

## 13.3 数据库兼容矩阵

| 数据库 | 推荐连接方式 | 初始能力 | 兼容性说明 |
|---|---|---|---|
| PostgreSQL 19 | SQLx PostgreSQL 驱动 | 连接、元数据、只读查询、流式读取 | SQLx 文档支持 PostgreSQL 13+；PostgreSQL 19 必须做目标版本实测认证 |
| MySQL 5.7 | SQLx MySQL 驱动 | 连接、元数据、只读查询、分页 | SQLx 文档列出 MySQL 5.7 支持 |
| DM8 | 厂商 ODBC 驱动 + Rust ODBC Adapter | 连接、元数据、只读查询 | 以对应平台的 DM8 客户端驱动和版本矩阵为准 |
| KingbaseES | 厂商 ODBC 驱动；经验证后可增加原生协议 Adapter | 连接、元数据、只读查询 | 优先使用官方 ODBC，不能仅因协议相似就宣称 SQLx 原生兼容 |

SQLx 对 PostgreSQL/MySQL/SQLite 有原生驱动，但 DM8、KingbaseES 不应未经验证就塞进 SQLx 的 PostgreSQL/MySQL 驱动。DM8 和 KingbaseES 官方均提供 ODBC 接口文档，适合通过 ODBC Adapter 接入。

## 13.4 ODBC Adapter 设计

```text
ms-connectors
   └── OdbcConnector
       ├── OdbcEnvironment
       ├── DriverDiscovery
       ├── ConnectionManager
       ├── StatementExecutor
       ├── TypeMapper
       ├── RowBatchReader
       └── ErrorMapper
```

ODBC 驱动由用户按数据库厂商许可安装，MetaSearch 检测驱动路径和版本。不能默认把厂商驱动二进制打包进安装包，除非已获得再分发许可。

macOS、Windows、Ubuntu 的 ODBC Driver Manager、动态库和厂商驱动安装方式不同，必须分别提供安装检查和兼容性测试。

## 13.5 插件描述文件

```json
{
  "id": "metasearch.datasource.dm8",
  "name": "Dameng DM8 Connector",
  "version": "1.0.0",
  "api_version": "1",
  "type": "datasource",
  "vendor": "Dameng",
  "capabilities": [
    "test_connection",
    "schema_discovery",
    "readonly_query",
    "streaming_read"
  ],
  "permissions": [
    "network.connect",
    "credential.read"
  ],
  "platforms": [
    "windows-x64",
    "macos-aarch64",
    "linux-x64"
  ],
  "driver": {
    "kind": "odbc",
    "external_installation": true
  }
}
```

插件安装时校验 manifest、签名、API 版本、平台、依赖和权限。manifest 不能成为绕过权限系统的途径。

## 13.6 插件运行安全

不建议第一版直接加载任意第三方 Rust 动态库（`.dylib`、`.dll`、`.so`）到主进程。Rust ABI 不稳定，插件崩溃也可能直接终止主程序。

推荐路线：
- 第一阶段：内置官方 Connector + 版本化 Rust Trait；
- 第二阶段：外部插件采用 Sidecar 子进程 + JSON-RPC/IPC；
- 第三阶段：需要高性能时再评估稳定 ABI（如经过审计的 C ABI）或 WASM 沙箱。

插件权限必须最小化，按插件声明和用户批准授予网络、文件、凭证和数据库访问能力。

---

# 14. 图表系统与图片导出

## 14.1 图表分层

```text
Statistical Result
      ↓
Chart View Model / Versioned Schema
      ↓
Chart Renderer
  ├── ECharts: 仪表盘、趋势、分布
  ├── Plotly: 交互探索
  └── D3 + SVG: 森林图、漏斗图、PRISMA、专业图
      ↓
Export Pipeline
  ├── SVG
  ├── PDF
  └── PNG
```

统计结果只生成一次，交互图和静态图共享相同的结果快照与图表配置。

## 14.2 图表类型

第一阶段：
- 森林图；
- 漏斗图；
- 亚组森林图；
- Leave-one-out 敏感性图；
- PRISMA 流程图；
- 研究特征分布图。

第二阶段：
- Baujat 图；
- Galbraith 图；
- 累积 Meta 分析；
- Meta 回归气泡图；
- 网络 Meta 分析网络图和排序图。

## 14.3 出版级导出参数

支持：
- SVG、PDF、PNG；
- 期刊单栏/双栏画布模板；
- 宽度、高度、DPI；
- 字体族、字号、线宽；
- 黑白/灰度/彩色；
- 图例位置、坐标轴和小数位；
- 图注与脚注；
- 字体嵌入或文字转路径（按授权和兼容性配置）。

导出任务需记录 chart_schema_version、analysis_snapshot_id、renderer_version、font_profile 和 export_config。

---

# 15. 数据、报告与飞书导出

## 15.1 数据导出

支持：
- CSV / TSV；
- XLSX；
- JSON；
- RIS；
- BibTeX；
- NBIB（按需求）；
- Parquet；
- Arrow IPC；
- 统计分析结果 JSON；
- PRISMA 数据。

导出时提供字段选择、编码、日期格式、缺失值策略、单位和数据字典。

## 15.2 报告导出

支持：
- 项目检索报告；
- PRISMA 流程与数量；
- 纳入研究特征表；
- 数据提取表；
- 统计结果；
- 图表集合；
- 方法和参数说明；
- 参考文献清单。

## 15.3 飞书 Bitable 适配

飞书作为外部协作目标，不作为唯一数据源。采用字段映射：
- 项目；
- 文献；
- 筛选状态；
- 提取数据；
- 分析摘要；
- 图表文件链接。

同步机制：
- 首次全量同步；
- 后续增量同步；
- 本地记录远端 record_id；
- 幂等键；
- 冲突检测；
- 失败重试；
- 限流处理；
- 同步日志。

默认采用单向推送；双向同步必须定义字段所有权和冲突策略，不能简单以最后写入者覆盖。

---

# 16. 核心数据模型

## 16.1 核心实体

```text
Workspace
 ├── Project
 │    ├── ResearchTopic
 │    │    └── SearchStrategy
 │    │         └── SearchRun
 │    ├── LiteratureReference
 │    │    ├── ReferenceIdentifier
 │    │    ├── ReferenceSource
 │    │    ├── ScreeningDecision
 │    │    └── DocumentAsset
 │    ├── ExtractionSchema
 │    ├── ExtractionRecord
 │    │    └── ExtractionEvidence
 │    └── AnalysisRun
 │         ├── AnalysisInputSnapshot
 │         ├── AnalysisResult
 │         └── ChartArtifact
 └── System
      ├── Account
      ├── Connector
      ├── Plugin
      ├── Task
      ├── AuditEvent
      └── UpdateRecord
```

## 16.2 SQLite 核心表

| 表 | 关键字段 | 说明 |
|---|---|---|
| workspaces | id, name, created_at | 工作空间 |
| projects | id, workspace_id, name, status | 研究项目 |
| research_topics | id, project_id, title, protocol_json | 检索主题 |
| search_strategies | id, topic_id, version, query_json | 检索策略版本 |
| search_runs | id, strategy_id, source_id, status | 检索执行 |
| search_run_pages | id, run_id, cursor, count | 分页记录 |
| references | id, title, year, doi, metadata_json | 文献主记录 |
| reference_sources | id, reference_id, source_id, external_id | 来源溯源 |
| reference_identifiers | id, reference_id, type, value | 标识符 |
| duplicate_candidates | id, left_id, right_id, score, status | 去重候选 |
| screening_decisions | id, reference_id, reviewer_id, stage, decision | 筛选决定 |
| screening_reasons | id, decision_id, reason_code | 排除理由 |
| document_assets | id, reference_id, storage_type, uri, hash | PDF/全文资源 |
| extraction_schemas | id, project_id, version, schema_json | 提取模板 |
| extraction_records | id, reference_id, schema_id, data_json | 提取记录 |
| extraction_evidence | id, record_id, field_key, page, quote | 字段证据 |
| analysis_runs | id, project_id, status, algorithm_version | 分析运行 |
| analysis_snapshots | id, analysis_id, input_hash, snapshot_uri | 输入快照 |
| analysis_results | id, analysis_id, result_json | 统计结果 |
| chart_configs | id, analysis_id, chart_type, config_json | 图表配置 |
| chart_exports | id, chart_id, format, file_uri | 图表文件 |
| external_connections | id, connector_id, config_json, credential_ref | 外部连接 |
| plugins | id, version, api_version, status | 插件 |
| tasks | id, task_type, status, progress, checkpoint | 任务 |
| task_events | id, task_id, event_type, payload_json | 任务事件 |
| audit_events | id, actor, action, resource, timestamp | 审计 |
| schema_migrations | version, applied_at, checksum | 迁移记录 |

## 16.3 数据库设计约束

- UUID/ULID 作为跨系统标识，避免依赖 SQLite 自增 ID 对外同步。
- DOI、PMID 等标识符单独建表并建立唯一约束（考虑规范化）。
- 大型 JSON、PDF 二进制不直接塞入普通业务表。
- 关键字段建立索引；文献标题/摘要采用 FTS5。
- 大表按项目、时间和访问模式设计索引。
- 分析结果不可覆盖历史版本。
- 删除采用软删除或归档，物理删除需受控。
- 数据库 schema 和数据契约均有版本号。

---

# 17. API 与前后端通信规范

## 17.1 命令分组

Tauri Commands 按领域分组：
- `project_*`
- `search_*`
- `literature_*`
- `dedup_*`
- `screening_*`
- `document_*`
- `extraction_*`
- `analysis_*`
- `chart_*`
- `export_*`
- `datasource_*`
- `plugin_*`
- `task_*`
- `lifecycle_*`

## 17.2 示例命令

| 命令 | 输入 | 输出 |
|---|---|---|
| project_create | ProjectCreateInput | ProjectDTO |
| search_run | SearchRunInput | TaskDTO |
| literature_import | ImportInput | TaskDTO |
| dedup_start | DedupInput | TaskDTO |
| screening_decide | ScreeningDecisionInput | DecisionDTO |
| document_import | FileImportInput | TaskDTO |
| extraction_run_ai | ExtractionRunInput | TaskDTO |
| analysis_run | AnalysisRunInput | TaskDTO |
| chart_get | ChartQuery | ChartDTO |
| export_start | ExportInput | TaskDTO |
| datasource_test | ConnectionTestInput | ConnectionTestDTO |
| datasource_query | ReadOnlyQueryInput | TaskDTO |
| plugin_install | PluginInstallInput | PluginDTO |
| lifecycle_check_update | UpdateCheckInput | UpdateDTO |

## 17.3 长任务事件

事件统一包含：
```json
{
  "task_id": "01J...",
  "event_id": "01J...",
  "sequence": 12,
  "type": "progress",
  "stage": "pdf_parse",
  "progress": 0.42,
  "message": "正在解析第 42 个文件",
  "timestamp": "2026-12-08T10:00:00Z"
}
```

事件类型：
- task.created；
- task.started；
- task.progress；
- task.checkpoint；
- task.warning；
- task.failed；
- task.cancelled；
- task.completed。

前端断线重连后根据 task_id 和 sequence 补取任务状态，不能只依赖瞬时事件。

---

# 18. 安全、隐私与审计

1. API Key、数据库密码和飞书凭证进入系统凭证管理器。
2. 日志默认不记录全文、Prompt、密码、访问令牌和完整数据库连接串。
3. 数据库插件默认只读，默认禁用 DDL/DML。
4. 所有外部网络请求配置超时、重试上限和域名策略。
5. PDF 和压缩包导入需校验文件类型、大小和路径，防止路径穿越。
6. 插件安装必须验证来源、签名、版本和权限。
7. 对 SQL 注入风险使用参数绑定；禁止把用户输入直接拼入 SQL。
8. 外部数据库连接支持 TLS 和证书校验；不默认关闭证书验证。
9. 审计记录谁在何时访问了哪个数据源、导入/导出了什么数据。
10. 用户可配置项目数据加密；密钥和加密策略必须有恢复方案。
11. 在线全文下载和 AI 处理必须考虑文献版权、机构协议和数据传输范围。
12. 支持诊断包脱敏导出，用户确认后才上传。

---

# 19. 日志、监控与故障诊断

日志分级：
- ERROR：任务失败、连接失败、数据损坏；
- WARN：重试、限流、解析质量低；
- INFO：任务开始/结束、更新、迁移；
- DEBUG：开发诊断信息，不包含敏感数据。

每个任务使用 trace_id、task_id、project_id。数据库连接记录 connector_id，不记录密码。

健康检查包括：
- SQLite 可读写；
- 文件库可用；
- 插件加载状态；
- 外部连接器驱动状态；
- 更新服务可达；
- 磁盘空间；
- 数据库 schema 版本；
- 最近备份状态。

---

# 20. 测试与质量体系

## 20.1 测试层级

| 层级 | 内容 |
|---|---|
| Unit | 领域规则、效应量、去重、字段映射 |
| Integration | SQLite、DuckDB、连接器、PDF 管线 |
| Contract | 插件 API、数据源接口、图表 Schema |
| Golden | 统计参考结果、图表快照 |
| Performance | 大文献库、批量 PDF、Parquet 查询 |
| Security | 凭证脱敏、SQL 只读限制、插件权限 |
| E2E | 项目创建到报告导出的完整流程 |
| Platform | macOS、Windows、Ubuntu 安装和升级 |

## 20.2 关键验收场景

- 导入十万级文献元数据，界面仍保持分页和虚拟滚动；
- DOI 缺失时能够执行候选去重并保留人工确认；
- 双人筛选冲突能够被识别和仲裁；
- PDF 证据能够定位到文档和页码；
- 修改提取值后，旧分析结果仍可复现；
- 统计图和导出图使用同一分析快照；
- 大型 CSV/Parquet 使用流式或列式处理，不一次性载入前端；
- 外部数据库断线后任务可失败恢复，不损坏本地项目；
- 插件版本不兼容时能够阻止启用；
- 应用升级失败后本地数据可恢复；
- 用户卸载应用但选择保留数据时，文献库和项目文件仍存在。

具体性能指标需在目标硬件、样本规模和数据类型明确后通过基准测试确定，不预先承诺未经测量的吞吐量。

---

# 21. RustRover 开发环境规范

## 21.1 主开发环境

- IDE：RustRover；
- Rust：rustup stable，项目通过 `rust-toolchain.toml` 固定；
- Node.js：LTS；
- 包管理：pnpm；
- Tauri：2.x；
- 数据库：SQLite + DuckDB；
- 调试：LLDB；
- 版本控制：Git；
- 自动化：GitHub Actions 或自建 Runner。

## 21.2 根目录工具文件

`rust-toolchain.toml`：
```toml
[toolchain]
channel = "stable"
components = ["rustfmt", "clippy", "rust-src"]
targets = ["aarch64-apple-darwin"]
profile = "default"
```

`.cargo/config.toml`：
```toml
[build]
jobs = 6
```

`rustfmt.toml`：
```toml
edition = "2024"
max_width = 100
use_small_heuristics = "Default"
```

## 21.3 常用命令

```bash
# 工程检查
cargo check --workspace

# 测试
cargo test --workspace

# 统计引擎
cargo test -p ms-stats

# 格式
cargo fmt --all -- --check

# 静态检查
cargo clippy --workspace --all-targets --all-features -- -D warnings

# 前端
pnpm lint
pnpm typecheck
pnpm test
pnpm build

# Tauri
pnpm tauri dev
pnpm tauri build
```

## 21.4 AI 编程工具协作规范

在仓库根目录维护 `AGENTS.md`，规定：
- 先阅读架构文档再修改；
- 不跨层调用数据库；
- 不在前端实现统计公式；
- 不修改统计算法而不更新 golden tests；
- 不删除迁移文件；
- 不把密钥写入代码或测试快照；
- 插件接口变化必须更新 API 版本和契约测试；
- 复杂任务先列出修改计划、影响模块和验收方式；
- 每次提交必须通过相关测试。

---

# 22. 研发阶段与交付里程碑

## M0：工程底座

交付：
- Rust Workspace；
- Tauri 2 桌面壳；
- React/TypeScript；
- SQLite 初始化和迁移；
- 日志、配置、凭证管理；
- 生命周期状态机；
- 三平台 CI 基础。

验收：macOS 可开发运行，Windows/Ubuntu 能完成构建流水线验证。

## M1：项目与检索

交付：
- 工作空间、项目、研究主题；
- PICO/PECO；
- 检索策略版本；
- OpenAlex/Crossref 等首批连接器；
- 检索历史与任务中心。

## M2：文献库与全文

交付：
- RIS/BibTeX/CSV 导入；
- DOI/标题去重；
- 文献筛选；
- 本地 PDF、在线引用；
- PDF 解析和证据定位；
- PRISMA 统计。

## M3：提取与 AI

交付：
- 提取模板；
- AI Provider；
- 字段结构化提取；
- 证据锚点；
- 人工复核；
- 数据质量校验。

## M4：统计核心

交付：
- 效应量；
- 固定/随机效应；
- 异质性；
- 亚组；
- 敏感性；
- 参考数据集和 golden tests。

## M5：图表与导出

交付：
- 森林图；
- 漏斗图；
- PRISMA；
- SVG/PDF/PNG；
- CSV/XLSX/JSON/Parquet；
- 报告生成。

## M6：大数据与数据库连接器

交付：
- DuckDB/Arrow/Parquet；
- PostgreSQL Connector；
- MySQL 5.7 Connector；
- ODBC Adapter；
- DM8/KingbaseES 驱动检测和兼容测试；
- 数据集导入与查询任务。

## M7：插件与正式发行

交付：
- 插件清单、权限、签名和版本管理；
- 更新源与签名更新；
- 备份恢复；
- macOS 签名公证；
- Windows 安装包；
- Ubuntu DEB/AppImage；
- 升级和卸载验收。

网络 Meta 分析、复杂 Meta 回归、更多机构数据库和高级 OCR 可作为后续独立里程碑。

---

# 23. 第一版范围建议

第一版应优先形成可完整跑通的研究闭环：

1. 创建研究项目和检索主题；
2. 执行多来源文献检索；
3. 导入、去重和筛选；
4. 管理本地 PDF 与在线全文；
5. 提取实验组/对照组数据；
6. 运行基础效应量、固定/随机效应和异质性分析；
7. 生成森林图、漏斗图和 PRISMA 图；
8. 导出 CSV/XLSX、SVG/PDF/PNG；
9. 备份项目并可恢复；
10. 安装、更新和迁移流程完整可用。

外部数据库插件先完成 PostgreSQL 和 MySQL 原生 Connector，再完成 DM8、KingbaseES ODBC 适配。DuckDB/Parquet 的分析能力与外部数据库连接器并行开发，但不应阻塞最初的文献研究闭环。

---

# 24. 关键技术决策记录（ADR）

| ADR | 决策 | 原因 |
|---|---|---|
| ADR-001 | Tauri 2 + Rust | 跨平台、原生桌面能力、Rust 核心 |
| ADR-002 | React + TypeScript | 复杂工作台和图表交互 |
| ADR-003 | SQLite 为业务主库 | 本地优先、免服务部署 |
| ADR-004 | DuckDB + Arrow + Parquet | 大数据分析和列式处理 |
| ADR-005 | Rust 自主统计计算 | 独立部署、算法可控 |
| ADR-006 | 统计 crate 与 UI 解耦 | 可测试、可复用 |
| ADR-007 | Connector Adapter | 多数据库驱动差异隔离 |
| ADR-008 | ODBC 接入 DM8/KingbaseES | 使用厂商官方驱动路径 |
| ADR-009 | 插件 Sidecar 作为长期方向 | 隔离崩溃和 ABI 风险 |
| ADR-010 | 本地/在线全文双模式 | 兼顾离线和机构授权 |
| ADR-011 | 分析输入快照 | 结果可复现 |
| ADR-012 | 签名更新与数据库迁移分离 | 软件升级安全和数据安全 |

---

# 25. 风险与待验证事项

| 风险 | 影响 | 验证/控制措施 |
|---|---|---|
| PostgreSQL 19 目标版本兼容 | 连接器可靠性 | 对目标正式版本执行集成测试 |
| DM8 驱动跨平台差异 | 安装和连接 | 获取各平台官方驱动并验证许可 |
| KingbaseES 版本/兼容模式差异 | SQL 与类型映射 | 以具体版本和兼容模式建立矩阵 |
| ODBC 动态库依赖 | 安装体验 | 安装前检测、诊断页、驱动版本记录 |
| PDF 版权与访问限制 | 全文获取 | 仅通过开放许可或用户合法授权来源 |
| AI 提取幻觉 | 原始数据错误 | 证据定位、校验、人工确认 |
| 统计算法差异 | 研究结论偏差 | 参数透明、golden tests、参考软件交叉验证 |
| 超大数据集内存压力 | 应用卡顿或崩溃 | Arrow 流式、DuckDB 内存限制、任务隔离 |
| 更新过程失败 | 用户数据损坏 | 备份、staging、健康检查、恢复机制 |
| 第三方插件风险 | 主程序安全 | 签名、权限、Sidecar 隔离 |

---

# 26. 参考资料与技术依据

以下为架构设计所依据的官方/技术文档。实际开发时应以所采用依赖的具体版本文档和厂商交付驱动为准。

1. Tauri 2 官方文档：<https://v2.tauri.app/>
2. Tauri Updater：<https://v2.tauri.app/plugin/updater/>
3. Tauri 插件开发：<https://v2.tauri.app/develop/plugins/>
4. SQLx 文档：<https://docs.rs/sqlx/latest/sqlx/>
5. DuckDB 文档：<https://duckdb.org/docs/>
6. Apache Arrow：<https://arrow.apache.org/docs/>
7. Rust：<https://www.rust-lang.org/>
8. RustRover：<https://www.jetbrains.com/rust/>
9. 达梦产品手册：<https://eco.dameng.com/document/dm/zh-cn/pm/>
10. 达梦 ODBC 文档：<https://eco.dameng.com/document/dm/zh-cn/app-dev/c_c%2B%2B_odbc.html>
11. KingbaseES ODBC 文档：<https://help.kingbase.com.cn/v9/development/client-interfaces/odbc/odbc-1.html>
12. SQLite：<https://www.sqlite.org/docs.html>
13. React：<https://react.dev/>
14. ECharts：<https://echarts.apache.org/>
15. D3.js：<https://d3js.org/>

---

# 27. 最终架构基线

```text
MetaSearch
├── Desktop Runtime
│   ├── Tauri 2
│   └── Rust Application Core
├── Frontend
│   ├── React
│   ├── TypeScript
│   ├── Ant Design
│   ├── ECharts
│   ├── Plotly
│   └── D3.js / SVG
├── Research Workflow
│   ├── Topic & Protocol
│   ├── Search & Sources
│   ├── Literature Library
│   ├── Screening
│   ├── PDF / Full Text
│   └── Extraction & Evidence
├── Compute
│   ├── Rust MetaStats
│   ├── Dedup Engine
│   ├── PDF Pipeline
│   └── Task Engine
├── Analytics
│   ├── DuckDB
│   ├── Arrow
│   └── Parquet
├── Storage
│   ├── SQLite
│   ├── Local Object Store
│   └── Online References
├── Visualization & Export
│   ├── Interactive Charts
│   ├── SVG / PDF / PNG
│   ├── CSV / XLSX / JSON
│   └── Reports / Feishu
├── Plugin System
│   ├── Literature Sources
│   ├── AI Providers
│   ├── PostgreSQL 19
│   ├── MySQL 5.7
│   ├── DM8 ODBC
│   └── KingbaseES ODBC
└── Lifecycle & Security
    ├── Installer / Updater
    ├── Migration / Backup
    ├── Plugin Manager
    ├── Credential Store
    └── Audit / Diagnostics
```

**架构结论：** MetaSearch 采用本地优先、分层解耦、插件扩展、统计计算独立和分析数据分层的桌面架构。SQLite 管理应用业务数据，DuckDB/Arrow/Parquet 处理大规模分析数据，Rust 负责核心业务和统计计算，Tauri 负责桌面生命周期，React 负责交互与可视化。外部数据库以连接器插件接入，不改变本地核心数据模型。
