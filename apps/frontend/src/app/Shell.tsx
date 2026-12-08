// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import type { ReactNode } from 'react';
import { Icon } from '@/components/Icon';
import type { HealthDTO } from '@/types/health';
import { findNavItem, type NavKey } from './nav';
import { Sidebar } from './Sidebar';
import { TaskTray } from './TaskTray';
import './Shell.css';

export type ThemeMode = 'light' | 'dark';

interface ShellProps {
  active: NavKey;
  version: string;
  health: HealthDTO | null;
  healthError: string | null;
  theme: ThemeMode;
  onSelect: (key: NavKey) => void;
  onToggleTheme: () => void;
  children: ReactNode;
}

/**
 * 应用外壳：左侧导航 + 顶栏 + 内容区。
 *
 * 只负责布局与全局状态展示，页面内容由 children 决定。
 * 页面切换在地基阶段用本地 state 完成；接入路由后此处改为 Outlet。
 */
export function Shell({
  active,
  version,
  health,
  healthError,
  theme,
  onSelect,
  onToggleTheme,
  children,
}: ShellProps) {
  const current = findNavItem(active);

  return (
    <div className="ms-shell">
      <Sidebar
        active={active}
        version={version}
        health={health}
        healthError={healthError}
        onSelect={onSelect}
      />

      <div className="ms-main">
        <header className="ms-topbar">
          <div className="ms-topbar__title">
            <span className="ms-topbar__heading">{current?.label ?? 'SCP'}</span>
            <span className="ms-topbar__subtitle">
              {current ? `计划里程碑 ${current.milestone}` : '桌面科研检索与元分析平台'}
            </span>
          </div>

          <div className="ms-topbar__spacer" />

          <div className="ms-topbar__actions">
            <button
              type="button"
              className="ms-icon-button"
              onClick={onToggleTheme}
              title={theme === 'light' ? '切换到深色' : '切换到浅色'}
              aria-label={theme === 'light' ? '切换到深色主题' : '切换到浅色主题'}
            >
              <Icon name={theme === 'light' ? 'moon' : 'sun'} />
            </button>
          </div>
        </header>

        <main className="ms-content">
          <div className="ms-content__inner">{children}</div>
        </main>

        <TaskTray />
      </div>
    </div>
  );
}
