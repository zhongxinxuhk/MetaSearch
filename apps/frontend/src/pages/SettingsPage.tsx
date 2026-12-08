// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import { useCallback, useEffect, useState } from 'react';
import {
  CREDENTIAL_PROVIDERS,
  fetchCredentialStatus,
  removeCredential,
  saveCredential,
  toErrorMessage,
  type CredentialProvider,
} from '@/services/credentials';
import './SettingsPage.css';

type MessageTone = 'error' | 'success';

/**
 * 凭证设置页（PF-10 的界面入口）。
 *
 * 关键约束：输入框是 `type="password"`；保存成功后立刻清空 state，
 * 组件重渲染时明文不再存在于 React 状态树里。
 */
export function SettingsPage() {
  const [statuses, setStatuses] = useState<Record<string, boolean>>({});
  const [secrets, setSecrets] = useState<Record<string, string>>({});
  const [messages, setMessages] = useState<Record<string, string>>({});
  const [tones, setTones] = useState<Record<string, MessageTone>>({});
  const [busy, setBusy] = useState<string | null>(null);

  const setMessage = useCallback((id: string, text: string, tone: MessageTone) => {
    setMessages((current) => ({ ...current, [id]: text }));
    setTones((current) => ({ ...current, [id]: tone }));
  }, []);

  const refresh = useCallback(async () => {
    const next: Record<string, boolean> = {};
    for (const provider of CREDENTIAL_PROVIDERS) {
      try {
        next[provider.id] = await fetchCredentialStatus(provider.id);
      } catch {
        next[provider.id] = false;
      }
    }
    setStatuses(next);
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  async function save(provider: CredentialProvider) {
    const secret = secrets[provider.id] ?? '';
    if (secret.trim().length === 0) {
      setMessage(provider.id, '请先输入密钥', 'error');
      return;
    }

    setBusy(provider.id);
    try {
      await saveCredential(provider.id, secret);
      setSecrets((current) => ({ ...current, [provider.id]: '' }));
      setMessage(provider.id, '已保存到系统钥匙库', 'success');
      await refresh();
    } catch (error) {
      setMessage(provider.id, toErrorMessage(error), 'error');
    } finally {
      setBusy(null);
    }
  }

  async function remove(provider: CredentialProvider) {
    setBusy(provider.id);
    try {
      await removeCredential(provider.id);
      setMessage(provider.id, '已删除', 'success');
      await refresh();
    } catch (error) {
      setMessage(provider.id, toErrorMessage(error), 'error');
    } finally {
      setBusy(null);
    }
  }

  return (
    <section className="ms-card ms-settings">
      <div className="ms-card__header">
        <span className="ms-card__title">密钥与凭证</span>
        <span className="ms-card__hint">PF-10 · 系统钥匙库</span>
      </div>
      <p className="ms-settings__intro">
        凭证只保存在系统钥匙库（macOS Keychain / Windows Credential Manager / Linux Secret
        Service）。应用数据库只记录引用，界面不回显明文。浏览器预览模式下命令不可用属预期行为。
      </p>

      {CREDENTIAL_PROVIDERS.map((provider) => {
        const configured = statuses[provider.id] ?? false;
        const message = messages[provider.id];
        const tone = tones[provider.id];
        const isBusy = busy === provider.id;

        return (
          <div className="ms-provider" key={provider.id}>
            <div className="ms-provider__name">
              {provider.label}
              <span className="ms-provider__state" data-configured={configured}>
                {configured ? '已配置' : '未配置'}
              </span>
            </div>
            <button
              type="button"
              className="ms-button ms-button--ghost"
              disabled={isBusy || !configured}
              onClick={() => {
                void remove(provider);
              }}
            >
              删除
            </button>

            <span className="ms-provider__hint">{provider.hint}</span>

            <div className="ms-provider__form">
              <input
                className="ms-input"
                type="password"
                autoComplete="off"
                aria-label={`${provider.label} 密钥`}
                placeholder={configured ? '已配置，输入可覆盖' : '输入密钥'}
                value={secrets[provider.id] ?? ''}
                onChange={(event) => {
                  setSecrets((current) => ({ ...current, [provider.id]: event.target.value }));
                }}
              />
              <button
                type="button"
                className="ms-button ms-button--primary"
                disabled={isBusy}
                onClick={() => {
                  void save(provider);
                }}
              >
                保存
              </button>
            </div>

            {message ? (
              <span className="ms-provider__message" data-tone={tone ?? 'error'}>
                {message}
              </span>
            ) : null}
          </div>
        );
      })}
    </section>
  );
}
