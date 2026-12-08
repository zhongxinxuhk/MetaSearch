// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { call } from '@/services/backend';
import type { WorkspaceTab } from '@/types/workspace';

/** 标签页与工作区状态命令的唯一出口。 */

export async function fetchTabs(projectId: string): Promise<WorkspaceTab[]> {
  return call<WorkspaceTab[]>('workspace_tabs', { projectId });
}

export async function openTab(tab: WorkspaceTab): Promise<WorkspaceTab> {
  return call<WorkspaceTab>('workspace_tab_open', { tab });
}

export async function closeTab(tabId: string): Promise<void> {
  await call('workspace_tab_close', { tabId });
}

export async function touchTab(tabId: string): Promise<void> {
  await call('workspace_tab_touch', { tabId });
}

export async function fetchWorkspaceState(key: string): Promise<string | null> {
  return call<string | null>('workspace_state_get', { key });
}

export async function saveWorkspaceState(key: string, value: string): Promise<void> {
  await call('workspace_state_set', { key, value });
}
