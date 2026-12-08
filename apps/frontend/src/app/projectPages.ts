// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import type { IconName } from '@/components/Icon';

/**
 * 项目级页面注册表。
 *
 * 对应实施文档 5.2 的 `/p/:projectId/...` 路由表；只登记已接入的页面，
 * 未接入的模块不放假入口。
 */
export interface ProjectPage {
  /** 路由片段。 */
  key: string;
  /** 显示名。 */
  label: string;
  /** 图标。 */
  icon: IconName;
  /** 计划交付里程碑（未落地时提示用）。 */
  milestone: string;
  /** 是否已接入。 */
  ready: boolean;
}

export const PROJECT_PAGES: readonly ProjectPage[] = [
  { key: 'overview', label: '概览', icon: 'workbench', milestone: 'M1', ready: true },
  { key: 'search', label: '检索', icon: 'search', milestone: 'M1', ready: false },
  { key: 'literature', label: '文献库', icon: 'library', milestone: 'M2', ready: false },
  { key: 'extraction', label: '数据提取', icon: 'extract', milestone: 'M3', ready: false },
  { key: 'data', label: '研究数据表', icon: 'dataset', milestone: 'M1', ready: true },
  { key: 'analysis', label: '统计分析', icon: 'analysis', milestone: 'M4', ready: false },
  { key: 'figures', label: '图表', icon: 'chart', milestone: 'M5', ready: false },
  { key: 'reports', label: '报告', icon: 'settings', milestone: 'M5', ready: false },
  { key: 'settings', label: '项目设置', icon: 'settings', milestone: 'M1', ready: true },
];

/** 按路由片段查页面。 */
export function findProjectPage(key: string | null): ProjectPage | undefined {
  if (!key) {
    return undefined;
  }
  return PROJECT_PAGES.find((page) => page.key === key);
}
