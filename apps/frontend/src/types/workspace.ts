// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

/** 标签页与工作区状态的前端镜像；真源在 scp-workspace。 */

export interface WorkspaceTab {
  tab_id: string;
  project_id: string;
  type: string;
  title: string;
  route: string;
  resource_id?: string | null;
  dirty: boolean;
  pinned: boolean;
  serialized_state: string;
  opened_at: string;
  last_active_at: string;
}
