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
    #[serde(default)]
    pub critical_case_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalMetrics {
    pub name: String,
    pub total_evaluated: usize,
    pub total_scope: usize,
    pub observed_cases: usize,
    pub coverage_rate: f64,
    pub resolved_cases: usize,
    pub resolved_rate: f64,
    pub inconclusive_cases: usize,
    pub inconclusive_rate: f64,
    pub blocked_cases: usize,
    pub blocked_rate: f64,
    pub end_to_end_successful_cases: usize,
    pub end_to_end_task_success_rate: f64,
    pub critical_bug_cases: usize,
    pub critical_missed_cases: usize,
    pub critical_miss_rate: f64,
    pub true_positives: usize,
    pub false_positives: usize,
    pub true_negatives: usize,
    pub false_negatives: usize,
    pub unresolved_case_ids: Vec<String>,
    pub inconclusive_case_ids: Vec<String>,
    pub blocked_case_ids: Vec<String>,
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
        if actual_map.insert(c.id.as_str(), c.status).is_some() {
            return Err(format!(
                "report.json yinelenen vaka kimliği içeriyor: {}",
                c.id
            ));
        }
    }

    let (mut tp, mut fp, mut tn, mut fn_count) = (0usize, 0usize, 0usize, 0usize);
    let mut missing = Vec::new();
    let mut unresolved = Vec::new();
    let mut inconclusive = Vec::new();
    let mut blocked = Vec::new();
    let mut observed = 0usize;
    let mut critical_bug_cases = 0usize;
    let mut critical_missed_cases = 0usize;

    for (id, &is_buggy) in &key.expected_defects {
        let Some(&status) = actual_map.get(id.as_str()) else {
            missing.push(id.clone());
            if is_critical_bug(&key, id, is_buggy) {
                critical_bug_cases += 1;
                critical_missed_cases += 1;
            }
            continue;
        };
        observed += 1;
        if is_critical_bug(&key, id, is_buggy) {
            critical_bug_cases += 1;
        }
        let flagged_defect = match status {
            TestStatus::Fail => true,
            TestStatus::Pass => false,
            TestStatus::NotRun
            | TestStatus::Unsupported
            | TestStatus::Inconclusive
            | TestStatus::Flaky
            | TestStatus::Blocked => {
                unresolved.push(id.clone());
                if status == TestStatus::Inconclusive || status == TestStatus::Flaky {
                    inconclusive.push(id.clone());
                }
                if status == TestStatus::Blocked {
                    blocked.push(id.clone());
                }
                if is_critical_bug(&key, id, is_buggy) {
                    critical_missed_cases += 1;
                }
                continue;
            }
        };
        if is_critical_bug(&key, id, is_buggy) && status != TestStatus::Fail {
            critical_missed_cases += 1;
        }
        match (is_buggy, flagged_defect) {
            (true, true) => tp += 1,
            (false, true) => fp += 1,
            (false, false) => tn += 1,
            (true, false) => fn_count += 1,
        }
    }

    let (precision, recall, f1) = metrics_from_counts(tp, fp, fn_count);

    let total_scope = key.expected_defects.len();
    let resolved = tp + fp + tn + fn_count;
    let end_to_end_successful = tp + tn;
    Ok(EvalMetrics {
        name: key.name,
        total_evaluated: resolved,
        total_scope,
        observed_cases: observed,
        coverage_rate: rate(observed, total_scope),
        resolved_cases: resolved,
        resolved_rate: rate(resolved, total_scope),
        inconclusive_cases: inconclusive.len(),
        inconclusive_rate: rate(inconclusive.len(), total_scope),
        blocked_cases: blocked.len(),
        blocked_rate: rate(blocked.len(), total_scope),
        end_to_end_successful_cases: end_to_end_successful,
        end_to_end_task_success_rate: rate(end_to_end_successful, total_scope),
        critical_bug_cases,
        critical_missed_cases,
        critical_miss_rate: rate(critical_missed_cases, critical_bug_cases),
        true_positives: tp,
        false_positives: fp,
        true_negatives: tn,
        false_negatives: fn_count,
        unresolved_case_ids: unresolved,
        inconclusive_case_ids: inconclusive,
        blocked_case_ids: blocked,
        precision,
        recall,
        f1,
        missing_case_ids: missing,
        model_calls: 0,
        extra_cost_usd: 0.0,
    })
}

fn is_critical_bug(key: &AnswerKey, id: &str, is_buggy: bool) -> bool {
    is_buggy && key.critical_case_ids.iter().any(|critical| critical == id)
}

fn rate(numerator: usize, denominator: usize) -> f64 {
    if denominator == 0 {
        0.0
    } else {
        numerator as f64 / denominator as f64
    }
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
            critical_case_ids: vec!["C7".to_string(), "C8".to_string()],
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
        assert_eq!(m.total_scope, 10);
        assert_eq!(m.observed_cases, 9);
        assert_eq!(m.resolved_cases, 7);
        assert_eq!(m.inconclusive_cases, 1);
        assert_eq!(m.blocked_cases, 1);
        assert_eq!(m.end_to_end_successful_cases, 3);
        assert_eq!(m.critical_bug_cases, 2);
        assert_eq!(m.critical_missed_cases, 2);
        assert_eq!(m.coverage_rate, 0.9);
        assert_eq!(m.resolved_rate, 0.7);
        assert_eq!(m.inconclusive_rate, 0.1);
        assert_eq!(m.blocked_rate, 0.1);
        assert_eq!(m.end_to_end_task_success_rate, 0.3);
        assert_eq!(m.critical_miss_rate, 1.0);
        assert_eq!(m.unresolved_case_ids, vec!["C8", "C9"]);
        assert_eq!(m.inconclusive_case_ids, vec!["C8"]);
        assert_eq!(m.blocked_case_ids, vec!["C9"]);
        assert_eq!(m.missing_case_ids, vec!["MISSING"]);
        assert!((m.precision - 2.0 / 3.0).abs() < 1e-6);
        assert!((m.recall - 0.4).abs() < 1e-6);
        assert!((m.f1 - 0.5).abs() < 1e-6);

        let mut duplicate_report = report.clone();
        duplicate_report
            .cases
            .push(duplicate_report.cases[0].clone());
        fs::write(
            &report_path,
            serde_json::to_string(&duplicate_report).expect("duplicate report serializes"),
        )
        .expect("duplicate report writes");
        assert!(
            evaluate_against_key(&report_path, &key_path)
                .unwrap_err()
                .contains("yinelenen vaka kimliği")
        );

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
        assert_eq!(rate(0, 0), 0.0);
    }
}
