// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { invoke, isTauri } from '@tauri-apps/api/core';
import type { HealthDTO } from '@/types/health';

/**
 * 桌面命令的唯一出口。
 *
 * 约束（AGENTS.md 5.2 D-03）：组件与 hooks 不得直接 `invoke`，
 * 一律经本目录封装，方便统一处理错误、超时与 trace_id 上报。
 */

/** 内核是否在当前环境可用（浏览器里跑 Vite 时为 false）。 */
export function hasBackend(): boolean {
  return isTauri();
}

/** 拉取健康检查结果。 */
export async function fetchHealth(): Promise<HealthDTO> {
  return invoke<HealthDTO>('system_health');
}

/**
 * 把后端错误转成可展示的文案。
 *
 * Rust 侧返回 `AppErrorDTO { code, message, trace_id }`（接入后），
 * 现在返回的是字符串，这里做一层归一，避免 UI 各处自己判断类型。
 */
export function toErrorMessage(error: unknown): string {
  if (typeof error === 'string') {
    return error;
  }
  if (error instanceof Error) {
    return error.message;
  }
  return '未知错误';
}
