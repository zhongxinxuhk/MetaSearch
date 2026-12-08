# 更名盘点（Phase 0 输出）

依据：`docs/实施文档.md` 第 13 章 Phase 0。

盘点对象：仓库内所有 `MetaSearch` / `metasearch` / `ms-` 标识出现位置。

> 分类原则来自文档 12.10：**不应无差别全局替换**。历史数据、外部协议字段、
> 已发布标识不在本次机械替换范围内。

## 1. 总量

| 标识 | 出现次数 |
|---|---|
| `ms-` | 1223 |
| `MetaSearch` | 325 |
| `metasearch` | 105 |

## 2. Rust crate 与依赖（78 个文件）

| 文件 | MetaSearch | metasearch | ms- |
|---|---|---|---|
| `Cargo.toml` | 2 | 0 | 36 |
| `crates/ms-application/Cargo.toml` | 1 | 0 | 9 |
| `crates/ms-application/README.md` | 1 | 2 | 12 |
| `crates/ms-application/src/dto/health.rs` | 1 | 0 | 0 |
| `crates/ms-application/src/dto/mod.rs` | 1 | 0 | 0 |
| `crates/ms-application/src/dto/project.rs` | 1 | 0 | 1 |
| `crates/ms-application/src/dto/study.rs` | 1 | 0 | 0 |
| `crates/ms-application/src/dto/task.rs` | 1 | 0 | 1 |
| `crates/ms-application/src/error.rs` | 1 | 0 | 0 |
| `crates/ms-application/src/lib.rs` | 1 | 0 | 2 |
| `crates/ms-application/src/service.rs` | 1 | 1 | 0 |
| `crates/ms-db-sqlite/Cargo.toml` | 1 | 0 | 4 |
| `crates/ms-db-sqlite/README.md` | 1 | 0 | 7 |
| `crates/ms-db-sqlite/src/error.rs` | 1 | 0 | 0 |
| `crates/ms-db-sqlite/src/lib.rs` | 1 | 0 | 1 |
| `crates/ms-db-sqlite/src/project_repo.rs` | 1 | 0 | 1 |
| `crates/ms-db-sqlite/src/store.rs` | 1 | 0 | 0 |
| `crates/ms-db-sqlite/src/study_repo.rs` | 1 | 0 | 2 |
| `crates/ms-domain/Cargo.toml` | 1 | 0 | 1 |
| `crates/ms-domain/README.md` | 1 | 0 | 9 |
| `crates/ms-domain/src/error.rs` | 1 | 0 | 0 |
| `crates/ms-domain/src/ids.rs` | 1 | 0 | 0 |
| `crates/ms-domain/src/lib.rs` | 1 | 0 | 3 |
| `crates/ms-domain/src/lifecycle.rs` | 1 | 0 | 1 |
| `crates/ms-export/Cargo.toml` | 1 | 0 | 2 |
| `crates/ms-export/README.md` | 1 | 0 | 4 |
| `crates/ms-export/src/error.rs` | 1 | 0 | 0 |
| `crates/ms-export/src/lib.rs` | 1 | 0 | 0 |
| `crates/ms-export/src/study_workbook.rs` | 1 | 0 | 0 |
| `crates/ms-kernel/Cargo.toml` | 1 | 0 | 6 |
| `crates/ms-kernel/README.md` | 1 | 1 | 7 |
| `crates/ms-kernel/src/error.rs` | 1 | 0 | 0 |
| `crates/ms-kernel/src/lib.rs` | 2 | 1 | 2 |
| `crates/ms-kernel/src/paths.rs` | 8 | 5 | 4 |
| `crates/ms-observability/Cargo.toml` | 1 | 0 | 1 |
| `crates/ms-observability/README.md` | 1 | 0 | 8 |
| `crates/ms-observability/src/health.rs` | 1 | 0 | 0 |
| `crates/ms-observability/src/lib.rs` | 1 | 0 | 1 |
| `crates/ms-observability/src/logging.rs` | 1 | 0 | 0 |
| `crates/ms-plugin-sdk/Cargo.toml` | 1 | 0 | 1 |
| `crates/ms-plugin-sdk/README.md` | 2 | 0 | 8 |
| `crates/ms-plugin-sdk/src/error.rs` | 1 | 0 | 0 |
| `crates/ms-plugin-sdk/src/kind.rs` | 1 | 0 | 0 |
| `crates/ms-plugin-sdk/src/lib.rs` | 1 | 0 | 2 |
| `crates/ms-plugin-sdk/src/manifest.rs` | 4 | 4 | 0 |
| `crates/ms-plugin-sdk/src/permission.rs` | 1 | 0 | 0 |
| `crates/ms-plugin-sdk/src/version.rs` | 1 | 0 | 0 |
| `crates/ms-security/Cargo.toml` | 1 | 0 | 1 |
| `crates/ms-security/README.md` | 1 | 1 | 5 |
| `crates/ms-security/src/error.rs` | 1 | 0 | 0 |
| `crates/ms-security/src/lib.rs` | 1 | 0 | 1 |
| `crates/ms-security/src/reference.rs` | 1 | 7 | 0 |
| `crates/ms-security/src/store.rs` | 1 | 1 | 0 |
| `crates/ms-study/Cargo.toml` | 1 | 0 | 1 |
| `crates/ms-study/README.md` | 1 | 0 | 10 |
| `crates/ms-study/src/error.rs` | 1 | 0 | 0 |
| `crates/ms-study/src/lib.rs` | 1 | 0 | 1 |
| `crates/ms-study/src/model.rs` | 1 | 0 | 0 |
| `crates/ms-study/src/repository.rs` | 1 | 0 | 0 |
| `crates/ms-task/Cargo.toml` | 1 | 0 | 1 |
| `crates/ms-task/README.md` | 1 | 0 | 4 |
| `crates/ms-task/src/engine.rs` | 1 | 0 | 0 |
| `crates/ms-task/src/error.rs` | 1 | 0 | 0 |
| `crates/ms-task/src/lib.rs` | 1 | 0 | 0 |
| `crates/ms-task/src/model.rs` | 1 | 0 | 1 |
| `crates/ms-viz-schema/Cargo.toml` | 1 | 0 | 2 |
| `crates/ms-viz-schema/README.md` | 1 | 0 | 8 |
| `crates/ms-viz-schema/src/error.rs` | 1 | 0 | 0 |
| `crates/ms-viz-schema/src/lib.rs` | 1 | 0 | 1 |
| `crates/ms-viz-schema/src/spec.rs` | 1 | 0 | 0 |
| `crates/ms-viz-schema/src/template.rs` | 1 | 2 | 0 |
| `crates/ms-workspace/Cargo.toml` | 1 | 0 | 1 |
| `crates/ms-workspace/README.md` | 1 | 0 | 8 |
| `crates/ms-workspace/src/error.rs` | 1 | 0 | 0 |
| `crates/ms-workspace/src/factory.rs` | 1 | 0 | 0 |
| `crates/ms-workspace/src/lib.rs` | 1 | 0 | 2 |
| `crates/ms-workspace/src/model.rs` | 1 | 0 | 0 |
| `crates/ms-workspace/src/repository.rs` | 1 | 0 | 2 |

