// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

/**
 * 线性图标集。
 *
 * 用内联 SVG 而不是图标库：地基阶段只有 12 个图标，引一个库不划算；
 * 后续如果图标数量上来，再评估替换（需 ADR）。
 * 统一 20x20 视框、1.5 描边、圆头圆角，视觉重量与 13px 正文匹配。
 */

export type IconName =
  | 'workbench'
  | 'project'
  | 'search'
  | 'library'
  | 'fulltext'
  | 'extract'
  | 'analysis'
  | 'chart'
  | 'dataset'
  | 'plugin'
  | 'task'
  | 'settings'
  | 'sun'
  | 'moon'
  | 'chevron-right'
  | 'branch'
  | 'folder'
  | 'plus'
  | 'remote'
  | 'docs';

const PATHS: Record<IconName, string> = {
  // 工作台：四宫格
  workbench: 'M3 3h6v6H3zM11 3h6v6h-6zM3 11h6v6H3zM11 11h6v6h-6z',
  // 研究项目：文件夹
  project: 'M3 6.5A1.5 1.5 0 0 1 4.5 5h3.2l1.6 2H15.5A1.5 1.5 0 0 1 17 8.5v6A1.5 1.5 0 0 1 15.5 16h-11A1.5 1.5 0 0 1 3 14.5z',
  // 检索：放大镜
  search: 'M9 15A6 6 0 1 0 9 3a6 6 0 0 0 0 12zM13.5 13.5 17 17',
  // 文献库：书本
  library: 'M4 4h5v12H4zM11 4h5v12h-5zM4 7h5M11 7h5',
  // 全文：文档
  fulltext: 'M6 3h5l3 3v11H6zM11 3v3h3M8 10h4M8 13h4',
  // 提取：表格
  extract: 'M3 5h14v10H3zM3 9h14M9 9v6',
  // 统计：折线柱
  analysis: 'M4 16V9M8 16V5M12 16v-5M16 16V7',
  // 图表：饼图与柱
  chart: 'M10 3a7 7 0 1 0 7 7h-7zM12 3.2A7 7 0 0 1 16.8 8H12z',
  // 数据集：数据库柱体
  dataset: 'M4 6c0-1.7 2.7-3 6-3s6 1.3 6 3-2.7 3-6 3-6-1.3-6-3zM4 6v4c0 1.7 2.7 3 6 3s6-1.3 6-3V6M4 10v4c0 1.7 2.7 3 6 3s6-1.3 6-3v-4',
  // 插件：拼图块
  plugin: 'M4 4h5v3a1.5 1.5 0 1 0 3 0V4h4v5h-3a1.5 1.5 0 1 0 0 3h3v4h-5v-3a1.5 1.5 0 1 0-3 0v3H4z',
  // 任务：清单
  task: 'M4 5h9M4 10h9M4 15h6M16 5.5l1.2 1.2L19 4.8',
  // 设置：滑杆
  settings: 'M4 6h10M16 6h0M4 14h4M10 14h6M14 6a1.6 1.6 0 1 1-3.2 0A1.6 1.6 0 0 1 14 6zM10 14a1.6 1.6 0 1 1-3.2 0A1.6 1.6 0 0 1 10 14z',
  sun: 'M10 13.5A3.5 3.5 0 1 0 10 6.5a3.5 3.5 0 0 0 0 7zM10 2v1.6M10 16.4V18M2 10h1.6M16.4 10H18M4.6 4.6l1.1 1.1M14.3 14.3l1.1 1.1M15.4 4.6l-1.1 1.1M5.7 14.3l-1.1 1.1',
  moon: 'M15.5 12.5A6 6 0 0 1 7.5 4.5a6 6 0 1 0 8 8z',
  'chevron-right': 'M8 5l5 5-5 5',
  // 分支：git 分支
  branch: 'M6 4v8a2.5 2.5 0 0 0 2.5 2.5H13M6 6.5a1.5 1.5 0 1 0 0-3 1.5 1.5 0 0 0 0 3zM13 12a1.5 1.5 0 1 0 0-3 1.5 1.5 0 0 0 0 3z',
  // 目录：打开目录
  folder: 'M3 6.5A1.5 1.5 0 0 1 4.5 5h3.2l1.6 2H15.5A1.5 1.5 0 0 1 17 8.5v6A1.5 1.5 0 0 1 15.5 16h-11A1.5 1.5 0 0 1 3 14.5z',
  // 加号
  plus: 'M10 4v12M4 10h12',
  // 远程：信号
  remote: 'M4 15a6 6 0 0 1 12 0M7 15a3 3 0 0 1 6 0M10 15.5v.5',
  // 文档：书签
  docs: 'M5 3h10v14l-5-3-5 3z',
};

interface IconProps {
  name: IconName;
  size?: number;
  className?: string;
}

export function Icon({ name, size = 18, className }: IconProps) {
  return (
    <svg
      className={className}
      width={size}
      height={size}
      viewBox="0 0 20 20"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.5}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      focusable="false"
    >
      <path d={PATHS[name]} />
    </svg>
  );
}
