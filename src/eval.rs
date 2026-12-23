use crate::model::{RunReport, TestStatus};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnswerKey {
    pub schema_version: String,
    pub name: String,
    /// Map from case ID to whether the fixture case is ACTUALLY buggy (`true` = defect exists).
    pub expected_defects: BTreeMap<String, bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalMetrics {
    pub name: String,
    pub total_evaluated: usize,
    pub true_positives: usize,
    pub false_positives: usize,
    pub true_negatives: usize,
    pub false_negatives: usize,
    pub unresolved_case_ids: Vec<String>,
    pub precision: f64,
    pub recall: f64,
    pub f1: f64,
    pub missing_case_ids: Vec<String>,
    pub model_calls: usize,
    pub extra_cost_usd: f64,
}

/// Evaluates an EminQA `report.json` against a separate ground-truth `AnswerKey`.
pub fn evaluate_against_key(report_path: &Path, key_path: &Path) -> Result<EvalMetrics, String> {
    let report_text =
        fs::read_to_string(report_path).map_err(|e| format!("report.json okunamadı: {e}"))?;
    let report: RunReport = serde_json::from_str(&report_text)
        .map_err(|e| format!("report.json ayrıştırılamadı: {e}"))?;

    let key_text =
        fs::read_to_string(key_path).map_err(|e| format!("cevap anahtarı okunamadı: {e}"))?;
    let key: AnswerKey = serde_json::from_str(&key_text)
        .map_err(|e| format!("cevap anahtarı ayrıştırılamadı: {e}"))?;

    let mut actual_map: BTreeMap<&str, TestStatus> = BTreeMap::new();
    for c in &report.cases {
        actual_map.insert(c.id.as_str(), c.status);
    }

    let (mut tp, mut fp, mut tn, mut fn_count) = (0usize, 0usize, 0usize, 0usize);
    let mut missing = Vec::new();
    let mut unresolved = Vec::new();

    for (id, &is_buggy) in &key.expected_defects {
        let Some(&status) = actual_map.get(id.as_str()) else {
            missing.push(id.clone());
            continue;
        };
        let flagged_defect = match status {
            TestStatus::Fail => true,
            TestStatus::Pass => false,
            TestStatus::NotRun
            | TestStatus::Unsupported
            | TestStatus::Inconclusive
            | TestStatus::Flaky
            | TestStatus::Blocked => {
                unresolved.push(id.clone());
                continue;
            }
        };
        match (is_buggy, flagged_defect) {
            (true, true) => tp += 1,
            (false, true) => fp += 1,
            (false, false) => tn += 1,
            (true, false) => fn_count += 1,
        }
    }

    let (precision, recall, f1) = metrics_from_counts(tp, fp, fn_count);

    Ok(EvalMetrics {
        name: key.name,
        total_evaluated: tp + fp + tn + fn_count,
        true_positives: tp,
        false_positives: fp,
        true_negatives: tn,
        false_negatives: fn_count,
        unresolved_case_ids: unresolved,
        precision,
        recall,
        f1,
        missing_case_ids: missing,
        model_calls: 0,
        extra_cost_usd: 0.0,
    })
}

fn metrics_from_counts(tp: usize, fp: usize, fn_count: usize) -> (f64, f64, f64) {
    let precision = if tp + fp == 0 {
        0.0
    } else {
        tp as f64 / (tp + fp) as f64
    };
    let recall = if tp + fn_count == 0 {
        0.0
    } else {
        tp as f64 / (tp + fn_count) as f64
    };
    let f1 = if precision + recall == 0.0 {
        0.0
    } else {
        2.0 * precision * recall / (precision + recall)
    };

    (precision, recall, f1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{
        CaseResult, OracleClaim, ProjectCategory, ReleaseDecision, ReleaseDecisionKind,
        SCHEMA_VERSION,
    };

    #[test]
    fn computes_precision_recall_f1() {
        let dir = std::env::temp_dir().join(crate::time_util::unique_id("eminqa_eval_test"));
        fs::create_dir_all(&dir).expect("mkdir");
        let report_path = dir.join("report.json");
        let key_path = dir.join("key.json");

        let report = RunReport {
            schema_version: SCHEMA_VERSION.to_string(),
            run_id: "r1".to_string(),
            suite_name: "s".to_string(),
            target_path: ".".to_string(),
            target_category: ProjectCategory::CliApp,
            source_fingerprint_sha256: "x".to_string(),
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
                    id: "C1".to_string(),
                    title: "good".to_string(),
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
                    repro_command: "x".to_string(),
                    stdout_log: None,
                    stderr_log: None,
                },
                CaseResult {
                    id: "C2".to_string(),
                    title: "bad".to_string(),
                    status: TestStatus::Fail,
                    oracle_claim: OracleClaim::OutcomeProven,
                    expected_outcome: "e".to_string(),
                    actual_outcome: "a".to_string(),
                    exit_code: Some(1),
                    timed_out: false,
                    output_truncated: false,
                    duration_ms: 1,
                    action_steps: vec![],
                    failures: vec!["boom".to_string()],
                    unverified_notes: vec![],
                    repro_command: "x".to_string(),
                    stdout_log: None,
                    stderr_log: None,
                },
                CaseResult {
                    id: "C3".to_string(),
                    title: "false positive".to_string(),
                    status: TestStatus::Fail,
                    oracle_claim: OracleClaim::OutcomeProven,
                    expected_outcome: "e".to_string(),
                    actual_outcome: "a".to_string(),
                    exit_code: Some(1),
                    timed_out: false,
                    output_truncated: false,
                    duration_ms: 1,
                    action_steps: vec![],
                    failures: vec!["boom".to_string()],
                    unverified_notes: vec![],
                    repro_command: "x".to_string(),
                    stdout_log: None,
                    stderr_log: None,
                },
                CaseResult {
                    id: "C4".to_string(),
                    title: "false negative".to_string(),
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
                    repro_command: "x".to_string(),
                    stdout_log: None,
                    stderr_log: None,
                },
                CaseResult {
                    id: "C5".to_string(),
                    title: "true positive".to_string(),
                    status: TestStatus::Fail,
                    oracle_claim: OracleClaim::OutcomeProven,
                    expected_outcome: "e".to_string(),
                    actual_outcome: "a".to_string(),
                    exit_code: Some(1),
                    timed_out: false,
                    output_truncated: false,
                    duration_ms: 1,
                    action_steps: vec![],
                    failures: vec!["boom".to_string()],
                    unverified_notes: vec![],
                    repro_command: "x".to_string(),
                    stdout_log: None,
                    stderr_log: None,
                },
                CaseResult {
                    id: "C6".to_string(),
                    title: "second false positive".to_string(),
                    status: TestStatus::Pass,
                    oracle_claim: OracleClaim::OutcomeProven,
                    expected_outcome: "e".to_string(),
                    actual_outcome: "a".to_string(),
                    exit_code: None,
                    timed_out: false,
                    output_truncated: false,
                    duration_ms: 1,
                    action_steps: vec![],
                    failures: vec![],
                    unverified_notes: vec![],
                    repro_command: "x".to_string(),
                    stdout_log: None,
                    stderr_log: None,
                },
                CaseResult {
                    id: "C7".to_string(),
                    title: "second false negative".to_string(),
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
                    repro_command: "x".to_string(),
                    stdout_log: None,
                    stderr_log: None,
                },
                CaseResult {
                    id: "C8".to_string(),
                    title: "uncertain".to_string(),
                    status: TestStatus::Inconclusive,
                    oracle_claim: OracleClaim::OutcomeUnverified,
                    expected_outcome: "e".to_string(),
                    actual_outcome: "unknown".to_string(),
                    exit_code: None,
                    timed_out: false,
                    output_truncated: false,
                    duration_ms: 0,
                    action_steps: vec![],
                    failures: vec![],
                    unverified_notes: vec!["insufficient evidence".to_string()],
                    repro_command: "x".to_string(),
                    stdout_log: None,
                    stderr_log: None,
                },
                CaseResult {
                    id: "C9".to_string(),
                    title: "blocked".to_string(),
                    status: TestStatus::Blocked,
                    oracle_claim: OracleClaim::OutcomeUnverified,
                    expected_outcome: "e".to_string(),
                    actual_outcome: "not run".to_string(),
                    exit_code: None,
                    timed_out: false,
                    output_truncated: false,
                    duration_ms: 0,
                    action_steps: vec![],
                    failures: vec![],
                    unverified_notes: vec!["blocked by policy".to_string()],
                    repro_command: "x".to_string(),
                    stdout_log: None,
                    stderr_log: None,
                },
            ],
            release_decision: ReleaseDecision {
                decision: ReleaseDecisionKind::Blocked,
                reasons: vec![],
            },
        };
        let key = AnswerKey {
            schema_version: SCHEMA_VERSION.to_string(),
            name: "unit".to_string(),
            expected_defects: BTreeMap::from([
                ("C1".to_string(), false),
                ("C2".to_string(), true),
                ("C3".to_string(), false),
                ("C4".to_string(), true),
                ("C5".to_string(), true),
                ("C6".to_string(), true),
                ("C7".to_string(), true),
                ("C8".to_string(), true),
                ("C9".to_string(), false),
                ("MISSING".to_string(), true),
            ]),
        };
        fs::write(&report_path, serde_json::to_string(&report).expect("ser")).expect("w1");
        fs::write(&key_path, serde_json::to_string(&key).expect("ser")).expect("w2");

        let m = evaluate_against_key(&report_path, &key_path).expect("eval");
        assert_eq!(m.true_positives, 2);
        assert_eq!(m.false_positives, 1);
        assert_eq!(m.true_negatives, 1);
        assert_eq!(m.false_negatives, 3);
        assert_eq!(m.total_evaluated, 7);
        assert_eq!(m.unresolved_case_ids, vec!["C8", "C9"]);
        assert_eq!(m.missing_case_ids, vec!["MISSING"]);
        assert!((m.precision - 2.0 / 3.0).abs() < 1e-6);
        assert!((m.recall - 0.4).abs() < 1e-6);
        assert!((m.f1 - 0.5).abs() < 1e-6);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn metrics_cover_equal_counts_and_zero_denominators() {
        let (precision, recall, f1) = metrics_from_counts(1, 1, 0);
        assert_eq!(precision, 0.5);
        assert_eq!(recall, 1.0);
        assert!((f1 - 2.0 / 3.0).abs() < 1e-6);

        let (precision, recall, f1) = metrics_from_counts(1, 1, 1);
        assert_eq!(precision, 0.5);
        assert_eq!(recall, 0.5);
        assert_eq!(f1, 0.5);

        let (precision, recall, f1) = metrics_from_counts(1, 0, 1);
        assert_eq!(precision, 1.0);
        assert_eq!(recall, 0.5);
        assert!((f1 - 2.0 / 3.0).abs() < 1e-6);

        assert_eq!(metrics_from_counts(0, 0, 0), (0.0, 0.0, 0.0));
        assert_eq!(metrics_from_counts(0, 1, 1), (0.0, 0.0, 0.0));
    }
}
