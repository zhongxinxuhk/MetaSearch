// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

/** 项目 DTO 的前端镜像；真源在 scp-application。 */

export type Framework = 'PICO' | 'PECO';

/** 项目 = 用户选定的一个本地目录。 */
export interface ProjectDTO {
  id: string;
  root_path: string;
  name: string;
  description: string;
  schema_version: number;
  created_at: string;
  updated_at: string;
  last_opened_at?: string | null;
  status: string;
}

export interface ProtocolDTO {
  id: string;
  version: number;
  framework: Framework;
  population: string;
  intervention: string;
  exposure: string;
  comparator: string;
  outcome: string;
  created_at: string;
}

export interface ProtocolInput {
  framework: Framework;
  population: string;
  intervention: string;
  exposure: string;
  comparator: string;
  outcome: string;
}

export const PROJECT_STATUS_LABEL: Record<string, string> = {
  DISCOVERED: '已发现',
  VALIDATING: '校验中',
  OPENING: '打开中',
  ACTIVE: '已打开',
  READ_ONLY: '只读',
  LOCKED: '已锁定',
  MISSING: '目录缺失',
  MIGRATION_REQUIRED: '待迁移',
  CORRUPTED: '已损坏',
  RECOVERY_REQUIRED: '待恢复',
  CLOSING: '关闭中',
  CLOSED: '已关闭',
};
