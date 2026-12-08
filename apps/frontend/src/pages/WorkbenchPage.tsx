// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { useEffect, useState } from 'react';
import { Icon } from '@/components/Icon';
import { fetchProjects } from '@/services/projects';
import type { NavKey } from '@/app/nav';
import type { HealthDTO } from '@/types/health';
import './WorkbenchPage.css';

interface WorkbenchPageProps {
  health: HealthDTO | null;
  healthError: string | null;
  onNavigate: (key: NavKey) => void;
}

/**
 * 工作台（地基版）。
 *
 * 当前只做三件事：说明这是地基、展示内核健康检查、明确下一步。
 * 刻意不放假数据图表——假指标比空状态更误导。
 */
export function WorkbenchPage({ health, healthError, onNavigate }: WorkbenchPageProps) {
  const [projectCount, setProjectCount] = useState<number | null>(null);

  useEffect(() => {
    void fetchProjects()
      .then((list) => {
        setProjectCount(list.length);
      })
      .catch(() => {
        setProjectCount(null);
      });
  }, []);

  return (
    <>
      <section className="ms-hero">
        <h1 className="ms-hero__title">从研究问题到可复现结论</h1>
        <p className="ms-hero__desc">
          检索、去重、双阶段筛选、数据提取、统计分析、科研绘图到导出，全部在本机完成。
          当前处于工程地基阶段：内核已能启动并自检，产品功能从 M1 开始逐个接入。
        </p>
        <div className="ms-hero__actions">
          <button
            type="button"
            className="ms-button ms-button--primary"
            onClick={() => {
              onNavigate('project');
            }}
          >
            <Icon name="project" size={16} />
            新建研究项目
          </button>
          <button type="button" className="ms-button ms-button--ghost" disabled>
            查看功能清单
          </button>
        </div>
        <span className="ms-card__hint">点击「新建研究项目」进入项目中心</span>
      </section>

      <section className="ms-stats">
        <StatCard
          label="研究项目"
          value={projectCount === null ? '—' : String(projectCount)}
          unit="个"
          footnote={projectCount === null ? '内核未连接' : '实时读取'}
        />
        <StatCard label="文献记录" value="0" unit="条" footnote="M2 接入" />
        <StatCard label="进行中任务" value="0" unit="个" footnote="M1 任务引擎" />
        <StatCard
          label="内核状态"
          value={health ? health.overall : '—'}
          footnote={health ? `v${health.app_version} · ${health.state}` : '未连接'}
        />
      </section>

      <section className="ms-card">
        <div className="ms-card__header">
          <span className="ms-card__title">内核健康检查</span>
          <span className="ms-card__hint">
            {health
              ? `检查时间 ${new Date(health.checked_at).toLocaleTimeString('zh-CN')}`
              : '等待内核响应'}
          </span>
        </div>

        {healthError ? (
          <div className="ms-alert ms-selectable">{healthError}</div>
        ) : health ? (
          <div className="ms-health-list">
            {health.components.map((component) => (
              <div key={component.component} className="ms-health-row">
                <span className="ms-dot" data-level={component.level} />
                <span className="ms-health-row__name">{component.component}</span>
                <span className="ms-health-row__detail">
                  {component.detail ?? component.level}
                </span>
              </div>
            ))}
          </div>
        ) : (
          <div className="ms-empty">
            <span className="ms-empty__title">正在自检…</span>
            <span className="ms-empty__desc">
              如果长时间停留在此状态，说明桌面壳没有连上内核，请查看终端日志。
            </span>
          </div>
        )}
      </section>
    </>
  );
}

interface StatCardProps {
  label: string;
  value: string;
  unit?: string;
  footnote: string;
}

function StatCard({ label, value, unit, footnote }: StatCardProps) {
  return (
    <div className="ms-stat">
      <div className="ms-stat__label">{label}</div>
      <div className="ms-stat__value">
        {value}
        {unit ? <span className="ms-stat__unit">{unit}</span> : null}
      </div>
      <div className="ms-stat__footnote">{footnote}</div>
    </div>
  );
}
