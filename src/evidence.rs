use crate::model::{
    EvidenceArtifact, EvidenceManifest, RunReport, SCHEMA_VERSION, VerificationResult,
};
use crate::security::{is_ignored_dir, is_reparse_point, is_sensitive_filename, safe_join};
use crate::time_util::now_rfc3339_utc;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs;
use std::io::Read;
use std::path::Path;

pub fn sha256_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex_lower(&hasher.finalize())
}

pub fn sha256_file(path: &Path) -> Result<(u64, String), String> {
    let mut file =
        fs::File::open(path).map_err(|e| format!("dosya açılamadı ({}): {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 8192];
    let mut size = 0u64;
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("dosya okunamadı ({}): {e}", path.display()))?;
        if n == 0 {
            break;
        }
        size += n as u64;
        hasher.update(&buf[..n]);
    }
    Ok((size, hex_lower(&hasher.finalize())))
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write as _;
        let _ = write!(out, "{b:02x}");
    }
    out
}

pub struct FingerprintStats {
    pub sha256: String,
    pub scanned_files: usize,
    pub skipped_sensitive_files: usize,
}

/// Computes a deterministic SHA-256 fingerprint of a project directory without
/// touching sensitive files or build caches.
pub fn fingerprint_directory(root: &Path, max_depth: usize) -> Result<FingerprintStats, String> {
    let mut entries: Vec<(String, u64, String)> = Vec::new();
    let mut skipped_sensitive = 0usize;
    collect_files(
        root,
        root,
        0,
        max_depth,
        &mut entries,
        &mut skipped_sensitive,
    )?;
    entries.sort_by(|a, b| a.0.cmp(&b.0));

    let mut hasher = Sha256::new();
    for (rel, size, hash) in &entries {
        hasher.update(rel.as_bytes());
        hasher.update(b"\0");
        hasher.update(size.to_le_bytes());
        hasher.update(b"\0");
        hasher.update(hash.as_bytes());
        hasher.update(b"\n");
    }

    Ok(FingerprintStats {
        sha256: hex_lower(&hasher.finalize()),
        scanned_files: entries.len(),
        skipped_sensitive_files: skipped_sensitive,
    })
}

fn collect_files(
    root: &Path,
    current: &Path,
    depth: usize,
    max_depth: usize,
    out: &mut Vec<(String, u64, String)>,
    skipped_sensitive: &mut usize,
) -> Result<(), String> {
    if depth > max_depth {
        return Ok(());
    }
    let read_dir = match fs::read_dir(current) {
        Ok(rd) => rd,
        Err(_) => return Ok(()),
    };
    for item in read_dir {
        let entry = match item {
            Ok(e) => e,
            Err(_) => continue,
        };
        let path = entry.path();
        let file_name = entry.file_name().to_string_lossy().to_string();
        let file_type = match entry.file_type() {
            Ok(ft) => ft,
            Err(_) => continue,
        };
        if file_type.is_symlink() || is_reparse_point(&path) {
            continue;
        }
        if file_type.is_dir() {
            if !is_ignored_dir(&file_name) {
                collect_files(root, &path, depth + 1, max_depth, out, skipped_sensitive)?;
            }
            continue;
        }
        if !file_type.is_file() {
            continue;
        }
        if is_sensitive_filename(&file_name) {
            *skipped_sensitive += 1;
            continue;
        }
        let rel = path
            .strip_prefix(root)
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or(file_name);
        if let Ok((size, hash)) = sha256_file(&path) {
            out.push((rel, size, hash));
        }
    }
    Ok(())
}

