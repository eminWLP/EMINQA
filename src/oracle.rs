use crate::model::{OracleClaim, OracleExpectation, TestStatus};
use crate::security::safe_join;
use std::fs;
use std::path::Path;

pub struct OracleEvaluation {
    pub status: TestStatus,
    pub claim: OracleClaim,
    pub actual_outcome: String,
    pub failures: Vec<String>,
    pub unverified_notes: Vec<String>,
}

const SELF_REPORTED_PASS_PATTERNS: &[&str] = &[
    "all tests passed",
    "tests passed",
    "test succeeded",
    "everything ok",
    "success!",
];

/// Evaluates observed process execution strictly against pre-declared oracle expectations.
/// Never treats exit code 0 or a self-reported "ALL TESTS PASSED" string as sufficient proof.
pub fn evaluate_oracle(
    target_dir: &Path,
    expect: &OracleExpectation,
    exit_code: Option<i32>,
    timed_out: bool,
    stdout: &str,
    stderr: &str,
) -> OracleEvaluation {
    let mut failures = Vec::new();
    let mut unverified_notes = Vec::new();
    let mut substantive_checks = 0usize;

    if timed_out {
        return OracleEvaluation {
            status: TestStatus::Fail,
            claim: OracleClaim::OutcomeProven,
            actual_outcome: "Zaman aşımı nedeniyle süreç sonlandırıldı".to_string(),
            failures: vec!["süreç zaman aşımına uğradı (kilitlenme veya sonsuz döngü)".to_string()],
            unverified_notes,
        };
    }

    match exit_code {
        Some(code) if code == expect.expected_exit_code => {}
        Some(code) => failures.push(format!(
            "çıkış kodu uyuşmuyor: beklenen={}, gerçek={code}",
            expect.expected_exit_code
        )),
        None => failures.push("süreç beklenmedik biçimde (sinyal/çökme) sonlandı".to_string()),
    }

    for needle in &expect.stdout_contains {
        substantive_checks += 1;
        if !stdout.contains(needle) {
            failures.push(format!("stdout içinde beklenen ifade yok: \"{needle}\""));
        }
    }

    for forbidden in &expect.stdout_not_contains {
        substantive_checks += 1;
        if stdout.contains(forbidden) {
            failures.push(format!(
                "stdout içinde yasaklı ifade bulundu: \"{forbidden}\""
            ));
        }
    }

    for forbidden in &expect.stderr_not_contains {
        substantive_checks += 1;
        if stderr.contains(forbidden) {
            failures.push(format!(
                "stderr içinde yasaklı ifade bulundu: \"{forbidden}\""
            ));
        }
    }

    if !expect.json_equals.is_empty() {
        match serde_json::from_str::<serde_json::Value>(stdout.trim()) {
            Ok(parsed) => {
                for (key, expected_val) in &expect.json_equals {
                    substantive_checks += 1;
                    match parsed.get(key) {
                        Some(actual_val) if actual_val == expected_val => {}
                        Some(actual_val) => failures.push(format!(
                            "JSON alanı uyuşmuyor ({key}): beklenen={expected_val}, gerçek={actual_val}"
                        )),
                        None => failures.push(format!("JSON çıktısında alan eksik: {key}")),
                    }
                }
            }
            Err(e) => {
                substantive_checks += expect.json_equals.len();
                failures.push(format!("stdout geçerli JSON değil: {e}"));
            }
        }
    }

    for rel in &expect.files_must_exist {
        substantive_checks += 1;
        match safe_join(target_dir, rel) {
            Ok(p) => {
                if !p.is_file() {
                    failures.push(format!("beklenen dosya oluşturulmamış: {rel}"));
                }
            }
            Err(e) => failures.push(format!("güvenlik reddi ({rel}): {e}")),
        }
    }

    for (rel, expected_content) in &expect.file_contains {
        substantive_checks += 1;
        match safe_join(target_dir, rel) {
            Ok(p) => match fs::read_to_string(&p) {
                Ok(content) => {
                    if !content.contains(expected_content) {
                        failures.push(format!(
                            "dosya içeriği beklenen değeri taşımıyor ({rel}): \"{expected_content}\""
                        ));
                    }
                }
                Err(e) => failures.push(format!("dosya okunamadı ({rel}): {e}")),
            },
            Err(e) => failures.push(format!("güvenlik reddi ({rel}): {e}")),
        }
    }

    let stdout_lower = stdout.to_ascii_lowercase();
    let self_reported_pass = SELF_REPORTED_PASS_PATTERNS
        .iter()
        .any(|p| stdout_lower.contains(p));

    if !failures.is_empty() {
        if self_reported_pass {
            failures.push(
                "uyarı: uygulama kendi çıktısında başarı mesajı verdi ancak bağımsız oracle bunu çürüttü (sahte başarı)"
                    .to_string(),
            );
        }
        return OracleEvaluation {
            status: TestStatus::Fail,
            claim: OracleClaim::OutcomeProven,
            actual_outcome: format!("{} oracle kontrolü başarısız oldu", failures.len()),
            failures,
            unverified_notes,
        };
    }

    if substantive_checks == 0 {
        if expect.forbid_self_reported_pass_without_checks && self_reported_pass {
            return OracleEvaluation {
                status: TestStatus::Inconclusive,
                claim: OracleClaim::OutcomeUnverified,
                actual_outcome:
                    "Uygulama başarı iddia etti ancak bağımsız oracle kontrolü tanımlı değil"
                        .to_string(),
                failures: vec![],
                unverified_notes: vec![
                    "Yalnızca çıkış kodu ve kendi başarı mesajı kanıt sayılmaz".to_string(),
                ],
            };
        }
        unverified_notes.push(
            "Yalnızca çıkış kodu doğrulandı; somut içerik/dosya kontrolü tanımlanmadığı için sonuç tam kanıtlanmış sayılmadı"
                .to_string(),
        );
        return OracleEvaluation {
            status: TestStatus::Inconclusive,
            claim: OracleClaim::ActionExecuted,
            actual_outcome:
                "Komut çalıştı ancak beklenen kullanıcı sonucu bağımsız olarak doğrulanmadı"
                    .to_string(),
            failures,
            unverified_notes,
        };
    }

    OracleEvaluation {
        status: TestStatus::Pass,
        claim: OracleClaim::OutcomeProven,
        actual_outcome: format!(
            "Tüm bağımsız oracle kontrolleri ({substantive_checks} kontrol) doğrulandı"
        ),
        failures,
        unverified_notes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn catches_fake_self_reported_pass() {
        let mut expect = OracleExpectation {
            expected_exit_code: 0,
            stdout_contains: vec![],
            stdout_not_contains: vec![],
            stderr_not_contains: vec![],
            json_equals: BTreeMap::new(),
            files_must_exist: vec![],
            file_contains: BTreeMap::new(),
            forbid_self_reported_pass_without_checks: true,
        };
        let res = evaluate_oracle(
            Path::new("."),
            &expect,
            Some(0),
            false,
            "ALL TESTS PASSED!\n",
            "",
        );
        assert_eq!(res.status, TestStatus::Inconclusive);
        assert_eq!(res.claim, OracleClaim::OutcomeUnverified);

        expect
            .json_equals
            .insert("result".to_string(), serde_json::json!(4));
        let res2 = evaluate_oracle(
            Path::new("."),
            &expect,
            Some(0),
            false,
            r#"{"result":5,"message":"ALL TESTS PASSED"}"#,
            "",
        );
        assert_eq!(res2.status, TestStatus::Fail);
        assert!(res2.failures.iter().any(|f| f.contains("sahte başarı")));
    }
}
