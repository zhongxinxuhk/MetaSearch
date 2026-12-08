// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { useCallback, useEffect, useState } from 'react';
import { DataGrid, type Column } from '@/components/DataGrid';
import { fetchProjects } from '@/services/projects';
import {
  deleteArticle,
  deleteEffectData,
  deleteScreeningCount,
  deleteSearchRecord,
  exportStudyXlsx,
  fetchPrismaCheck,
  listArticles,
  listEffectData,
  listScreeningCounts,
  listSearchRecords,
  saveArticle,
  saveEffectData,
  saveScreeningCount,
  saveSearchRecord,
} from '@/services/study';
import type { ProjectDTO } from '@/types/project';
import type {
  EffectData,
  PrismaCheck,
  ScreeningCount,
  SearchRecord,
  StudyArticle,
} from '@/types/study';
import { DATABASES, DEFAULT_QUERY, STAGES } from '@/types/study';
import './StudyPage.css';

type TabKey = 'search' | 'prisma' | 'articles' | 'effects';

const SEARCH_COLUMNS: readonly Column[] = [
  { key: 'database_name', label: '数据库', kind: 'select', options: DATABASES },
  { key: 'query_text', label: '检索式', kind: 'text' },
  { key: 'year_from', label: '起始年', kind: 'number' },
  { key: 'year_to', label: '结束年', kind: 'number' },
  { key: 'language', label: '语言', kind: 'text' },
  { key: 'peer_reviewed', label: '同行评审', kind: 'bool' },
  { key: 'hit_count', label: '命中数', kind: 'number' },
  { key: 'searched_at', label: '检索时间', kind: 'text' },
  { key: 'source_url', label: '检索入口', kind: 'text' },
  { key: 'note', label: '备注', kind: 'text' },
];

const PRISMA_COLUMNS: readonly Column[] = [
  {
    key: 'stage',
    label: '阶段',
    kind: 'select',
    options: STAGES.map((stage) => stage.code),
  },
  { key: 'reason', label: '排除理由', kind: 'text' },
  { key: 'count', label: '数量', kind: 'number' },
  { key: 'note', label: '备注', kind: 'text' },
];

const ARTICLE_COLUMNS: readonly Column[] = [
  { key: 'seq', label: '序号', kind: 'number' },
  { key: 'first_author', label: '第一作者', kind: 'text' },
  { key: 'year', label: '年份', kind: 'number' },
  { key: 'title', label: '标题', kind: 'text' },
  { key: 'doi', label: 'DOI', kind: 'text' },
  { key: 'exp_n', label: '实验组人数', kind: 'number' },
  { key: 'ctrl_n', label: '对照组人数', kind: 'number' },
  { key: 'education_level', label: '教育阶段', kind: 'text' },
  { key: 'subject', label: '学科/科目', kind: 'text' },
  { key: 'research_method', label: '研究方法', kind: 'text' },
  { key: 'duration', label: '实验时间跨度', kind: 'text' },
  { key: 'assessment', label: '评测方法', kind: 'text' },
  { key: 'source_index', label: '文章来源', kind: 'text' },
  { key: 'note', label: '备注', kind: 'text' },
];

const EFFECT_COLUMNS: readonly Column[] = [
  { key: 'article_id', label: '文章 ID', kind: 'text' },
  { key: 'outcome_label', label: '结局', kind: 'text' },
  { key: 'exp_mean', label: '实验组 Mean', kind: 'number' },
  { key: 'exp_sd', label: '实验组 SD', kind: 'number' },
  { key: 'exp_n', label: '实验组 Total', kind: 'number' },
  { key: 'ctrl_mean', label: '对照组 Mean', kind: 'number' },
  { key: 'ctrl_sd', label: '对照组 SD', kind: 'number' },
  { key: 'ctrl_n', label: '对照组 Total', kind: 'number' },
  { key: 'note', label: '备注', kind: 'text' },
];

interface StudyPageProps {
  /** 固定项目（项目级路由传入时用）；不传则显示项目选择器。 */
  projectId?: string;
}

