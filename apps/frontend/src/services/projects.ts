// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { invoke } from '@tauri-apps/api/core';
import type { ProjectDTO, ProtocolDTO, ProtocolInput } from '@/types/project';

/**
 * 项目命令的唯一出口。
 *
 * 参数一律用 camelCase：Tauri v2 会把 JS 的 camelCase 键映射到 Rust 的 snake_case 形参。
 */

export async function fetchProjects(): Promise<ProjectDTO[]> {
  return invoke<ProjectDTO[]>('project_list');
}

/** 在选定目录创建项目（生成标准目录结构 + project.json + 项目库）。 */
export async function createProject(
  rootPath: string,
  name: string,
  description: string,
): Promise<ProjectDTO> {
  return invoke<ProjectDTO>('project_create', { rootPath, name, description });
}

export async function openProject(id: string): Promise<ProjectDTO> {
  return invoke<ProjectDTO>('project_open', { id });
}

export async function closeProject(id: string): Promise<void> {
  await invoke('project_close', { id });
}

export async function renameProject(id: string, name: string): Promise<ProjectDTO> {
  return invoke<ProjectDTO>('project_rename', { id, name });
}

/** 从索引移除（不删除用户目录）。 */
export async function forgetProject(id: string): Promise<void> {
  await invoke('project_forget', { id });
}

export async function listProtocols(projectId: string): Promise<ProtocolDTO[]> {
  return invoke<ProtocolDTO[]>('protocol_list', { projectId });
}

export async function saveProtocol(
  projectId: string,
  input: ProtocolInput,
): Promise<ProtocolDTO> {
  return invoke<ProtocolDTO>('protocol_save', { projectId, input });
}
