// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { useCallback, useEffect, useState } from 'react';
import { listProtocols, saveProtocol } from '@/services/projects';
import type { Framework, ProtocolDTO, ProjectDTO } from '@/types/project';
import './ProjectSettingsPage.css';

interface ProjectSettingsPageProps {
  project: ProjectDTO;
}

/** 项目设置：项目身份、目录结构与研究方案（PICO/PECO）。 */
export function ProjectSettingsPage({ project }: ProjectSettingsPageProps) {
  const [protocols, setProtocols] = useState<ProtocolDTO[]>([]);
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
      setProtocols(await listProtocols(project.id));
    } catch (error) {
      setMessage(error instanceof Error ? error.message : String(error));
    }
  }, [project.id]);

  useEffect(() => {
    void reload();
  }, [reload]);

  async function addProtocol() {
    setBusy(true);
    try {
      await saveProtocol(project.id, {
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

  return (
    <>
      <section className="ms-card">
        <div className="ms-card__header">
          <span className="ms-card__title">项目信息</span>
          <span className="ms-card__hint">{project.status}</span>
        </div>
        <div className="ms-protocol__grid ms-selectable">
          <span className="ms-protocol__key">名称</span>
          <span className="ms-protocol__value">{project.name}</span>
          <span className="ms-protocol__key">目录</span>
          <span className="ms-protocol__value">{project.root_path}</span>
          <span className="ms-protocol__key">项目 ID</span>
          <span className="ms-protocol__value">{project.id}</span>
          <span className="ms-protocol__key">创建时间</span>
          <span className="ms-protocol__value">
            {new Date(project.created_at).toLocaleString('zh-CN')}
          </span>
          <span className="ms-protocol__key">最近打开</span>
          <span className="ms-protocol__value">
            {project.last_opened_at
              ? new Date(project.last_opened_at).toLocaleString('zh-CN')
              : '—'}
          </span>
        </div>
      </section>

      <section className="ms-card">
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
              新增方案版本
            </button>
          </div>
        </div>

        {message ? <div className="ms-message ms-selectable">{message}</div> : null}
      </section>
    </>
  );
}
