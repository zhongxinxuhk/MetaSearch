// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

/**
 * 任务 DTO 的前端镜像。
 *
 * 唯一真源在 Rust：`crates/scp-task/src/model.rs`。
 * 接入 ts-rs 生成后改为 `types/generated/` 自动产物。
 */

export type TaskStatus =
  | 'CREATED'
  | 'RUNNING'
  | 'WAITING'
  | 'SUCCEEDED'
  | 'FAILED'
  | 'CANCELLED';

export type TaskEventType =
  | 'created'
  | 'started'
  | 'progress'
  | 'checkpoint'
  | 'warning'
  | 'failed'
  | 'cancelled'
  | 'completed';

export interface TaskDTO {
  task_id: string;
  task_type: string;
  status: TaskStatus;
  stage: string;
  progress: number;
  message?: string;
  created_at: string;
  updated_at: string;
}

export interface TaskEventDTO {
  task_id: string;
  event_id: string;
  sequence: number;
  type: TaskEventType;
  stage: string;
  progress: number;
  message?: string;
  timestamp: string;
}

export function isTerminal(status: TaskStatus): boolean {
  return status === 'SUCCEEDED' || status === 'FAILED' || status === 'CANCELLED';
}

export function statusLabel(status: TaskStatus): string {
  switch (status) {
    case 'CREATED':
      return '排队中';
    case 'RUNNING':
      return '进行中';
    case 'WAITING':
      return '待确认';
    case 'SUCCEEDED':
      return '已完成';
    case 'FAILED':
      return '失败';
    case 'CANCELLED':
      return '已取消';
  }
}
