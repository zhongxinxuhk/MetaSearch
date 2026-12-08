<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# apps/frontend

## 1. 模块信息

| 项 | 内容 |
|---|---|
| 所属层 | 界面（Frontend） |
| 责任 | React + TypeScript 前端：应用外壳、主导航、页面容器、跨端 DTO 展示 |
| 上游调用方 | Tauri 桌面壳（`apps/desktop/src-tauri`）加载 `dist/` |
| 下游依赖 | `@tauri-apps/api`（仅 command 调用）、React、Vite |
| 状态 | M0 骨架：工作台 + 占位页 + 主题切换 + 内核健康检查已可用 |
| 对应规范 | AGENTS.md 第 7 章、`docs/design/SCP_UIUX设计规范.md` |

## 2. 组成结构

```text
apps/frontend/
├── package.json / pnpm 依赖
├── tsconfig.json             strict + noUncheckedIndexedAccess + exactOptionalPropertyTypes
├── vite.config.ts            固定 5173 端口（Tauri devUrl 要求）
├── eslint.config.js          禁 any、禁 console.log
├── .prettierrc.json          单引号、分号、100 列
├── index.html
└── src/
    ├── main.tsx              挂载点 + 全局样式引入
    ├── App.tsx               顶层状态：导航、主题、健康检查
    ├── app/
    │   ├── Shell.tsx         Sidebar + TopBar + Content + TaskTray
    │   ├── Sidebar.tsx       品牌 / 四组导航 / 内核状态
    │   ├── Sidebar.css
    │   ├── Shell.css
    │   └── nav.ts            12 项主导航定义（与架构文档第 2 节对齐）
    ├── app/TaskTray.tsx      底部上拉任务栏 + CSS（仿 vCenter）
    ├── app/AppFrame.tsx      应用级外壳（左侧栏 + 主区）
    ├── app/SideRail.tsx      应用级侧栏（品牌 / 导航 / 设置）
    ├── app/ProjectShell.tsx  项目工作区外壳（项目导航 + 标签页栏）
    ├── app/router.ts         hash 路由（/projects、/p/:projectId/:page）
    ├── app/projectPages.ts   项目级页面注册表
    ├── app/useProjectTabs.ts 标签页管理（落库 + 复用同路由标签页）
    ├── app/projectTabsContext.ts 打开项目内页面的上下文
    ├── components/DataGrid.tsx 通用可编辑表格（四表共用）
    ├── components/Icon.tsx   14 枚内联线性图标（地基阶段不引图标库）
    ├── pages/WorkbenchPage.tsx + .css
    ├── services/system.ts    系统域 invoke 唯一出口
    ├── services/tasks.ts     任务命令 + Tauri 事件订阅
    ├── services/projects.ts  项目命令唯一出口（创建/打开/关闭/重命名/移除）
    ├── services/study.ts     四表 + PRISMA + 导出命令
    ├── types/task.ts         TaskDTO / TaskEventDTO 镜像
    ├── types/project.ts      ProjectDTO / ProtocolDTO 镜像
    ├── types/study.ts        四表行 + PRISMA 校验镜像
    ├── styles/tokens.css     设计令牌（深色默认 + 浅色对照）
    ├── styles/global.css     reset 与排版基线
    └── types/health.ts       HealthDTO 的手工镜像（待 ts-rs 生成替换）
```

## 3. 架构设计

**三段式外壳。** `Shell` 只做布局，页面内容由 `children` 决定。当前导航用本地 state，
接路由后换成 `Outlet`，组件本身不用改。

**设计令牌单点定义。** 所有颜色、圆角、阴影、模糊、动效都在 `styles/tokens.css`，
组件 CSS 只引用变量。深色主题只覆盖同名变量（`[data-theme='dark']`），
组件完全不感知主题——这保证后续做「跟随系统」时不需要改组件。

**跨端 IO 只有一个出口。** 组件与 hooks 禁止直接 `invoke`，一律走 `services/system.ts`。
这样做的原因很实际：将来加超时、错误归一化、`trace_id` 上报时只改一处。

**类型真源在 Rust。** `types/health.ts` 目前是手工镜像，已标注；接入 `ts-rs` 后改为
`types/generated/` 的生成物，禁止手改。

## 4. 服务流程

```text
main.tsx
  → App
      ├─ useEffect：主题写入 document.documentElement.dataset.theme
      ├─ useEffect：hasBackend() ? fetchHealth() : 显示"浏览器预览未连接内核"
      └─ Shell(active, health, theme)
           ├─ Sidebar：按 NAV_GROUPS 渲染 12 项；底部显示内核状态点
           ├─ TopBar：当前页标题 + 里程碑提示 + 主题切换
           ├─ LauncherPage / ProjectOverviewPage / ProjectSettingsPage / StudyPage
      │  / SettingsPage / PlaceholderPage
      └─ TaskTray（订阅 task-event → 按 sequence 触发 task_list 补齐）
```

启动命令（在仓库根目录）：

```bash
pnpm tauri dev       # 先起 Vite，再起 Tauri 窗口
pnpm --filter @scp/frontend typecheck
pnpm --filter @scp/frontend lint
pnpm --filter @scp/frontend build
```

## 5. 边界与不做

- **不**在组件里写统计公式、SQL、文件读写（AGENTS.md D-03/D-04）。
- **不**直接 `invoke`；不手工复制 Rust DTO 之外的隐藏字段。
- **不**在组件 CSS 里写死颜色或圆角，必须引用令牌。
- **不**放假数据图表——假指标比空状态更误导用户。
- **不**把大列表塞进 React state；列表一律分页 / 虚拟滚动（M2 起）。
- **不**用 `any`；外部数据先 `unknown` 再收窄。

## 6. 变更记录

| 日期 | 变更 |
|---|---|
| 2026-12-08 | M0 骨架：外壳、导航、设计令牌、健康检查、主题切换、工作台 |
