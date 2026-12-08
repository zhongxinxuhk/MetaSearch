<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# scp-kernel

## 1. 模块信息

| 项 | 内容 |
|---|---|
| 所属层 | 应用内核 / 组合根（Composition Root） |
| 责任 | 解析平台目录、按序装配启动流程、驱动生命周期状态机、汇总健康检查 |
| 上游调用方 | `scp-application`（进而 `scp-desktop`） |
| 下游依赖 | `scp-domain`、`scp-db-sqlite`、`scp-observability` |
| 状态 | 已落地：应用库 + 项目库装配（应用级项目索引 + 按需打开项目库） |

## 2. 组成结构

```text
crates/scp-kernel/
├── Cargo.toml
└── src/
    ├── lib.rs      APP_VERSION、BootOptions、Kernel（boot / boot_with / health）
    ├── error.rs    KernelError（MissingEnv / Io / Db / Lifecycle）
    └── paths.rs    KernelPaths（resolve / from_root / ensure / db_path / backup_dir）
```

## 3. 架构设计

**平台目录按 OS 分支，不用第三方库。** `resolve()` 按 `std::env::consts::OS` 分三支，
分别对应架构文档 5.4 节的 macOS / Windows / Linux 规范。之所以不引 `directories`：
规则只有三条且需要严格对齐文档，自己写反而更可控。`SCP_DATA_DIR` 可整体重定向，
测试与便携模式靠它隔离，生产环境不应设置。

**组合根只装配，不实现。** kernel 做的事：建目录 → 初始化日志 → 打开库 → 跑迁移 →
驱动状态机 → 装配健康检查。任何业务规则都不进这里（AGENTS.md D-05）。

**两个启动入口。** `boot()` 走平台目录（生产），`boot_with(paths)` 接受显式目录
（测试、便携）。后者存在的原因很实际：测试里改环境变量是进程级全局状态，并行测试会互相污染。

```text
Kernel::boot()
   │
   ├─ KernelPaths::resolve()      平台目录 or SCP_DATA_DIR
   ├─ paths.ensure()              data/config/cache/logs/plugins
   ├─ observability::init(level)  RUST_LOG 优先
   ├─ SqliteStore::open()         WAL / FK / busy_timeout
   ├─ store.migrate()             编译期嵌入的迁移
   ├─ install_id 判定             首次 → Install；否则 resume(Installed)
   ├─ apply(FirstLaunch)          → INITIALIZING
   ├─ set_meta(last_launch_at)
   └─ apply(InitSuccess)          → READY
```

## 4. 服务流程

启动（一次）：

1. `resolve` + `ensure` — 任一目录创建失败即 `KernelError::Io`，启动中止。
2. `init(level)` — 日志就绪，后续所有日志可见。
3. `open` + `migrate` — 数据库与 schema 就绪；迁移失败不允许降级启动。
4. 安装标识判定 — 无 `install_id` 则生成 ULID 落库并 `apply(Install)`。
5. `apply(FirstLaunch)` → 写 `last_launch_at` → `apply(InitSuccess)`。
6. 返回 `Kernel`，此时 `state() == READY`。

健康检查（按需）：`stage` 四步聚合——`sqlite`（来自 store）、`app_dirs`（写探针文件再删）、
`lifecycle`（`accepts_user_work()` 才 OK）、`schema`（版本号进 detail）。
`app_dirs` 用真实写探测而不是 `metadata().is_writable()`，因为后者在 macOS 上对
只读挂载点的判断并不可靠。

## 5. 边界与不做

- **不**注册 Tauri 命令、不开窗口、不启动前端。
- **不**实现业务用例（检索、筛选、统计、导出）。
- **不**做备份与恢复逻辑；`backup_dir()` 只解析路径。
- **不**创建默认工作空间（属 M1，架构文档 5.3 节第 5 步之后）。
- 禁止在本 crate 出现 SQL 语句——SQL 属于 `scp-db-sqlite` 或业务仓储。
