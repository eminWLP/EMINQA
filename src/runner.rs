use crate::discover::discover_project;
use crate::evidence::finalize_evidence_bundle;
use crate::model::{
    CaseResult, ReleaseDecision, ReleaseDecisionKind, RunReport, SCHEMA_VERSION, TestCase,
    TestStatus, TestSuite,
};
use crate::oracle::evaluate_oracle;
use crate::time_util::{now_rfc3339_utc, now_unix_millis};
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const MAX_CAPTURE_BYTES: usize = 1024 * 1024; // 1 MiB per stream

pub struct RunOutcome {
    pub run_dir: PathBuf,
    pub report: RunReport,
}

pub fn run_suite(
    suite_path: &Path,
    target_dir: &Path,
    evidence_root: &Path,
) -> Result<RunOutcome, String> {
    let suite_text = fs::read_to_string(suite_path)
        .map_err(|e| format!("test paketi okunamadı ({}): {e}", suite_path.display()))?;
    let suite: TestSuite = serde_json::from_str(&suite_text)
        .map_err(|e| format!("test paketi geçerli JSON değil: {e}"))?;

    let discovery = discover_project(target_dir)?;
    let run_id = format!("run-{}", now_unix_millis());
    let run_dir = evidence_root.join(&run_id);
    fs::create_dir_all(&run_dir)
        .map_err(|e| format!("kanıt dizini oluşturulamadı ({}): {e}", run_dir.display()))?;

    let started_at = now_rfc3339_utc();
    let mut results = Vec::with_capacity(suite.cases.len());

    for case in &suite.cases {
        let res = execute_case(target_dir, &run_dir, case, suite.default_timeout_ms)?;
        results.push(res);
    }

    let finished_at = now_rfc3339_utc();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for r in &results {
        let key = format!("{:?}", r.status).to_uppercase();
        *counts.entry(key).or_insert(0) += 1;
    }

    let release_decision = decide_release(&results);

    let report = RunReport {
        schema_version: SCHEMA_VERSION.to_string(),
        run_id,
        suite_name: suite.name,
        target_path: target_dir.to_string_lossy().to_string(),
        target_category: suite.target_category.unwrap_or(discovery.category),
        source_fingerprint_sha256: discovery.source_fingerprint_sha256,
        started_at,
        finished_at,
        os: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
        environment_notes: vec![format!(
            "proje keşif durumu: {:?} ({})",
            discovery.support_status, discovery.label_tr
        )],
        model_used: "none (deterministic classical engine)".to_string(),
        tools_used: vec!["eminqa 0.1.0".to_string()],
        isolation_note:
            "Çalışma dizini sınırı, sert zaman aşımı ve 1 MiB çıktı sınırı uygulandı. OS düzeyinde tam sandbox (AppContainer/VM) Faz 1'de mevcut değildir."
                .to_string(),
        total_cases: results.len(),
        counts,
        cases: results,
        release_decision,
    };

    finalize_evidence_bundle(&run_dir, &report)?;
    Ok(RunOutcome { run_dir, report })
}

