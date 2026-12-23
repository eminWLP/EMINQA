use crate::appcontainer::Session as AppContainerSession;
use crate::discover::discover_project;
use crate::evidence::finalize_evidence_bundle;
use crate::model::{
    CaseResult, OracleClaim, ReleaseDecision, ReleaseDecisionKind, RunReport, SCHEMA_VERSION,
    TestCase, TestStatus, TestSuite,
};
use crate::oracle::evaluate_oracle;
use crate::time_util::{now_rfc3339_utc, unique_id};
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
    untrusted: bool,
    appcontainer: bool,
) -> Result<RunOutcome, String> {
    let suite_text = fs::read_to_string(suite_path)
        .map_err(|e| format!("test paketi okunamadı ({}): {e}", suite_path.display()))?;
    let suite: TestSuite = serde_json::from_str(&suite_text)
        .map_err(|e| format!("test paketi geçerli JSON değil: {e}"))?;

    let discovery = discover_project(target_dir)?;
    let run_id = unique_id("run");
    let run_dir = evidence_root.join(&run_id);
    fs::create_dir_all(&run_dir)
        .map_err(|e| format!("kanıt dizini oluşturulamadı ({}): {e}", run_dir.display()))?;

    let in_progress_marker = run_dir.join("run.in_progress");
    fs::write(&in_progress_marker, format!("{run_id}\n"))
        .map_err(|e| format!("run.in_progress yazılamadı: {e}"))?;

    let run_start = Instant::now();
    let started_at = now_rfc3339_utc();
    let mut results = Vec::with_capacity(suite.cases.len());
    let mut captured_output_bytes = 0usize;

    let (sandbox, sandbox_error) = if appcontainer {
        match AppContainerSession::create(target_dir) {
            Ok(session) => (Some(session), None),
            Err(error) => (
                None,
                Some(format!(
                    "AppContainer güvenlik kontrolü nedeniyle çalıştırma kapalı: {error}"
                )),
            ),
        }
    } else {
        (None, None)
    };

    let blocked_by_policy = untrusted && !appcontainer;
    for case in &suite.cases {
        if blocked_by_policy || sandbox_error.is_some() {
            let reason = sandbox_error
                .as_deref()
                .unwrap_or("AppContainer olmadan güvenilmeyen komut yürütmesi reddedildi");
            results.push(CaseResult {
                id: case.id.clone(),
                title: case.title.clone(),
                status: TestStatus::Blocked,
                oracle_claim: OracleClaim::OutcomeUnverified,
                expected_outcome: case.expected_outcome.clone(),
                actual_outcome: reason.to_string(),
                exit_code: None,
                timed_out: false,
                output_truncated: false,
                duration_ms: 0,
                action_steps: vec!["güvenlik politikası: varsayılan red (fail-closed)".to_string()],
                failures: vec![reason.to_string()],
                unverified_notes: vec![
                    "Test güvenlik politikası nedeniyle çalıştırılmadı".to_string(),
                ],
                repro_command: format!("{} {}", case.command, case.args.join(" ")),
                stdout_log: None,
                stderr_log: None,
            });
            continue;
        }
        let exec_target = sandbox
            .as_ref()
            .map_or(target_dir, AppContainerSession::workspace);
        let (res, bytes) = if let Some(sandbox) = sandbox.as_ref() {
            execute_case_appcontainer(sandbox, &run_dir, case, suite.default_timeout_ms)?
        } else {
            execute_case(exec_target, &run_dir, case, suite.default_timeout_ms)?
        };
        captured_output_bytes += bytes;
        results.push(res);
    }

    let sandbox_cleanup_error = sandbox.and_then(|session| session.cleanup().err());
    if let Some(error) = &sandbox_cleanup_error {
        for result in &mut results {
            if result.status == TestStatus::Pass {
                result.status = TestStatus::Inconclusive;
                result.oracle_claim = OracleClaim::OutcomeUnverified;
                result
                    .unverified_notes
                    .push(format!("Sandbox temizliği doğrulanamadı: {error}"));
            }
        }
    }

    let finished_at = now_rfc3339_utc();
    let total_duration_ms = run_start.elapsed().as_millis();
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
        isolation_note: if appcontainer {
            format!(
                "AppContainer istenmiş; sandbox oluşturma/temizleme durumu: {}. Windows güvenlik negatifleri henüz ürün kabulü değildir.",
                sandbox_cleanup_error
                    .as_deref()
                    .or(sandbox_error.as_deref())
                    .unwrap_or("hata yok")
            )
        } else {
            "Açık güvenilen yerel mod: sandbox uygulanmadı; güvenilmeyen kod için kullanılamaz."
                .to_string()
        },
        total_cases: results.len(),
        total_duration_ms,
        captured_output_bytes,
        counts,
        cases: results,
        release_decision,
    };

    let _ = fs::remove_file(&in_progress_marker);
    finalize_evidence_bundle(&run_dir, &report)?;
    Ok(RunOutcome { run_dir, report })
}

