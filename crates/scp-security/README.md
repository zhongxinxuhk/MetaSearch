<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# scp-security

## 1. 模块信息

| 项 | 内容 |
|---|---|
| 所属层 | 基础设施（安全） |
| 责任 | 凭证引用校验、系统钥匙库存取、内存测试实现 |
| 上游调用方 | `scp-application`（唯一公开入口）、未来各数据源/IM 连接器 |
| 下游依赖 | `keyring`、`thiserror` |
| 状态 | M0 已落地（PF-10），已贯通到桌面设置页 |
| 对应规范 | AGENTS.md 第 11 章；流程文档 §4 账户与凭证 |

## 2. 组成结构

```text
crates/scp-security/
├── Cargo.toml
└── src/
    ├── lib.rs        模块声明与重导出
    ├── error.rs      SecurityError（引用非法 / 空明文 / 后端失败）
    ├── reference.rs  CredentialRef：不透明引用，构造时校验
    └── store.rs      CredentialStore trait + SystemCredentialStore + MemoryCredentialStore
```

## 3. 架构设计

**引用与明文分离。** `CredentialRef` 只有 `service` + `account` 两个字段，
没有 secret，因此 `Debug` / 日志 / 序列化都是安全的。业务侧只持有引用，
明文只在写入钥匙库的瞬间存在于内存。

```text
用户输入 ──▶ CredentialRef::new(service, account)  ← 校验在此收敛
                    │
                    ▼
        CredentialStore::set(ref, secret)
                    │
        SystemCredentialStore → 系统钥匙库（macOS Keychain / Windows CM / Linux Secret Service）
        MemoryCredentialStore → 进程内存（测试，退出即丢）
```

**trait 是同步的。** 钥匙库是少量本地 IPC，耗时可控；若在 async 上下文调用，
上层用 `spawn_blocking` 包一层，不把阻塞带进 Tokio 运行时。

**后端错误不带原文。** `keyring` 返回的底层错误可能包含账户名或路径，
本 crate 只保留"哪个账户、哪一步失败"，不把底层字符串透传出去。
明文、密钥片段、用户主目录路径一律不进错误与日志。

**`get` 是危险方法。** 它返回明文，只允许应用层内部消费（构造 API 客户端），
禁止作为 Tauri 命令返回值或 DTO 字段。桌面命令只暴露 `status` / `set` / `delete`。

## 4. 服务流程

```text
前端设置页
  → credential_status / credential_set / credential_delete（只有布尔与一次性明文）
  → scp-application::AppService
  → CredentialRef::new("scp", account)
  → CredentialStore 实现
  → 系统钥匙库
```

1. 查询：`status` 只返回 bool，前端永远拿不到明文。
2. 写入：明文经 IPC 进入应用层 → 立刻写入钥匙库 → 前端清空输入框。
3. 删除：幂等，不存在视为成功。
4. 钥匙库不可用：明确报错，**禁止**退化为明文落盘。

## 5. 边界与不做

- **不**做账户业务（项目/成员/权限在 `scp-account`，M2）。
- **不**把明文写 SQLite、日志、诊断包、DTO。
- **不**自行实现加密算法；依赖平台钥匙库。
- **不**在生产启动路径使用 `MemoryCredentialStore`。
- **不**通过 Tauri 命令暴露 `get`。

## 6. 变更记录

| 日期 | 变更 |
|---|---|
| 2026-12-08 | PF-10 初版：不透明引用、系统钥匙库、内存实现、6 个单测 |
