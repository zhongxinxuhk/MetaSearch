---
name: tauri-v2-development
description: Use when adding windows, commands, events, state, or capabilities in the Tauri 2 shell — enforces thin commands, DTO boundaries, and capability least-privilege.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# Tauri 2 开发 / Tauri v2 Development

## 硬规则

1. **命令层极薄**：只做参数校验 → 调 `AppService` → 转 DTO。禁止业务规则、禁止 SQL（AGENTS.md D-05）。
2. **状态只放 `Arc<AppService>`**。禁止在 `manage()` 里塞多个半成品对象。
3. **命令按域分组**：`project_*` / `search_*` / `analysis_*` / `task_*` / `lifecycle_*`（架构文档 17.1）。
4. **长任务立即返回 `TaskDTO`**，进度走事件；命令阻塞会让 UI 冻结。
5. **命令名与 DTO 一经发布即契约**，改名视为破坏性变更。
6. **capabilities 最小权限**：只开用到的 plugin 与命令，禁止 `"permissions": ["all"]` 式放行。
7. **前端不直连文件系统与数据库**，一律经命令。
8. **更新私钥永不入库**（Tauri Updater 签名密钥只进 CI Secret）。

## 命令骨架

```rust
#[tauri::command]
async fn system_health(
    service: tauri::State<'_, Arc<AppService>>,
) -> Result<HealthDTO, AppErrorDTO> {
    Ok(service.health().await)
}
```

## 检查清单

- [ ] 命令体 ≤ 10 行
- [ ] 返回 DTO 而非内部类型
- [ ] 长任务返回 `TaskDTO`
- [ ] `tauri.conf.json` 与 capabilities 无过度授权
- [ ] 错误统一转 `AppErrorDTO` 并带 `trace_id`
- [ ] 无密钥进配置

## 验证

```bash
pnpm tauri info
pnpm tauri dev
grep -rn "tauri::command" apps/desktop/src-tauri/src | wc -l
```

## 当前状态

M0 只做到"启动 + 健康自检"，`tauri::Builder` 尚未接入。
接入时注意：`main.rs` 只做装配，命令注册放 `lib.rs` + `commands/`，
且必须补 `apps/desktop/src-tauri/README.md` 的结构章节。
