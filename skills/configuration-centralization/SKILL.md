---
name: configuration-centralization
description: Use when config values are scattered or hardcoded — moves them into workspace-declared options, env overrides documented in one place, and constants grouped by owner.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 配置集中化 / Configuration Centralization

## 硬规则

1. **一个配置只有一个家**：`BootOptions`（启动）、`KernelPaths`（目录）、各模块 `Options`（能力参数）。
2. **常量集中在所属模块顶部**，不散落在函数体里。如 `META_INSTALL_ID` 在 `scp-db-sqlite::store`。
3. **环境变量必须有白名单文档**：目前只有 `SCP_DATA_DIR`、`RUST_LOG`。
4. **禁止魔法数字**：`Duration::from_secs(5)` 必须有名字或进 Options。
5. **默认值可读**：用 `Default::default()` 实现，不用一堆 `if x.is_none() { x = 5 }`。
6. **用户可见配置落库或落配置文件**（`config_dir`），不进源码。
7. **密钥永不进配置**，只存 `credential_ref`（AGENTS.md 第 11 章）。

## 环境变量白名单

| 变量 | 作用 | 生产可用 |
|---|---|---|
| `SCP_DATA_DIR` | 重定向应用数据根目录 | 否（测试/便携） |
| `RUST_LOG` | 日志级别过滤 | 是（调试） |

新增环境变量必须在本表登记，否则视为隐性配置。

## 检查清单

- [ ] 无常量散落在函数内
- [ ] 无魔法数字
- [ ] 新增环境变量已登记
- [ ] 默认值走 `Default`
- [ ] 无密钥入配置

## 验证

```bash
grep -rn "env::var" crates apps --include=*.rs
grep -rnE "from_secs\([0-9]+\)|from_millis\([0-9]+\)" crates --include=*.rs | head
```
