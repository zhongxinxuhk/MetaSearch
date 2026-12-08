// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { invoke as tauriInvoke, isTauri } from '@tauri-apps/api/core';

/**
 * 后端调用的统一入口。
 *
 * 浏览器预览（没有 Tauri 运行时）时 `invoke` 是 undefined，直接调用会抛
 * "Cannot read properties of undefined"，对使用者毫无意义。这里先探测环境，
 * 给出可读的提示。
 */

/** 内核是否在当前环境可用（浏览器里跑 Vite 时为 false）。 */
export function hasBackend(): boolean {
  return isTauri();
}

/** 未连接内核时的统一提示。 */
export const NO_BACKEND_MESSAGE = '当前运行在浏览器预览中，未连接桌面内核。请用 pnpm run tauri 启动。';

/** 调用桌面命令；环境不满足时给出可读错误。 */
export async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (!hasBackend()) {
    throw new Error(NO_BACKEND_MESSAGE);
  }
  return tauriInvoke<T>(command, args);
}
