-- Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
-- SPDX-License-Identifier: Apache-2.0
-- Repository: https://github.com/zhongxinxuhk/scientific-computing-platform
--
-- 0001_init — 应用级数据库。
--
-- 范围（依据 docs/实施文档.md 8.1 / 8.3）：
--   应用级数据库只放「跨项目」的东西：安装元信息、项目索引、工作区状态、
--   最近标签页、全局设置。**不放任何项目业务数据**。
--
-- 约定：
--   - 主键 ULID 字符串，禁止自增 ID 对外；
--   - 时间 TEXT + RFC3339 UTC；
--   - STRICT 表强制列类型；
--   - 迁移只增不删。

CREATE TABLE IF NOT EXISTS app_meta (
  key        TEXT NOT NULL PRIMARY KEY,
  value      TEXT NOT NULL,
  updated_at TEXT NOT NULL
) STRICT;

INSERT INTO app_meta (key, value, updated_at)
VALUES ('schema_baseline', '0001_init', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
ON CONFLICT(key) DO NOTHING;

-- 项目索引：一个项目 = 用户选定的一个本地目录。
CREATE TABLE IF NOT EXISTS app_projects (
  id             TEXT NOT NULL PRIMARY KEY,
  root_path      TEXT NOT NULL UNIQUE,
  name           TEXT NOT NULL,
  description    TEXT NOT NULL DEFAULT '',
  schema_version INTEGER NOT NULL DEFAULT 1,
  created_at     TEXT NOT NULL,
  updated_at     TEXT NOT NULL,
  last_opened_at TEXT,
  status         TEXT NOT NULL DEFAULT 'DISCOVERED'
) STRICT;

-- 工作区状态：当前打开的项目、最近路由等。
CREATE TABLE IF NOT EXISTS app_workspace_state (
  key        TEXT NOT NULL PRIMARY KEY,
  value      TEXT NOT NULL,
  updated_at TEXT NOT NULL
) STRICT;

-- 最近标签页：多标签页恢复用（实施文档 4.4 的字段集）。
CREATE TABLE IF NOT EXISTS app_recent_tabs (
  id              TEXT NOT NULL PRIMARY KEY,
  project_id      TEXT NOT NULL,
  type            TEXT NOT NULL,
  title           TEXT NOT NULL,
  route           TEXT NOT NULL,
  resource_id     TEXT,
  dirty           INTEGER NOT NULL DEFAULT 0,
  pinned          INTEGER NOT NULL DEFAULT 0,
  serialized_state TEXT NOT NULL DEFAULT '{}',
  opened_at       TEXT NOT NULL,
  last_active_at  TEXT NOT NULL
) STRICT;

-- 全局设置：主题、并发度、更新策略等。
CREATE TABLE IF NOT EXISTS app_global_settings (
  key        TEXT NOT NULL PRIMARY KEY,
  value      TEXT NOT NULL,
  updated_at TEXT NOT NULL
) STRICT;

CREATE INDEX IF NOT EXISTS idx_recent_tabs_project
  ON app_recent_tabs(project_id, last_active_at);
