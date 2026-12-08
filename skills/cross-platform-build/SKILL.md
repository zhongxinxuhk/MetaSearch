---
name: cross-platform-build
description: Use when adding platform-specific code or changing build config — enforces Path-based handling, explicit cfg, and three-platform CI parity.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 跨平台构建 / Cross-Platform Build

## 硬规则

1. **路径一律 `Path` / `PathBuf`**，禁硬编码 `/` 或 `\`，禁用字符串拼路径。
2. **平台分支用 `std::env::consts::OS` 或 `#[cfg]`**，且必须三平台都覆盖（macOS / Windows / Linux）。
3. **平台差异收敛在 `scp-kernel::KernelPaths`**，业务代码不做平台判断。
4. **换行与编码**：文件读写显式 UTF-8；不做 `\r\n` 假设。
5. **CI 覆盖 ubuntu + macos**；Windows 由打包流水线覆盖（后续接入）。
6. **不依赖 shell 工具**（`sh`、`sed`）跑产品逻辑；脚本只用于开发工具。
7. **字体与图标**：随包内置，不依赖系统字体存在。
8. **平台特有 API 必须在 `#[cfg(target_os = ...)]` 内**，且提供另一平台的等价实现或明确不支持。

## 检查清单

- [ ] 无硬编码路径分隔符
- [ ] `cfg` 覆盖三分支
- [ ] 平台逻辑只在 kernel
- [ ] 显式 UTF-8
- [ ] CI 至少两平台

## 验证

```bash
grep -rn '"/\|\\\\' crates apps --include=*.rs | grep -v "https://\|//" | head
cargo check --workspace
cargo check --workspace --target x86_64-pc-windows-msvc   # 装了目标时
```

## 反例

```rust
// 反例
let p = format!("{}/logs/app.log", dir);

// 正例
let p = dir.join("logs").join("app.log");
```
