use crate::evidence::finalize_evidence_bundle;
use crate::model::{
    CaseResult, OracleClaim, ProjectCategory, ReleaseDecision, ReleaseDecisionKind, RunReport,
    SCHEMA_VERSION, TestStatus,
};
use crate::time_util::{now_rfc3339_utc, unique_id};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

pub struct WebRunOutcome {
    pub run_dir: PathBuf,
    pub report: RunReport,
}

fn find_adapter_script() -> Result<PathBuf, String> {
    let local = PathBuf::from("adapters/web/eminqa-web.mjs");
    if local.is_file() {
        return Ok(local);
    }
    Err("adapters/web/eminqa-web.mjs bulunamadı".to_string())
}

pub fn run_web_explore(
    url: &str,
    max_pages: usize,
    evidence_root: &Path,
) -> Result<WebRunOutcome, String> {
    let adapter = find_adapter_script()?;
    let run_id = unique_id("web-explore");
    let run_dir = evidence_root.join(&run_id);
    fs::create_dir_all(&run_dir)
        .map_err(|e| format!("kanıt dizini oluşturulamadı ({}): {e}", run_dir.display()))?;

    let started_at = now_rfc3339_utc();
    let t0 = Instant::now();

    let output = Command::new("node")
        .arg(&adapter)
        .args([
            "explore",
            "--url",
            url,
            "--out",
            &run_dir.to_string_lossy(),
            "--max-pages",
            &max_pages.to_string(),
        ])
        .output()
        .map_err(|e| format!("Playwright adaptörü başlatılamadı: {e}"))?;

    let total_duration_ms = t0.elapsed().as_millis();
    let finished_at = now_rfc3339_utc();

    let web_report_path = run_dir.join("web-report.json");
    if !web_report_path.is_file() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("web-report.json üretilemedi: {stderr}"));
    }
    let web_text = fs::read_to_string(&web_report_path)
        .map_err(|e| format!("web-report.json okunamadı: {e}"))?;
    let web_json: serde_json::Value = serde_json::from_str(&web_text)
        .map_err(|e| format!("web-report.json ayrıştırılamadı: {e}"))?;

    let findings = web_json
        .get("findings")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let visited = web_json
        .get("visited_pages")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let unique_states = web_json
        .get("unique_states")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);

    let mut cases = Vec::new();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();

    if findings.is_empty() {
        cases.push(CaseResult {
            id: "WEB-EXPLORE-00".to_string(),
            title: "Deterministik web keşfi".to_string(),
            status: TestStatus::Inconclusive,
            oracle_claim: OracleClaim::OutcomeEstimated,
            expected_outcome: "Ziyaret edilen sayfalarda belirgin otomatik hata olmamalı".to_string(),
            actual_outcome: format!(
                "{visited} sayfa ({unique_states} benzersiz durum) gezildi, otomatik hata bulunmadı"
            ),
            exit_code: output.status.code(),
            timed_out: false,
            output_truncated: false,
            duration_ms: total_duration_ms,
            action_steps: vec![format!("start url: {url}")],
            failures: vec![],
            unverified_notes: vec![
                "Otomatik keşif yalnızca tespit edebildiği hata sınıflarını kontrol eder; insan testi veya senaryo testi yerine geçmez."
                    .to_string(),
            ],
            repro_command: format!("eminqa web-explore --url {url} --max-pages {max_pages}"),
            stdout_log: None,
            stderr_log: None,
        });
    } else {
        for (idx, f) in findings.iter().enumerate() {
            let kind = f.get("kind").and_then(|v| v.as_str()).unwrap_or("unknown");
            let detail = f.get("detail").and_then(|v| v.as_str()).unwrap_or("");
            let f_url = f.get("url").and_then(|v| v.as_str()).unwrap_or(url);
            cases.push(CaseResult {
                id: format!("WEB-F{:02}", idx + 1),
                title: format!("{kind} ({f_url})"),
                status: TestStatus::Fail,
                oracle_claim: OracleClaim::OutcomeProven,
                expected_outcome:
                    "Sayfa etkileşimi, JS, ağ, mobil görünüm ve erişilebilirlik hatasız olmalı"
                        .to_string(),
                actual_outcome: detail.to_string(),
                exit_code: output.status.code(),
                timed_out: false,
                output_truncated: false,
                duration_ms: 0,
                action_steps: vec![format!("keşif URL: {f_url}")],
                failures: vec![detail.to_string()],
                unverified_notes: vec![],
                repro_command: format!("eminqa web-explore --url {f_url} --max-pages 1"),
                stdout_log: None,
                stderr_log: None,
            });
        }
    }

    for c in &cases {
        let key = format!("{:?}", c.status).to_uppercase();
        *counts.entry(key).or_insert(0) += 1;
    }

    let release_decision = if findings.is_empty() {
        ReleaseDecision {
            decision: ReleaseDecisionKind::NeedsHumanReview,
            reasons: vec![
                "Otomatik keşif hata bulmadı ancak keşif tek başına yayın onayı için yeterli değildir."
                    .to_string(),
            ],
        }
    } else {
        ReleaseDecision {
            decision: ReleaseDecisionKind::Blocked,
            reasons: vec![format!(
                "Otomatik web keşfi {} gerçek bulgu tespit etti.",
                findings.len()
            )],
        }
    };

    let report = RunReport {
        schema_version: SCHEMA_VERSION.to_string(),
        run_id,
        suite_name: format!("web-explore ({url})"),
        target_path: url.to_string(),
        target_category: ProjectCategory::WebApp,
        source_fingerprint_sha256: "remote-http-target".to_string(),
        started_at,
        finished_at,
        os: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
        environment_notes: vec![
            format!("gezilen sayfa: {visited}, benzersiz durum: {unique_states}"),
            "Bu motor deterministik DOM/erişilebilirlik keşfi yapar; insan davranışı değildir."
                .to_string(),
        ],
        model_used: "none (deterministic Playwright DOM exploration)".to_string(),
        tools_used: vec!["eminqa 0.1.0".to_string(), "playwright-core + system Chrome".to_string()],
        isolation_note:
            "Headless Chrome yerel izole tarayıcı bağlamında çalıştırıldı (kişisel profil kullanılmadı)."
                .to_string(),
        total_cases: cases.len(),
        total_duration_ms,
        captured_output_bytes: output.stdout.len() + output.stderr.len(),
        counts,
        cases,
        release_decision,
    };

    finalize_evidence_bundle(&run_dir, &report)?;
    Ok(WebRunOutcome { run_dir, report })
}

