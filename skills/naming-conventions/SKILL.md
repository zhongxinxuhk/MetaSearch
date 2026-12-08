---
name: naming-conventions
description: Use when adding types, functions, or DB columns — enforces Rust/TS/SQL naming rules and the project's bilingual documentation convention.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 命名规范 / Naming Conventions

## 硬规则

| 场景 | 规则 | 例 |
|---|---|---|
| 类型 / trait / 枚举 | `UpperCamelCase` | `AnalysisRunId`、`LiteratureSource` |
| 函数 / 变量 / 模块 | `snake_case` | `set_meta`、`scp_db_sqlite` |
| 常量 / 静态 | `SCREAMING_SNAKE_CASE` | `META_INSTALL_ID`、`APP_VERSION` |
| 错误类型 | `<域>Error` | `DbError`、`KernelError` |
| 结果别名 | `<域>Result<T>` | `DbResult<T>` |
| DB 表 / 列 | `snake_case`，表用单数 | `app_meta`、`updated_at` |
| TS 组件 | `PascalCase`；hooks `useXxx` | `HealthPanel`、`useHealth` |
| TS 文件（组件） | 与组件同名 | `HealthPanel.tsx` |

## 语义规则

1. **名字要说"是什么"，不说"怎么实现"**。`install_id` 优于 `ulid_string`。
2. **禁止编码类型**：`data_str`、`list_vec`、`flag_bool`。
3. **禁止模糊词**：`manager`、`helper`、`util`、`common`、`misc`、`data2`。它们说明作者没想清职责。
4. **布尔用 `is_` / `has_` / `can_`**，不用 `enable`（那是动词）。
5. **函数用动词短语**，`parse_pdf` 而非 `pdf`。
6. **单位进名字**：`timeout_ms`、`size_bytes`、`progress`（0..1）必须写明尺度。
7. **ID 参数带实体名**：`project_id` 而非 `id`，能防串型。
8. **中文注释、英文标识符**（AGENTS.md 6.5）。
9. **术语中英双语对齐**：`异质性（heterogeneity）`。

## 检查清单

- [ ] 无 `manager` / `util` / `helper` / `common` 命名
- [ ] 布尔以 `is_` / `has_` / `can_` 开头
- [ ] 含时间的字段带单位
- [ ] ID 字段带实体前缀
- [ ] 重命名时同步改了所有调用方与文档

## 验证

```bash
grep -rnE "\b(util|utils|helper|helpers|manager|common|misc)\b" crates apps --include=*.rs --include=*.ts | head
cargo check --workspace
```
