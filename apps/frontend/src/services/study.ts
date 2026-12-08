// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { invoke } from '@tauri-apps/api/core';
import type {
  EffectData,
  PrismaCheck,
  ScreeningCount,
  SearchRecord,
  StudyArticle,
} from '@/types/study';

/** 四表命令的唯一出口。 */

export async function listSearchRecords(projectId: string): Promise<SearchRecord[]> {
  return invoke<SearchRecord[]>('study_list_search_records', { projectId });
}

export async function saveSearchRecord(row: SearchRecord): Promise<SearchRecord> {
  return invoke<SearchRecord>('study_save_search_record', { row });
}

export async function deleteSearchRecord(id: string): Promise<void> {
  await invoke('study_delete_search_record', { id });
}

export async function listScreeningCounts(projectId: string): Promise<ScreeningCount[]> {
  return invoke<ScreeningCount[]>('study_list_screening_counts', { projectId });
}

export async function saveScreeningCount(row: ScreeningCount): Promise<ScreeningCount> {
  return invoke<ScreeningCount>('study_save_screening_count', { row });
}

export async function deleteScreeningCount(id: string): Promise<void> {
  await invoke('study_delete_screening_count', { id });
}

export async function listArticles(projectId: string): Promise<StudyArticle[]> {
  return invoke<StudyArticle[]>('study_list_articles', { projectId });
}

export async function saveArticle(row: StudyArticle): Promise<StudyArticle> {
  return invoke<StudyArticle>('study_save_article', { row });
}

export async function deleteArticle(id: string): Promise<void> {
  await invoke('study_delete_article', { id });
}

export async function listEffectData(projectId: string): Promise<EffectData[]> {
  return invoke<EffectData[]>('study_list_effect_data', { projectId });
}

export async function saveEffectData(row: EffectData): Promise<EffectData> {
  return invoke<EffectData>('study_save_effect_data', { row });
}

export async function deleteEffectData(id: string): Promise<void> {
  await invoke('study_delete_effect_data', { id });
}

export async function fetchPrismaCheck(projectId: string): Promise<PrismaCheck> {
  return invoke<PrismaCheck>('study_prisma_check', { projectId });
}

export async function exportStudyXlsx(projectId: string): Promise<string> {
  return invoke<string>('study_export_xlsx', { projectId });
}
