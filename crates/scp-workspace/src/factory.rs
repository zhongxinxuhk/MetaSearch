// Copyright (c) 2026 Zhongxin Xu <xuzhongxin@sec.hn.cn>
// SPDX-License-Identifier: Apache-2.0
// Repository: https://github.com/zhongxinxuhk/scientific-computing-platform

//! 研究方案构造规则（纯函数，无 IO）。
//!
//! 把校验放在「造对象」的那一刻，仓储拿到的方案一定是合法的。

use crate::error::WorkspaceError;
use crate::model::{Framework, ProtocolId, ProtocolInput, ProtocolVersion, now_rfc3339};

/// 由合法输入构造研究方案 v1。
///
/// 校验规则：
/// - 人群与结局必填（检索策略的基础）；
/// - PICO 必须填干预，PECO 必须填暴露。
pub fn build_protocol(
    input: &ProtocolInput,
    project_id: &str,
) -> Result<ProtocolVersion, WorkspaceError> {
    let required = |field: &'static str, value: &str| -> Result<(), WorkspaceError> {
        if value.trim().is_empty() {
            Err(WorkspaceError::InvalidInput {
                field,
                reason: "不能为空",
            })
        } else {
            Ok(())
        }
    };

    required("population", &input.population)?;
    required("outcome", &input.outcome)?;
    match input.framework {
        Framework::Pico => required("intervention", &input.intervention)?,
        Framework::Peco => required("exposure", &input.exposure)?,
    }

    Ok(ProtocolVersion {
        id: ProtocolId::new(),
        project_id: project_id.to_owned(),
        version: 1,
        framework: input.framework,
        population: input.population.trim().to_owned(),
        intervention: input.intervention.trim().to_owned(),
        exposure: input.exposure.trim().to_owned(),
        comparator: input.comparator.trim().to_owned(),
        outcome: input.outcome.trim().to_owned(),
        created_at: now_rfc3339(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(framework: Framework) -> ProtocolInput {
        ProtocolInput {
            framework,
            population: "系统综述作者".to_owned(),
            intervention: "AI 辅助筛选".to_owned(),
            exposure: "使用 AI 工具".to_owned(),
            comparator: "人工筛选".to_owned(),
            outcome: "筛选一致性".to_owned(),
        }
    }

    #[test]
    fn builds_version_one() {
        let protocol = build_protocol(&input(Framework::Pico), "P1").expect("合法输入");
        assert_eq!(protocol.version, 1);
        assert_eq!(protocol.project_id, "P1");
        assert_eq!(protocol.framework, Framework::Pico);
    }

    #[test]
    fn pico_requires_intervention() {
        let mut value = input(Framework::Pico);
        value.intervention.clear();
        assert!(matches!(
            build_protocol(&value, "P1"),
            Err(WorkspaceError::InvalidInput {
                field: "intervention",
                ..
            })
        ));
    }

    #[test]
    fn peco_requires_exposure_not_intervention() {
        let mut value = input(Framework::Peco);
        value.intervention.clear();
        assert!(build_protocol(&value, "P1").is_ok());

        let mut value = input(Framework::Peco);
        value.exposure.clear();
        assert!(build_protocol(&value, "P1").is_err());
    }

    #[test]
    fn requires_population_and_outcome() {
        let mut value = input(Framework::Pico);
        value.population.clear();
        assert!(build_protocol(&value, "P1").is_err());

        let mut value = input(Framework::Pico);
        value.outcome.clear();
        assert!(build_protocol(&value, "P1").is_err());
    }
}
