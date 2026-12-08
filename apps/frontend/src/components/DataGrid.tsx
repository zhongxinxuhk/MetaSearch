// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { useState } from 'react';

export type ColumnKind = 'text' | 'number' | 'bool' | 'select';

export interface Column {
  key: string;
  label: string;
  kind: ColumnKind;
  options?: readonly string[];
}

interface DataGridProps<T extends { id: string }> {
  columns: readonly Column[];
  rows: readonly T[];
  blank: () => Record<string, unknown>;
  onSave: (row: T) => Promise<void>;
  onDelete: (id: string) => Promise<void>;
  disabled?: boolean;
}

/**
 * 通用可编辑表格。
 *
 * 一次只编辑一行：点击「编辑」后该行变输入框，保存或取消后回到只读。
 * 这样既满足增删改查，又避免整表进入编辑态带来的误操作。
 */
export function DataGrid<T extends { id: string }>({
  columns,
  rows,
  blank,
  onSave,
  onDelete,
  disabled = false,
}: DataGridProps<T>) {
  const [draft, setDraft] = useState<Record<string, unknown> | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  function startEdit(row: T) {
    setError(null);
    setDraft({ ...(row as unknown as Record<string, unknown>) });
  }

  function startCreate() {
    setError(null);
    setDraft(blank());
  }

  function setField(key: string, value: unknown) {
    setDraft((current) => (current ? { ...current, [key]: value } : current));
  }

  async function save() {
    if (!draft) {
      return;
    }
    setBusy(true);
    try {
      await onSave(draft as unknown as T);
      setDraft(null);
      setError(null);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  async function remove(id: string) {
    setBusy(true);
    try {
      await onDelete(id);
      setError(null);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setBusy(false);
    }
  }

  const editingId = draft ? String(draft.id ?? '') : null;
  const isCreating = draft !== null && editingId === '';

  return (
    <div className="ms-grid">
      <div className="scp-study__toolbar">
        <button
          type="button"
          className="ms-button ms-button--ghost"
          disabled={disabled || busy || draft !== null}
          onClick={startCreate}
        >
          新增一行
        </button>
        {isCreating ? <span className="ms-card__hint">填写后点「保存」</span> : null}
      </div>

      {error ? <div className="ms-message ms-selectable">{error}</div> : null}

      <table className="ms-grid__table">
        <thead>
          <tr>
            {columns.map((column) => (
              <th key={column.key}>{column.label}</th>
            ))}
            <th>操作</th>
          </tr>
        </thead>
        <tbody>
          {isCreating && draft ? (
            <tr>
              {columns.map((column) => (
                <td key={column.key}>
                  <CellEditor column={column} draft={draft} onChange={setField} />
                </td>
              ))}
              <td>
                <div className="ms-grid__actions">
                  <button type="button" className="ms-grid__link" disabled={busy} onClick={save}>
                    保存
                  </button>
                  <button
                    type="button"
                    className="ms-grid__link ms-grid__link--danger"
                    disabled={busy}
                    onClick={() => {
                      setDraft(null);
                    }}
                  >
                    取消
                  </button>
                </div>
              </td>
            </tr>
          ) : null}

          {rows.map((row) => {
            const editing = editingId !== null && editingId === row.id && draft !== null;
            return (
              <tr key={row.id}>
                {columns.map((column) => (
                  <td key={column.key}>
                    {editing && draft ? (
                      <CellEditor column={column} draft={draft} onChange={setField} />
                    ) : (
                      display(row as unknown as Record<string, unknown>, column)
                    )}
                  </td>
                ))}
                <td>
                  <div className="ms-grid__actions">
                    {editing ? (
                      <>
                        <button
                          type="button"
                          className="ms-grid__link"
                          disabled={busy}
                          onClick={save}
                        >
                          保存
                        </button>
                        <button
                          type="button"
                          className="ms-grid__link ms-grid__link--danger"
                          disabled={busy}
                          onClick={() => {
                            setDraft(null);
                          }}
                        >
                          取消
                        </button>
                      </>
                    ) : (
                      <>
                        <button
                          type="button"
                          className="ms-grid__link"
                          disabled={disabled || busy || draft !== null}
                          onClick={() => {
                            startEdit(row);
                          }}
                        >
                          编辑
                        </button>
                        <button
                          type="button"
                          className="ms-grid__link ms-grid__link--danger"
                          disabled={disabled || busy}
                          onClick={() => {
                            void remove(row.id);
                          }}
                        >
                          删除
                        </button>
                      </>
                    )}
                  </div>
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>

      {rows.length === 0 && !isCreating ? (
        <div className="ms-empty">
          <span className="ms-empty__title">还没有数据</span>
          <span className="ms-empty__desc">点「新增一行」开始录入。</span>
        </div>
      ) : null}
    </div>
  );
}

interface CellEditorProps {
  column: Column;
  draft: Record<string, unknown>;
  onChange: (key: string, value: unknown) => void;
}

function CellEditor({ column, draft, onChange }: CellEditorProps) {
  const value = draft[column.key];

  if (column.kind === 'select') {
    return (
      <select
        className="ms-grid__cell--editing"
        value={String(value ?? '')}
        onChange={(event) => {
          onChange(column.key, event.target.value);
        }}
      >
        {(column.options ?? []).map((option) => (
          <option key={option} value={option}>
            {option}
          </option>
        ))}
      </select>
    );
  }

  if (column.kind === 'bool') {
    return (
      <select
        className="ms-grid__cell--editing"
        value={value === true ? 'true' : 'false'}
        onChange={(event) => {
          onChange(column.key, event.target.value === 'true');
        }}
      >
        <option value="true">是</option>
        <option value="false">否</option>
      </select>
    );
  }

  if (column.kind === 'number') {
    return (
      <input
        className="ms-grid__cell--editing"
        type="number"
        step="any"
        value={value === undefined || value === null ? '' : String(value)}
        onChange={(event) => {
          const raw = event.target.value;
          onChange(column.key, raw === '' ? 0 : Number(raw));
        }}
      />
    );
  }

  return (
    <input
      className="ms-grid__cell--editing"
      value={String(value ?? '')}
      onChange={(event) => {
        onChange(column.key, event.target.value);
      }}
    />
  );
}

function display(row: Record<string, unknown>, column: Column): string {
  const value = row[column.key];
  if (value === null || value === undefined || value === '') {
    return '—';
  }
  if (column.kind === 'bool') {
    return value === true ? '是' : '否';
  }
  return String(value);
}
