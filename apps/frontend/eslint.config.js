// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

import js from '@eslint/js';
import globals from 'globals';
import tseslint from 'typescript-eslint';

// 说明：暂不启用 typescript-eslint 的 type-aware 规则（需要额外 tsconfig 工程引用，
// 会显著拖慢 lint）。等前端规模上来、需要检查 floating promise 时再开。
export default tseslint.config(
  {
    ignores: ['dist/**', 'node_modules/**', 'src/types/generated/**'],
  },
  js.configs.recommended,
  ...tseslint.configs.recommended,
  {
    files: ['**/*.{ts,tsx}'],
    languageOptions: {
      globals: globals.browser,
      parserOptions: {
        ecmaFeatures: { jsx: true },
      },
    },
    rules: {
      // 与 AGENTS.md 7.1 对齐：禁用 any，外部数据先用 unknown 再收窄。
      '@typescript-eslint/no-explicit-any': 'error',
      '@typescript-eslint/consistent-type-imports': 'error',
      'no-console': ['warn', { allow: ['warn', 'error'] }],
      eqeqeq: ['error', 'always'],
    },
  },
);
