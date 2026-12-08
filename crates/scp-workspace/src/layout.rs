// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 项目布局：标准目录结构。
//!
//! 依据 `docs/实施文档.md` 第 6 节。一个项目 = 用户选定的一个本地目录，
//! `.scp/` 是管理目录，其余是业务目录。
//!
//! ```text
//! Research_Project/
//! ├── .scp/{project.json,manifest.json,project.db,cache,logs,checkpoints,migrations,locks}
//! ├── literature/{imported,fulltext,supplementary,metadata,annotations}
//! ├── searches/{strategies,history,results}
//! ├── datasets/{raw,processed,extracted,exports}
//! ├── analyses/ figures/{interactive,publication,drafts}
//! ├── reports/{drafts,final} plugins/ backups/
//! ```
//!
//! 文件资源优先使用相对路径；缓存不得作为唯一数据来源。

use std::path::{Path, PathBuf};

/// 管理目录名。
pub const SCP_DIR: &str = ".scp";

/// 项目标准目录布局。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectLayout {
    root: PathBuf,
}

impl ProjectLayout {
    /// 以项目根目录构造。
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// 项目根目录。
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// `.scp/` 管理目录。
    #[must_use]
    pub fn scp_dir(&self) -> PathBuf {
        self.root.join(SCP_DIR)
    }

    /// 项目清单 `project.json`。
    #[must_use]
    pub fn project_json(&self) -> PathBuf {
        self.scp_dir().join("project.json")
    }

    /// 项目清单 `manifest.json`。
    #[must_use]
    pub fn manifest_json(&self) -> PathBuf {
        self.scp_dir().join("manifest.json")
    }

    /// 项目数据库。
    #[must_use]
    pub fn project_db(&self) -> PathBuf {
        self.scp_dir().join("project.db")
    }

    /// 缓存目录（可重建）。
    #[must_use]
    pub fn cache_dir(&self) -> PathBuf {
        self.scp_dir().join("cache")
    }

    /// 日志目录。
    #[must_use]
    pub fn logs_dir(&self) -> PathBuf {
        self.scp_dir().join("logs")
    }

    /// 检查点目录。
    #[must_use]
    pub fn checkpoints_dir(&self) -> PathBuf {
        self.scp_dir().join("checkpoints")
    }

    /// 迁移目录。
    #[must_use]
    pub fn migrations_dir(&self) -> PathBuf {
        self.scp_dir().join("migrations")
    }

    /// 锁目录。
    #[must_use]
    pub fn locks_dir(&self) -> PathBuf {
        self.scp_dir().join("locks")
    }

    /// 文献目录。
    #[must_use]
    pub fn literature_dir(&self) -> PathBuf {
        self.root.join("literature")
    }

    /// 检索目录。
    #[must_use]
    pub fn searches_dir(&self) -> PathBuf {
        self.root.join("searches")
    }

    /// 数据集目录。
    #[must_use]
    pub fn datasets_dir(&self) -> PathBuf {
        self.root.join("datasets")
    }

    /// 分析目录。
    #[must_use]
    pub fn analyses_dir(&self) -> PathBuf {
        self.root.join("analyses")
    }

    /// 图表目录。
    #[must_use]
    pub fn figures_dir(&self) -> PathBuf {
        self.root.join("figures")
    }

    /// 报告目录。
    #[must_use]
    pub fn reports_dir(&self) -> PathBuf {
        self.root.join("reports")
    }

    /// 插件目录。
    #[must_use]
    pub fn plugins_dir(&self) -> PathBuf {
        self.root.join("plugins")
    }

    /// 备份目录。
    #[must_use]
    pub fn backups_dir(&self) -> PathBuf {
        self.root.join("backups")
    }

    /// 全部需要创建的目录（含二级子目录）。
    #[must_use]
    pub fn all_dirs(&self) -> Vec<PathBuf> {
        let mut dirs = vec![
            self.scp_dir(),
            self.cache_dir(),
            self.logs_dir(),
            self.checkpoints_dir(),
            self.migrations_dir(),
            self.locks_dir(),
            self.literature_dir(),
            self.searches_dir(),
            self.datasets_dir(),
            self.analyses_dir(),
            self.figures_dir(),
            self.reports_dir(),
            self.plugins_dir(),
            self.backups_dir(),
        ];
        let tree: Vec<(PathBuf, Vec<&str>)> = vec![
            (
                self.literature_dir(),
                vec![
                    "imported",
                    "fulltext",
                    "supplementary",
                    "metadata",
                    "annotations",
                ],
            ),
            (
                self.searches_dir(),
                vec!["strategies", "history", "results"],
            ),
            (
                self.datasets_dir(),
                vec!["raw", "processed", "extracted", "exports"],
            ),
            (
                self.figures_dir(),
                vec!["interactive", "publication", "drafts"],
            ),
            (self.reports_dir(), vec!["drafts", "final"]),
        ];
        for (parent, children) in tree {
            for child in children {
                dirs.push(parent.join(child));
            }
        }
        dirs
    }

    /// 创建全部目录（幂等）。
    pub fn ensure(&self) -> std::io::Result<()> {
        for dir in self.all_dirs() {
            std::fs::create_dir_all(dir)?;
        }
        Ok(())
    }

    /// 判断该目录是否像一个 SCP 项目（存在 `project.json`）。
    #[must_use]
    pub fn is_project(&self) -> bool {
        self.project_json().is_file()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_paths_follow_spec() {
        let layout = ProjectLayout::new("/tmp/demo");
        assert_eq!(layout.scp_dir(), Path::new("/tmp/demo/.scp"));
        assert_eq!(layout.project_db(), Path::new("/tmp/demo/.scp/project.db"));
        assert_eq!(
            layout.project_json(),
            Path::new("/tmp/demo/.scp/project.json")
        );
        assert_eq!(layout.literature_dir(), Path::new("/tmp/demo/literature"));
        assert_eq!(layout.datasets_dir(), Path::new("/tmp/demo/datasets"));
    }

    #[test]
    fn ensure_creates_standard_folders() {
        let dir = tempfile::tempdir().expect("创建临时目录");
        let layout = ProjectLayout::new(dir.path());
        layout.ensure().expect("创建目录");
        assert!(layout.scp_dir().is_dir());
        assert!(layout.literature_dir().is_dir());
        assert!(layout.datasets_dir().join("raw").is_dir());
        assert!(layout.figures_dir().join("publication").is_dir());
        assert!(!layout.is_project(), "还没有 project.json");
    }
}
