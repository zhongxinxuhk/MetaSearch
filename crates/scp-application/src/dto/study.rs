// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 研究执行相关 DTO。
//!
//! 四表行结构本身即跨端契约（字段与数据库列一一对应，无隐藏字段），
//! 这里只放需要前端二次消费的派生结构。

use serde::{Deserialize, Serialize};

/// PRISMA 计数校验结果。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrismaCheckDTO {
    /// 检索命中合计（表 A 的 hit_count 之和）。
    pub hits_total: i64,
    /// IDENTIFIED 阶段登记数。
    pub identified: i64,
    /// 去重移除数。
    pub duplicates_removed: i64,
    /// 题目摘要筛选数。
    pub screened: i64,
    /// 题目摘要排除数。
    pub excluded_title_abstract: i64,
    /// 全文评估数。
    pub fulltext_assessed: i64,
    /// 全文排除合计。
    pub excluded_fulltext: i64,
    /// 最终纳入数。
    pub included: i64,
    /// 表 C 实际文章数。
    pub articles: i64,
    /// 不一致项；空表示全部自洽。
    pub issues: Vec<String>,
}