## 3. 前端包与配置（37 个文件）

| 文件 | MetaSearch | metasearch | ms- |
|---|---|---|---|
| `apps/frontend/README.md` | 2 | 3 | 0 |
| `apps/frontend/eslint.config.js` | 1 | 0 | 0 |
| `apps/frontend/index.html` | 2 | 0 | 0 |
| `apps/frontend/package.json` | 2 | 1 | 0 |
| `apps/frontend/src/App.tsx` | 2 | 0 | 4 |
| `apps/frontend/src/app/Shell.css` | 1 | 0 | 33 |
| `apps/frontend/src/app/Shell.tsx` | 2 | 0 | 11 |
| `apps/frontend/src/app/Sidebar.css` | 1 | 0 | 61 |
| `apps/frontend/src/app/Sidebar.tsx` | 2 | 0 | 18 |
| `apps/frontend/src/app/TaskTray.css` | 1 | 0 | 61 |
| `apps/frontend/src/app/TaskTray.tsx` | 1 | 0 | 14 |
| `apps/frontend/src/app/nav.ts` | 1 | 0 | 0 |
| `apps/frontend/src/components/DataGrid.tsx` | 1 | 0 | 26 |
| `apps/frontend/src/components/Icon.tsx` | 1 | 0 | 0 |
| `apps/frontend/src/main.tsx` | 1 | 0 | 0 |
| `apps/frontend/src/pages/ProjectsPage.css` | 1 | 0 | 44 |
| `apps/frontend/src/pages/ProjectsPage.tsx` | 1 | 0 | 70 |
| `apps/frontend/src/pages/SettingsPage.css` | 1 | 0 | 39 |
| `apps/frontend/src/pages/SettingsPage.tsx` | 1 | 0 | 17 |
| `apps/frontend/src/pages/StudyPage.css` | 1 | 0 | 49 |
| `apps/frontend/src/pages/StudyPage.tsx` | 1 | 0 | 27 |
| `apps/frontend/src/pages/WorkbenchPage.css` | 1 | 0 | 103 |
| `apps/frontend/src/pages/WorkbenchPage.tsx` | 1 | 0 | 29 |
| `apps/frontend/src/services/credentials.ts` | 1 | 0 | 0 |
| `apps/frontend/src/services/projects.ts` | 1 | 0 | 0 |
| `apps/frontend/src/services/study.ts` | 1 | 0 | 0 |
| `apps/frontend/src/services/system.ts` | 1 | 0 | 0 |
| `apps/frontend/src/services/tasks.ts` | 1 | 0 | 0 |
| `apps/frontend/src/styles/global.css` | 1 | 0 | 13 |
| `apps/frontend/src/styles/tokens.css` | 1 | 0 | 66 |
| `apps/frontend/src/types/health.ts` | 1 | 0 | 1 |
| `apps/frontend/src/types/project.ts` | 1 | 0 | 1 |
| `apps/frontend/src/types/study.ts` | 1 | 0 | 1 |
| `apps/frontend/src/types/task.ts` | 1 | 0 | 1 |
| `apps/frontend/vite.config.ts` | 1 | 0 | 0 |
| `package.json` | 2 | 6 | 0 |
| `pnpm-workspace.yaml` | 1 | 0 | 0 |

