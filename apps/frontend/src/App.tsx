// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { useCallback, useEffect, useState } from 'react';
import { AppFrame, type ThemeMode } from '@/app/AppFrame';
import { findProjectPage } from '@/app/projectPages';
import { navigate, parseRoute, type Route } from '@/app/router';
import { ProjectShell } from '@/app/ProjectShell';
import { LauncherPage } from '@/pages/LauncherPage';
import { PlaceholderPage } from '@/pages/PlaceholderPage';
import { ProjectOverviewPage } from '@/pages/ProjectOverviewPage';
import { ProjectSettingsPage } from '@/pages/ProjectSettingsPage';
import { SettingsPage } from '@/pages/SettingsPage';
import { StudyPage } from '@/pages/StudyPage';
import { fetchProjects } from '@/services/projects';
import { fetchHealth } from '@/services/system';
import type { ProjectDTO } from '@/types/project';

/**
 * 应用入口：**以项目为导向**。
 *
 * - 应用级只有 Launcher（项目列表）与设置；
 * - 项目级才有工作区，路由形如 `/p/:projectId/:page`；
 * - 路由负责定位资源，标签页负责保存页面实例（实施文档第 5 节）。
 */
export function App() {
  const [route, setRoute] = useState<Route>(() => parseRoute(window.location.hash));
  // 默认深色：长时间科研工作更省眼，且更贴近专业工具的观感
  const [theme, setTheme] = useState<ThemeMode>('dark');
  const [projects, setProjects] = useState<ProjectDTO[]>([]);
  const [version, setVersion] = useState('0.1.0');

  // 主题写到根元素上，CSS 变量按 [data-theme] 覆盖，组件不感知主题。
  useEffect(() => {
    document.documentElement.dataset.theme = theme;
  }, [theme]);

  useEffect(() => {
    const onHashChange = () => {
      setRoute(parseRoute(window.location.hash));
    };
    window.addEventListener('hashchange', onHashChange);
    if (!window.location.hash) {
      navigate('/projects');
    }
    return () => {
      window.removeEventListener('hashchange', onHashChange);
    };
  }, []);

  const reloadProjects = useCallback(async () => {
    try {
      setProjects(await fetchProjects());
    } catch {
      setProjects([]);
    }
  }, []);

  useEffect(() => {
    void reloadProjects();
  }, [reloadProjects, route.projectId]);

  // 版本号取自内核健康检查；取不到时用构建期默认值。
  useEffect(() => {
    let cancelled = false;
    void fetchHealth()
      .then((result) => {
        if (!cancelled) {
          setVersion(result.app_version);
        }
      })
      .catch(() => {
        // 浏览器预览下没有内核，保留默认版本号。
      });
    return () => {
      cancelled = true;
    };
  }, []);

  const appNavKey = route.page === 'settings' ? 'settings' : 'projects';

  const selectNav = useCallback(
    (key: string) => {
      if (key === 'settings') {
        navigate('/settings');
        return;
      }
      if (key === 'projects') {
        navigate('/projects');
      }
    },
    [],
  );

  const project = route.projectId
    ? projects.find((item) => item.id === route.projectId)
    : undefined;

  if (route.isProject) {
    if (!project) {
      return (
        <AppFrame
          theme={theme}
          activeKey={appNavKey}
          version={version}
          onToggleTheme={toggleTheme}
          onSelectNav={selectNav}
        >
          <section className="ms-card">
            <div className="ms-empty">
              <span className="ms-empty__title">项目不可用</span>
              <span className="ms-empty__desc">
                项目可能已被移除，或目录不在了。回到项目列表重新选择。
              </span>
            </div>
            <button
              type="button"
              className="ms-button ms-button--primary"
              onClick={() => {
                navigate('/projects');
              }}
            >
              返回项目列表
            </button>
          </section>
        </AppFrame>
      );
    }

    return (
      <ProjectShell project={project} activePage={route.page}>
        {renderProjectPage(route.page, project)}
      </ProjectShell>
    );
  }

  return (
    <AppFrame
      theme={theme}
      activeKey={appNavKey}
      version={version}
      onToggleTheme={toggleTheme}
      onSelectNav={selectNav}
    >
      {route.page === 'settings' ? <SettingsPage /> : <LauncherPage />}
    </AppFrame>
  );

  function toggleTheme() {
    setTheme((current) => (current === 'light' ? 'dark' : 'light'));
  }
}

function renderProjectPage(page: string | null, project: ProjectDTO) {
  switch (page) {
    case 'overview':
      return <ProjectOverviewPage project={project} />;
    case 'data':
      return <StudyPage projectId={project.id} />;
    case 'settings':
      return <ProjectSettingsPage project={project} />;
    default: {
      const definition = findProjectPage(page);
      return (
        <PlaceholderPage
          title={definition?.label ?? '该模块'}
          milestone={definition?.milestone ?? '后续里程碑'}
        />
      );
    }
  }
}