fn execute_case(
    target_dir: &Path,
    run_dir: &Path,
    case: &TestCase,
    default_timeout_ms: u64,
) -> Result<CaseResult, String> {
    let timeout_ms = case.timeout_ms.unwrap_or(default_timeout_ms).max(100);
    let repro_command = if case.args.is_empty() {
        case.command.clone()
    } else {
        format!("{} {}", case.command, case.args.join(" "))
    };

    let start = Instant::now();
    let mut child = match Command::new(&case.command)
        .args(&case.args)
        .current_dir(target_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            return Ok(CaseResult {
                id: case.id.clone(),
                title: case.title.clone(),
                status: TestStatus::Blocked,
                oracle_claim: crate::model::OracleClaim::OutcomeUnverified,
                expected_outcome: case.expected_outcome.clone(),
                actual_outcome: format!("Komut başlatılamadı: {e}"),
                exit_code: None,
                timed_out: false,
                duration_ms: start.elapsed().as_millis(),
                action_steps: vec![format!("spawn: {repro_command}")],
                failures: vec![format!("başlatma hatası: {e}")],
                unverified_notes: vec!["Araç/komut sistemde çalışamadı".to_string()],
                repro_command,
                stdout_log: None,
                stderr_log: None,
            });
        }
    };

    let mut stdout_pipe = child.stdout.take();
    let mut stderr_pipe = child.stderr.take();

    let stdout_thread = thread::spawn(move || read_capped(stdout_pipe.take()));
    let stderr_thread = thread::spawn(move || read_capped(stderr_pipe.take()));

    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    let mut timed_out = false;
    let exit_status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => {
                if Instant::now() >= deadline {
                    timed_out = true;
                    let _ = child.kill();
                    let _ = child.wait();
                    break None;
                }
                thread::sleep(Duration::from_millis(20));
            }
            Err(_) => break None,
        }
    };

    let stdout_bytes = stdout_thread.join().unwrap_or_default();
    let stderr_bytes = stderr_thread.join().unwrap_or_default();
    let stdout_text = String::from_utf8_lossy(&stdout_bytes).to_string();
    let stderr_text = String::from_utf8_lossy(&stderr_bytes).to_string();

    let stdout_name = format!("logs/{}.stdout.log", sanitize_id(&case.id));
    let stderr_name = format!("logs/{}.stderr.log", sanitize_id(&case.id));
    fs::create_dir_all(run_dir.join("logs"))
        .map_err(|e| format!("logs dizini oluşturulamadı: {e}"))?;
    fs::write(run_dir.join(&stdout_name), &stdout_bytes)
        .map_err(|e| format!("stdout log yazılamadı: {e}"))?;
    fs::write(run_dir.join(&stderr_name), &stderr_bytes)
        .map_err(|e| format!("stderr log yazılamadı: {e}"))?;

    let exit_code = exit_status.and_then(|s| s.code());
    let eval = evaluate_oracle(
        target_dir,
        &case.oracle,
        exit_code,
        timed_out,
        &stdout_text,
        &stderr_text,
    );

    Ok(CaseResult {
        id: case.id.clone(),
        title: case.title.clone(),
        status: eval.status,
        oracle_claim: eval.claim,
        expected_outcome: case.expected_outcome.clone(),
        actual_outcome: eval.actual_outcome,
        exit_code,
        timed_out,
        duration_ms: start.elapsed().as_millis(),
        action_steps: vec![
            format!("çalışma dizini: {}", target_dir.display()),
            format!("komut çalıştırıldı: {repro_command}"),
            format!("zaman aşımı sınırı: {timeout_ms} ms"),
            "bağımsız oracle değerlendirmesi yapıldı".to_string(),
        ],
        failures: eval.failures,
        unverified_notes: eval.unverified_notes,
        repro_command,
        stdout_log: Some(stdout_name),
        stderr_log: Some(stderr_name),
    })
}

fn read_capped(pipe: Option<impl Read>) -> Vec<u8> {
    let Some(mut reader) = pipe else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut buf = [0u8; 4096];
    while out.len() < MAX_CAPTURE_BYTES {
        match reader.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                let remaining = MAX_CAPTURE_BYTES - out.len();
                out.extend_from_slice(&buf[..n.min(remaining)]);
            }
        }
    }
    out
}

fn sanitize_id(id: &str) -> String {
    id.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

pub fn decide_release(results: &[CaseResult]) -> ReleaseDecision {
    let mut reasons = Vec::new();
    let mut has_fail = false;
    let mut has_block_or_unverified = false;

    for r in results {
        match r.status {
            TestStatus::Fail => {
                has_fail = true;
                reasons.push(format!("FAIL: {} ({})", r.id, r.title));
            }
            TestStatus::Blocked => {
                has_block_or_unverified = true;
                reasons.push(format!("BLOCKED: {} ({})", r.id, r.title));
            }
            TestStatus::Unsupported => {
                has_block_or_unverified = true;
                reasons.push(format!("UNSUPPORTED: {} ({})", r.id, r.title));
            }
            TestStatus::Inconclusive => {
                has_block_or_unverified = true;
                reasons.push(format!("INCONCLUSIVE: {} ({})", r.id, r.title));
            }
            TestStatus::Flaky => {
                has_block_or_unverified = true;
                reasons.push(format!("FLAKY: {} ({})", r.id, r.title));
            }
            TestStatus::NotRun => {
                has_block_or_unverified = true;
                reasons.push(format!("NOT_RUN: {} ({})", r.id, r.title));
            }
            TestStatus::Pass => {}
        }
    }

    if results.is_empty() {
        return ReleaseDecision {
            decision: ReleaseDecisionKind::Blocked,
            reasons: vec!["hiçbir test çalıştırılmadı".to_string()],
        };
    }
    if has_fail {
        ReleaseDecision {
            decision: ReleaseDecisionKind::Blocked,
            reasons,
        }
    } else if has_block_or_unverified {
        ReleaseDecision {
            decision: ReleaseDecisionKind::NeedsHumanReview,
            reasons,
        }
    } else {
        ReleaseDecision {
            decision: ReleaseDecisionKind::Approved,
            reasons: vec![format!(
                "Tüm testler ({}/{}) bağımsız oracle ile doğrulandı.",
                results.len(),
                results.len()
            )],
        }
    }
}
