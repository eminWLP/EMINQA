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

pub struct DesktopRunOutcome {
    pub run_dir: PathBuf,
    pub report: RunReport,
}

pub fn run_desktop_scenario(
    scenario_file: &Path,
    evidence_root: &Path,
) -> Result<DesktopRunOutcome, String> {
    let adapter = PathBuf::from("adapters/desktop/eminqa-uia.ps1");
    if !adapter.is_file() {
        return Err("adapters/desktop/eminqa-uia.ps1 bulunamadı".to_string());
    }

    let run_id = unique_id("desktop-uia");
    let run_dir = evidence_root.join(&run_id);
    fs::create_dir_all(&run_dir)
        .map_err(|e| format!("kanıt dizini oluşturulamadı ({}): {e}", run_dir.display()))?;

    let started_at = now_rfc3339_utc();
    let t0 = Instant::now();

    let output = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
            &adapter.to_string_lossy(),
            "-ScenarioFile",
            &scenario_file.to_string_lossy(),
            "-OutDir",
            &run_dir.to_string_lossy(),
        ])
        .output()
        .map_err(|e| format!("Windows UIA adaptörü başlatılamadı: {e}"))?;

    let total_duration_ms = t0.elapsed().as_millis();
    let finished_at = now_rfc3339_utc();

    let desktop_report_path = run_dir.join("desktop-report.json");
    if !desktop_report_path.is_file() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("desktop-report.json üretilemedi: {stderr}"));
    }
    let text = fs::read_to_string(&desktop_report_path)
        .map_err(|e| format!("desktop-report.json okunamadı: {e}"))?;
    let trimmed = text.trim_start_matches('\u{feff}');
    let json: serde_json::Value = serde_json::from_str(trimmed)
        .map_err(|e| format!("desktop-report.json ayrıştırılamadı: {e}"))?;

    let raw_cases = json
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
            .unwrap_or("DL")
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
        let peak_ram_mb = c
            .get("peak_ram_bytes")
            .and_then(|v| v.as_u64())
            .map(|b| b as f64 / (1024.0 * 1024.0))
            .unwrap_or(0.0);

        cases.push(CaseResult {
            id,
            title,
            status,
            oracle_claim: OracleClaim::OutcomeProven,
            expected_outcome:
                "Windows UIA arayüz, dosya kalıcılığı ve yanıt verme kontrolleri geçmeli"
                    .to_string(),
            actual_outcome: if failures.is_empty() {
                format!("Tüm UIA kontrolleri doğrulandı (tepe RAM: {peak_ram_mb:.1} MB)")
            } else {
                format!("{} (tepe RAM: {peak_ram_mb:.1} MB)", failures.join("; "))
            },
            exit_code: output.status.code(),
            timed_out: false,
            output_truncated: false,
            duration_ms,
            action_steps: vec![
                "Windows UI Automation (InvokePattern/ValuePattern) ile etkileşim kuruldu"
                    .to_string(),
            ],
            failures,
            unverified_notes: vec![],
            repro_command: format!("eminqa desktop-run --scenario {}", scenario_file.display()),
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
            reasons: vec!["Masaüstü senaryo dosyasında test yok".to_string()],
        }
    } else if failed_count > 0 {
        ReleaseDecision {
            decision: ReleaseDecisionKind::Blocked,
            reasons: vec![format!(
                "{failed_count}/{} masaüstü UIA testi başarısız.",
                cases.len()
            )],
        }
    } else {
        ReleaseDecision {
            decision: ReleaseDecisionKind::Approved,
            reasons: vec![format!(
                "Tüm masaüstü UIA testleri ({}/{}) doğrulandı.",
                cases.len(),
                cases.len()
            )],
        }
    };

    let report = RunReport {
        schema_version: SCHEMA_VERSION.to_string(),
        run_id,
        suite_name: json
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("desktop-uia")
            .to_string(),
        target_path: scenario_file.to_string_lossy().to_string(),
        target_category: ProjectCategory::WindowsDesktop,
        source_fingerprint_sha256: "windows-uia-scenario".to_string(),
        started_at,
        finished_at,
        os: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
        environment_notes: vec![
            "Windows UI Automation (InvokePattern/ValuePattern) kullanıldı; fiziksel fare imleci ele geçirilmedi."
                .to_string(),
        ],
        model_used: "none (deterministic Windows UI Automation)".to_string(),
        tools_used: vec![
            "eminqa 0.1.0".to_string(),
            "System.Windows.Automation (native Windows 11)".to_string(),
        ],
        isolation_note:
            "Her test sonunda hedef süreç sonlandırıldı; OS düzeyinde güvenlik sandbox'ı yoktur."
                .to_string(),
        total_cases: cases.len(),
        total_duration_ms,
        captured_output_bytes: output.stdout.len() + output.stderr.len(),
        counts,
        cases,
        release_decision,
    };

    finalize_evidence_bundle(&run_dir, &report)?;
    Ok(DesktopRunOutcome { run_dir, report })
}
