// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

/**
 * 极简 hash 路由。
 *
 * 路由只负责**定位资源**，标签页负责保存页面实例与工作状态——两者不混为一个状态对象
 * （实施文档第 5 节末）。
 *
 * 路由形态：
 * - 应用级：`/`、`/projects`、`/settings`
 * - 项目级：`/p/:projectId/:page`（可选 `/:resourceId`）
 */

export interface Route {
  /** 完整路径（不含 `#`）。 */
  path: string;
  /** 路径分段。 */
  segments: string[];
  /** 项目标识（项目级路由才有）。 */
  projectId: string | null;
  /** 项目内页面标识。 */
  page: string | null;
  /** 资源标识（如文献 id、分析 id）。 */
  resourceId: string | null;
  /** 是否是项目级路由。 */
  isProject: boolean;
}

/** 解析 hash（不含 `#`）为路由。 */
export function parseRoute(hash: string): Route {
  const path = hash.replace(/^#/, '').replace(/^\/+/, '');
  const segments = path.split('/').filter((part) => part.length > 0);
  const empty: Route = {
    path,
    segments,
    projectId: null,
    page: null,
    resourceId: null,
    isProject: false,
  };

  if (segments[0] === 'p' && segments[1]) {
    return {
      ...empty,
      projectId: segments[1],
      page: segments[2] ?? null,
      resourceId: segments[3] ?? null,
      isProject: true,
    };
  }

  return { ...empty, page: segments[0] ?? null };
}

/** 项目内页面路由。 */
export function projectRoute(projectId: string, page: string, resourceId?: string): string {
  const base = `/p/${projectId}/${page}`;
  return resourceId ? `${base}/${resourceId}` : base;
}

/** 跳转到指定路径。 */
export function navigate(path: string): void {
  window.location.hash = path.startsWith('/') ? path : `/${path}`;
}
