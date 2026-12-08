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
 * 项目 = 用户选定的一个本地目录。这里做四件事：列项目、选目录建项目、
 * 打开项目、从索引移除（**不删用户目录**）。
 */
export function LauncherPage() {
  const [projects, setProjects] = useState<ProjectDTO[]>([]);
  const [rootPath, setRootPath] = useState('');
  const [name, setName] = useState('');
  const [description, setDescription] = useState('');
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
      const project = await createProject(rootPath, name || '未命名项目', description);
      setName('');
      setDescription('');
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
      <section className="ms-card ms-launcher__hero">
        <div className="ms-card__header">
          <span className="ms-card__title">Scientific Computing Platform</span>
          <span className="ms-card__hint">选择或创建一个项目开始工作</span>
        </div>
        <p className="ms-launcher__lead">
          项目 = 一个本地目录。创建后会在目录内生成标准结构
          （<code>.scp/</code>、<code>literature/</code>、<code>datasets/</code> 等）
          与独立的项目数据库；不同项目之间数据互相隔离。
        </p>
      </section>

      <section className="ms-card">
        <div className="ms-card__header">
          <span className="ms-card__title">项目</span>
          <span className="ms-card__hint">{projects.length} 个</span>
        </div>

        {projects.length === 0 ? (
          <div className="ms-empty">
            <span className="ms-empty__title">还没有项目</span>
            <span className="ms-empty__desc">用下方表单选一个本地目录，创建第一个项目。</span>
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

      <section className="ms-card">
        <div className="ms-card__header">
          <span className="ms-card__title">新建项目</span>
          <span className="ms-card__hint">选一个空目录</span>
        </div>

        <div className="ms-form">
          <label className="ms-form__label ms-form__full">
            项目目录
            <div className="ms-form__row">
              <input
                className="ms-input"
                value={rootPath}
                placeholder="选择项目目录"
                onChange={(event) => {
                  setRootPath(event.target.value);
                }}
              />
              <button type="button" className="ms-button ms-button--ghost" onClick={pickDirectory}>
                浏览…
              </button>
            </div>
          </label>
          <label className="ms-form__label">
            项目名称
            <input
              className="ms-input"
              value={name}
              onChange={(event) => {
                setName(event.target.value);
              }}
            />
          </label>
          <label className="ms-form__label">
            项目描述
            <input
              className="ms-input"
              value={description}
              onChange={(event) => {
                setDescription(event.target.value);
              }}
            />
          </label>
          <div className="ms-form__actions">
            <button
              type="button"
              className="ms-button ms-button--primary"
              disabled={busy}
              onClick={() => {
                void create();
              }}
            >
              创建并进入
            </button>
          </div>
        </div>

        {message ? <div className="ms-message ms-selectable">{message}</div> : null}
      </section>
    </div>
  );
}
