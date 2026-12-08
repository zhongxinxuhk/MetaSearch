// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

/**
 * Tauri CLI 转发器。
 *
 * 背景：Tauri CLI 要求显式子命令，直接 `pnpm run tauri` 会打印帮助并以退出码 2 结束。
 * 对日常开发这很反直觉——用户想的是"启动应用"。这里补一层薄转发：
 *
 *   pnpm run tauri          →  tauri dev
 *   pnpm tauri dev          →  tauri dev
 *   pnpm tauri build        →  tauri build
 *   pnpm tauri info         →  tauri info
 *
 * 不做任何业务逻辑，只处理"无参数时补 dev"这一件事。
 */

import { spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { platform } from 'node:os';

const forwarded = process.argv.slice(2);
const command = forwarded.length > 0 ? forwarded : ['dev'];

// 实测：macOS 上只有 Command Line Tools 时 `tauri dev` 可正常启动，
// 但打包（`tauri build`）通常需要完整 Xcode。因此只对 build 提示，
// 不干扰日常开发启动。
if (
  platform() === 'darwin' &&
  command[0] === 'build' &&
  !existsSync('/Applications/Xcode.app') &&
  !existsSync('/Applications/Xcode-beta.app')
) {
  console.warn('[提示] 未检测到 /Applications/Xcode.app。macOS 打包通常需要完整 Xcode。');
}

const result = spawnSync('pnpm', ['--filter', '@scp/desktop', 'tauri', ...command], {
  stdio: 'inherit',
});

if (result.error) {
  console.error(result.error);
  process.exit(1);
}

process.exit(result.status ?? 1);
