mod appcontainer;
mod desktop;
mod discover;
mod eval;
mod evidence;
mod gui;
mod mcp;
mod mcp_tasks;
mod memory;
mod model;
mod oracle;
mod regression;
mod runner;
mod security;
mod time_util;
mod web;

use clap::{Parser, Subcommand};
use model::{MemoryStatus, ReleaseDecisionKind, RunReport, TestStatus};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

#[derive(Parser)]
#[command(
    name = "eminqa",
    version = "0.1.0",
    about = "EminQA — Bağımsız, yerel öncelikli, kanıt tabanlı kalite kontrol motoru"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Hedef proje klasörünü salt okunur inceleyip türünü ve yeteneklerini raporlar
    Discover {
        path: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Declarative test paketini LLM gerektirmeden çalıştırır ve kanıt paketi üretir
    Run {
        #[arg(long)]
        suite: PathBuf,
        #[arg(long)]
        target: PathBuf,
        #[arg(long, default_value = "evidence")]
        evidence_dir: PathBuf,
        /// Güvenilir yerel proje için sandbox olmadan çalıştırmaya açık onay verir
        #[arg(long)]
        allow_trusted_local: bool,
        /// Güvenilmeyen proje olarak işaretler (varsayılan davranış zaten güvenli reddir)
        #[arg(long)]
        untrusted: bool,
        /// Windows AppContainer içinde özel kopyada çalıştırır; kurulum hatasında çalıştırmayı engeller
        #[arg(long, conflicts_with = "allow_trusted_local")]
        appcontainer: bool,
    },
    /// Kanıt klasörünün SHA-256 manifest ve dosya bütünlüğünü doğrular
    Verify { run_dir: PathBuf },
    /// Çalıştırmanın bütünlüğünü ve yayın kapısını denetler
    Gate {
        #[arg(long)]
        run_dir: PathBuf,
    },
    /// Makine okunur görev ve hafıza durumunu gösterir
    Status {
        #[arg(long, default_value = ".eminqa")]
        state_dir: PathBuf,
    },
    /// Kalıcı hata hafızasını yönetir
    Memory {
        #[command(subcommand)]
        action: MemoryAction,
    },
    /// Gerçek Chrome/Playwright üzerinde sıfır-LLM web keşfi yapar ve kanıt üretir
    WebExplore {
        #[arg(long)]
        url: String,
        #[arg(long, default_value_t = 15)]
        max_pages: usize,
        #[arg(long, default_value = "evidence")]
        evidence_dir: PathBuf,
    },
    /// Gerçek Chrome/Playwright üzerinde declarative web senaryosunu çalıştırır
    WebRun {
        #[arg(long)]
        scenario: PathBuf,
        #[arg(long)]
        base_url: Option<String>,
        #[arg(long, default_value = "evidence")]
        evidence_dir: PathBuf,
    },
    /// Windows UI Automation üzerinde masaüstü test senaryosu çalıştırır
    DesktopRun {
        #[arg(long)]
        scenario: PathBuf,
        #[arg(long, default_value = "evidence")]
        evidence_dir: PathBuf,
        /// Güvenilir yerel masaüstü testi için açık onay (yoksa varsayılan olarak BLOCKED)
        #[arg(long)]
        allow_trusted_local: bool,
    },
    /// Belirtilen süreç penceresini UI Automation ile salt okunur keşfeder
    DesktopDiscover {
        #[arg(long)]
        pid: u32,
        #[arg(long, default_value = "evidence")]
        evidence_dir: PathBuf,
    },
    /// Doğrulanmış bir FAIL vakasını kalıcı regresyon JSON kaydına dönüştürür
    Promote {
        #[arg(long)]
        report: PathBuf,
        #[arg(long)]
        case: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// Güvenli, salt-okunur ağırlıklı stdio JSON-RPC 2.0 MCP sunucusunu başlatır
    Mcp,
    /// Yerel Windows EminQA arayüzünü açar
    Gui,
    /// Bir çalıştırma raporunu ayrı bir cevap anahtarıyla puanlar (TP/FP/TN/FN/P/R/F1)
    Eval {
        #[arg(long)]
        report: PathBuf,
        #[arg(long)]
        answer_key: PathBuf,
    },
    /// Yerel ortamı ve LLM-siz çalışabilirlik durumunu kontrol eder
    Doctor,
}

#[derive(Subcommand)]
enum MemoryAction {
    List {
        #[arg(long, default_value = ".eminqa")]
        state_dir: PathBuf,
        /// Yalnızca belirtilen projeye ait kayıtları gösterir (çapraz proje izolasyonu)
        #[arg(long)]
        project: Option<String>,
    },
    Add {
        #[arg(long, default_value = ".eminqa")]
        state_dir: PathBuf,
        #[arg(long)]
        project: String,
        #[arg(long)]
        title: String,
        #[arg(long)]
        symptom: String,
        #[arg(long)]
        repro: String,
        #[arg(long)]
        run_id: Option<String>,
        #[arg(long, default_value = "verified")]
        status: String,
    },
    Invalidate {
        #[arg(long, default_value = ".eminqa")]
        state_dir: PathBuf,
        #[arg(long)]
        id: String,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match execute(cli) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("HATA: {err}");
            ExitCode::from(3)
        }
    }
}

