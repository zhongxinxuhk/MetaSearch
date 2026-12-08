// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import type { ReactNode } from 'react';
import { Icon } from '@/components/Icon';
import { PROJECT_PAGES } from '@/app/projectPages';
import { TaskTray } from '@/app/TaskTray';
import { ProjectTabsContext } from '@/app/projectTabsContext';
import { useProjectTabs } from '@/app/useProjectTabs';
import { navigate } from '@/app/router';
import type { ProjectDTO } from '@/types/project';
import { PROJECT_STATUS_LABEL } from '@/types/project';
import './ProjectShell.css';

interface ProjectShellProps {
  project: ProjectDTO;
  activePage: string | null;
  children: ReactNode;
}

/**
 * 项目工作区外壳。
 *
 * 项目级界面只有这里才有：左侧是项目内导航，顶部是**标签页**（页面实例），
 * 与应用级 Launcher 分离。切换项目时标签页各自独立（实施文档 4.3）。
 */
export function ProjectShell({ project, activePage, children }: ProjectShellProps) {
  const { tabs, open, close } = useProjectTabs(project.id, activePage);

  return (
    <ProjectTabsContext.Provider value={open}>
      <div className="ms-project">
      <header className="ms-project__top">
        <button
          type="button"
          className="ms-project__back"
          onClick={() => {
            navigate('/projects');
          }}
        >
          <Icon name="chevron-right" size={14} />
          所有项目
        </button>
        <span className="ms-project__name">{project.name}</span>
        <span className="ms-project__status">
          {PROJECT_STATUS_LABEL[project.status] ?? project.status}
        </span>
        <span className="ms-project__path" title={project.root_path}>
          {project.root_path}
        </span>
      </header>

      <div className="ms-project__body">
        <nav className="ms-project__nav">
          {PROJECT_PAGES.map((page) => (
            <button
              key={page.key}
              type="button"
              className="ms-project__nav-item"
              aria-current={page.key === activePage}
              disabled={!page.ready}
              onClick={() => {
                void open(page.key, page.label);
              }}
            >
              <Icon name={page.icon} size={15} />
              {page.label}
              {page.ready ? null : <span className="ms-project__nav-tag">{page.milestone}</span>}
            </button>
          ))}
        </nav>

        <div className="ms-project__main">
          <div className="ms-project__tabs" role="tablist">
            {tabs.map((tab) => (
              <span
                key={tab.tab_id}
                className="ms-project__tab"
                role="tab"
                aria-selected={tab.route === `#${window.location.hash.slice(1)}`}
              >
                <button
                  type="button"
                  className="ms-project__tab-title"
                  onClick={() => {
                    navigate(tab.route);
                  }}
                >
                  {tab.title}
                </button>
                <button
                  type="button"
                  className="ms-project__tab-close"
                  aria-label={`关闭 ${tab.title}`}
                  onClick={() => {
                    void close(tab);
                  }}
                >
                  ×
                </button>
              </span>
            ))}
          </div>

          <div className="ms-project__content">{children}</div>
        </div>
      </div>

        <TaskTray />
      </div>
    </ProjectTabsContext.Provider>
  );
}
