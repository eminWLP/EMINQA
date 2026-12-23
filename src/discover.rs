use crate::evidence::fingerprint_directory;
use crate::model::{ProjectCategory, ProjectDiscovery, SCHEMA_VERSION, TestStatus};
use std::fs;
use std::path::Path;
use std::process::Command;

fn tool_available(name: &str) -> bool {
    Command::new("where")
        .arg(name)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn discover_project(target: &Path) -> Result<ProjectDiscovery, String> {
    if !target.exists() {
        return Err(format!("hedef klasör bulunamadı: {}", target.display()));
    }
    if !target.is_dir() {
        return Err(format!("hedef bir klasör değil: {}", target.display()));
    }

    let mut signals = Vec::new();
    let mut missing = Vec::new();
    let mut supported_now = Vec::new();
    let mut planned = Vec::new();

    let has = |rel: &str| target.join(rel).exists();
    let read_opt = |rel: &str| fs::read_to_string(target.join(rel)).ok();

    let (category, label_tr, confidence, support_status, honest_summary_tr) =
        if has("ProjectSettings/ProjectVersion.txt") && has("Assets") {
            signals.push("ProjectSettings/ProjectVersion.txt ve Assets/ bulundu".to_string());
            planned.push("Katmanlı oyun testi (girdi + adaptör + keşif) — Faz 7".to_string());
            missing.push("Unity oyun test adaptörü (henüz uygulanmadı)".to_string());
            (
                ProjectCategory::UnityGame,
                "Unity oyunu",
                "high",
                TestStatus::Unsupported,
                "Unity projesi tespit edildi ancak Faz 1'de oyun test adaptörü henüz yoktur. Sahte başarı üretilmedi.",
            )
        } else if has_extension(target, "uproject") {
            signals.push("*.uproject dosyası bulundu".to_string());
            planned.push("Unreal oyun test adaptörü — Faz 7".to_string());
            missing.push("Unreal oyun test adaptörü (henüz uygulanmadı)".to_string());
            (
                ProjectCategory::UnrealGame,
                "Unreal Engine oyunu",
                "high",
                TestStatus::Unsupported,
                "Unreal Engine projesi tespit edildi ancak oyun test adaptörü henüz yoktur.",
            )
        } else if has("project.godot") {
            signals.push("project.godot bulundu".to_string());
            planned.push("Godot oyun test adaptörü — Faz 7".to_string());
            missing.push("Godot oyun test adaptörü (henüz uygulanmadı)".to_string());
            (
                ProjectCategory::GodotGame,
                "Godot oyunu",
                "high",
                TestStatus::Unsupported,
                "Godot projesi tespit edildi ancak oyun test adaptörü henüz yoktur.",
            )
        } else if has("desktop/Cargo.toml") && has("src/eminhub") {
            signals.push("desktop/Cargo.toml ve src/eminhub/ bulundu (EminHub Studio yapısı)".to_string());
            supported_now.push("Salt okunur proje keşfi ve kaynak parmak izi".to_string());
            supported_now.push("Klasik CLI/komut test paketleri (eminqa run)".to_string());
            planned.push("WebView2 / Windows UIA masaüstü arayüz testi — Faz 3".to_string());
            planned.push("EminHub canlı sözleşme entegrasyonu — Faz 9".to_string());
            missing.push("FlaUI / Windows UIA masaüstü adaptörü (henüz uygulanmadı)".to_string());
            (
                ProjectCategory::WindowsDesktop,
                "Windows masaüstü uygulaması (EminHub Studio)",
                "high",
                TestStatus::Pass,
                "EminHub Studio yapısı tespit edildi. Faz 1'de yalnızca keşif, parmak izi ve CLI komut testleri desteklenir; canlı arayüz testi Faz 3'tedir.",
            )
        } else if has("Cargo.toml") {
            signals.push("Cargo.toml bulundu".to_string());
            supported_now.push("Klasik CLI/komut ve cargo test çalıştırma (eminqa run)".to_string());
            supported_now.push("Bağımsız oracle + SHA-256 kanıt doğrulama".to_string());
            if !tool_available("cargo") {
                missing.push("cargo araç zinciri bulunamadı".to_string());
            }
            if !tool_available("cargo-mutants") {
                missing.push("cargo-mutants (opsiyonel mutation testing aracı) kurulu değil".to_string());
            }
            let is_web = read_opt("Cargo.toml")
                .map(|c| c.contains("axum") || c.contains("actix-web") || c.contains("rocket"))
                .unwrap_or(false);
            if is_web {
                signals.push("Web framework bağımlılığı tespit edildi".to_string());
                (
                    ProjectCategory::ApiBackend,
                    "Rust API / Backend uygulaması",
                    "medium",
                    TestStatus::Pass,
                    "Rust API/backend projesi tespit edildi. CLI/süreç testleri çalışır; HTTP senaryo adaptörü genişletilebilir.",
                )
            } else {
                (
                    ProjectCategory::CliApp,
                    "Rust komut satırı / kütüphane projesi",
                    "high",
                    TestStatus::Pass,
                    "Rust projesi tespit edildi. Faz 1 klasik test çalıştırma, bağımsız oracle ve kanıt doğrulama tam desteklenir.",
                )
            }
        } else if has("package.json") || has("index.html") {
            if has("package.json") {
                signals.push("package.json bulundu".to_string());
            }
            if has("index.html") {
                signals.push("index.html bulundu".to_string());
            }
            supported_now.push("Node.js CLI/komut test paketleri (eminqa run)".to_string());
            planned.push("Playwright tabanlı gerçek tarayıcı E2E testi — Faz 2".to_string());
            if !tool_available("playwright") {
                missing.push("playwright kurulu değil (Faz 2 web E2E için gerekir)".to_string());
            }
            let is_web = has("index.html")
                || read_opt("package.json")
                    .map(|c| {
                        c.contains("react")
                            || c.contains("vite")
                            || c.contains("next")
                            || c.contains("vue")
                            || c.contains("svelte")
                    })
                    .unwrap_or(false);
            if is_web {
                (
                    ProjectCategory::WebApp,
                    "Web uygulaması",
                    "medium",
                    TestStatus::Unsupported,
                    "Web uygulaması tespit edildi. CLI script testleri çalışabilir ancak gerçek tarayıcı (Playwright) E2E adaptörü Faz 2'dedir.",
                )
            } else {
                (
                    ProjectCategory::CliApp,
                    "Node.js komut satırı / script uygulaması",
                    "medium",
                    TestStatus::Pass,
                    "Node.js CLI projesi tespit edildi. Klasik süreç testi, bağımsız oracle ve kanıt doğrulama çalışır.",
                )
            }
        } else if has("pyproject.toml") || has("requirements.txt") {
            signals.push("Python proje dosyası bulundu".to_string());
            if !tool_available("py") {
                missing.push("Python kurulu değil (sistemde yalnızca Windows Store yönlendirmesi var)".to_string());
            }
            (
                ProjectCategory::Automation,
                "Python projesi / otomasyon",
                "medium",
                TestStatus::Blocked,
                "Python projesi tespit edildi ancak bu makinede kullanılabilir Python yorumlayıcısı bulunamadı.",
            )
        } else if has_extension(target, "csproj") || has_extension(target, "sln") {
            signals.push(".NET proje dosyası (.csproj/.sln) bulundu".to_string());
            planned.push("Windows masaüstü FlaUI adaptörü — Faz 3".to_string());
            (
                ProjectCategory::WindowsDesktop,
                ".NET / Windows masaüstü uygulaması",
                "medium",
                TestStatus::Unsupported,
                ".NET projesi tespit edildi ancak Faz 1'de FlaUI arayüz adaptörü henüz yoktur.",
            )
        } else {
            signals.push("Bilinen proje imza dosyası bulunamadı".to_string());
            (
                ProjectCategory::Unknown,
                "Bilinmeyen / desteklenmeyen proje türü",
                "low",
                TestStatus::Unsupported,
                "Proje türü güvenilir biçimde tespit edilemedi. Test edilmiş veya başarılı olarak raporlanmayacaktır.",
            )
        };

    let fp = fingerprint_directory(target, 6)?;

    Ok(ProjectDiscovery {
        schema_version: SCHEMA_VERSION.to_string(),
        target_path: target.to_string_lossy().to_string(),
        category,
        label_tr: label_tr.to_string(),
        detection_confidence: confidence.to_string(),
        evidence_signals: signals,
        supported_now,
        planned_capabilities: planned,
        missing_dependencies: missing,
        support_status,
        honest_summary_tr: honest_summary_tr.to_string(),
        source_fingerprint_sha256: fp.sha256,
        scanned_files: fp.scanned_files,
        skipped_sensitive_files: fp.skipped_sensitive_files,
    })
}

fn has_extension(dir: &Path, ext: &str) -> bool {
    let Ok(rd) = fs::read_dir(dir) else {
        return false;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        if path.is_file()
            && path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case(ext))
                .unwrap_or(false)
        {
            return true;
        }
    }
    false
}
