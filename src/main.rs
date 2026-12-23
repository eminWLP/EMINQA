mod discover;
mod evidence;
mod memory;
mod model;
mod oracle;
mod runner;
mod security;
mod time_util;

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
    /// Yerel ortamı ve LLM-siz çalışabilirlik durumunu kontrol eder
    Doctor,
}

#[derive(Subcommand)]
enum MemoryAction {
    List {
        #[arg(long, default_value = ".eminqa")]
        state_dir: PathBuf,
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
                println!("Kaynak parmak izi (SHA-256): {}", result.source_fingerprint_sha256);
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
        } => {
            let outcome = runner::run_suite(&suite, &target, &evidence_dir)?;
            println!("=== EminQA Test Çalıştırması Tamamlandı ===");
            println!("Run ID: {}", outcome.report.run_id);
            println!("Kanıt klasörü: {}", outcome.run_dir.display());
            println!("Yayın kararı: {:?}", outcome.report.release_decision.decision);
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
            let text = serde_json::to_string_pretty(&res)
                .map_err(|e| format!("JSON üretilemedi: {e}"))?;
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
            let report_text = fs::read_to_string(run_dir.join("report.json"))
                .map_err(|e| format!("report.json okunamadı: {e}"))?;
            let report: RunReport = serde_json::from_str(&report_text)
                .map_err(|e| format!("report.json ayrıştırılamadı: {e}"))?;
            println!("Kanıt bütünlüğü: GEÇERLİ ({} dosya)", verification.checked_artifacts);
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
            MemoryAction::List { state_dir } => {
                let store = memory::load_memory(&state_dir)?;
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
        Commands::Doctor => {
            println!("=== EminQA Doctor ===");
            println!("OS: {} {}", std::env::consts::OS, std::env::consts::ARCH);
            println!("LLM-siz klasik motor: HAZIR");
            println!("Zorunlu ücretli API: YOK");
            println!("Zorunlu Docker / daemon: YOK");
            for tool in &["git", "rustc", "cargo", "rustfmt", "node", "npm", "playwright", "cargo-mutants", "py"] {
                let found = check_tool(tool);
                println!("  tool {:<14}: {}", tool, if found { "VAR" } else { "YOK" });
            }
            let chrome = Path::new(r"C:\Program Files\Google\Chrome\Application\chrome.exe").exists();
            println!("  chrome             : {}", if chrome { "VAR" } else { "YOK" });
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn check_tool(name: &str) -> bool {
    Command::new("where")
        .arg(name)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}
