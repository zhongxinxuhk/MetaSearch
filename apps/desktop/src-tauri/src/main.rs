// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! SCP 桌面入口。
//!
//! 职责只有三件：启动内核、把应用服务注入 Tauri 状态、注册命令。
//! **不写业务逻辑**（AGENTS.md 5.2 D-05）。
//!
//! 启动顺序：
//! 1. `main` → `run`
//! 2. `setup` 阶段同步启动内核（建目录、开库、跑迁移、驱动状态机），耗时在毫秒级
//! 3. 内核失败直接让进程退出并打印原因——不允许"窗口开了但内核没起来"的半死状态
//! 4. 注入 `Arc<AppService>`，前端通过 `system_health` 拿到自检结果

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use std::error::Error;
use std::sync::Arc;

use scp_application::AppService;
use scp_kernel::BootOptions;
use tauri::{Emitter, Manager};

fn main() {
    if let Err(err) = run() {
        eprintln!("SCP 启动失败：{err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // `tauri::async_runtime` 内部复用 Tokio，内核里的 SQLx 需要它。
            let service =
                tauri::async_runtime::block_on(AppService::start(BootOptions::default()))?;

            tracing::info!(
                state = service.state().code(),
                "桌面壳已注入应用服务，等待前端调用"
            );

            // 任务事件桥：内核产生的 TaskEventDTO 原样发到前端事件总线。
            // 前端按 sequence 合并；若广播落后会调 task_list 补齐。
            let mut task_events = service.subscribe_tasks();
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                while let Ok(event) = task_events.recv().await {
                    if let Err(err) = handle.emit("task-event", event) {
                        tracing::warn!(error = %err, "任务事件转发前端失败");
                    }
                }
            });

            app.manage(Arc::new(service));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::system_health,
            commands::system_lifecycle_state,
            commands::credential_status,
            commands::credential_set,
            commands::credential_delete,
            commands::task_list,
            commands::task_get,
            commands::task_cancel,
            commands::project_create,
            commands::project_open,
            commands::project_close,
            commands::project_list,
            commands::project_rename,
            commands::project_forget,
            commands::protocol_list,
            commands::protocol_save,
            commands::study_list_search_records,
            commands::study_save_search_record,
            commands::study_delete_search_record,
            commands::study_list_screening_counts,
            commands::study_save_screening_count,
            commands::study_delete_screening_count,
            commands::study_list_articles,
            commands::study_save_article,
            commands::study_delete_article,
            commands::study_list_effect_data,
            commands::study_save_effect_data,
            commands::study_delete_effect_data,
            commands::study_prisma_check,
            commands::study_export_xlsx,
            commands::workspace_tabs,
            commands::workspace_tab_open,
            commands::workspace_tab_close,
            commands::workspace_tab_touch,
            commands::workspace_state_get,
            commands::workspace_state_set,
        ])
        .run(tauri::generate_context!())?;

    Ok(())
}