/// Writes `report.json`, `report.md`, `manifest.json`, and `integrity.sha256`
/// inside `run_dir`. All existing log files inside `run_dir` are included in the manifest.
pub fn finalize_evidence_bundle(
    run_dir: &Path,
    report: &RunReport,
) -> Result<EvidenceManifest, String> {
    let report_json = serde_json::to_string_pretty(report)
        .map_err(|e| format!("report.json serileştirilemedi: {e}"))?;
    fs::write(run_dir.join("report.json"), report_json.as_bytes())
        .map_err(|e| format!("report.json yazılamadı: {e}"))?;

    let report_md = render_turkish_report(report);
    fs::write(run_dir.join("report.md"), report_md.as_bytes())
        .map_err(|e| format!("report.md yazılamadı: {e}"))?;

    let mut artifacts = Vec::new();
    let mut skipped = 0usize;
    let mut raw_files = Vec::new();
    collect_files(run_dir, run_dir, 0, 5, &mut raw_files, &mut skipped)?;
    raw_files.sort_by(|a, b| a.0.cmp(&b.0));

    for (rel, size_bytes, sha256) in raw_files {
        if rel == "manifest.json" || rel == "integrity.sha256" {
            continue;
        }
        artifacts.push(EvidenceArtifact {
            path: rel,
            size_bytes,
            sha256,
        });
    }

    let manifest = EvidenceManifest {
        schema_version: SCHEMA_VERSION.to_string(),
        run_id: report.run_id.clone(),
        created_at: now_rfc3339_utc(),
        source_fingerprint_sha256: report.source_fingerprint_sha256.clone(),
        target_path: report.target_path.clone(),
        artifacts,
    };

    let manifest_json = serde_json::to_string_pretty(&manifest)
        .map_err(|e| format!("manifest.json serileştirilemedi: {e}"))?;
    let manifest_hash = sha256_bytes(manifest_json.as_bytes());
    fs::write(run_dir.join("manifest.json"), manifest_json.as_bytes())
        .map_err(|e| format!("manifest.json yazılamadı: {e}"))?;
    fs::write(
        run_dir.join("integrity.sha256"),
        format!("{manifest_hash}  manifest.json\n").as_bytes(),
    )
    .map_err(|e| format!("integrity.sha256 yazılamadı: {e}"))?;

    Ok(manifest)
}

/// Independently verifies a run directory's `integrity.sha256`, `manifest.json`,
/// every recorded artifact hash, and checks for unexpected unrecorded files.
pub fn verify_evidence_bundle(run_dir: &Path) -> Result<VerificationResult, String> {
    let mut errors = Vec::new();
    let manifest_path = run_dir.join("manifest.json");
    let integrity_path = run_dir.join("integrity.sha256");

    if run_dir.join("run.in_progress").exists() {
        errors.push("çalıştırma tamamlanmadan kesildi (run.in_progress mevcut)".to_string());
    }
    if !manifest_path.is_file() {
        errors.push("manifest.json eksik".to_string());
    }
    if !integrity_path.is_file() {
        errors.push("integrity.sha256 eksik".to_string());
    }
    if !errors.is_empty() {
        return Ok(VerificationResult {
            valid: false,
            run_dir: run_dir.to_string_lossy().to_string(),
            checked_artifacts: 0,
            errors,
        });
    }

    let manifest_bytes =
        fs::read(&manifest_path).map_err(|e| format!("manifest.json okunamadı: {e}"))?;
    let actual_manifest_hash = sha256_bytes(&manifest_bytes);

    let integrity_text = fs::read_to_string(&integrity_path)
        .map_err(|e| format!("integrity.sha256 okunamadı: {e}"))?;
    let expected_manifest_hash = integrity_text
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if actual_manifest_hash != expected_manifest_hash {
        errors.push(format!(
            "manifest.json özeti uyuşmuyor: beklenen={expected_manifest_hash}, gerçek={actual_manifest_hash}"
        ));
    }

    let manifest: EvidenceManifest = serde_json::from_slice(&manifest_bytes)
        .map_err(|e| format!("manifest.json ayrıştırılamadı: {e}"))?;

    let mut listed = BTreeSet::new();
    let mut checked = 0usize;
    for art in &manifest.artifacts {
        listed.insert(art.path.clone());
        let path = match safe_join(run_dir, &art.path) {
            Ok(p) => p,
            Err(e) => {
                errors.push(format!("geçersiz kanıt yolu ({}): {e}", art.path));
                continue;
            }
        };
        if !path.is_file() {
            errors.push(format!("kanıt dosyası eksik: {}", art.path));
            continue;
        }
        let (size, hash) = sha256_file(&path)?;
        checked += 1;
        if size != art.size_bytes {
            errors.push(format!(
                "boyut uyuşmazlığı ({}): beklenen={}, gerçek={size}",
                art.path, art.size_bytes
            ));
        }
        if hash != art.sha256 {
            errors.push(format!(
                "SHA-256 uyuşmazlığı ({}): beklenen={}, gerçek={hash}",
                art.path, art.sha256
            ));
        }
    }

    // Detect unrecorded extra files injected into the evidence folder.
    let mut actual_files = Vec::new();
    let mut skipped = 0usize;
    collect_files(run_dir, run_dir, 0, 5, &mut actual_files, &mut skipped)?;
    for (rel, _, _) in actual_files {
        if rel == "manifest.json" || rel == "integrity.sha256" || rel == "run.in_progress" {
            continue;
        }
        if !listed.contains(&rel) {
            errors.push(format!("manifest dışı beklenmeyen dosya bulundu: {rel}"));
        }
    }

    Ok(VerificationResult {
        valid: errors.is_empty(),
        run_dir: run_dir.to_string_lossy().to_string(),
        checked_artifacts: checked,
        errors,
    })
}

