<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# scp-desktop

## 1. 模块信息

| 项 | 内容 |
|---|---|
| 所属层 | 界面壳（Desktop Shell） |
| 责任 | 进程入口：启动内核、注入应用服务、注册 Tauri 命令与窗口配置 |
| 上游调用方 | 无（进程根，由 Tauri CLI 拉起） |
| 下游依赖 | `scp-application`、`scp-kernel`、`tauri`、`tracing` |
| 状态 | 已落地：Tauri 2 窗口 + 29 个命令 + 任务事件桥 + 目录选择插件 |
| 对应规范 | AGENTS.md 5.2 D-05、架构文档 17 章 |

## 2. 组成结构

```text
apps/desktop/src-tauri/
├── Cargo.toml                 bin: scp-desktop
├── build.rs                   tauri_build::build()（编译期装配）
├── tauri.conf.json            窗口、CSP、前端入口、bundle 图标
├── capabilities/default.json  主窗口权限白名单（core:default）
├── icons/                     32/64/128/256/512/1024 PNG + icns + ico + Windows 商店尺寸
└── src/
    ├── main.rs                tauri::Builder + setup 注入 + generate_handler
    └── commands.rs            system_* / credential_* / task_* / project_* / protocol_* / study_*（共 29 个命令）
apps/desktop/
├── package.json               @tauri-apps/cli 与 dev/build 脚本
└── (pnpm workspace 成员)
```

## 3. 架构设计

**内核先于窗口。** `setup` 里用 `tauri::async_runtime::block_on` 启动内核；
内核失败则进程直接退出，不出现"窗口开着但内核没起来"的半死状态。
内核启动只涉及建目录、开库、跑迁移、状态机推进，实测毫秒级，不值得做成异步后台。

**壳层只有 29 个命令。** 系统域 2 个、凭证域 3 个、任务域 3 个、项目域 6 个、方案域 2 个、四表域 13 个。
每个命令函数 ≤ 4 行，只做「取状态 → 调服务 → 转 DTO」，业务逻辑一律在 `scp-application`。
凭证命令只暴露 `status`（bool）/ `set` / `delete`，**没有读取明文的命令**。

**权限白名单最小化。** `capabilities/default.json` 只给 `core:default` 与 `dialog:allow-open`（目录选择），
没有 `fs` / `shell` / `dialog` / `http` 权限。新增能力必须显式追加并记录原因。

**CSP 是收紧的。** `default-src 'self'`，只额外放行 Vite 的 HMR WebSocket；
`connect-src` 中的 `ipc:` 是 Tauri 命令通道，不能删。

**没有类型别名包裹 `State`。** 看起来更简洁，但 Tauri 命令宏按字面类型识别
`State<'_, T>`，别名会让参数被当作普通请求体反序列化而编译失败。

```text
main()
  └─ tauri::Builder
       ├─ setup  → block_on(AppService::start) → app.manage(Arc<AppService>)
       ├─ invoke_handler → system_health / system_lifecycle_state
       └─ generate_context! → tauri.conf.json + icons
```

## 4. 服务流程

开发态：

```bash
# 仓库根目录
pnpm tauri dev
# → beforeDevCommand 启动 Vite (127.0.0.1:5173)
# → 打开主窗口加载前端
# → 前端调 system_health 拿到内核状态
```

生产态：

```bash
pnpm tauri build
# → beforeBuildCommand 构建前端到 apps/frontend/dist
# → 打包各平台安装包
```

任务事件桥：`setup` 里订阅 `scp-task` 广播，收到 `TaskEventDTO` 后
`AppHandle::emit("task-event", event)` 转发前端。前端按 `sequence` 过滤后调 `task_list`
取权威快照，广播 `Lagged` 也能自愈。

健康检查链路：

1. 前端 `hasBackend()` 判定是否在 Tauri 环境。
2. 调 `system_health` → `AppService::health()` → `Kernel::health()`。
3. 返回 4 个组件（sqlite / app_dirs / lifecycle / schema）。
4. 前端侧边栏显示状态点，工作台展示逐项明细。

## 5. 边界与不做

- **不**写业务规则、SQL、统计公式（AGENTS.md D-05）。
- **不**把 `Kernel`、`SqliteStore`、领域实体暴露给前端；只返回 DTO。
- **不**用通配权限；不关闭 CSP。
- **不**加载第三方动态库（架构文档 13.8）。
- **不**在主进程做长任务；M1 起全部走 `TaskDTO` + 事件。
- **不**把更新签名私钥放进仓库或 `tauri.conf.json`。

## 6. 变更记录

| 日期 | 变更 |
|---|---|
| 2026-12-08 | v1：从纯 Rust 自检二进制升级为 Tauri 2 窗口壳；新增命令、权限、CSP、图标 |
