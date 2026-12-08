---
name: desktop-release-engineering
description: Use when preparing installers, signing, or updates — covers MSI/DMG/DEB packaging, notarization, updater signing, and rollback.
---

<!-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn> -->
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform -->

# 桌面发布工程 / Desktop Release Engineering

## 平台产物（架构文档 5.2）

| 平台 | 格式 | 关键点 |
|---|---|---|
| Windows x64 | MSI / NSIS | 安装目录、快捷方式、卸载注册 |
| macOS ARM64 | DMG / APP | Developer ID 签名 + 公证 |
| Ubuntu x64 | DEB / AppImage | WebKitGTK 依赖声明 |

安装包内含：主程序、前端静态资源、Rust 核心、默认配置、迁移脚本、内置插件清单。
**不含**大型 OCR 模型、语言包、厂商数据库驱动。

## 硬规则

1. **更新包必须签名**；私钥只存 CI Secret 或离线密钥系统，**永不入库**（AGENTS.md 第 11 章）。
2. **更新流程 11 步**（架构文档 5.5）：取元数据 → 比较版本 → 检查兼容 → 下载 staging →
   校验签名/哈希/大小/平台 → 检查磁盘 → 一致性备份 → 安装 → 迁移 → 健康检查 → 清理或回滚。
3. **回滚不等于降级**：不可逆迁移只能靠备份恢复或前向修复。
4. **卸载不默认删数据**（仅卸载应用 / 保留文献库 / 全删需二次确认）。
5. **发布前门禁全绿** + 三平台安装冒烟。
6. **版本号语义化**，与 `app_meta.schema_baseline`、迁移版本一起记录。

## 发布检查清单

- [ ] 全部门禁绿
- [ ] `LICENSE` / `NOTICE` 已包含在产物中
- [ ] 迁移在空库与旧库上都验证过
- [ ] 签名与公证完成
- [ ] 更新元数据与公钥匹配
- [ ] 卸载三选项验证
- [ ] 备份/恢复演练一次

## 验证

```bash
cargo test --workspace
pnpm tauri build
# macOS 签名与公证
codesign -dv --verbose=4 target/release/bundle/macos/*.app
spctl -a -vv target/release/bundle/macos/*.app
```

## 禁止

- 私钥进仓库、进 `.env`、进安装包。
- 用未签名的包做自动更新源。
- 跳过健康检查直接标记发布成功。
