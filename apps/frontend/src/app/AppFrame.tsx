// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { useEffect, useState } from 'react';
import { SideRail, type RailItem } from '@/app/SideRail';
import { fetchHealth, hasBackend, toErrorMessage } from '@/services/system';
import type { HealthDTO } from '@/types/health';
import './AppFrame.css';

export type ThemeMode = 'light' | 'dark';

/** 应用级导航。未接入的模块置灰，不给假入口。 */
const APP_NAV: readonly RailItem[] = [
  { key: 'projects', label: '项目', icon: 'project' },
  { key: 'sources', label: '数据源', icon: 'dataset', disabled: true },
  { key: 'algorithms', label: '算法', icon: 'analysis', disabled: true },
  { key: 'plugins', label: '插件', icon: 'plugin', disabled: true },
  { key: 'docs', label: '文档', icon: 'docs', disabled: true },
];

interface AppFrameProps {
  theme: ThemeMode;
  activeKey: string;
  version: string;
  onToggleTheme: () => void;
  onSelectNav: (key: string) => void;
  children: React.ReactNode;
}

/** 应用级外壳：顶栏 + 内容区。应用级只有 Launcher 与设置。 */
export function AppFrame({
  theme,
  activeKey,
  version,
  onToggleTheme,
  onSelectNav,
  children,
}: AppFrameProps) {
  const [health, setHealth] = useState<HealthDTO | null>(null);
  const [healthError, setHealthError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;

    async function load() {
      if (!hasBackend()) {
        if (!cancelled) {
          setHealthError('当前运行在浏览器预览中，未连接桌面内核。请用 pnpm run tauri 启动。');
        }
        return;
      }
      try {
        const result = await fetchHealth();
        if (!cancelled) {
          setHealth(result);
          setHealthError(null);
        }
      } catch (error) {
        if (!cancelled) {
          setHealthError(toErrorMessage(error));
        }
      }
    }

    void load();
    return () => {
      cancelled = true;
    };
  }, []);

  return (
    <div className="ms-frame">
      <SideRail
        items={APP_NAV}
        activeKey={activeKey}
        version={version}
        theme={theme}
        onSelect={onSelectNav}
        onToggleTheme={onToggleTheme}
      />
      <div className="ms-frame__main">
        <header className="ms-frame__top">
          <span className="ms-frame__health" data-state={health?.overall ?? (healthError ? 'ERR' : '—')}>
            {healthError ? '内核未连接' : `内核 ${health?.overall ?? '检查中'}`}
          </span>
        </header>
        <main className="ms-frame__body">{children}</main>
      </div>
    </div>
  );
}
