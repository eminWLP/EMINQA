use crate::model::{RunReport, SCHEMA_VERSION, TestStatus};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegressionCase {
    pub schema_version: String,
    pub source_run_id: String,
    pub source_case_id: String,
    pub source_suite: String,
    pub target_path: String,
    pub title: String,
    pub repro_command: String,
    pub expected_outcome: String,
    pub observed_failure: Vec<String>,
    pub status_at_capture: TestStatus,
    pub immutable_policy_note: String,
}

/// Promotes a verified `FAIL` case from a `report.json` into a reusable,
/// persistent regression record without modifying security policies or
/// acceptance criteria.
pub fn promote_failure_to_regression(
    report_path: &Path,
    case_id: &str,
    out_path: &Path,
) -> Result<RegressionCase, String> {
    let text =
        fs::read_to_string(report_path).map_err(|e| format!("report.json okunamadı: {e}"))?;
    let report: RunReport =
        serde_json::from_str(&text).map_err(|e| format!("report.json ayrıştırılamadı: {e}"))?;

    let case = report
        .cases
        .iter()
        .find(|c| c.id == case_id)
        .ok_or_else(|| format!("rapor içinde case bulunamadı: {case_id}"))?;

    if case.status != TestStatus::Fail {
        return Err(format!(
            "yalnızca doğrulanmış FAIL vakaları regresyona dönüştürülebilir (durum: {:?})",
            case.status
        ));
    }

    let reg = RegressionCase {
        schema_version: SCHEMA_VERSION.to_string(),
        source_run_id: report.run_id,
        source_case_id: case.id.clone(),
        source_suite: report.suite_name,
        target_path: report.target_path,
        title: case.title.clone(),
        repro_command: case.repro_command.clone(),
        expected_outcome: case.expected_outcome.clone(),
        observed_failure: case.failures.clone(),
        status_at_capture: case.status,
        immutable_policy_note:
            "Bu kayıt güvenlik politikalarını veya yayın kriterlerini değiştiremez.".to_string(),
    };

    if let Some(parent) = out_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|e| format!("çıktı dizini oluşturulamadı: {e}"))?;
    }
    let json = serde_json::to_string_pretty(&reg)
        .map_err(|e| format!("regresyon JSON üretilemedi: {e}"))?;
    fs::write(out_path, json).map_err(|e| format!("regresyon dosyası yazılamadı: {e}"))?;
    Ok(reg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{
        CaseResult, OracleClaim, ProjectCategory, ReleaseDecision, ReleaseDecisionKind,
    };
    use std::collections::BTreeMap;

    #[test]
    fn promotes_only_fail_cases() {
        let dir = std::env::temp_dir().join(crate::time_util::unique_id("eminqa_reg_test"));
        fs::create_dir_all(&dir).expect("mkdir");
        let report_path = dir.join("report.json");
        let out_path = dir.join("reg.json");

        let report = RunReport {
            schema_version: SCHEMA_VERSION.to_string(),
            run_id: "r-reg".to_string(),
            suite_name: "s".to_string(),
            target_path: ".".to_string(),
            target_category: ProjectCategory::CliApp,
            source_fingerprint_sha256: "h".to_string(),
            started_at: "t0".to_string(),
            finished_at: "t1".to_string(),
            os: "windows".to_string(),
            environment_notes: vec![],
            model_used: "none".to_string(),
            tools_used: vec![],
            isolation_note: "n".to_string(),
            total_cases: 2,
            total_duration_ms: 1,
            captured_output_bytes: 0,
            counts: BTreeMap::new(),
            cases: vec![
                CaseResult {
                    id: "P1".to_string(),
                    title: "pass".to_string(),
                    status: TestStatus::Pass,
                    oracle_claim: OracleClaim::OutcomeProven,
                    expected_outcome: "e".to_string(),
                    actual_outcome: "a".to_string(),
                    exit_code: Some(0),
                    timed_out: false,
                    output_truncated: false,
                    duration_ms: 1,
                    action_steps: vec![],
                    failures: vec![],
                    unverified_notes: vec![],
                    repro_command: "ok".to_string(),
                    stdout_log: None,
                    stderr_log: None,
                },
                CaseResult {
                    id: "F1".to_string(),
                    title: "fail".to_string(),
                    status: TestStatus::Fail,
                    oracle_claim: OracleClaim::OutcomeProven,
                    expected_outcome: "4".to_string(),
                    actual_outcome: "5".to_string(),
                    exit_code: Some(0),
                    timed_out: false,
                    output_truncated: false,
                    duration_ms: 1,
                    action_steps: vec![],
                    failures: vec!["wrong math".to_string()],
                    unverified_notes: vec![],
                    repro_command: "node calc.js add 2 2".to_string(),
                    stdout_log: None,
                    stderr_log: None,
                },
            ],
            release_decision: ReleaseDecision {
                decision: ReleaseDecisionKind::Blocked,
                reasons: vec![],
            },
        };
        fs::write(&report_path, serde_json::to_string(&report).expect("ser")).expect("write");
        assert!(promote_failure_to_regression(&report_path, "P1", &out_path).is_err());
        let reg = promote_failure_to_regression(&report_path, "F1", &out_path).expect("promote");
        assert_eq!(reg.source_case_id, "F1");
        assert!(out_path.is_file());
        let _ = fs::remove_dir_all(&dir);
    }
}