fn render_turkish_report(report: &RunReport) -> String {
    let mut md = String::new();
    md.push_str(&format!("# EminQA Test Raporu — {}\n\n", report.suite_name));
    md.push_str(&format!("- **Çalıştırma ID:** `{}`\n", report.run_id));
    md.push_str(&format!("- **Hedef:** `{}`\n", report.target_path));
    md.push_str(&format!(
        "- **Kaynak parmak izi (SHA-256):** `{}`\n",
        report.source_fingerprint_sha256
    ));
    md.push_str(&format!(
        "- **Başlangıç / Bitiş:** {} / {}\n",
        report.started_at, report.finished_at
    ));
    md.push_str(&format!("- **İşletim sistemi:** {}\n", report.os));
    md.push_str(&format!("- **Kullanılan model:** {}\n", report.model_used));
    md.push_str(&format!(
        "- **İzolasyon notu:** {}\n",
        report.isolation_note
    ));
    md.push_str(&format!(
        "- **Yayın kararı:** `{:?}`\n\n",
        report.release_decision.decision
    ));

    if !report.release_decision.reasons.is_empty() {
        md.push_str("## Karar Gerekçeleri\n");
        for r in &report.release_decision.reasons {
            md.push_str(&format!("- {r}\n"));
        }
        md.push('\n');
    }

    md.push_str("## Özet Sayımlar\n");
    for (k, v) in &report.counts {
        md.push_str(&format!("- **{k}:** {v}\n"));
    }
    md.push('\n');

    md.push_str("## Test Sonuçları\n\n");
    md.push_str("| ID | Başlık | Durum | Oracle | Süre (ms) | Özet |\n");
    md.push_str("|----|--------|-------|--------|-----------|------|\n");
    for c in &report.cases {
        let note = if c.failures.is_empty() {
            c.actual_outcome.replace('|', "/")
        } else {
            c.failures.join("; ").replace('|', "/")
        };
        md.push_str(&format!(
            "| `{}` | {} | `{:?}` | `{:?}` | {} | {} |\n",
            c.id, c.title, c.status, c.oracle_claim, c.duration_ms, note
        ));
    }

    md
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ReleaseDecision, ReleaseDecisionKind};
    use std::collections::BTreeMap;

    #[test]
    fn evidence_verify_detects_tampering() {
        let dir = std::env::temp_dir().join(format!(
            "eminqa_test_evidence_{}",
            crate::time_util::now_unix_millis()
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        fs::write(dir.join("stdout.log"), b"ok\n").expect("write log");

        let report = RunReport {
            schema_version: SCHEMA_VERSION.to_string(),
            run_id: "test-run".to_string(),
            suite_name: "unit".to_string(),
            target_path: ".".to_string(),
            target_category: crate::model::ProjectCategory::CliApp,
            source_fingerprint_sha256: "abc".to_string(),
            started_at: "2026-12-23T00:00:00Z".to_string(),
            finished_at: "2026-12-23T00:00:01Z".to_string(),
            os: "windows".to_string(),
            environment_notes: vec![],
            model_used: "none (deterministic)".to_string(),
            tools_used: vec!["eminqa".to_string()],
            isolation_note: "timeout-only".to_string(),
            total_cases: 0,
            total_duration_ms: 0,
            captured_output_bytes: 0,
            counts: BTreeMap::new(),
            cases: vec![],
            release_decision: ReleaseDecision {
                decision: ReleaseDecisionKind::Approved,
                reasons: vec![],
            },
        };

        finalize_evidence_bundle(&dir, &report).expect("finalize");
        let ok = verify_evidence_bundle(&dir).expect("verify ok");
        assert!(ok.valid);

        fs::write(dir.join("stdout.log"), b"tampered\n").expect("tamper");
        let bad = verify_evidence_bundle(&dir).expect("verify bad");
        assert!(!bad.valid);
        assert!(!bad.errors.is_empty());

        // Restore valid log, then inject an extra unrecorded file.
        fs::write(dir.join("stdout.log"), b"ok\n").expect("restore");
        fs::write(dir.join("injected.txt"), b"evil").expect("inject");
        let extra = verify_evidence_bundle(&dir).expect("verify extra");
        assert!(!extra.valid);
        assert!(extra.errors.iter().any(|e| e.contains("injected.txt")));

        // Leftover crash marker must fail verification.
        let _ = fs::remove_file(dir.join("injected.txt"));
        fs::write(dir.join("run.in_progress"), b"test-run").expect("marker");
        let crashed = verify_evidence_bundle(&dir).expect("verify crashed");
        assert!(!crashed.valid);
        assert!(crashed.errors.iter().any(|e| e.contains("run.in_progress")));

        let _ = fs::remove_dir_all(&dir);
    }
}
