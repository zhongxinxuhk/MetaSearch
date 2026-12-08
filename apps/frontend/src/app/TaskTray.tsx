// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { useEffect, useRef, useState } from 'react';
import { Icon } from '@/components/Icon';
import { cancelTask, fetchTasks, subscribeTaskEvents } from '@/services/tasks';
import {
  isTerminal,
  statusLabel,
  type TaskDTO,
  type TaskEventDTO,
  type TaskStatus,
} from '@/types/task';
import './TaskTray.css';

function tone(status: TaskStatus): 'error' | 'success' | undefined {
  if (status === 'FAILED') {
    return 'error';
  }
  if (status === 'SUCCEEDED') {
    return 'success';
  }
  return undefined;
}

/** 底部任务托盘：仿 vCenter 的上拉栏。 */
export function TaskTray() {
  const [tasks, setTasks] = useState<TaskDTO[]>([]);
  const [expanded, setExpanded] = useState(false);
  const sequences = useRef<Record<string, number>>({});

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;

    const reload = () => {
      void fetchTasks()
        .then((list) => {
          if (active) {
            setTasks(list);
          }
        })
        .catch(() => {
          // 浏览器预览或内核未就绪时静默：顶部健康检查已有说明。
        });
    };

    reload();

    void subscribeTaskEvents((event: TaskEventDTO) => {
      const last = sequences.current[event.task_id] ?? 0;
      if (event.sequence <= last) {
        return;
      }
      sequences.current[event.task_id] = event.sequence;
      // 事件只作触发器，状态以 task_list 为准（广播 Lagged 也能自愈）。
      reload();
    }).then((dispose) => {
      if (active) {
        unlisten = dispose;
      } else {
        dispose();
      }
    });

    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  const running = tasks.filter((task) => !isTerminal(task.status)).length;
  const latest = tasks[tasks.length - 1];

  return (
    <div className="ms-tray">
      <button
        type="button"
        className="ms-tray__handle"
        onClick={() => {
          setExpanded((current) => !current);
        }}
        aria-expanded={expanded}
      >
        <Icon name="task" size={15} />
        <span>任务</span>
        <span className="ms-tray__badge" data-active={running > 0}>
          {running > 0 ? running : tasks.length}
        </span>
        <span className="ms-tray__latest">
          {latest ? `${latest.task_type} · ${statusLabel(latest.status)} · ${latest.stage}` : '暂无任务'}
        </span>
        <span className="ms-tray__chevron" data-expanded={expanded}>
          <Icon name="chevron-right" size={14} />
        </span>
      </button>

      {expanded ? (
        <div className="ms-tray__body">
          {tasks.length === 0 ? (
            <div className="ms-tray__empty">
              检索、导入、解析、分析等长任务会在此显示；当前没有运行中的任务。
            </div>
          ) : (
            tasks.map((task) => (
              <div className="ms-tray__row" key={task.task_id}>
                <div>
                  <div className="ms-tray__name">{task.task_type}</div>
                  <div className="ms-tray__stage">{task.stage}</div>
                </div>
                <div className="ms-tray__progress" title={`${Math.round(task.progress * 100)}%`}>
                  <div
                    className="ms-tray__progress-fill"
                    style={{ width: `${Math.round(task.progress * 100)}%` }}
                  />
                </div>
                <div className="ms-tray__status" data-tone={tone(task.status)}>
                  {statusLabel(task.status)}
                </div>
                {isTerminal(task.status) ? (
                  <span />
                ) : (
                  <button
                    type="button"
                    className="ms-tray__cancel"
                    onClick={() => {
                      void cancelTask(task.task_id).then(() => {
                        void fetchTasks().then(setTasks);
                      });
                    }}
                  >
                    取消
                  </button>
                )}
              </div>
            ))
          )}
        </div>
      ) : null}
    </div>
  );
}