## 4. Tauri 标识与打包（6 个文件）

| 文件 | MetaSearch | metasearch | ms- |
|---|---|---|---|
| `apps/desktop/src-tauri/Cargo.toml` | 2 | 2 | 2 |
| `apps/desktop/src-tauri/README.md` | 1 | 2 | 4 |
| `apps/desktop/src-tauri/build.rs` | 1 | 0 | 0 |
| `apps/desktop/src-tauri/src/commands.rs` | 1 | 0 | 0 |
| `apps/desktop/src-tauri/src/main.rs` | 3 | 0 | 0 |
| `apps/desktop/src-tauri/tauri.conf.json` | 3 | 3 | 0 |

## 5. 数据库 Schema（4 个文件）

| 文件 | MetaSearch | metasearch | ms- |
|---|---|---|---|
| `migrations/README.md` | 1 | 0 | 1 |
| `migrations/sqlite/0001_init.sql` | 1 | 0 | 0 |
| `migrations/sqlite/0002_workspace.sql` | 1 | 0 | 0 |
| `migrations/sqlite/0003_study_tables.sql` | 1 | 0 | 0 |

## 6. CI 与脚本（6 个文件）

| 文件 | MetaSearch | metasearch | ms- |
|---|---|---|---|
| `.githooks/pre-commit` | 1 | 0 | 0 |
| `.github/workflows/ci.yml` | 1 | 0 | 0 |
| `tools/README.md` | 1 | 0 | 0 |
| `tools/check_docs.sh` | 1 | 0 | 0 |
| `tools/check_headers.sh` | 2 | 0 | 0 |
| `tools/check_version.sh` | 1 | 0 | 0 |

## 7. 文档与品牌文本（70 个文件）

