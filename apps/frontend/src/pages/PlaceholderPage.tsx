// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { Icon } from '@/components/Icon';

/** 未落地模块的统一占位。写明计划里程碑，不做假的「正在加载」。 */
export function PlaceholderPage({ title, milestone }: { title: string; milestone: string }) {
  return (
    <section className="ms-card">
      <div className="ms-empty">
        <span className="ms-empty__title">
          <Icon name="task" size={16} /> {title} 尚未接入
        </span>
        <span className="ms-empty__desc">
          计划在 {milestone} 交付。功能范围见 docs/SCP_功能清单.md，
          开发顺序遵循依赖关系，不做跳步。
        </span>
      </div>
    </section>
  );
}
