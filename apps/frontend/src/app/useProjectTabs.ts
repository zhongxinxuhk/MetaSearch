// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { useCallback, useEffect, useState } from 'react';
import { closeTab, fetchTabs, openTab, touchTab } from '@/services/workspace';
import { navigate, projectRoute } from '@/app/router';
import type { WorkspaceTab } from '@/types/workspace';

/**
 * 项目标签页管理。
 *
 * 标签页是**页面实例**：同一路由再次打开时复用已有标签页，
 * 切换项目时各自独立，互不影响（实施文档 4.3 / 4.4）。
 */
export function useProjectTabs(projectId: string | null, activePage: string | null) {
  const [tabs, setTabs] = useState<WorkspaceTab[]>([]);

  const reload = useCallback(async () => {
    if (!projectId) {
      setTabs([]);
      return;
    }
    try {
      setTabs(await fetchTabs(projectId));
    } catch {
      // 后端不可用（浏览器预览）时保持空列表，不阻塞界面。
      setTabs([]);
    }
  }, [projectId]);

  useEffect(() => {
    void reload();
  }, [reload]);

  // 当前页面对应的标签页被激活时刷新时间戳，保证「最近使用」顺序正确。
  useEffect(() => {
    if (!projectId || !activePage) {
      return;
    }
    const route = projectRoute(projectId, activePage);
    const current = tabs.find((tab) => tab.route === route);
    if (current) {
      void touchTab(current.tab_id).then(reload);
    }
  }, [activePage, projectId, tabs, reload]);

  /** 打开一个项目内页面（复用同路由标签页）。 */
  const open = useCallback(
    async (page: string, title: string) => {
      if (!projectId) {
        return;
      }
      const route = projectRoute(projectId, page);
      const now = new Date().toISOString().replace(/\.\d+Z$/, 'Z');
      try {
        await openTab({
          tab_id: '',
          project_id: projectId,
          type: page,
          title,
          route,
          resource_id: null,
          dirty: false,
          pinned: false,
          serialized_state: '{}',
          opened_at: now,
          last_active_at: now,
        });
      } catch {
        // 打不开也要能跳转：标签页持久化失败不该阻断导航。
      }
      navigate(route);
      await reload();
    },
    [projectId, reload],
  );

  /** 关闭标签页。 */
  const close = useCallback(
    async (tab: WorkspaceTab) => {
      try {
        await closeTab(tab.tab_id);
      } catch {
        // 忽略：关闭失败不应阻断界面。
      }
      await reload();
    },
    [reload],
  );

  return { tabs, open, close, reload };
}