| 文件 | MetaSearch | metasearch | ms- |
|---|---|---|---|
| `AGENTS.md` | 15 | 2 | 45 |
| `README.md` | 10 | 7 | 5 |
| `docs/MetaSearch_功能清单.md` | 3 | 1 | 0 |
| `docs/MetaSearch_完整软件架构与开发实施文档.md` | 14 | 5 | 70 |
| `docs/archive/MetaSearch_完整软件架构与开发实施文档_v1.0.0.md` | 14 | 5 | 38 |
| `docs/design/MetaSearch_UIUX设计规范.md` | 3 | 0 | 12 |
| `docs/design/协作学习元分析_数据表与流程设计.md` | 1 | 0 | 4 |
| `docs/flows/MetaSearch_服务流程设计.md` | 4 | 0 | 37 |
| `docs/flows/README.md` | 3 | 0 | 0 |
| `docs/实施文档.md` | 15 | 14 | 0 |
| `schemas/README.md` | 1 | 0 | 4 |
| `skills/README.md` | 1 | 0 | 0 |
| `skills/ai-data-extraction/SKILL.md` | 1 | 0 | 2 |
| `skills/algorithm-optimization/SKILL.md` | 1 | 0 | 3 |
| `skills/api-design/SKILL.md` | 1 | 0 | 1 |
| `skills/architecture-refactoring/SKILL.md` | 1 | 0 | 1 |
| `skills/async-optimization/SKILL.md` | 1 | 0 | 0 |
| `skills/bug-detection/SKILL.md` | 1 | 1 | 0 |
| `skills/cache-optimization/SKILL.md` | 1 | 0 | 0 |
| `skills/code-formatting/SKILL.md` | 1 | 0 | 0 |
| `skills/code-refactoring/SKILL.md` | 1 | 0 | 0 |
| `skills/code-review/SKILL.md` | 1 | 0 | 0 |
| `skills/code-simplification/SKILL.md` | 1 | 0 | 0 |
| `skills/component-decoupling/SKILL.md` | 1 | 0 | 1 |
| `skills/configuration-centralization/SKILL.md` | 1 | 0 | 1 |
| `skills/cpu-optimization/SKILL.md` | 1 | 1 | 2 |
| `skills/cross-platform-build/SKILL.md` | 1 | 0 | 1 |
| `skills/data-engineering/SKILL.md` | 1 | 0 | 1 |
| `skills/database-connector/SKILL.md` | 1 | 0 | 0 |
| `skills/database-migration/SKILL.md` | 1 | 3 | 5 |
| `skills/database-query-optimization/SKILL.md` | 1 | 2 | 0 |
| `skills/dead-code-elimination/SKILL.md` | 1 | 1 | 1 |
| `skills/dependency-audit/SKILL.md` | 1 | 0 | 0 |
| `skills/dependency-inversion/SKILL.md` | 1 | 0 | 10 |
| `skills/dependency-optimization/SKILL.md` | 1 | 0 | 1 |
| `skills/design-pattern-optimization/SKILL.md` | 1 | 0 | 1 |
| `skills/desktop-release-engineering/SKILL.md` | 1 | 0 | 0 |
| `skills/dry-principle/SKILL.md` | 1 | 1 | 0 |
| `skills/duckdb-analytics/SKILL.md` | 1 | 0 | 2 |
| `skills/duplicate-code-detection/SKILL.md` | 1 | 0 | 0 |
| `skills/exception-handling/SKILL.md` | 1 | 0 | 4 |
| `skills/fullstack-developer/SKILL.md` | 2 | 0 | 2 |
| `skills/function-optimization/SKILL.md` | 1 | 0 | 0 |
| `skills/git-workflow/SKILL.md` | 1 | 0 | 2 |
| `skills/interface-simplification/SKILL.md` | 1 | 0 | 1 |
| `skills/io-optimization/SKILL.md` | 1 | 0 | 0 |
| `skills/literature-search/SKILL.md` | 1 | 0 | 2 |
| `skills/memory-optimization/SKILL.md` | 1 | 1 | 0 |
| `skills/meta-analysis/SKILL.md` | 1 | 0 | 1 |
| `skills/modularization/SKILL.md` | 1 | 0 | 0 |
| `skills/naming-conventions/SKILL.md` | 1 | 0 | 0 |
| `skills/pdf-document-processing/SKILL.md` | 1 | 0 | 1 |
| `skills/plugin-system-engineering/SKILL.md` | 2 | 0 | 1 |
| `skills/regression-testing/SKILL.md` | 1 | 0 | 3 |
| `skills/rust-architecture/SKILL.md` | 1 | 0 | 4 |
| `skills/rust-engineering/SKILL.md` | 2 | 0 | 0 |
| `skills/scientific-visualization/SKILL.md` | 1 | 0 | 1 |
| `skills/security-code-audit/SKILL.md` | 1 | 0 | 0 |
| `skills/software-architecture/SKILL.md` | 1 | 0 | 1 |
| `skills/solid-principles/SKILL.md` | 1 | 0 | 7 |
| `skills/sqlite-engineering/SKILL.md` | 1 | 3 | 0 |
| `skills/sqlx-development/SKILL.md` | 1 | 1 | 0 |
| `skills/static-code-analysis/SKILL.md` | 1 | 0 | 0 |
| `skills/statistical-computing/SKILL.md` | 1 | 0 | 1 |
| `skills/tauri-v2-development/SKILL.md` | 1 | 0 | 0 |
| `skills/technical-debt-cleanup/SKILL.md` | 1 | 0 | 2 |
| `skills/technical-documentation/SKILL.md` | 1 | 0 | 0 |
| `skills/test-coverage/SKILL.md` | 1 | 0 | 4 |
| `skills/type-safety/SKILL.md` | 1 | 0 | 0 |
| `skills/typescript-react/SKILL.md` | 1 | 0 | 0 |

