// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { Icon, type IconName } from '@/components/Icon';
import './SideRail.css';

export interface RailItem {
  key: string;
  label: string;
  icon: IconName;
  /** 未接入的模块置灰，避免给出假入口。 */
  disabled?: boolean;
}

interface SideRailProps {
  items: readonly RailItem[];
  activeKey: string;
  version: string;
  theme: 'light' | 'dark';
  onSelect: (key: string) => void;
  onToggleTheme: () => void;
}

/**
 * 应用级侧栏。
 *
 * 布局参照专业科研工具的欢迎页：左上品牌与版本，下面是导航，底部是设置。
 * 只有应用级功能放这里——项目级导航在 `ProjectShell` 内。
 */
export function SideRail({
  items,
  activeKey,
  version,
  theme,
  onSelect,
  onToggleTheme,
}: SideRailProps) {
  return (
    <aside className="ms-rail">
      <div className="ms-rail__brand">
        <span className="ms-rail__mark" aria-hidden="true">
          SCP
        </span>
        <span className="ms-rail__brand-text">
          <span className="ms-rail__name">Scientific Computing Platform</span>
          <span className="ms-rail__version">{version}</span>
        </span>
      </div>

      <nav className="ms-rail__nav">
        {items.map((item) => (
          <button
            key={item.key}
            type="button"
            className="ms-rail__item"
            aria-current={item.key === activeKey}
            disabled={item.disabled}
            onClick={() => {
              onSelect(item.key);
            }}
          >
            {item.label}
          </button>
        ))}
      </nav>

      <div className="ms-rail__foot">
        <button
          type="button"
          className="ms-rail__icon"
          aria-label={theme === 'light' ? '切换到深色' : '切换到浅色'}
          title={theme === 'light' ? '切换到深色' : '切换到浅色'}
          onClick={onToggleTheme}
        >
          <Icon name={theme === 'light' ? 'moon' : 'sun'} size={16} />
        </button>
        <button
          type="button"
          className="ms-rail__icon"
          aria-label="设置"
          title="设置"
          onClick={() => {
            onSelect('settings');
          }}
        >
          <Icon name="settings" size={16} />
        </button>
      </div>
    </aside>
  );
}
