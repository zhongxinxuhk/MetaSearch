// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 任务引擎实现。
//!
//! 状态变更与事件发送在同一把写锁内完成，保证「状态」与「序号」始终一致——
//! 如果先改状态后发事件，中间订阅者可能看到一个 sequence 对不上的快照。

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};

use tokio::sync::broadcast;
use ulid::Ulid;

use crate::error::TaskError;
use crate::model::{TaskDTO, TaskEventDTO, TaskEventType, TaskStatus, now_rfc3339};

/// 事件通道容量。落后超过这个数量的订阅者会收到 `Lagged`，
/// 必须按 `task_list` 补状态（这就是 sequence 存在的意义）。
pub const EVENT_CHANNEL_CAPACITY: usize = 256;

#[derive(Debug)]
struct TaskRecord {
    dto: TaskDTO,
    sequence: u64,
    cancelled: Arc<AtomicBool>,
}

/// 任务引擎。
#[derive(Debug)]
pub struct TaskEngine {
    tasks: RwLock<HashMap<String, TaskRecord>>,
    sender: broadcast::Sender<TaskEventDTO>,
}

impl Default for TaskEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl TaskEngine {
    /// 构造引擎与事件通道。
    #[must_use]
    pub fn new() -> Self {
        let (sender, _) = broadcast::channel(EVENT_CHANNEL_CAPACITY);
        Self {
            tasks: RwLock::new(HashMap::new()),
            sender,
        }
    }

    /// 创建任务，立即返回 `TaskDTO` 并发出 `created` 事件。
    pub fn create(
        &self,
        task_type: impl Into<String>,
        stage: impl Into<String>,
    ) -> Result<TaskDTO, TaskError> {
        let mut tasks = self.tasks.write().map_err(|_| TaskError::LockPoisoned)?;
        let now = now_rfc3339();
        let task_id = Ulid::new().to_string();
        let dto = TaskDTO {
            task_id: task_id.clone(),
            task_type: task_type.into(),
            status: TaskStatus::Created,
            stage: stage.into(),
            progress: 0.0,
            message: None,
            created_at: now.clone(),
            updated_at: now.clone(),
        };

        tasks.insert(
            task_id.clone(),
            TaskRecord {
                dto: dto.clone(),
                sequence: 1,
                cancelled: Arc::new(AtomicBool::new(false)),
            },
        );

        let event = TaskEventDTO {
            task_id: task_id.clone(),
            event_id: Ulid::new().to_string(),
            sequence: 1,
            event_type: TaskEventType::Created,
            stage: dto.stage.clone(),
            progress: 0.0,
            message: None,
            timestamp: now,
        };
        drop(tasks);
        let _ = self.sender.send(event);

        Ok(dto)
    }

    /// 开始执行。
    pub fn start(&self, task_id: &str) -> Result<(), TaskError> {
        self.emit_event(task_id, TaskEventType::Started, None, |dto| {
            dto.status = TaskStatus::Running
        })
    }

    /// 更新进度。进度必须落在 0.0–1.0，避免前端算出负数的进度条宽度。
    pub fn progress(
        &self,
        task_id: &str,
        stage: &str,
        progress: f64,
        message: Option<String>,
    ) -> Result<(), TaskError> {
        if !progress.is_finite() || !(0.0..=1.0).contains(&progress) {
            return Err(TaskError::InvalidProgress { value: progress });
        }
        self.emit_event(task_id, TaskEventType::Progress, message, |dto| {
            dto.stage = stage.to_owned();
            dto.progress = progress;
        })
    }

    /// 检查点已落盘。阶段可更新，状态保持不变。
    pub fn checkpoint(&self, task_id: &str, stage: &str) -> Result<(), TaskError> {
        self.emit_event(task_id, TaskEventType::Checkpoint, None, |dto| {
            dto.stage = stage.to_owned();
        })
    }

    /// 进入等待用户确认状态。
    pub fn wait(&self, task_id: &str, message: Option<String>) -> Result<(), TaskError> {
        self.emit_event(task_id, TaskEventType::Progress, message, |dto| {
            dto.status = TaskStatus::Waiting
        })
    }

