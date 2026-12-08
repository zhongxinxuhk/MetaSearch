// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 项目锁。
//!
//! 同一项目被多个进程打开时，必须通过项目锁和数据库协调机制控制写入
//! （实施文档 4.3）。本实现用**文件独占锁**（`fs2`）：锁随进程退出自动释放，
//! 崩溃不会留下死锁，也不需要自己判断 PID 是否存活。

use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};

use fs2::FileExt;

use crate::error::WorkspaceError;

/// 锁文件名。
pub const LOCK_FILE: &str = "project.lock";

/// 项目锁。持有期间独占写权限，析构时释放。
#[derive(Debug)]
pub struct ProjectLock {
    path: PathBuf,
    file: Option<File>,
}

impl ProjectLock {
    /// 尝试获取独占锁。
    ///
    /// 已被其它进程持有 → 返回 [`WorkspaceError::Locked`]。
    pub fn acquire(locks_dir: &Path) -> Result<Self, WorkspaceError> {
        std::fs::create_dir_all(locks_dir).map_err(|err| WorkspaceError::Storage {
            context: format!("创建锁目录失败：{err}"),
        })?;
        let path = locks_dir.join(LOCK_FILE);

        let file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(&path)
            .map_err(|err| WorkspaceError::Storage {
                context: format!("打开项目锁失败：{err}"),
            })?;

        FileExt::try_lock_exclusive(&file).map_err(|_err| WorkspaceError::Locked {
            pid: std::process::id(),
        })?;

        Ok(Self {
            path,
            file: Some(file),
        })
    }

    /// 锁文件路径。
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for ProjectLock {
    fn drop(&mut self) {
        if let Some(file) = self.file.take() {
            let _ = FileExt::unlock(&file);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acquires_and_releases() {
        let dir = tempfile::tempdir().expect("创建临时目录");
        let locks = dir.path().join("locks");

        let lock = ProjectLock::acquire(&locks).expect("获取锁");
        assert!(lock.path().is_file());
        drop(lock);
    }

    #[test]
    fn second_acquire_is_rejected() {
        // flock 绑定在打开的文件描述上，同进程重新打开同一文件也会冲突。
        // 这正好挡住「同一项目被打开两次」的误操作。
        let dir = tempfile::tempdir().expect("创建临时目录");
        let locks = dir.path().join("locks");
        let _first = ProjectLock::acquire(&locks).expect("获取锁");
        assert!(matches!(
            ProjectLock::acquire(&locks),
            Err(WorkspaceError::Locked { .. })
        ));
    }
}