fn execute(cli: Cli) -> Result<ExitCode, String> {
    match cli.command {
        Commands::Discover { path, json } => {
            let result = discover::discover_project(&path)?;
            if json {
                let text = serde_json::to_string_pretty(&result)
                    .map_err(|e| format!("JSON üretilemedi: {e}"))?;
                println!("{text}");
            } else {
                println!("=== EminQA Proje Keşfi ===");
                println!("Hedef: {}", result.target_path);
                println!("Kategori: {:?} ({})", result.category, result.label_tr);
                println!("Güven: {}", result.detection_confidence);
                println!("Destek durumu: {:?}", result.support_status);
                println!("Özet: {}", result.honest_summary_tr);
                println!(
                    "Kaynak parmak izi (SHA-256): {}",
                    result.source_fingerprint_sha256
                );
                println!(
                    "Taranan dosya: {} | Atlanan hassas dosya: {}",
                    result.scanned_files, result.skipped_sensitive_files
                );
                if !result.missing_dependencies.is_empty() {
                    println!("Eksik bağımlılıklar:");
                    for m in &result.missing_dependencies {
                        println!("  - {m}");
                    }
                }
            }
            if result.support_status == TestStatus::Unsupported {
                Ok(ExitCode::from(2))
            } else {
                Ok(ExitCode::SUCCESS)
            }
        }
        Commands::Run {
            suite,
            target,
            evidence_dir,
            allow_trusted_local,
            untrusted,
            appcontainer,
        } => {
            let block_untrusted = untrusted || (!allow_trusted_local && !appcontainer);
            let outcome = runner::run_suite(
                &suite,
                &target,
                &evidence_dir,
                block_untrusted,
                appcontainer,
            )?;
            println!("=== EminQA Test Çalıştırması Tamamlandı ===");
            println!("Run ID: {}", outcome.report.run_id);
            println!("Kanıt klasörü: {}", outcome.run_dir.display());
            println!(
                "Yayın kararı: {:?}",
                outcome.report.release_decision.decision
            );
            for case in &outcome.report.cases {
                println!(
                    "  [{:?}] {} — {} ({} ms) | {}",
                    case.status, case.id, case.title, case.duration_ms, case.actual_outcome
                );
                for f in &case.failures {
                    println!("      -> {f}");
                }
            }
            match outcome.report.release_decision.decision {
                ReleaseDecisionKind::Approved => Ok(ExitCode::SUCCESS),
                ReleaseDecisionKind::Blocked | ReleaseDecisionKind::NeedsHumanReview => {
                    Ok(ExitCode::from(1))
                }
            }
        }
        Commands::Verify { run_dir } => {
            let res = evidence::verify_evidence_bundle(&run_dir)?;
            let text =
                serde_json::to_string_pretty(&res).map_err(|e| format!("JSON üretilemedi: {e}"))?;
            println!("{text}");
            if res.valid {
                Ok(ExitCode::SUCCESS)
            } else {
                Ok(ExitCode::from(3))
            }
        }
        Commands::Gate { run_dir } => {
            let verification = evidence::verify_evidence_bundle(&run_dir)?;
            if !verification.valid {
                eprintln!("YAYIN ENGELLENDİ: kanıt bütünlüğü doğrulanamadı.");
                for e in &verification.errors {
                    eprintln!("  - {e}");
                }
                return Ok(ExitCode::from(3));
            }
            let manifest_text = fs::read_to_string(run_dir.join("manifest.json"))
                .map_err(|e| format!("manifest.json okunamadı: {e}"))?;
            let manifest: model::EvidenceManifest = serde_json::from_str(&manifest_text)
                .map_err(|e| format!("manifest.json ayrıştırılamadı: {e}"))?;
            let report_text = fs::read_to_string(run_dir.join("report.json"))
                .map_err(|e| format!("report.json okunamadı: {e}"))?;
            let report: RunReport = serde_json::from_str(&report_text)
                .map_err(|e| format!("report.json ayrıştırılamadı: {e}"))?;
            if report.run_id != manifest.run_id {
                eprintln!(
                    "YAYIN ENGELLENDİ: report.run_id ({}) ile manifest.run_id ({}) uyuşmuyor.",
                    report.run_id, manifest.run_id
                );
                return Ok(ExitCode::from(3));
            }
            if report.total_cases != report.cases.len() {
                eprintln!(
                    "YAYIN ENGELLENDİ: total_cases ({}) ile cases.len() ({}) uyuşmuyor.",
                    report.total_cases,
                    report.cases.len()
                );
                return Ok(ExitCode::from(3));
            }
            println!(
                "Kanıt bütünlüğü: GEÇERLİ ({} dosya)",
                verification.checked_artifacts
            );
            println!("Yayın kararı: {:?}", report.release_decision.decision);
            for r in &report.release_decision.reasons {
                println!("  - {r}");
            }
            match report.release_decision.decision {
                ReleaseDecisionKind::Approved => Ok(ExitCode::SUCCESS),
                _ => Ok(ExitCode::from(1)),
            }
        }
        Commands::Status { state_dir } => {
            let tasks = memory::load_tasks(&state_dir)?;
            let mem = memory::load_memory(&state_dir)?;
            println!("=== EminQA Durum ===");
            println!("Görev sayısı: {}", tasks.tasks.len());
            for t in &tasks.tasks {
                println!("  [{}] {} ({}) — {}", t.status, t.id, t.phase, t.title);
            }
            println!("Hafıza kaydı sayısı: {}", mem.entries.len());
            Ok(ExitCode::SUCCESS)
        }
        Commands::Memory { action } => match action {
            MemoryAction::List { state_dir, project } => {
                let mut store = memory::load_memory(&state_dir)?;
                if let Some(proj) = project {
                    store.entries.retain(|e| e.project == proj);
                }
                let text = serde_json::to_string_pretty(&store)
                    .map_err(|e| format!("JSON üretilemedi: {e}"))?;
                println!("{text}");
                Ok(ExitCode::SUCCESS)
            }
            MemoryAction::Add {
                state_dir,
                project,
                title,
                symptom,
                repro,
                run_id,
                status,
            } => {
                let parsed_status = match status.to_ascii_lowercase().as_str() {
                    "verified" => MemoryStatus::Verified,
                    "estimated" => MemoryStatus::Estimated,
                    "stale" => MemoryStatus::Stale,
                    "invalidated" => MemoryStatus::Invalidated,
                    other => return Err(format!("geçersiz hafıza durumu: {other}")),
                };
                let entry = memory::add_memory_entry(
                    &state_dir,
                    project,
                    title,
                    symptom,
                    repro,
                    run_id,
                    parsed_status,
                )?;
                println!("Hafıza kaydı eklendi: {} ({:?})", entry.id, entry.status);
                Ok(ExitCode::SUCCESS)
            }
            MemoryAction::Invalidate { state_dir, id } => {
                if memory::invalidate_memory_entry(&state_dir, &id)? {
                    println!("Kayıt geçersiz olarak işaretlendi: {id}");
                    Ok(ExitCode::SUCCESS)
                } else {
                    eprintln!("Kayıt bulunamadı: {id}");
                    Ok(ExitCode::from(1))
                }
            }
        },
        Commands::WebExplore {
            url,
            max_pages,
            evidence_dir,
        } => {
            let outcome = web::run_web_explore(&url, max_pages, &evidence_dir)?;
            println!("=== EminQA Web Keşfi Tamamlandı ===");
            println!("Run ID: {}", outcome.report.run_id);
            println!("Kanıt klasörü: {}", outcome.run_dir.display());
            println!("Süre: {} ms", outcome.report.total_duration_ms);
            println!(
                "Yayın kararı: {:?}",
                outcome.report.release_decision.decision
            );
            for case in &outcome.report.cases {
                println!("  [{:?}] {} — {}", case.status, case.id, case.title);
                if !case.actual_outcome.is_empty() {
                    println!("      -> {}", case.actual_outcome);
                }
            }
            match outcome.report.release_decision.decision {
                ReleaseDecisionKind::Approved => Ok(ExitCode::SUCCESS),
                _ => Ok(ExitCode::from(1)),
            }
        }
        Commands::WebRun {
            scenario,
            base_url,
            evidence_dir,
        } => {
            let outcome = web::run_web_scenario(&scenario, base_url.as_deref(), &evidence_dir)?;
            println!("=== EminQA Web Senaryosu Tamamlandı ===");
            println!("Run ID: {}", outcome.report.run_id);
            println!("Kanıt klasörü: {}", outcome.run_dir.display());
            println!("Süre: {} ms", outcome.report.total_duration_ms);
            println!(
                "Yayın kararı: {:?}",
                outcome.report.release_decision.decision
            );
            for case in &outcome.report.cases {
                println!(
                    "  [{:?}] {} — {} ({} ms)",
                    case.status, case.id, case.title, case.duration_ms
                );
                for f in &case.failures {
                    println!("      -> {f}");
                }
            }
            match outcome.report.release_decision.decision {
                ReleaseDecisionKind::Approved => Ok(ExitCode::SUCCESS),
                _ => Ok(ExitCode::from(1)),
            }
        }
        Commands::DesktopRun {
            scenario,
            evidence_dir,
            allow_trusted_local,
        } => {
            let outcome =
                desktop::run_desktop_scenario(&scenario, &evidence_dir, allow_trusted_local)?;
            println!("=== EminQA Masaüstü UIA Çalıştırması Tamamlandı ===");
            println!("Run ID: {}", outcome.report.run_id);
            println!("Kanıt klasörü: {}", outcome.run_dir.display());
            println!("Süre: {} ms", outcome.report.total_duration_ms);
            println!(
                "Yayın kararı: {:?}",
                outcome.report.release_decision.decision
            );
            for case in &outcome.report.cases {
                println!(
                    "  [{:?}] {} — {} ({} ms) | {}",
                    case.status, case.id, case.title, case.duration_ms, case.actual_outcome
                );
            }
            match outcome.report.release_decision.decision {
                ReleaseDecisionKind::Approved => Ok(ExitCode::SUCCESS),
                _ => Ok(ExitCode::from(1)),
            }
        }
        Commands::DesktopDiscover { pid, evidence_dir } => {
            let outcome = desktop::discover_desktop_process(pid, &evidence_dir)?;
            println!("=== Masaüstü Arayüz Keşfi ===");
            println!("PID: {pid}");
            println!("Kanıt klasörü: {}", outcome.run_dir.display());
            if let Some(case) = outcome.report.cases.first() {
                println!("Durum: {:?} — {}", case.status, case.actual_outcome);
                for failure in &case.failures {
                    println!("  -> {failure}");
                }
            }
            if outcome
                .report
                .cases
                .iter()
                .any(|case| case.status == TestStatus::Blocked)
            {
                Ok(ExitCode::from(1))
            } else {
                Ok(ExitCode::SUCCESS)
            }
        }
        Commands::Promote { report, case, out } => {
            let reg = regression::promote_failure_to_regression(&report, &case, &out)?;
            println!(
                "Regresyon kaydı oluşturuldu: {} -> {}",
                reg.source_case_id,
                out.display()
            );
            Ok(ExitCode::SUCCESS)
        }
        Commands::Mcp => {
            mcp::serve_stdio()?;
            Ok(ExitCode::SUCCESS)
        }
        Commands::Gui => gui::run(),
        Commands::Eval { report, answer_key } => {
            let metrics = eval::evaluate_against_key(&report, &answer_key)?;
            let text = serde_json::to_string_pretty(&metrics)
                .map_err(|e| format!("JSON üretilemedi: {e}"))?;
            println!("{text}");
            Ok(ExitCode::SUCCESS)
        }
        Commands::Doctor => {
            println!("=== EminQA Doctor ===");
            println!("OS: {} {}", std::env::consts::OS, std::env::consts::ARCH);
            println!("LLM-siz klasik motor: HAZIR");
            println!("Zorunlu ücretli API: YOK");
            println!("Zorunlu Docker / daemon: YOK");
            for tool in &[
                "git",
                "rustc",
                "cargo",
                "rustfmt",
                "node",
                "npm",
                "playwright",
                "cargo-mutants",
                "py",
            ] {
                let found = check_tool(tool);
                println!("  tool {:<14}: {}", tool, if found { "VAR" } else { "YOK" });
            }
            let local_pw = Path::new("adapters/web/node_modules/playwright-core").is_dir();
            println!(
                "  playwright-core    : {}",
                if local_pw {
                    "VAR (adapters/web)"
                } else {
                    "YOK"
                }
            );
            let chrome =
                Path::new(r"C:\Program Files\Google\Chrome\Application\chrome.exe").exists();
            println!(
                "  chrome             : {}",
                if chrome { "VAR" } else { "YOK" }
            );
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn check_tool(name: &str) -> bool {
    if name == "cargo-mutants" {
        return Command::new("cargo")
            .args(["mutants", "--version"])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
    }
    let flag = if name == "py" { "-V" } else { "--version" };
    if name == "npm" && cfg!(windows) {
        return Command::new("npm.cmd")
            .arg(flag)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
    }
    Command::new(name)
        .arg(flag)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}
