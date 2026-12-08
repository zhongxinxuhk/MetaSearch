// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { call } from '@/services/backend';
import type { ProjectDTO } from '@/types/project';

/**
 * 项目命令的唯一出口。
 *
 * 参数一律用 camelCase：Tauri v2 会把 JS 的 camelCase 键映射到 Rust 的 snake_case 形参。
 */

export async function fetchProjects(): Promise<ProjectDTO[]> {
  return call<ProjectDTO[]>('project_list');
}

/**
 * 在选定目录创建项目。
 *
 * 项目名默认取目录名，用户不需要额外填写名称与描述。
 */
export async function createProject(rootPath: string): Promise<ProjectDTO> {
  return call<ProjectDTO>('project_create', { rootPath });
}

export async function openProject(id: string): Promise<ProjectDTO> {
  return call<ProjectDTO>('project_open', { id });
}

export async function closeProject(id: string): Promise<void> {
  await call('project_close', { id });
}

export async function renameProject(id: string, name: string): Promise<ProjectDTO> {
  return call<ProjectDTO>('project_rename', { id, name });
}

/** 从索引移除（不删除用户目录）。 */
export async function forgetProject(id: string): Promise<void> {
  await call('project_forget', { id });
}


/** 项目目录的 Git 分支；不是 Git 仓库时返回 null。 */
export async function fetchGitBranch(id: string): Promise<string | null> {
  return call<string | null>('project_git_branch', { id });
}