pub fn run_web_scenario(
    scenario_file: &Path,
    base_url: Option<&str>,
    evidence_root: &Path,
) -> Result<WebRunOutcome, String> {
    let adapter = find_adapter_script()?;
    let run_id = unique_id("web-scenario");
    let run_dir = evidence_root.join(&run_id);
    fs::create_dir_all(&run_dir)
        .map_err(|e| format!("kanıt dizini oluşturulamadı ({}): {e}", run_dir.display()))?;

    let started_at = now_rfc3339_utc();
    let t0 = Instant::now();

    let mut cmd = Command::new("node");
    cmd.arg(&adapter).args([
        "scenario",
        "--file",
        &scenario_file.to_string_lossy(),
        "--out",
        &run_dir.to_string_lossy(),
    ]);
    if let Some(u) = base_url {
        cmd.args(["--base-url", u]);
    }
    let output = cmd
        .output()
        .map_err(|e| format!("Playwright senaryo adaptörü başlatılamadı: {e}"))?;

    let total_duration_ms = t0.elapsed().as_millis();
    let finished_at = now_rfc3339_utc();

    let web_report_path = run_dir.join("web-report.json");
    if !web_report_path.is_file() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("web-report.json üretilemedi: {stderr}"));
    }
    let web_text = fs::read_to_string(&web_report_path)
        .map_err(|e| format!("web-report.json okunamadı: {e}"))?;
    let web_json: serde_json::Value = serde_json::from_str(&web_text)
        .map_err(|e| format!("web-report.json ayrıştırılamadı: {e}"))?;

    let raw_cases = web_json
        .get("cases")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let mut cases = Vec::new();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut failed_count = 0usize;

    for c in &raw_cases {
        let id = c
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("WEB")
            .to_string();
        let title = c
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let status_str = c.get("status").and_then(|v| v.as_str()).unwrap_or("FAIL");
        let status = if status_str == "PASS" {
            TestStatus::Pass
        } else {
            failed_count += 1;
            TestStatus::Fail
        };
        let failures: Vec<String> = c
            .get("failures")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        let duration_ms = c.get("duration_ms").and_then(|v| v.as_u64()).unwrap_or(0) as u128;

        cases.push(CaseResult {
            id,
            title,
            status,
            oracle_claim: OracleClaim::OutcomeProven,
            expected_outcome: "Tüm Playwright arayüz ve kalıcılık kontrolleri geçmeli".to_string(),
            actual_outcome: if failures.is_empty() {
                "Tüm tarayıcı kontrolleri doğrulandı".to_string()
            } else {
                failures.join("; ")
            },
            exit_code: output.status.code(),
            timed_out: false,
            output_truncated: false,
            duration_ms,
            action_steps: vec!["Playwright headless Chrome senaryosu çalıştırıldı".to_string()],
            failures,
            unverified_notes: vec![],
            repro_command: format!("eminqa web-run --scenario {}", scenario_file.display()),
            stdout_log: None,
            stderr_log: None,
        });
    }

    for c in &cases {
        let key = format!("{:?}", c.status).to_uppercase();
        *counts.entry(key).or_insert(0) += 1;
    }

    let release_decision = if cases.is_empty() {
        ReleaseDecision {
            decision: ReleaseDecisionKind::Blocked,
            reasons: vec!["Senaryo dosyasında test yok".to_string()],
        }
    } else if failed_count > 0 {
        ReleaseDecision {
            decision: ReleaseDecisionKind::Blocked,
            reasons: vec![format!(
                "{failed_count}/{} web senaryo testi başarısız.",
                cases.len()
            )],
        }
    } else {
        ReleaseDecision {
            decision: ReleaseDecisionKind::Approved,
            reasons: vec![format!(
                "Tüm web senaryoları ({}/{}) gerçek tarayıcıda doğrulandı.",
                cases.len(),
                cases.len()
            )],
        }
    };

    let report = RunReport {
        schema_version: SCHEMA_VERSION.to_string(),
        run_id,
        suite_name: web_json
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("web-scenario")
            .to_string(),
        target_path: base_url.unwrap_or("scenario-base-url").to_string(),
        target_category: ProjectCategory::WebApp,
        source_fingerprint_sha256: "remote-http-target".to_string(),
        started_at,
        finished_at,
        os: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
        environment_notes: vec!["Playwright headless Chrome ile gerçek kullanıcı etkileşimi".to_string()],
        model_used: "none (deterministic Playwright)".to_string(),
        tools_used: vec!["eminqa 0.1.0".to_string(), "playwright-core + system Chrome".to_string()],
        isolation_note:
            "Headless Chrome yerel izole tarayıcı bağlamında çalıştırıldı (kişisel profil kullanılmadı)."
                .to_string(),
        total_cases: cases.len(),
        total_duration_ms,
        captured_output_bytes: output.stdout.len() + output.stderr.len(),
        counts,
        cases,
        release_decision,
    };

    finalize_evidence_bundle(&run_dir, &report)?;
    Ok(WebRunOutcome { run_dir, report })
}
