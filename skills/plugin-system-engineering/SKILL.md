---
name: plugin-system-engineering
description: Use when building or loading plugins — enforces manifest contracts, sidecar isolation, signature checks, and least-privilege permissions.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 插件体系工程 / Plugin System Engineering

## 硬规则

1. **第一版不把第三方 Rust 动态库加载进主进程**（Rust ABI 不稳定，一个 panic 拖垮整个应用）。外部插件走 **Sidecar + JSON-RPC/IPC**。
2. **manifest 必须完整**：`id` / `version` / `api_version` / `author` / `homepage` / `permissions` / `platforms`。
3. **接口版本化**：不兼容变更必须递增 `api_version` 并更新契约测试。
4. **权限最小化 + 用户批准**；升级不得自动扩权，必须展示权限差异。
5. **安装校验**：来源、签名、版本、平台、权限差异，全部检查后才允许启用。
6. **原子替换**：新版本先 staging → 校验 → 停旧 → 换新 → 健康检查 → 失败回滚。
7. **崩溃隔离**：sidecar 挂掉只影响该插件任务，主进程必须存活并报告状态。

## manifest 基线

```json
{
  "id": "source-openalex",
  "name": "OpenAlex",
  "version": "1.0.0",
  "api_version": 1,
  "author": "Zhongxin Xu",
  "homepage": "https://github.com/zhongxinxuhk/scientific-computing-platform",
  "permissions": ["net:api.openalex.org"],
  "platforms": ["macos-aarch64", "windows-x64", "linux-x64"]
}
```

## 检查清单

- [ ] 未在主进程加载第三方 dylib
- [ ] manifest 字段齐全（含 `author` / `homepage`）
- [ ] `api_version` 变更已更新契约测试
- [ ] 权限最小化且升级要复核
- [ ] 安装有签名校验
- [ ] 崩溃不影响主进程

## 验证

```bash
find plugins -name "*.json" | head        # manifest 清单
cargo test -p scp-plugin-sdk               # 契约测试（实现后）
```

## 边界

插件**不**承载领域规则、**不**直接写业务表。连接器只管连接、读取、映射、错误转换。
