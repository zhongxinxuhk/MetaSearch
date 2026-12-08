// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { useCallback, useEffect, useMemo, useState } from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import { Icon } from '@/components/Icon';
import {
  closeProject,
  createProject,
  fetchGitBranch,
  fetchProjects,
  forgetProject,
  openProject,
} from '@/services/projects';
import { navigate, projectRoute } from '@/app/router';
import type { ProjectDTO } from '@/types/project';
import { PROJECT_STATUS_LABEL } from '@/types/project';
import './LauncherPage.css';

/**
 * 项目启动器（应用级欢迎页）。
 *
 * 布局：左上工具条（新建 / 打开 / 克隆仓库 / 连接到远程）、搜索框、项目列表。
 * 未接入的动作置灰并标注原因，不给假入口。
 */
export function LauncherPage() {
  const [projects, setProjects] = useState<ProjectDTO[]>([]);
  const [branches, setBranches] = useState<Record<string, string>>({});
  const [keyword, setKeyword] = useState('');
  const [message, setMessage] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const reload = useCallback(async () => {
    try {
      const list = await fetchProjects();
      setProjects(list);
      const loaded = await Promise.all(
        list.map(async (project) => ({
          projectId: project.id,
          branch: (await fetchGitBranch(project.id).catch(() => null)) ?? '',
        })),
      );
      setBranches(
        Object.fromEntries(
          loaded.filter((item) => item.branch).map((item) => [item.projectId, item.branch]),
        ),
      );
    } catch (error) {
      setMessage(error instanceof Error ? error.message : String(error));
    }
  }, []);

  useEffect(() => {
    void reload();
  }, [reload]);

  const visible = useMemo(() => {
    const key = keyword.trim().toLowerCase();
    if (!key) {
      return projects;
    }
    return projects.filter(
      (project) =>
        project.name.toLowerCase().includes(key) ||
        project.root_path.toLowerCase().includes(key),
    );
  }, [keyword, projects]);

  async function pickDirectory() {
    try {
      const selected = await open({ directory: true, multiple: false });
      if (typeof selected === 'string') {
        setMessage(null);
        await createProject(selected);
        await reload();
      }
    } catch (error) {
      setMessage(error instanceof Error ? error.message : String(error));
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
      <div className="ms-launcher__toolbar">
        <button
          type="button"
          className="ms-button ms-button--ghost"
          disabled={busy}
          onClick={() => {
            void pickDirectory();
          }}
        >
          <Icon name="plus" size={14} />
          新建项目
        </button>
        <button
          type="button"
          className="ms-button ms-button--ghost"
          disabled={busy}
          title="选择已有目录并纳入项目"
          onClick={() => {
            void pickDirectory();
          }}
        >
          <Icon name="folder" size={14} />
          打开
        </button>
        <button type="button" className="ms-button ms-button--ghost" disabled title="Git 克隆尚未接入">
          <Icon name="branch" size={14} />
          克隆仓库
        </button>
        <button
          type="button"
          className="ms-button ms-button--ghost"
          disabled
          title="远程开发环境尚未接入"
        >
          <Icon name="remote" size={14} />
          连接到远程
        </button>
      </div>

      <div className="ms-launcher__search">
        <Icon name="search" size={14} />
        <input
          value={keyword}
          placeholder="搜索项目"
          aria-label="搜索项目"
          onChange={(event) => {
            setKeyword(event.target.value);
          }}
        />
      </div>

      {visible.length === 0 ? (
        <div className="ms-empty">
          <span className="ms-empty__title">
            {projects.length === 0 ? '还没有项目' : '没有匹配的项目'}
          </span>
          <span className="ms-empty__desc">
            {projects.length === 0
              ? '用「新建项目」选择一个本地目录，项目名默认取目录名。'
              : '换个关键词试试。'}
          </span>
        </div>
      ) : (
        <div className="ms-launcher__list">
          {visible.map((project) => (
            <div className="ms-launcher__item" key={project.id}>
              <button
                type="button"
                className="ms-launcher__item-main"
                disabled={busy}
                onClick={() => {
                  void enter(project);
                }}
              >
                <span className="ms-launcher__mark" aria-hidden="true">
                  {monogram(project.name)}
                </span>
                <span className="ms-launcher__meta">
                  <span className="ms-launcher__name">{project.name}</span>
                  <span className="ms-launcher__path" title={project.root_path}>
                    {project.root_path}
                  </span>
                  {branches[project.id] ? (
                    <span className="ms-launcher__branch">
                      <Icon name="branch" size={12} />
                      {branches[project.id]}
                    </span>
                  ) : null}
                </span>
              </button>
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

      {message ? <div className="ms-message ms-selectable">{message}</div> : null}
    </div>
  );
}

/** 用项目名首字母生成标识块（RustRover 风格的彩色方块）。 */
function monogram(name: string): string {
  const parts = name.split(/[\s\-_]+/).filter(Boolean);
  const first = parts[0]?.charAt(0) ?? '';
  const second = parts[1]?.charAt(0) ?? '';
  if (first && second) {
    return (first + second).toUpperCase();
  }
  return (first + name.slice(1, 2)).toUpperCase() || 'SC';
}
