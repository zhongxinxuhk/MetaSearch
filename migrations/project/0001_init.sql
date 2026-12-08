-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
-- SPDX-License-Identifier: Apache-2.0
-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform
--
-- 0001_init — 项目级数据库（<project>/.scp/project.db）。
--
-- 范围（依据 docs/实施文档.md 8.1 / 8.3）：
--   一个项目一个库。项目之间默认隔离，跨项目查询必须显式。
--   这里放：研究方案、检索记录、筛选计数、纳入文献、效应数据。
--
-- 约定：主键 ULID；时间 TEXT + RFC3339；STRICT 表。

-- 研究方案（PICO / PECO），项目内版本化。
CREATE TABLE IF NOT EXISTS protocol (
  id           TEXT NOT NULL PRIMARY KEY,
  project_id   TEXT NOT NULL,
  version      INTEGER NOT NULL,
  framework    TEXT NOT NULL,
  population   TEXT NOT NULL DEFAULT '',
  intervention TEXT NOT NULL DEFAULT '',
  exposure     TEXT NOT NULL DEFAULT '',
  comparator   TEXT NOT NULL DEFAULT '',
  outcome      TEXT NOT NULL DEFAULT '',
  created_at   TEXT NOT NULL,
  UNIQUE (project_id, version)
) STRICT;

-- 检索记录：每个数据源一条。
CREATE TABLE IF NOT EXISTS search_record (
  id            TEXT NOT NULL PRIMARY KEY,
  project_id    TEXT NOT NULL,
  database_name TEXT NOT NULL,
  query_text    TEXT NOT NULL,
  year_from     INTEGER NOT NULL,
  year_to       INTEGER NOT NULL,
  language      TEXT NOT NULL DEFAULT 'en',
  peer_reviewed INTEGER NOT NULL DEFAULT 1,
  hit_count     INTEGER NOT NULL DEFAULT 0,
  searched_at   TEXT NOT NULL,
  source_url    TEXT NOT NULL DEFAULT '',
  note          TEXT NOT NULL DEFAULT '',
  updated_at    TEXT NOT NULL,
  UNIQUE (project_id, database_name)
) STRICT;

-- PRISMA 各阶段计数。
CREATE TABLE IF NOT EXISTS screening_count (
  id         TEXT NOT NULL PRIMARY KEY,
  project_id TEXT NOT NULL,
  stage      TEXT NOT NULL,
  reason     TEXT NOT NULL DEFAULT '',
  count      INTEGER NOT NULL DEFAULT 0,
  note       TEXT NOT NULL DEFAULT '',
  updated_at TEXT NOT NULL,
  UNIQUE (project_id, stage, reason)
) STRICT;

-- 纳入文献特征。
CREATE TABLE IF NOT EXISTS study_article (
  id              TEXT NOT NULL PRIMARY KEY,
  project_id      TEXT NOT NULL,
  seq             INTEGER NOT NULL,
  first_author    TEXT NOT NULL,
  year            INTEGER NOT NULL,
  title           TEXT NOT NULL DEFAULT '',
  doi             TEXT NOT NULL DEFAULT '',
  exp_n           INTEGER NOT NULL DEFAULT 0,
  ctrl_n          INTEGER NOT NULL DEFAULT 0,
  education_level TEXT NOT NULL DEFAULT '',
  subject         TEXT NOT NULL DEFAULT '',
  research_method TEXT NOT NULL DEFAULT '',
  duration        TEXT NOT NULL DEFAULT '',
  assessment      TEXT NOT NULL DEFAULT '',
  source_index    TEXT NOT NULL DEFAULT '',
  note            TEXT NOT NULL DEFAULT '',
  created_at      TEXT NOT NULL,
  updated_at      TEXT NOT NULL,
  UNIQUE (project_id, seq)
) STRICT;

-- 两组对比数据（效应量输入）。
CREATE TABLE IF NOT EXISTS effect_data (
  id            TEXT NOT NULL PRIMARY KEY,
  project_id    TEXT NOT NULL,
  article_id    TEXT NOT NULL REFERENCES study_article(id),
  outcome_label TEXT NOT NULL DEFAULT '',
  exp_mean      REAL NOT NULL,
  exp_sd        REAL NOT NULL,
  exp_n         INTEGER NOT NULL,
  ctrl_mean     REAL NOT NULL,
  ctrl_sd       REAL NOT NULL,
  ctrl_n        INTEGER NOT NULL,
  note          TEXT NOT NULL DEFAULT '',
  updated_at    TEXT NOT NULL,
  UNIQUE (article_id, outcome_label)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_search_record_project
  ON search_record(project_id, database_name);

CREATE INDEX IF NOT EXISTS idx_screening_count_project
  ON screening_count(project_id, stage);

CREATE INDEX IF NOT EXISTS idx_study_article_project
  ON study_article(project_id, seq);

CREATE INDEX IF NOT EXISTS idx_effect_data_article
  ON effect_data(article_id);
