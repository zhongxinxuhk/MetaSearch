// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { Icon } from '@/components/Icon';
import type { HealthDTO } from '@/types/health';
import { NAV_GROUPS, type NavKey } from './nav';
import './Sidebar.css';

interface SidebarProps {
  active: NavKey;
  version: string;
  health: HealthDTO | null;
  healthError: string | null;
  onSelect: (key: NavKey) => void;
}

/** 健康状态 → 一句话描述。未连上内核时明确说"未连接"，不假装正常。 */
function healthLabel(health: HealthDTO | null, error: string | null): string {
  if (error) {
    return '内核未连接';
  }
  if (!health) {
    return '正在自检…';
  }
  switch (health.overall) {
    case 'OK':
      return '内核就绪';
    case 'DEGRADED':
      return '内核降级';
    case 'FAILED':
      return '内核异常';
  }
}

export function Sidebar({ active, version, health, healthError, onSelect }: SidebarProps) {
  return (
    <aside className="ms-sidebar">
      <div className="ms-brand">
        <div className="ms-brand__mark" aria-hidden="true">
          <Icon name="analysis" size={16} />
        </div>
        <div className="ms-brand__text">
          <span className="ms-brand__name">SCP</span>
          <span className="ms-brand__version ms-tabular">v{version}</span>
        </div>
      </div>

      <nav className="ms-nav" aria-label="主导航">
        {NAV_GROUPS.map((group) => (
          <div key={group.title}>
            <div className="ms-nav__group-title">{group.title}</div>
            <div className="ms-nav__items">
              {group.items.map((item) => (
                <button
                  key={item.key}
                  type="button"
                  className="ms-nav__item"
                  aria-current={item.key === active ? 'page' : undefined}
                  onClick={() => {
                    onSelect(item.key);
                  }}
                >
                  <Icon name={item.icon} className="ms-nav__item-icon" />
                  <span className="ms-nav__item-label">{item.label}</span>
                  {/* 尚未落地的模块显式标注里程碑，避免用户以为是坏了 */}
                  {item.key !== 'workbench' ? (
                    <span className="ms-nav__item-badge">{item.milestone}</span>
                  ) : null}
                </button>
              ))}
            </div>
          </div>
        ))}
      </nav>

      <div className="ms-sidebar__footer">
        <button type="button" className="ms-health" title={healthError ?? '查看健康检查详情'}>
          <span className="ms-health__dot" data-level={health?.overall ?? 'FAILED'} />
          <span className="ms-health__label">{healthLabel(health, healthError)}</span>
          <Icon name="chevron-right" size={14} />
        </button>
      </div>
    </aside>
  );
}
