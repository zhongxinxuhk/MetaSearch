// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { createContext, useContext } from 'react';

/**
 * 项目内「打开页面」能力。
 *
 * 由 `ProjectShell` 提供：走这条路的页面切换会**先落标签页再跳转**，
 * 保证标签页与页面实例始终一致。
 */
export type OpenProjectPage = (page: string, title: string) => void;

const ProjectTabsContext = createContext<OpenProjectPage | null>(null);

/** 取得「打开项目内页面」能力；在项目工作区之外使用会抛错。 */
export function useOpenProjectPage(): OpenProjectPage {
  const open = useContext(ProjectTabsContext);
  if (!open) {
    throw new Error('useOpenProjectPage 必须在 ProjectShell 内使用');
  }
  return open;
}

export { ProjectTabsContext };