/** 研究执行四表页面。 */
export function StudyPage({ projectId: fixedProjectId }: StudyPageProps) {
  const [projects, setProjects] = useState<ProjectDTO[]>([]);
  const [projectId, setProjectId] = useState<string>(fixedProjectId ?? '');
  const [tab, setTab] = useState<TabKey>('search');

  const [searches, setSearches] = useState<SearchRecord[]>([]);
  const [counts, setCounts] = useState<ScreeningCount[]>([]);
  const [articles, setArticles] = useState<StudyArticle[]>([]);
  const [effects, setEffects] = useState<EffectData[]>([]);
  const [prisma, setPrisma] = useState<PrismaCheck | null>(null);
  const [message, setMessage] = useState<string | null>(null);
  const [exportPath, setExportPath] = useState<string | null>(null);

  useEffect(() => {
    if (fixedProjectId) {
      setProjectId(fixedProjectId);
      return;
    }
    void fetchProjects()
      .then((list) => {
        setProjects(list);
        setProjectId((current) => current || list[0]?.id || '');
      })
      .catch((error: unknown) => {
        setMessage(error instanceof Error ? error.message : String(error));
      });
  }, [fixedProjectId]);

  const reload = useCallback(async () => {
    if (!projectId) {
      return;
    }
    try {
      const [searchRows, countRows, articleRows, effectRows, check] = await Promise.all([
        listSearchRecords(projectId),
        listScreeningCounts(projectId),
        listArticles(projectId),
        listEffectData(projectId),
        fetchPrismaCheck(projectId),
      ]);
      setSearches(searchRows);
      setCounts(countRows);
      setArticles(articleRows);
      setEffects(effectRows);
      setPrisma(check);
      setMessage(null);
    } catch (error) {
      setMessage(error instanceof Error ? error.message : String(error));
    }
  }, [projectId]);

  useEffect(() => {
    void reload();
  }, [reload]);

  const nowIso = () => new Date().toISOString().replace(/\.\d+Z$/, 'Z');

  return (
    <>
      <section className="ms-card">
        <div className="scp-study__toolbar">
          <span className="ms-card__title">研究执行数据表</span>
          {fixedProjectId ? null : (
            <select
              className="ms-input"
              style={{ maxWidth: '260px' }}
              value={projectId}
              aria-label="选择项目"
              onChange={(event) => {
                setProjectId(event.target.value);
              }}
            >
              {projects.map((project) => (
                <option key={project.id} value={project.id}>
                  {project.name}
                </option>
              ))}
            </select>
          )}
          <div className="scp-study__spacer" />
          <button
            type="button"
            className="ms-button ms-button--primary"
            disabled={!projectId}
            onClick={() => {
              void exportStudyXlsx(projectId)
                .then((path) => {
                  setExportPath(path);
                })
                .catch((error: unknown) => {
                  setMessage(error instanceof Error ? error.message : String(error));
                });
            }}
          >
            导出 xlsx
          </button>
        </div>

        {exportPath ? <div className="ms-card__hint ms-selectable">已导出：{exportPath}</div> : null}
        {message ? <div className="ms-message ms-selectable">{message}</div> : null}
      </section>

      {prisma ? (
        <section className="ms-card">
          <div className="ms-card__header">
            <span className="ms-card__title">PRISMA 计数链</span>
            <span className="ms-card__hint">由四表数据实时计算</span>
          </div>
          <div className="ms-prisma">
            {[
              ['检索命中', prisma.hits_total],
              ['去重移除', prisma.duplicates_removed],
              ['题目摘要筛选', prisma.screened],
              ['题目摘要排除', prisma.excluded_title_abstract],
              ['全文评估', prisma.fulltext_assessed],
              ['全文排除', prisma.excluded_fulltext],
              ['最终纳入', prisma.included],
              ['文献表实际', prisma.articles],
            ].map(([label, value]) => (
              <div className="ms-prisma__item" key={String(label)}>
                <div className="ms-prisma__label">{label}</div>
                <div className="ms-prisma__value">{value}</div>
              </div>
            ))}
          </div>
          {prisma.issues.length > 0 ? (
            <div className="ms-issues" style={{ marginTop: 'var(--scp-gap-md)' }}>
              {prisma.issues.map((issue) => (
                <span key={issue}>{issue}</span>
              ))}
            </div>
          ) : (
            <div className="ms-card__hint" style={{ marginTop: 'var(--scp-gap-md)' }}>
              各阶段计数自洽。
            </div>
          )}
        </section>
      ) : null}

      <section className="ms-card">
        <div className="ms-tabs" role="tablist">
          {(
            [
              ['search', `检索记录（${searches.length}）`],
              ['prisma', `筛选计数（${counts.length}）`],
              ['articles', `表1 纳入文献（${articles.length}）`],
              ['effects', `表2 对比数据（${effects.length}）`],
            ] as const
          ).map(([key, label]) => (
            <button
              key={key}
              type="button"
              className="ms-tab"
              role="tab"
              aria-selected={tab === key}
              onClick={() => {
                setTab(key);
              }}
            >
              {label}
            </button>
          ))}
        </div>

        <div style={{ marginTop: 'var(--scp-gap-md)' }}>
          {tab === 'search' ? (
            <DataGrid<SearchRecord>
              columns={SEARCH_COLUMNS}
              rows={searches}
              blank={() => ({
                id: '',
                project_id: projectId,
                database_name: DATABASES[0] ?? 'ERIC',
                query_text: DEFAULT_QUERY,
                year_from: 2017,
                year_to: 2026,
                language: 'en',
                peer_reviewed: true,
                hit_count: 0,
                searched_at: nowIso(),
                source_url: '',
                note: '',
                updated_at: '',
              })}
              onSave={async (row) => {
                await saveSearchRecord({ ...row, project_id: projectId });
                await reload();
              }}
              onDelete={async (id) => {
                await deleteSearchRecord(id);
                await reload();
              }}
            />
          ) : null}

          {tab === 'prisma' ? (
            <DataGrid<ScreeningCount>
              columns={PRISMA_COLUMNS}
              rows={counts}
              blank={() => ({
                id: '',
                project_id: projectId,
                stage: STAGES[0]?.code ?? 'IDENTIFIED',
                reason: '',
                count: 0,
                note: '',
                updated_at: '',
              })}
              onSave={async (row) => {
                await saveScreeningCount({ ...row, project_id: projectId });
                await reload();
              }}
              onDelete={async (id) => {
                await deleteScreeningCount(id);
                await reload();
              }}
            />
          ) : null}

          {tab === 'articles' ? (
            <DataGrid<StudyArticle>
              columns={ARTICLE_COLUMNS}
              rows={articles}
              blank={() => ({
                id: '',
                project_id: projectId,
                seq: articles.length + 1,
                first_author: '',
                year: new Date().getFullYear(),
                title: '',
                doi: '',
                exp_n: 0,
                ctrl_n: 0,
                education_level: '',
                subject: '',
                research_method: '',
                duration: '',
                assessment: '',
                source_index: '',
                note: '',
                created_at: '',
                updated_at: '',
              })}
              onSave={async (row) => {
                await saveArticle({ ...row, project_id: projectId });
                await reload();
              }}
              onDelete={async (id) => {
                await deleteArticle(id);
                await reload();
              }}
            />
          ) : null}

          {tab === 'effects' ? (
            <DataGrid<EffectData>
              columns={EFFECT_COLUMNS}
              rows={effects}
              blank={() => ({
                id: '',
                project_id: projectId,
                article_id: articles[0]?.id ?? '',
                outcome_label: '',
                exp_mean: 0,
                exp_sd: 1,
                exp_n: 1,
                ctrl_mean: 0,
                ctrl_sd: 1,
                ctrl_n: 1,
                note: '',
                updated_at: '',
              })}
              onSave={async (row) => {
                await saveEffectData({ ...row, project_id: projectId });
                await reload();
              }}
              onDelete={async (id) => {
                await deleteEffectData(id);
                await reload();
              }}
            />
          ) : null}
        </div>
      </section>
    </>
  );
}
