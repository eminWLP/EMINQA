use crate::evidence::finalize_evidence_bundle;
use crate::model::{
    CaseResult, OracleClaim, ProjectCategory, ReleaseDecision, ReleaseDecisionKind, RunReport,
    SCHEMA_VERSION, TestStatus,
};
use crate::time_util::{now_rfc3339_utc, unique_id};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

pub struct DesktopRunOutcome {
    pub run_dir: PathBuf,
    pub report: RunReport,
}

pub fn run_desktop_scenario(
    scenario_file: &Path,
    evidence_root: &Path,
    allow_trusted_local: bool,
) -> Result<DesktopRunOutcome, String> {
    if !allow_trusted_local {
        let run_id = unique_id("desktop-uia");
        let run_dir = evidence_root.join(&run_id);
        fs::create_dir_all(&run_dir)
            .map_err(|e| format!("kanıt dizini oluşturulamadı ({}): {e}", run_dir.display()))?;
        let now = now_rfc3339_utc();
        let report = RunReport {
            schema_version: SCHEMA_VERSION.to_string(),
            run_id,
            suite_name: "desktop-uia-blocked".to_string(),
            target_path: scenario_file.to_string_lossy().to_string(),
            target_category: ProjectCategory::WindowsDesktop,
            source_fingerprint_sha256: "blocked-by-policy".to_string(),
            started_at: now.clone(),
            finished_at: now,
            os: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
            environment_notes: vec![
                "Varsayılan fail-closed politikası: masaüstü uygulaması çalıştırılmadı."
                    .to_string(),
            ],
            model_used: "none".to_string(),
            tools_used: vec!["eminqa 0.1.0".to_string()],
            isolation_note:
                "OS düzeyinde sandbox yoktur; güvenilir yerel çalıştırma için --allow-trusted-local gerekir."
                    .to_string(),
            total_cases: 1,
            total_duration_ms: 0,
            captured_output_bytes: 0,
            counts: BTreeMap::from([("BLOCKED".to_string(), 1)]),
            cases: vec![CaseResult {
                id: "DESKTOP-POLICY".to_string(),
                title: "Güvenlik politikası engeli".to_string(),
                status: TestStatus::Blocked,
                oracle_claim: OracleClaim::OutcomeUnverified,
                expected_outcome: "Güvenilir onay veya OS sandbox".to_string(),
                actual_outcome:
                    "Varsayılan güvenlik politikası: --allow-trusted-local verilmeden masaüstü uygulaması çalıştırılmaz"
                        .to_string(),
                exit_code: None,
                timed_out: false,
                output_truncated: false,
                duration_ms: 0,
                action_steps: vec!["güvenlik politikası: varsayılan red (fail-closed)".to_string()],
                failures: vec![
                    "Güvenilir yerel test için --allow-trusted-local bayrağını açıkça ekleyin."
                        .to_string(),
                ],
                unverified_notes: vec!["Hiçbir süreç başlatılmadı".to_string()],
                repro_command: format!("eminqa desktop-run --scenario {}", scenario_file.display()),
                stdout_log: None,
                stderr_log: None,
            }],
            release_decision: ReleaseDecision {
                decision: ReleaseDecisionKind::NeedsHumanReview,
                reasons: vec!["Masaüstü testi güvenlik politikası nedeniyle engellendi.".to_string()],
            },
        };
        finalize_evidence_bundle(&run_dir, &report)?;
        return Ok(DesktopRunOutcome { run_dir, report });
    }

    let adapter = find_adapter("adapters/desktop/eminqa-uia.ps1")?;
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

/// Enumerates UI Automation structure for an explicitly selected existing PID.
/// It does not launch, click, type into, or read input values from the target.
pub fn discover_desktop_process(
    process_id: u32,
    evidence_root: &Path,
) -> Result<DesktopRunOutcome, String> {
    if !cfg!(windows) {
        return Err("Masaüstü UIA keşfi yalnızca Windows üzerinde kullanılabilir".to_string());
    }
    if process_id == 0 || process_id > i32::MAX as u32 || process_id == std::process::id() {
        return Err("Geçersiz veya EminQA'ya ait PID reddedildi".to_string());
    }
    let adapter = find_adapter("adapters/desktop/discover.ps1")?;
    let run_id = unique_id("desktop-discover");
    let run_dir = evidence_root.join(&run_id);
    let logs_dir = run_dir.join("logs");
    fs::create_dir_all(&logs_dir)
        .map_err(|error| format!("keşif kanıt dizini oluşturulamadı: {error}"))?;
    let discovery_file = run_dir.join("desktop-discovery.json");
    let stderr_path = logs_dir.join("desktop-discovery.stderr.log");
    let stderr_file = fs::File::create(&stderr_path)
        .map_err(|error| format!("UIA hata günlüğü oluşturulamadı: {error}"))?;
    let started_at = now_rfc3339_utc();
    let start = Instant::now();
    let mut child = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
        ])
        .arg(&adapter)
        .arg("-ProcessId")
        .arg(process_id.to_string())
        .arg("-OutFile")
        .arg(&discovery_file)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(stderr_file))
        .spawn()
        .map_err(|error| format!("UIA keşif süreci başlatılamadı: {error}"))?;
    let deadline = Instant::now() + Duration::from_secs(15);
    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(25)),
            Ok(None) => {
                timed_out = true;
                let _ = child.kill();
                break child.wait().ok();
            }
            Err(_) => {
                let _ = child.kill();
                break child.wait().ok();
            }
        }
    };
    let mut failures = Vec::new();
    let mut summary = String::new();
    let data = if timed_out {
        failures.push(
            "UI Automation provider 15 saniyede yanıt vermedi; keşif sonlandırıldı".to_string(),
        );
        None
    } else if !status.as_ref().is_some_and(|value| value.success()) {
        let stderr = fs::read_to_string(&stderr_path).unwrap_or_default();
        failures.push(if stderr.trim().is_empty() {
            format!(
                "UIA keşfi başarısız oldu (exit={:?})",
                status.as_ref().and_then(|value| value.code())
            )
        } else {
            format!("UIA keşfi başarısız oldu: {}", stderr.trim())
        });
        None
    } else {
        match fs::read_to_string(&discovery_file)
            .map_err(|error| error.to_string())
            .and_then(|text| {
                serde_json::from_str::<serde_json::Value>(text.trim_start_matches('\u{feff}'))
                    .map_err(|error| error.to_string())
            }) {
            Ok(value)
                if value.get("process_id").and_then(serde_json::Value::as_u64)
                    == Some(process_id as u64)
                    && value
                        .get("values_read")
                        .and_then(serde_json::Value::as_bool)
                        == Some(false)
                    && value
                        .get("actions_executed")
                        .and_then(serde_json::Value::as_bool)
                        == Some(false) =>
            {
                let count = value
                    .get("controls_returned")
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(0);
                let name = value
                    .get("process_name")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("unknown");
                summary = format!(
                    "{name}: {count} kontrol yapısı bulundu; değer okunmadı ve eylem yapılmadı"
                );
                Some(value)
            }
            Ok(_) => {
                failures.push(
                    "UIA çıktısı PID veya salt-okunur sözleşme doğrulamasından geçmedi".to_string(),
                );
                None
            }
            Err(error) => {
                failures.push(format!("UIA keşif çıktısı geçerli değil: {error}"));
                None
            }
        }
    };
    let duration = start.elapsed().as_millis();
    let discovery_status = if data.is_some() {
        TestStatus::Inconclusive
    } else {
        TestStatus::Blocked
    };
    let actual_outcome = if data.is_some() {
        summary
    } else {
        failures.join("; ")
    };
    let case = CaseResult {
        id: "DESKTOP-DISCOVERY".to_string(),
        title: "Salt okunur UI Automation keşfi".to_string(),
        status: discovery_status,
        oracle_claim: if data.is_some() { OracleClaim::ActionExecuted } else { OracleClaim::OutcomeUnverified },
        expected_outcome: "Seçilen PID için sınırlı UIA kontrol ağacı alınmalı; kontrol değerleri okunmamalı ve eylem yapılmamalı".to_string(),
        actual_outcome,
        exit_code: status.as_ref().and_then(|value| value.code()),
        timed_out,
        output_truncated: false,
        duration_ms: duration,
        action_steps: vec![format!("kullanıcının seçtiği PID: {process_id}"), "salt-okunur UIA kontrol ağacı alındı".to_string()],
        failures,
        unverified_notes: vec!["UI ağacının toplanması hedef uygulamanın kalite PASS'i değildir".to_string()],
        repro_command: format!("eminqa desktop-discover --pid {process_id}"),
        stdout_log: None,
        stderr_log: Some("logs/desktop-discovery.stderr.log".to_string()),
    };
    let counts = BTreeMap::from([(format!("{:?}", case.status).to_uppercase(), 1)]);
    let report = RunReport {
        schema_version: SCHEMA_VERSION.to_string(),
        run_id,
        suite_name: "desktop-uia-discovery".to_string(),
        target_path: format!("process:{process_id}"),
        target_category: ProjectCategory::WindowsDesktop,
        source_fingerprint_sha256: "not-computed-read-only-process-discovery".to_string(),
        started_at,
        finished_at: now_rfc3339_utc(),
        os: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
        environment_notes: vec!["Yalnızca kullanıcı tarafından açıkça seçilen PID incelendi; hedef başlatılmadı".to_string()],
        model_used: "none (deterministic Windows UI Automation)".to_string(),
        tools_used: vec!["eminqa 0.1.0".to_string(), "System.Windows.Automation".to_string()],
        isolation_note: "Pasif UIA sorgusu; kontrol değerleri alınmaz, UI eylemi yapılmaz. UIA provider yanıtı zamanla sınırlandırılır.".to_string(),
        total_cases: 1,
        total_duration_ms: duration,
        captured_output_bytes: fs::metadata(&discovery_file).map(|metadata| metadata.len() as usize).unwrap_or(0),
        counts,
        cases: vec![case],
        release_decision: ReleaseDecision {
            decision: ReleaseDecisionKind::NeedsHumanReview,
            reasons: vec!["UIA keşfi yapısal gözlem sağlar; ürün davranışı test edilmedi".to_string()],
        },
    };
    finalize_evidence_bundle(&run_dir, &report)?;
    Ok(DesktopRunOutcome { run_dir, report })
}

fn find_adapter(relative: &str) -> Result<PathBuf, String> {
    let local = PathBuf::from(relative);
    if local.is_file() {
        return Ok(local);
    }
    if let Some(exe_dir) = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf))
    {
        let installed = exe_dir.join(relative);
        if installed.is_file() {
            return Ok(installed);
        }
    }
    Err(format!(
        "{relative} bulunamadı (depo veya kurulu paket dizini)"
    ))
}

#[cfg(test)]
mod discovery_tests {
    use super::discover_desktop_process;
    #[test]
    fn rejects_invalid_and_self_pid_without_launching_uia() {
        let evidence = std::env::temp_dir().join(crate::time_util::unique_id("eminqa-invalid-pid"));
        assert!(discover_desktop_process(0, &evidence).is_err());
        assert!(discover_desktop_process(i32::MAX as u32 + 1, &evidence).is_err());
        assert!(discover_desktop_process(std::process::id(), &evidence).is_err());
        assert!(!evidence.exists());
    }
}
