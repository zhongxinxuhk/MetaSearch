// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

/**
 * 跨端 DTO 的前端镜像。
 *
 * 唯一真源在 Rust：`crates/scp-application/src/dto/health.rs`。
 * 当前为手工镜像，任何字段变更必须两边同时改；接入 ts-rs 生成后会改为
 * `types/generated/` 自动产物，本文件届时只剩 UI 侧派生类型。
 */

export type HealthLevelCode = 'OK' | 'DEGRADED' | 'FAILED';

export interface ComponentDTO {
  component: string;
  level: HealthLevelCode;
  detail?: string;
}

export interface HealthDTO {
  app_version: string;
  state: string;
  healthy: boolean;
  overall: HealthLevelCode;
  checked_at: string;
  components: ComponentDTO[];
}
