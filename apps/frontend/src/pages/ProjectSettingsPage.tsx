// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import type { ProjectDTO } from '@/types/project';

/** 项目设置：项目身份与目录信息。 */
export function ProjectSettingsPage({ project }: { project: ProjectDTO }) {
  return (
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
          {project.last_opened_at ? new Date(project.last_opened_at).toLocaleString('zh-CN') : '—'}
        </span>
        <span className="ms-protocol__key">数据库版本</span>
        <span className="ms-protocol__value">schema v{project.schema_version}</span>
      </div>
    </section>
  );
}