## 8. 其他（配置、图标等）（15 个文件）

| 文件 | MetaSearch | metasearch | ms- |
|---|---|---|---|
| `.cargo/config.toml` | 1 | 0 | 0 |
| `.gitignore` | 1 | 0 | 0 |
| `.idea/MetaSearch.iml` | 0 | 0 | 12 |
| `.idea/modules.xml` | 2 | 0 | 0 |
| `.idea/workspace.xml` | 9 | 6 | 13 |
| `Cargo.lock` | 0 | 1 | 32 |
| `NOTICE` | 2 | 0 | 0 |
| `apps/desktop/package.json` | 2 | 1 | 0 |
| `apps/desktop/tauri.mjs` | 1 | 1 | 0 |
| `docs/APER--Effects of mind mapping‑based instruction on student cognitive.pdf` | 0 | 0 | 0 |
| `docs/dev/开发测试用材料.txt` | 0 | 4 | 0 |
| `docs/协作学习元分析需求说明文档.docx` | 0 | 0 | 0 |
| `rust-toolchain.toml` | 1 | 0 | 0 |
| `rustfmt.toml` | 1 | 0 | 0 |
| `schemas/plugin-manifest/plugin.schema.json` | 3 | 2 | 0 |

## 9. 分类处置决策

| 类别 | 处置 | 原因 |
|---|---|---|
| Rust crate 与依赖 | **改名** `ms-*` → `scp-*`，`metasearch-desktop` → `scp-desktop` | 文档 12.3；crate 名与模块标识符分别处理 |
| 前端包与配置 | **改名** `@metasearch/*` → `@scp/*` | 文档 12.4 |
| Tauri 标识与打包 | **改名** productName / identifier / 窗口标题 | 文档 12.5 |
| 数据库 Schema | **保留旧标识**：已落库的 `schema_baseline=0001_init` 与 `app_meta` 键不改 | 文档 12.10：历史数据不强制替换 |
| CI 与脚本 | **改名**（工作流名、脚本路径） | 文档 12.9 |
| 文档与品牌文本 | **改名**（当前状态文档）；历史版本说明保留原名 | 文档 12.9 末句 |
| 用户数据目录 | **改名** `Application Support/MetaSearch` → `.../SCP`，并提供一次性迁移 | 文档 12.6 |

## 10. 不在本次机械替换范围

- 已落库的历史 `app_meta` 键值与 `schema_baseline`；
- 旧版项目目录 `.metasearch/` 的识别逻辑（只识别、只迁移，不就地改名）；
- 插件 ID、外部 API 字段、历史日志与诊断文件；
- `docs/实施文档.md` 本身（它是本次更名的依据，需保留原文对照）。