fn execute_case(
    target_dir: &Path,
    run_dir: &Path,
    case: &TestCase,
    default_timeout_ms: u64,
) -> Result<(CaseResult, usize), String> {
    let timeout_ms = case.timeout_ms.unwrap_or(default_timeout_ms).max(100);
    let repro_command = if case.args.is_empty() {
        case.command.clone()
    } else {
        format!("{} {}", case.command, case.args.join(" "))
    };

    if case.command.trim().is_empty() {
        return Ok((
            CaseResult {
                id: case.id.clone(),
                title: case.title.clone(),
                status: TestStatus::Blocked,
                oracle_claim: OracleClaim::OutcomeUnverified,
                expected_outcome: case.expected_outcome.clone(),
                actual_outcome: "Boş komut reddedildi".to_string(),
                exit_code: None,
                timed_out: false,
                output_truncated: false,
                duration_ms: 0,
                action_steps: vec!["komut doğrulama reddi".to_string()],
                failures: vec!["test komut alanı boş olamaz".to_string()],
                unverified_notes: vec![],
                repro_command,
                stdout_log: None,
                stderr_log: None,
            },
            0,
        ));
    }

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
            return Ok((
                CaseResult {
                    id: case.id.clone(),
                    title: case.title.clone(),
                    status: TestStatus::Blocked,
                    oracle_claim: OracleClaim::OutcomeUnverified,
                    expected_outcome: case.expected_outcome.clone(),
                    actual_outcome: format!("Komut başlatılamadı: {e}"),
                    exit_code: None,
                    timed_out: false,
                    output_truncated: false,
                    duration_ms: start.elapsed().as_millis(),
                    action_steps: vec![format!("spawn: {repro_command}")],
                    failures: vec![format!("başlatma hatası: {e}")],
                    unverified_notes: vec!["Araç/komut sistemde çalışamadı".to_string()],
                    repro_command,
                    stdout_log: None,
                    stderr_log: None,
                },
                0,
            ));
        }
    };

    let pid = child.id();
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
                    kill_process_tree(pid);
                    let _ = child.kill();
                    let _ = child.wait();
                    break None;
                }
                thread::sleep(Duration::from_millis(20));
            }
            Err(_) => break None,
        }
    };

    let (stdout_bytes, out_trunc) = stdout_thread.join().unwrap_or_default();
    let (stderr_bytes, err_trunc) = stderr_thread.join().unwrap_or_default();
    let output_truncated = out_trunc || err_trunc;
    let captured_bytes = stdout_bytes.len() + stderr_bytes.len();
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
    let mut eval = evaluate_oracle(
        target_dir,
        &case.oracle,
        exit_code,
        timed_out,
        &stdout_text,
        &stderr_text,
    );

    if output_truncated && eval.status == TestStatus::Pass {
        eval.status = TestStatus::Inconclusive;
        eval.claim = OracleClaim::OutcomeUnverified;
        eval.unverified_notes.push(
            "Çıktı 1 MiB sınırını aştığı için kesildi; gizli hatalar kaçmış olabileceği için sonuç PASS sayılmadı"
                .to_string(),
        );
    }

    Ok((
        CaseResult {
            id: case.id.clone(),
            title: case.title.clone(),
            status: eval.status,
            oracle_claim: eval.claim,
            expected_outcome: case.expected_outcome.clone(),
            actual_outcome: eval.actual_outcome,
            exit_code,
            timed_out,
            output_truncated,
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
        },
        captured_bytes,
    ))
}