    /// 非致命警告，不中断任务。
    pub fn warn(&self, task_id: &str, message: impl Into<String>) -> Result<(), TaskError> {
        self.emit_event(
            task_id,
            TaskEventType::Warning,
            Some(message.into()),
            |_| {},
        )
    }

    /// 成功完成。
    pub fn succeed(&self, task_id: &str, message: Option<String>) -> Result<(), TaskError> {
        self.emit_event(task_id, TaskEventType::Completed, message, |dto| {
            dto.status = TaskStatus::Succeeded;
            dto.progress = 1.0;
        })
    }

    /// 失败。错误信息中不得带凭证或完整路径。
    pub fn fail(&self, task_id: &str, message: impl Into<String>) -> Result<(), TaskError> {
        self.emit_event(
            task_id,
            TaskEventType::Failed,
            Some(message.into()),
            |dto| dto.status = TaskStatus::Failed,
        )
    }

    /// 取消任务。设置取消标志并进入终态；重复取消或取消终态任务返回错误。
    pub fn cancel(&self, task_id: &str) -> Result<(), TaskError> {
        {
            let tasks = self.tasks.read().map_err(|_| TaskError::LockPoisoned)?;
            let record = tasks.get(task_id).ok_or_else(|| TaskError::NotFound {
                task_id: task_id.to_owned(),
            })?;
            record.cancelled.store(true, Ordering::SeqCst);
        }
        self.emit_event(task_id, TaskEventType::Cancelled, None, |dto| {
            dto.status = TaskStatus::Cancelled
        })
    }

    /// 任务是否被请求取消。工作线程应在每个检查点调用它。
    pub fn is_cancelled(&self, task_id: &str) -> Result<bool, TaskError> {
        let tasks = self.tasks.read().map_err(|_| TaskError::LockPoisoned)?;
        let record = tasks.get(task_id).ok_or_else(|| TaskError::NotFound {
            task_id: task_id.to_owned(),
        })?;
        Ok(record.cancelled.load(Ordering::SeqCst))
    }

    /// 查询单个任务。
    #[must_use]
    pub fn get(&self, task_id: &str) -> Option<TaskDTO> {
        let tasks = self.tasks.read().ok()?;
        tasks.get(task_id).map(|record| record.dto.clone())
    }

    /// 列出全部任务，按 ULID（即创建时间）升序。
    #[must_use]
    pub fn list(&self) -> Vec<TaskDTO> {
        let tasks = match self.tasks.read() {
            Ok(guard) => guard,
            Err(_) => return Vec::new(),
        };
        let mut items: Vec<TaskDTO> = tasks.values().map(|record| record.dto.clone()).collect();
        items.sort_by(|a, b| a.task_id.cmp(&b.task_id));
        items
    }

    /// 订阅任务事件。
    #[must_use]
    pub fn subscribe(&self) -> broadcast::Receiver<TaskEventDTO> {
        self.sender.subscribe()
    }

