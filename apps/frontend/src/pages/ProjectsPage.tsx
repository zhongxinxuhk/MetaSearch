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
  listProtocols,
  openProject,
  renameProject,
  saveProtocol,
} from '@/services/projects';
import type { Framework, ProjectDTO, ProtocolDTO } from '@/types/project';
import { PROJECT_STATUS_LABEL } from '@/types/project';
import './ProjectsPage.css';

/**
 * 项目中心。
 *
 * 项目 = 用户选定的一个本地目录。创建时会生成标准目录结构、
 * `project.json` 与项目库 `.scp/project.db`。
 */
export function ProjectsPage() {
  const [projects, setProjects] = useState<ProjectDTO[]>([]);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [protocols, setProtocols] = useState<ProtocolDTO[]>([]);
  const [rootPath, setRootPath] = useState<string>('');
  const [name, setName] = useState<string>('');
  const [description, setDescription] = useState<string>('');
  const [framework, setFramework] = useState<Framework>('PICO');
  const [population, setPopulation] = useState('');
  const [intervention, setIntervention] = useState('');
  const [exposure, setExposure] = useState('');
  const [comparator, setComparator] = useState('');
  const [outcome, setOutcome] = useState('');
  const [message, setMessage] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const reload = useCallback(async () => {
    try {
      const list = await fetchProjects();
      setProjects(list);
      setSelectedId((current) => current ?? list[0]?.id ?? null);
    } catch (error) {
      setMessage(error instanceof Error ? error.message : String(error));
    }
  }, []);

  useEffect(() => {
    void reload();
  }, [reload]);

  useEffect(() => {
    if (!selectedId) {
      setProtocols([]);
      return;
    }
    void listProtocols(selectedId)
      .then(setProtocols)
      .catch((error: unknown) => {
        setMessage(error instanceof Error ? error.message : String(error));
      });
  }, [selectedId, projects]);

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
      setSelectedId(project.id);
      await reload();
    } catch (error) {
      setMessage(error instanceof Error ? error.message : String(error));
    } finally {
      setBusy(false);
    }
  }

  async function withProject(action: (id: string) => Promise<unknown>) {
    if (!selectedId) {
      return;
    }
    setBusy(true);
    try {
      await action(selectedId);
      setMessage(null);
      await reload();
    } catch (error) {
      setMessage(error instanceof Error ? error.message : String(error));
    } finally {
      setBusy(false);
    }
  }

  async function addProtocol() {
    if (!selectedId) {
      return;
    }
    setBusy(true);
    try {
      await saveProtocol(selectedId, {
        framework,
        population,
        intervention,
        exposure,
        comparator,
        outcome,
      });
      setPopulation('');
      setIntervention('');
      setExposure('');
      setComparator('');
      setOutcome('');
      setMessage(null);
      await reload();
    } catch (error) {
      setMessage(error instanceof Error ? error.message : String(error));
    } finally {
      setBusy(false);
    }
  }

  const selected = projects.find((project) => project.id === selectedId);

  return (
    <>
      <section className="ms-card">
        <div className="ms-card__header">
          <span className="ms-card__title">新建项目</span>
          <span className="ms-card__hint">项目 = 一个本地目录</span>
        </div>

        <div className="ms-form">
          <label className="ms-form__label ms-form__full">
            项目目录
            <div className="ms-provider__form">
              <input
                className="ms-input"
                value={rootPath}
                placeholder="选择一个空目录或已有项目目录"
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
              创建项目
            </button>
          </div>
        </div>

        {message ? <div className="ms-message ms-selectable">{message}</div> : null}
      </section>

      <div className="ms-projects">
        <div className="ms-projects__list">
          {projects.length === 0 ? (
            <div className="ms-empty">
              <span className="ms-empty__title">还没有项目</span>
              <span className="ms-empty__desc">选一个本地目录，创建第一个项目。</span>
            </div>
          ) : (
            projects.map((project) => (
              <button
                type="button"
                className="ms-project-row"
                key={project.id}
                aria-current={project.id === selectedId}
                onClick={() => {
                  setSelectedId(project.id);
                }}
              >
                <span className="ms-project-row__title">{project.name}</span>
                <span className="ms-project-row__status">
                  {PROJECT_STATUS_LABEL[project.status] ?? project.status}
                </span>
              </button>
            ))
          )}
        </div>

        <section className="ms-card">
          {selected ? (
            <>
              <div className="ms-detail__title">
                <span className="ms-card__title">{selected.name}</span>
                <span className="ms-card__hint">
                  {PROJECT_STATUS_LABEL[selected.status] ?? selected.status}
                </span>
              </div>
              <div className="ms-card__hint ms-selectable" style={{ marginTop: 'var(--scp-gap-sm)' }}>
                目录：{selected.root_path}
              </div>
              <div className="ms-detail__actions" style={{ marginTop: 'var(--scp-gap-md)' }}>
                <button
                  type="button"
                  className="ms-button ms-button--primary"
                  disabled={busy}
                  onClick={() => {
                    void withProject(openProject);
                  }}
                >
                  打开
                </button>
                <button
                  type="button"
                  className="ms-button ms-button--ghost"
                  disabled={busy}
                  onClick={() => {
                    void withProject(closeProject);
                  }}
                >
                  关闭
                </button>
                <button
                  type="button"
                  className="ms-button ms-button--ghost"
                  disabled={busy}
                  onClick={() => {
                    const next = window.prompt('新的项目名称', selected.name);
                    if (next) {
                      void withProject(async (id) => {
                        await renameProject(id, next);
                      });
                    }
                  }}
                >
                  重命名
                </button>
                <button
                  type="button"
                  className="ms-button ms-button--ghost"
                  disabled={busy}
                  onClick={() => {
                    if (window.confirm('从列表移除该项目？用户目录不会被删除。')) {
                      void withProject(forgetProject);
                    }
                  }}
                >
                  从列表移除
                </button>
              </div>

              <div className="ms-protocol">
                <div className="ms-card__header">
                  <span className="ms-card__title">研究方案</span>
                  <span className="ms-card__hint">{protocols.length} 个版本</span>
                </div>

                {protocols.map((protocol) => (
                  <div className="ms-protocol__grid ms-selectable" key={protocol.id}>
                    <span className="ms-protocol__key">版本</span>
                    <span className="ms-protocol__value">
                      v{protocol.version} · {protocol.framework}
                    </span>
                    <span className="ms-protocol__key">人群 P</span>
                    <span className="ms-protocol__value">{protocol.population}</span>
                    {protocol.framework === 'PICO' ? (
                      <>
                        <span className="ms-protocol__key">干预 I</span>
                        <span className="ms-protocol__value">{protocol.intervention}</span>
                      </>
                    ) : (
                      <>
                        <span className="ms-protocol__key">暴露 E</span>
                        <span className="ms-protocol__value">{protocol.exposure}</span>
                      </>
                    )}
                    <span className="ms-protocol__key">对照 C</span>
                    <span className="ms-protocol__value">{protocol.comparator}</span>
                    <span className="ms-protocol__key">结局 O</span>
                    <span className="ms-protocol__value">{protocol.outcome}</span>
                  </div>
                ))}

                <div className="ms-form" style={{ marginTop: 'var(--scp-gap-md)' }}>
                  <label className="ms-form__label ms-form__full">
                    框架
                    <select
                      className="ms-input"
                      value={framework}
                      onChange={(event) => {
                        setFramework(event.target.value as Framework);
                      }}
                    >
                      <option value="PICO">PICO — 干预</option>
                      <option value="PECO">PECO — 暴露</option>
                    </select>
                  </label>
                  <label className="ms-form__label">
                    人群 P
                    <input
                      className="ms-input"
                      value={population}
                      onChange={(event) => {
                        setPopulation(event.target.value);
                      }}
                    />
                  </label>
                  {framework === 'PICO' ? (
                    <label className="ms-form__label">
                      干预 I
                      <input
                        className="ms-input"
                        value={intervention}
                        onChange={(event) => {
                          setIntervention(event.target.value);
                        }}
                      />
                    </label>
                  ) : (
                    <label className="ms-form__label">
                      暴露 E
                      <input
                        className="ms-input"
                        value={exposure}
                        onChange={(event) => {
                          setExposure(event.target.value);
                        }}
                      />
                    </label>
                  )}
                  <label className="ms-form__label">
                    对照 C
                    <input
                      className="ms-input"
                      value={comparator}
                      onChange={(event) => {
                        setComparator(event.target.value);
                      }}
                    />
                  </label>
                  <label className="ms-form__label">
                    结局 O
                    <input
                      className="ms-input"
                      value={outcome}
                      onChange={(event) => {
                        setOutcome(event.target.value);
                      }}
                    />
                  </label>
                  <div className="ms-form__actions">
                    <button
                      type="button"
                      className="ms-button ms-button--primary"
                      disabled={busy}
                      onClick={() => {
                        void addProtocol();
                      }}
                    >
                      保存研究方案
                    </button>
                  </div>
                </div>
              </div>
            </>
          ) : (
            <div className="ms-empty">
              <span className="ms-empty__title">选择一个项目</span>
              <span className="ms-empty__desc">左侧列表中选择项目后显示目录与研究方案。</span>
            </div>
          )}
        </section>
      </div>
    </>
  );
}
