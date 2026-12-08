// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { TaskDTO, TaskEventDTO } from '@/types/task';

/**
 * 任务命令与事件的唯一出口。
 *
 * 断线补齐策略：事件只作为"刷新触发器"，真实状态一律从 `task_list` 取回。
 * 这样即使广播通道 `Lagged`，界面也不会显示过时状态。
 */

export const TASK_EVENT_CHANNEL = 'task-event';

export async function fetchTasks(): Promise<TaskDTO[]> {
  return invoke<TaskDTO[]>('task_list');
}

export async function fetchTask(taskId: string): Promise<TaskDTO | null> {
  return invoke<TaskDTO | null>('task_get', { taskId });
}

export async function cancelTask(taskId: string): Promise<void> {
  await invoke('task_cancel', { taskId });
}

export async function subscribeTaskEvents(
  onEvent: (event: TaskEventDTO) => void,
): Promise<UnlistenFn> {
  return listen<TaskEventDTO>(TASK_EVENT_CHANNEL, ({ payload }) => {
    onEvent(payload);
  });
}
