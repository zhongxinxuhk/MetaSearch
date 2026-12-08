---
name: fullstack-developer
description: Use for changes that span Rust backend, SQLite, and React frontend in one flow — sequences the work so the contract is fixed before either side is written.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 全栈开发 / Fullstack Developer

> 说明：用户指定的上游路径 `Shubhamsaboo/awesome-llm-apps/awesome_agent_skills/fullstack-developer`
> 在 GitHub 上返回 404（仓库实际目录为 `agent_skills/`，且不含该 skill）。
> 因此本 skill 由本项目自建，内容对齐 SCP 的分层规范。

## 全栈改动的固定顺序

```text
1. 定契约      DTO 字段 + 命令签名（写进 scp-application）
2. 定数据      迁移文件 + 仓储接口
3. 写后端      领域规则 → 应用用例 → 命令
4. 生类型      Rust → TS（ts-rs / specta）
5. 写前端      服务封装 → 组件 → 页面
6. 串门禁      fmt / clippy / test / typecheck / build
7. 补文档      模块 README + DTO 说明
```

**顺序不能倒**。先写前端页面再定 DTO，等于让 UI 决定数据模型，最后两遍返工。

## 硬规则

1. **契约先行**：DTO 与命令签名先定，前后端并行时以此为唯一依据。
2. **后端是唯一真源**：TS 类型由 Rust 生成，禁手抄。
3. **前端不做业务计算**：聚合、统计、排序全部在 Rust 侧。
4. **一次端到端薄切片**优先于"后端全做完再做前端"。切片能早暴露契约问题。
5. **每层都要有测试**：Rust 单测 + DTO 序列化测试 + 前端关键交互。
6. **迁移先于代码**：后端代码假定新 schema 之前，迁移必须已能空库重放。

## 切片示例（以"健康检查"为例）

| 步骤 | 交付 |
|---|---|
| 契约 | `HealthDTO { app_version, state, healthy, overall, checked_at, components }` |
| 数据 | 无需新表（读 `app_meta`） |
| 后端 | `AppService::health()` → `Kernel::health()` |
| 类型 | `types/generated/HealthDTO.ts`（接入生成器后） |
| 前端 | `services/health.ts` + `HealthPanel` |
| 门禁 | 全绿 |
| 文档 | `scp-application/README.md` 服务流程章节 |

## 检查清单

- [ ] 契约先定且已评审
- [ ] 迁移可空库重放
- [ ] TS 类型是生成的
- [ ] 前端无业务计算
- [ ] 各层测试齐全
- [ ] 门禁全绿
- [ ] README 已更新

## 验证

```bash
cargo fmt --all -- --check && cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
pnpm lint && pnpm typecheck && pnpm test && pnpm build
bash tools/check_headers.sh && bash tools/check_docs.sh
```
