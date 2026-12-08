// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { useEffect, useState } from 'react';
import { Shell, type ThemeMode } from '@/app/Shell';
import type { NavKey } from '@/app/nav';
import { findNavItem } from '@/app/nav';
import { WorkbenchPage } from '@/pages/WorkbenchPage';
import { SettingsPage } from '@/pages/SettingsPage';
import { ProjectsPage } from '@/pages/ProjectsPage';
import { StudyPage } from '@/pages/StudyPage';
import { fetchHealth, hasBackend, toErrorMessage } from '@/services/system';
import type { HealthDTO } from '@/types/health';

/** 地基版本号；接入构建注入后由 `@tauri-apps/api/app` 提供真实版本。 */
const FALLBACK_VERSION = '0.1.0';

export function App() {
  const [active, setActive] = useState<NavKey>('workbench');
  const [theme, setTheme] = useState<ThemeMode>('light');
  const [health, setHealth] = useState<HealthDTO | null>(null);
  const [healthError, setHealthError] = useState<string | null>(null);

  // 主题写到根元素上，CSS 变量按 [data-theme] 覆盖，组件不感知主题。
  useEffect(() => {
    document.documentElement.dataset.theme = theme;
  }, [theme]);

  // 启动即自检：内核没起来要让用户立刻看见，而不是等到点功能才报错。
  useEffect(() => {
    let cancelled = false;

    async function load() {
      if (!hasBackend()) {
        if (!cancelled) {
          setHealthError('当前运行在浏览器预览中，未连接桌面内核。请用 pnpm tauri dev 启动。');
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

  const version = health?.app_version ?? FALLBACK_VERSION;

  return (
    <Shell
      active={active}
      version={version}
      health={health}
      healthError={healthError}
      theme={theme}
      onSelect={setActive}
      onToggleTheme={() => {
        setTheme((current) => (current === 'light' ? 'dark' : 'light'));
      }}
    >
      {active === 'workbench' ? (
        <WorkbenchPage health={health} healthError={healthError} onNavigate={setActive} />
      ) : active === 'study' ? (
        <StudyPage />
      ) : active === 'project' ? (
        <ProjectsPage />
      ) : active === 'settings' ? (
        <SettingsPage />
      ) : (
        <PlaceholderPage navKey={active} />
      )}
    </Shell>
  );
}

/** 未落地模块的统一占位。写明计划里程碑，不做假的"正在加载"。 */
function PlaceholderPage({ navKey }: { navKey: NavKey }) {
  const item = findNavItem(navKey);
  return (
    <section className="ms-card">
      <div className="ms-empty">
        <span className="ms-empty__title">{item?.label ?? '该模块'}尚未接入</span>
        <span className="ms-empty__desc">
          计划在 {item?.milestone ?? '后续里程碑'} 交付。功能范围见
          docs/SCP_功能清单.md，开发顺序遵循依赖关系，不做跳步。
        </span>
      </div>
    </section>
  );
}
