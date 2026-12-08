// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import type { IconName } from '@/components/Icon';

/**
 * 主导航定义。
 *
 * 与架构文档第 2 节「建议主导航」一一对应，顺序即信息架构：
 * 研究（做什么） → 资料（有什么） → 分析（得什么） → 系统（怎么管）。
 *
 * `milestone` 是给开发看的，不展示给用户；模块未落地时用来解释"为什么点不动"。
 */

export type NavKey =
  | 'workbench'
  | 'project'
  | 'search'
  | 'study'
  | 'library'
  | 'fulltext'
  | 'extract'
  | 'analysis'
  | 'chart'
  | 'dataset'
  | 'plugin'
  | 'task'
  | 'settings';

export interface NavItem {
  key: NavKey;
  label: string;
  icon: IconName;
  /** 计划交付里程碑；用于占位提示。 */
  milestone: string;
}

export interface NavGroup {
  title: string;
  items: NavItem[];
}

export const NAV_GROUPS: NavGroup[] = [
  {
    title: '研究',
    items: [
      { key: 'workbench', label: '工作台', icon: 'workbench', milestone: 'M1' },
      { key: 'project', label: '研究项目', icon: 'project', milestone: 'M1' },
      { key: 'search', label: '检索中心', icon: 'search', milestone: 'M1' },
      { key: 'study', label: '研究数据表', icon: 'extract', milestone: 'M1' },
    ],
  },
  {
    title: '资料',
    items: [
      { key: 'library', label: '文献库', icon: 'library', milestone: 'M2' },
      { key: 'fulltext', label: '全文中心', icon: 'fulltext', milestone: 'M2' },
      { key: 'extract', label: '数据提取', icon: 'extract', milestone: 'M3' },
    ],
  },
  {
    title: '分析',
    items: [
      { key: 'analysis', label: '统计分析', icon: 'analysis', milestone: 'M4' },
      { key: 'chart', label: '图表中心', icon: 'chart', milestone: 'M5' },
      { key: 'dataset', label: '数据集与数据源', icon: 'dataset', milestone: 'M6' },
    ],
  },
  {
    title: '系统',
    items: [
      { key: 'plugin', label: '插件中心', icon: 'plugin', milestone: 'P2' },
      { key: 'task', label: '任务中心', icon: 'task', milestone: 'M1' },
      { key: 'settings', label: '设置与更新', icon: 'settings', milestone: 'M7' },
    ],
  },
];

/** 按 key 找导航项，用于标题与面包屑。 */
export function findNavItem(key: NavKey): NavItem | undefined {
  for (const group of NAV_GROUPS) {
    const hit = group.items.find((item) => item.key === key);
    if (hit) {
      return hit;
    }
  }
  return undefined;
}
