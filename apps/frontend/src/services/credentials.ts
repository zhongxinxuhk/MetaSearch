// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { invoke } from '@tauri-apps/api/core';
import { toErrorMessage } from './system';

/**
 * 凭证命令封装。
 *
 * 安全约束（AGENTS.md 第 11 章）：
 *   - 前端只提交 secret，不读取、不缓存、不回显；
 *   - 状态查询只返回布尔值；
 *   - 保存成功后立即清空输入框。
 */

export interface CredentialProvider {
  id: string;
  label: string;
  hint: string;
}

/** 第一阶段支持的凭证目标。新增连接器时在这里登记，不动态生成任意 account。 */
export const CREDENTIAL_PROVIDERS: readonly CredentialProvider[] = [
  { id: 'openalex', label: 'OpenAlex', hint: '公开 API，可不配置密钥' },
  { id: 'crossref', label: 'Crossref', hint: '可配置 mailto 以提升限额' },
  { id: 'semantic-scholar', label: 'Semantic Scholar', hint: '建议配置 API Key' },
  { id: 'feishu', label: '飞书 Bitable', hint: '同步多维表格时必填' },
] as const;

export async function fetchCredentialStatus(account: string): Promise<boolean> {
  return invoke<boolean>('credential_status', { account });
}

export async function saveCredential(account: string, secret: string): Promise<void> {
  await invoke('credential_set', { account, secret });
}

export async function removeCredential(account: string): Promise<void> {
  await invoke('credential_delete', { account });
}

export { toErrorMessage };
