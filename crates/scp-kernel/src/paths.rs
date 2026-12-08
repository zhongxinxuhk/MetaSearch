// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 应用目录解析。
//!
//! 遵循架构文档 5.4 节：数据库、日志、插件、PDF 一律不放安装目录。
//!
//! 环境变量 `SCP_DATA_DIR` 可将整套目录重定向到指定根目录，
//! 供测试、便携模式与 CI 使用。生产环境不应设置该变量。

use std::path::{Path, PathBuf};

use crate::error::KernelError;

/// 应用目录集合。
#[derive(Debug, Clone)]
pub struct KernelPaths {
    /// 应用数据根目录（数据库、文献库、插件、日志）。
    pub data_dir: PathBuf,
    /// 配置目录。
    pub config_dir: PathBuf,
    /// 缓存目录。
    pub cache_dir: PathBuf,
    /// 日志目录。
    pub log_dir: PathBuf,
    /// 插件目录。
    pub plugin_dir: PathBuf,
}

impl KernelPaths {
    /// 按平台标准解析目录。
    pub fn resolve() -> Result<Self, KernelError> {
        if let Some(root) = env_path("SCP_DATA_DIR") {
            return Ok(Self::from_root(&root));
        }

        let home = home_dir()?;

        match std::env::consts::OS {
            "macos" => Ok(Self {
                data_dir: home.join("Library").join("Application Support").join("SCP"),
                config_dir: home.join("Library").join("Preferences").join("SCP"),
                cache_dir: home.join("Library").join("Caches").join("SCP"),
                log_dir: home
                    .join("Library")
                    .join("Application Support")
                    .join("SCP")
                    .join("logs"),
                plugin_dir: home
                    .join("Library")
                    .join("Application Support")
                    .join("SCP")
                    .join("plugins"),
            }),
            "windows" => {
                let local = env_path("LOCALAPPDATA")
                    .unwrap_or_else(|| home.join("AppData").join("Local"))
                    .join("SCP");
                let roaming = env_path("APPDATA")
                    .unwrap_or_else(|| home.join("AppData").join("Roaming"))
                    .join("SCP");
                Ok(Self {
                    log_dir: local.join("logs"),
                    plugin_dir: local.join("plugins"),
                    cache_dir: local.join("Cache"),
                    data_dir: local,
                    config_dir: roaming,
                })
            }
            _ => {
                let data = env_path("XDG_DATA_HOME")
                    .unwrap_or_else(|| home.join(".local").join("share"))
                    .join("scp");
                let cache = env_path("XDG_CACHE_HOME")
                    .unwrap_or_else(|| home.join(".cache"))
                    .join("scp");
                let config = env_path("XDG_CONFIG_HOME")
                    .unwrap_or_else(|| home.join(".config"))
                    .join("scp");
                Ok(Self {
                    log_dir: data.join("logs"),
                    plugin_dir: data.join("plugins"),
                    data_dir: data,
                    config_dir: config,
                    cache_dir: cache,
                })
            }
        }
    }

    /// 以单一根目录派生全部子目录（测试、便携模式）。
    #[must_use]
    pub fn from_root(root: &Path) -> Self {
        Self {
            data_dir: root.to_path_buf(),
            config_dir: root.join("config"),
            cache_dir: root.join("cache"),
            log_dir: root.join("logs"),
            plugin_dir: root.join("plugins"),
        }
    }

    /// 创建全部目录（幂等）。
    pub fn ensure(&self) -> Result<(), KernelError> {
        for dir in [
            &self.data_dir,
            &self.config_dir,
            &self.cache_dir,
            &self.log_dir,
            &self.plugin_dir,
        ] {
            std::fs::create_dir_all(dir).map_err(|source| KernelError::Io {
                path: dir.display().to_string(),
                source,
            })?;
        }
        Ok(())
    }

    /// SQLite 主库文件路径。
    #[must_use]
    pub fn db_path(&self) -> PathBuf {
        self.data_dir.join("scp.db")
    }

    /// 备份目录（M0 只解析路径，备份逻辑按里程碑实现）。
    #[must_use]
    pub fn backup_dir(&self) -> PathBuf {
        self.data_dir.join("backups")
    }
}

fn env_path(key: &str) -> Option<PathBuf> {
    std::env::var_os(key)
        .map(PathBuf::from)
        .filter(|path| !path.as_os_str().is_empty())
}

fn home_dir() -> Result<PathBuf, KernelError> {
    env_path("HOME")
        .or_else(|| env_path("USERPROFILE"))
        .ok_or(KernelError::MissingEnv { key: "HOME" })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_root_derives_subdirs() {
        let paths = KernelPaths::from_root(Path::new("/tmp/scp-test"));
        assert_eq!(paths.log_dir, Path::new("/tmp/scp-test/logs"));
        assert_eq!(paths.plugin_dir, Path::new("/tmp/scp-test/plugins"));
        assert_eq!(paths.db_path(), Path::new("/tmp/scp-test/scp.db"));
    }

    #[test]
    fn ensure_creates_all_dirs() {
        let dir = tempfile::tempdir().expect("创建临时目录");
        let paths = KernelPaths::from_root(dir.path());
        paths.ensure().expect("创建应用目录");
        paths.ensure().expect("重复创建必须幂等");
        for path in [
            &paths.data_dir,
            &paths.config_dir,
            &paths.cache_dir,
            &paths.log_dir,
            &paths.plugin_dir,
        ] {
            assert!(path.is_dir(), "目录未创建：{}", path.display());
        }
    }
}
