// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! Tauri 构建脚本。
//!
//! 做两件事：生成命令与权限的 schema、把 `tauri.conf.json` 与图标打包进二进制。
//! 这里的代码在编译期执行，不参与运行时逻辑。

fn main() {
    tauri_build::build();
}
