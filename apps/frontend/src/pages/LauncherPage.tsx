// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { useCallback, useEffect, useState } from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import {
  closeProject,
  createProject,
  fetchProjects,
  forgetProject,
  openProject,
} from '@/services/projects';
import { navigate, projectRoute } from '@/app/router';
import type { ProjectDTO } from '@/types/project';
import { PROJECT_STATUS_LABEL } from '@/types/project';
import './LauncherPage.css';

/**
 * 项目启动器（应用级）。
 *
 * 项目 = 用户选定的一个本地目录，名字默认取目录名，用户不需要另外起名。
 * 布局：左上「新建项目」，右侧选路径；下面紧跟已有项目列表。
 */
export function LauncherPage() {
  const [projects, setProjects] = useState<ProjectDTO[]>([]);
  const [rootPath, setRootPath] = useState('');
  const [message, setMessage] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const reload = useCallback(async () => {
    try {
      setProjects(await fetchProjects());
    } catch (error) {
      setMessage(error instanceof Error ? error.message : String(error));
    }
  }, []);

  useEffect(() => {
    void reload();
  }, [reload]);

  async function pickDirectory() {
    try {
      const selected = await open({ directory: true, multiple: false });
      if (typeof selected === 'string') {
        setRootPath(selected);
      }
    } catch (error) {
      setMessage(error instanceof Error ? error.message : String(error));
    }
  }

  async function create() {
    if (!rootPath) {
      setMessage('请先选择项目目录');
      return;
    }
    setBusy(true);
    try {
      const project = await createProject(rootPath);
      setRootPath('');
      setMessage(null);
      await reload();
      navigate(projectRoute(project.id, 'overview'));
    } catch (error) {
      setMessage(error instanceof Error ? error.message : String(error));
    } finally {
      setBusy(false);
    }
  }

  async function enter(project: ProjectDTO) {
    setBusy(true);
    try {
      await openProject(project.id);
      setMessage(null);
      navigate(projectRoute(project.id, 'overview'));
    } catch (error) {
      setMessage(error instanceof Error ? error.message : String(error));
    } finally {
      setBusy(false);
    }
  }

  async function leave(project: ProjectDTO) {
    setBusy(true);
    try {
      await closeProject(project.id);
      await reload();
    } catch (error) {
      setMessage(error instanceof Error ? error.message : String(error));
    } finally {
      setBusy(false);
    }
  }

  async function forget(project: ProjectDTO) {
    if (!window.confirm(`从列表移除「${project.name}」？用户目录不会被删除。`)) {
      return;
    }
    setBusy(true);
    try {
      await forgetProject(project.id);
      setMessage(null);
      await reload();
    } catch (error) {
      setMessage(error instanceof Error ? error.message : String(error));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="ms-launcher">
      <section className="ms-launcher__new">
        <span className="ms-launcher__new-title">新建项目</span>
        <input
          className="ms-input ms-launcher__path-input"
          value={rootPath}
          placeholder="选择项目目录"
          aria-label="项目目录"
          onChange={(event) => {
            setRootPath(event.target.value);
          }}
        />
        <button type="button" className="ms-button ms-button--ghost" onClick={pickDirectory}>
          浏览…
        </button>
        <button
          type="button"
          className="ms-button ms-button--primary"
          disabled={busy || !rootPath}
          onClick={() => {
            void create();
          }}
        >
          创建并进入
        </button>
      </section>

      <section className="ms-launcher__projects">
        <div className="ms-launcher__projects-head">
          <span className="ms-card__title">已有项目</span>
          <span className="ms-card__hint">{projects.length} 个</span>
        </div>

        {projects.length === 0 ? (
          <div className="ms-empty">
            <span className="ms-empty__title">还没有项目</span>
            <span className="ms-empty__desc">选一个本地目录，创建第一个项目。</span>
          </div>
        ) : (
          <div className="ms-launcher__list">
            {projects.map((project) => (
              <div className="ms-launcher__item" key={project.id}>
                <button
                  type="button"
                  className="ms-launcher__name"
                  disabled={busy}
                  onClick={() => {
                    void enter(project);
                  }}
                >
                  {project.name}
                </button>
                <span className="ms-launcher__path" title={project.root_path}>
                  {project.root_path}
                </span>
                <span className="ms-launcher__status">
                  {PROJECT_STATUS_LABEL[project.status] ?? project.status}
                </span>
                <div className="ms-grid__actions">
                  <button
                    type="button"
                    className="ms-grid__link"
                    disabled={busy}
                    onClick={() => {
                      void leave(project);
                    }}
                  >
                    关闭
                  </button>
                  <button
                    type="button"
                    className="ms-grid__link ms-grid__link--danger"
                    disabled={busy}
                    onClick={() => {
                      void forget(project);
                    }}
                  >
                    移除
                  </button>
                </div>
              </div>
            ))}
          </div>
        )}
      </section>

      {message ? <div className="ms-message ms-selectable">{message}</div> : null}
    </div>
  );
}