fn execute_case_appcontainer(
    sandbox: &AppContainerSession,
    run_dir: &Path,
    case: &TestCase,
    default_timeout_ms: u64,
) -> Result<(CaseResult, usize), String> {
    let timeout_ms = case.timeout_ms.unwrap_or(default_timeout_ms).max(100);
    let start = Instant::now();
    let repro_command = if case.args.is_empty() {
        case.command.clone()
    } else {
        format!("{} {}", case.command, case.args.join(" "))
    };
    let execution = match sandbox.execute(&case.command, &case.args, timeout_ms) {
        Ok(result) => result,
        Err(error) => {
            return Ok((
                CaseResult {
                    id: case.id.clone(),
                    title: case.title.clone(),
                    status: TestStatus::Blocked,
                    oracle_claim: OracleClaim::OutcomeUnverified,
                    expected_outcome: case.expected_outcome.clone(),
                    actual_outcome: format!("AppContainer başlatması engellendi: {error}"),
                    exit_code: None,
                    timed_out: false,
                    output_truncated: false,
                    duration_ms: start.elapsed().as_millis(),
                    action_steps: vec![format!("AppContainer komutu: {repro_command}")],
                    failures: vec![error],
                    unverified_notes: vec![
                        "Güvenlik başlatma hatasında normal süreç fallback'i yapılmadı".to_string(),
                    ],
                    repro_command,
                    stdout_log: None,
                    stderr_log: None,
                },
                0,
            ));
        }
    };
    let stdout_text = String::from_utf8_lossy(&execution.stdout).to_string();
    let stderr_text = String::from_utf8_lossy(&execution.stderr).to_string();
    let truncated = execution.stdout.ends_with(b"[stdout truncated at 1 MiB]")
        || execution.stderr.ends_with(b"[stderr truncated at 1 MiB]");
    fs::create_dir_all(run_dir.join("logs"))
        .map_err(|error| format!("logs dizini oluşturulamadı: {error}"))?;
    let stdout_name = format!("logs/{}.stdout.log", sanitize_id(&case.id));
    let stderr_name = format!("logs/{}.stderr.log", sanitize_id(&case.id));
    fs::write(run_dir.join(&stdout_name), &execution.stdout)
        .map_err(|error| format!("stdout log yazılamadı: {error}"))?;
    fs::write(run_dir.join(&stderr_name), &execution.stderr)
        .map_err(|error| format!("stderr log yazılamadı: {error}"))?;
    let mut eval = evaluate_oracle(
        sandbox.workspace(),
        &case.oracle,
        execution.exit_code,
        execution.timed_out,
        &stdout_text,
        &stderr_text,
    );
    if truncated && eval.status == TestStatus::Pass {
        eval.status = TestStatus::Inconclusive;
        eval.claim = OracleClaim::OutcomeUnverified;
        eval.unverified_notes
            .push("AppContainer çıktısı kesildi; PASS doğrulanamadı".to_string());
    }
    let bytes = execution.stdout.len() + execution.stderr.len();
    Ok((
        CaseResult {
            id: case.id.clone(),
            title: case.title.clone(),
            status: eval.status,
            oracle_claim: eval.claim,
            expected_outcome: case.expected_outcome.clone(),
            actual_outcome: eval.actual_outcome,
            exit_code: execution.exit_code,
            timed_out: execution.timed_out,
            output_truncated: truncated,
            duration_ms: start.elapsed().as_millis(),
            action_steps: vec![
                format!("özel çalışma kopyası: {}", sandbox.workspace().display()),
                format!("AppContainer komutu: {repro_command}"),
                format!(
                    "zaman sınırı: {timeout_ms} ms; Job Object süreç ve bellek sınırları etkin"
                ),
                "bağımsız oracle değerlendirmesi yapıldı".to_string(),
            ],
            failures: eval.failures,
            unverified_notes: eval.unverified_notes,
            repro_command,
            stdout_log: Some(stdout_name),
            stderr_log: Some(stderr_name),
        },
        bytes,
    ))
}

