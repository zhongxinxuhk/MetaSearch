// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

/** 研究执行四表的前端镜像；真源在 scp-study。 */

export interface SearchRecord {
  id: string;
  project_id: string;
  database_name: string;
  query_text: string;
  year_from: number;
  year_to: number;
  language: string;
  peer_reviewed: boolean;
  hit_count: number;
  searched_at: string;
  source_url: string;
  note: string;
  updated_at: string;
}

export interface ScreeningCount {
  id: string;
  project_id: string;
  stage: string;
  reason: string;
  count: number;
  note: string;
  updated_at: string;
}

export interface StudyArticle {
  id: string;
  project_id: string;
  seq: number;
  first_author: string;
  year: number;
  title: string;
  doi: string;
  exp_n: number;
  ctrl_n: number;
  education_level: string;
  subject: string;
  research_method: string;
  duration: string;
  assessment: string;
  source_index: string;
  note: string;
  created_at: string;
  updated_at: string;
}

export interface EffectData {
  id: string;
  project_id: string;
  article_id: string;
  outcome_label: string;
  exp_mean: number;
  exp_sd: number;
  exp_n: number;
  ctrl_mean: number;
  ctrl_sd: number;
  ctrl_n: number;
  note: string;
  updated_at: string;
}

export interface PrismaCheck {
  hits_total: number;
  identified: number;
  duplicates_removed: number;
  screened: number;
  excluded_title_abstract: number;
  fulltext_assessed: number;
  excluded_fulltext: number;
  included: number;
  articles: number;
  issues: string[];
}

export const STAGES: { code: string; label: string; exclusion: boolean }[] = [
  { code: 'IDENTIFIED', label: '检索命中', exclusion: false },
  { code: 'DUPLICATES_REMOVED', label: '去除重复', exclusion: false },
  { code: 'SCREENED', label: '题目摘要筛选', exclusion: false },
  { code: 'EXCLUDED_TITLE_ABSTRACT', label: '题目摘要排除', exclusion: true },
  { code: 'FULLTEXT_ASSESSED', label: '全文评估', exclusion: false },
  { code: 'EXCLUDED_FULLTEXT', label: '全文排除', exclusion: true },
  { code: 'INCLUDED', label: '最终纳入', exclusion: false },
];

export const DATABASES = [
  'ERIC',
  'Elsevier Science Direct',
  'Web of Science',
  'EBSCO',
  'ProQuest',
  'Taylor & Francis Online',
  'Springer Link',
];

export const DEFAULT_QUERY =
  '(Collaborative Learning OR cooperative learning) AND (achievement OR outcomes OR effects)';