    fn emit_event<F>(
        &self,
        task_id: &str,
        event_type: TaskEventType,
        message: Option<String>,
        change: F,
    ) -> Result<(), TaskError>
    where
        F: FnOnce(&mut TaskDTO),
    {
        let mut tasks = self.tasks.write().map_err(|_| TaskError::LockPoisoned)?;
        let event = {
            let record = tasks.get_mut(task_id).ok_or_else(|| TaskError::NotFound {
                task_id: task_id.to_owned(),
            })?;

            if record.dto.status.is_terminal() {
                return Err(TaskError::TerminalState {
                    task_id: task_id.to_owned(),
                    status: record.dto.status,
                });
            }

            change(&mut record.dto);
            record.dto.updated_at = now_rfc3339();
            record.sequence += 1;

            TaskEventDTO {
                task_id: task_id.to_owned(),
                event_id: Ulid::new().to_string(),
                sequence: record.sequence,
                event_type,
                stage: record.dto.stage.clone(),
                progress: record.dto.progress,
                message,
                timestamp: record.dto.updated_at.clone(),
            }
        };
        // 没有订阅者时 send 返回 Err，这在启动阶段完全正常；有订阅者则必须送达。
        let _ = self.sender.send(event);

        tracing::debug!(task_id, ?event_type, "任务事件已广播");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn created(engine: &TaskEngine) -> TaskDTO {
        engine.create("search_run", "prepare").expect("创建任务")
    }

    #[test]
    fn create_and_query() {
        let engine = TaskEngine::new();
        let task = created(&engine);

        assert_eq!(task.status, TaskStatus::Created);
        assert_eq!(task.progress, 0.0);
        assert_eq!(
            engine.get(&task.task_id).expect("查询").status,
            TaskStatus::Created
        );
        assert_eq!(engine.list().len(), 1);
    }

    #[test]
    fn task_ids_are_unique_and_time_sortable() {
        let engine = TaskEngine::new();
        let first = created(&engine);
        let second = created(&engine);
        assert_ne!(first.task_id, second.task_id);
        // 同一毫秒内的 ULID 随机部分无序，只比较时间戳部分。
        let first_time = Ulid::from_string(&first.task_id)
            .expect("解析 ULID")
            .timestamp_ms();
        let second_time = Ulid::from_string(&second.task_id)
            .expect("解析 ULID")
            .timestamp_ms();
        assert!(first_time <= second_time, "ULID 时间戳不应倒退");
    }

    #[test]
    fn events_are_sequential() {
        let engine = TaskEngine::new();
        let mut receiver = engine.subscribe();
        let task = created(&engine);

        engine.start(&task.task_id).expect("开始");
        engine
            .progress(&task.task_id, "fetch", 0.5, Some("抓取中".to_owned()))
            .expect("进度");
        engine.succeed(&task.task_id, None).expect("完成");

        let events: Vec<TaskEventDTO> = (0..4)
            .map(|_| receiver.try_recv().expect("事件应已送达"))
            .collect();

        assert_eq!(events.len(), 4);
        for (index, event) in events.iter().enumerate() {
            assert_eq!(event.task_id, task.task_id);
            assert_eq!(event.sequence, (index + 1) as u64, "序号必须连续");
        }
        assert_eq!(events[0].event_type, TaskEventType::Created);
        assert_eq!(events[1].event_type, TaskEventType::Started);
        assert_eq!(events[3].event_type, TaskEventType::Completed);
        assert!((events[3].progress - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn cancel_sets_flag_and_terminal_state() {
        let engine = TaskEngine::new();
        let task = created(&engine);

        assert!(!engine.is_cancelled(&task.task_id).expect("查询取消标志"));
        engine.start(&task.task_id).expect("开始");
        engine.cancel(&task.task_id).expect("取消");

        assert!(engine.is_cancelled(&task.task_id).expect("查询取消标志"));
        assert_eq!(
            engine.get(&task.task_id).expect("查询").status,
            TaskStatus::Cancelled
        );
        assert!(matches!(
            engine.progress(&task.task_id, "run", 0.8, None),
            Err(TaskError::TerminalState { .. })
        ));
    }

    #[test]
    fn rejects_invalid_progress() {
        let engine = TaskEngine::new();
        let task = created(&engine);
        assert!(matches!(
            engine.progress(&task.task_id, "run", -0.1, None),
            Err(TaskError::InvalidProgress { .. })
        ));
        assert!(matches!(
            engine.progress(&task.task_id, "run", 1.2, None),
            Err(TaskError::InvalidProgress { .. })
        ));
        assert!(matches!(
            engine.progress(&task.task_id, "run", f64::NAN, None),
            Err(TaskError::InvalidProgress { .. })
        ));
    }

    #[test]
    fn unknown_task_is_rejected() {
        let engine = TaskEngine::new();
        assert!(matches!(
            engine.start("missing"),
            Err(TaskError::NotFound { .. })
        ));
        assert!(matches!(
            engine.cancel("missing"),
            Err(TaskError::NotFound { .. })
        ));
    }

    #[test]
    fn multiple_subscribers_receive_the_same_events() {
        let engine = TaskEngine::new();
        let mut first = engine.subscribe();
        let mut second = engine.subscribe();
        let task = created(&engine);

        engine.start(&task.task_id).expect("开始");

        let a = first.try_recv().expect("订阅者 A");
        let b = second.try_recv().expect("订阅者 B");
        assert_eq!(a.sequence, b.sequence);
        assert_eq!(a.event_id, b.event_id);
    }
}