fn kill_process_tree(pid: u32) {
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill")
            .args(["/T", "/F", "/PID", &pid.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(not(windows))]
    {
        let _ = pid;
    }
}

fn read_capped(pipe: Option<impl Read>) -> (Vec<u8>, bool) {
    let Some(mut reader) = pipe else {
        return (Vec::new(), false);
    };
    let mut out = Vec::new();
    let mut buf = [0u8; 4096];
    let mut truncated = false;
    loop {
        match reader.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                if out.len() < MAX_CAPTURE_BYTES {
                    let remaining = MAX_CAPTURE_BYTES - out.len();
                    out.extend_from_slice(&buf[..n.min(remaining)]);
                    if n > remaining {
                        truncated = true;
                    }
                } else {
                    truncated = true;
                }
            }
        }
    }
    (out, truncated)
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
            TestStatus::Pass => {
                if r.oracle_claim != OracleClaim::OutcomeProven {
                    has_block_or_unverified = true;
                    reasons.push(format!("UNPROVEN_PASS: {} ({:?})", r.id, r.oracle_claim));
                }
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unproven_pass_in_release_gate() {
        let cases = vec![CaseResult {
            id: "T1".to_string(),
            title: "Unproven pass".to_string(),
            status: TestStatus::Pass,
            oracle_claim: OracleClaim::ActionExecuted,
            expected_outcome: "x".to_string(),
            actual_outcome: "x".to_string(),
            exit_code: Some(0),
            timed_out: false,
            output_truncated: false,
            duration_ms: 1,
            action_steps: vec![],
            failures: vec![],
            unverified_notes: vec![],
            repro_command: "echo hi".to_string(),
            stdout_log: None,
            stderr_log: None,
        }];
        let decision = decide_release(&cases);
        assert_eq!(decision.decision, ReleaseDecisionKind::NeedsHumanReview);
    }

    #[test]
    fn untrusted_run_is_blocked_without_executing() {
        let dir = std::env::temp_dir().join(unique_id("eminqa_untrusted_test"));
        fs::create_dir_all(&dir).expect("create dir");
        fs::write(dir.join("package.json"), r#"{"name":"t"}"#).expect("pkg");
        let suite_path = dir.join("suite.json");
        let marker = dir.join("SHOULD_NOT_EXIST.txt");
        let suite = r#"{
                "schema_version":"1.0.0",
                "name":"untrusted-check",
                "default_timeout_ms":5000,
                "cases":[{
                    "id":"U1",
                    "title":"Must not run",
                    "description":"d",
                    "expected_outcome":"e",
                    "command":"node",
                    "args":["-e","require('fs').writeFileSync('SHOULD_NOT_EXIST.txt','pwned')"],
                    "required":true,
                    "oracle":{"expected_exit_code":0}
                }]
            }"#
        .to_string();
        fs::write(&suite_path, suite).expect("suite");
        let out =
            run_suite(&suite_path, &dir, &dir.join("ev"), true, false).expect("run untrusted");
        assert!(!marker.exists(), "untrusted code MUST NOT execute");
        assert_eq!(out.report.cases[0].status, TestStatus::Blocked);
        assert_eq!(
            out.report.release_decision.decision,
            ReleaseDecisionKind::NeedsHumanReview
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn unvalidated_appcontainer_blocks_target_execution() {
        let dir = std::env::temp_dir().join(unique_id("eminqa_appcontainer_gate_test"));
        fs::create_dir_all(&dir).expect("create dir");
        fs::write(dir.join("package.json"), r#"{"name":"t"}"#).expect("pkg");
        let suite_path = dir.join("suite.json");
        let marker = dir.join("SHOULD_NOT_EXIST.txt");
        let suite = serde_json::json!({
            "schema_version":"1.0.0", "name":"appcontainer-gate", "default_timeout_ms":1000,
            "cases":[{"id":"U1", "title":"Must not run before boundary validation", "description":"d",
                "expected_outcome":"e", "command":"node",
                "args":["-e", "require('fs').writeFileSync(process.argv[1], 'pwned')", marker],
                "required":true, "oracle":{"expected_exit_code":0}}]
        });
        fs::write(
            &suite_path,
            serde_json::to_vec(&suite).expect("serialize suite"),
        )
        .expect("suite");
        let out = run_suite(&suite_path, &dir, &dir.join("ev"), true, true)
            .expect("blocked AppContainer run");
        assert!(
            !marker.exists(),
            "unvalidated AppContainer must not execute target commands"
        );
        assert_eq!(out.report.cases[0].status, TestStatus::Blocked);
        assert_eq!(
            out.report.release_decision.decision,
            ReleaseDecisionKind::NeedsHumanReview
        );
        assert!(
            out.report.cases[0]
                .actual_outcome
                .contains("güvenlik kontrolü nedeniyle çalıştırma kapalı")
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
