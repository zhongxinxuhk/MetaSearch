---
name: typescript-react
description: Use for any React + TypeScript work — enforces strict typing, generated DTO types, state layering, and no business logic in components.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# TypeScript + React 规范

## 硬规则

1. `strict: true` + `noUncheckedIndexedAccess` + `noImplicitOverride` + `exactOptionalPropertyTypes`。
2. **禁 `any`**；外部数据 `unknown` → 守卫函数收窄。
3. **DTO 类型由 Rust 生成**（`ts-rs` / `specta`）到 `src/types/generated/`，禁手抄、禁改生成物。
4. **状态分层**：服务端状态 TanStack Query；跨页 UI 状态 Zustand；表格/表单局部 state。
5. **大列表不进 state**：分页 / 虚拟滚动 / 游标。
6. **函数组件 + hooks**，class 仅用于错误边界。
7. **不做统计计算、不直连 DB、不持凭证**。
8. **不用 `dangerouslySetInnerHTML`** 渲染文献元数据或 AI 输出。
9. 命令失败必须进入用户可见错误态并显示 `trace_id`。

## 目录约定

```text
src/
├── app/          应用壳、路由、Provider
├── pages/        页面级组合
├── features/     业务域（每域自带 hooks + components）
├── components/   通用组件（无业务语义）
├── charts/       图表封装
├── services/     Tauri 命令封装（唯一 IO 出口）
└── types/        generated/ + 手写 UI 类型
```

## 检查清单

- [ ] 无 `any`
- [ ] DTO 来自生成目录
- [ ] 无统计公式
- [ ] 大列表有分页/虚拟化
- [ ] 错误态可见
- [ ] `pnpm typecheck` 通过

## 验证

```bash
pnpm lint
pnpm typecheck
pnpm test
pnpm build
grep -rn ": any" src components features 2>/dev/null | head
```

## UI 风格基线

Apple 极简 + iOS 毛玻璃质感：辅助文本用灰色小字（`#8a8f99`），留白优先，
动效克制（`cubic-bezier(0.4, 0, 0.2, 1)`）。组件细节参考上游 skill
`frontend-design` 与 `apple-design`。
