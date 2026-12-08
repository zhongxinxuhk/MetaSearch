// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { useEffect, useState } from 'react';
import { Icon } from '@/components/Icon';
import { useOpenProjectPage } from '@/app/projectTabsContext';
import { fetchHealth, hasBackend, toErrorMessage } from '@/services/system';
import type { HealthDTO } from '@/types/health';
import type { ProjectDTO } from '@/types/project';
import './ProjectOverviewPage.css';

interface ProjectOverviewPageProps {
  project: ProjectDTO;
}

/** 项目概览：项目身份 + 内核健康 + 常用入口。 */
export function ProjectOverviewPage({ project }: ProjectOverviewPageProps) {
  const openPage = useOpenProjectPage();
  const [health, setHealth] = useState<HealthDTO | null>(null);
  const [healthError, setHealthError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;

    async function load() {
      if (!hasBackend()) {
        if (!cancelled) {
          setHealthError('浏览器预览模式：未连接桌面内核。');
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
    <>
      <section className="ms-card">
        <div className="ms-card__header">
          <span className="ms-card__title">{project.name}</span>
          <span className="ms-card__hint">{project.description || '未填写描述'}</span>
        </div>
        <div className="ms-overview__grid">
          <div className="ms-overview__fact">
            <span className="ms-overview__label">项目 ID</span>
            <span className="ms-overview__value ms-selectable">{project.id}</span>
          </div>
          <div className="ms-overview__fact">
            <span className="ms-overview__label">目录</span>
            <span className="ms-overview__value ms-selectable">{project.root_path}</span>
          </div>
          <div className="ms-overview__fact">
            <span className="ms-overview__label">创建时间</span>
            <span className="ms-overview__value">
              {new Date(project.created_at).toLocaleString('zh-CN')}
            </span>
          </div>
          <div className="ms-overview__fact">
            <span className="ms-overview__label">状态</span>
            <span className="ms-overview__value">{project.status}</span>
          </div>
        </div>
        <div className="ms-hero__actions" style={{ marginTop: 'var(--scp-gap-md)' }}>
          <button
            type="button"
            className="ms-button ms-button--primary"
            onClick={() => {
              openPage('data', '研究数据表');
            }}
          >
            <Icon name="dataset" size={15} />
            研究数据表
          </button>
          <button
            type="button"
            className="ms-button ms-button--ghost"
            onClick={() => {
              openPage('settings', '项目设置');
            }}
          >
            <Icon name="settings" size={15} />
            项目设置
          </button>
        </div>
      </section>

      <section className="ms-card">
        <div className="ms-card__header">
          <span className="ms-card__title">内核健康</span>
          <span className="ms-card__hint">{health?.overall ?? '检查中'}</span>
        </div>

        {healthError ? <div className="ms-alert">{healthError}</div> : null}

        {health ? (
          <div className="ms-health-list">
            {health.components.map((component) => (
              <div className="ms-health-row" key={component.component}>
                <span className="ms-dot" data-level={component.level} />
                <span className="ms-health-row__name">{component.component}</span>
                <span className="ms-health-row__detail">{component.detail ?? '正常'}</span>
              </div>
            ))}
          </div>
        ) : null}
      </section>
    </>
  );
}
