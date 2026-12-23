use crate::model::{
    FailureMemoryEntry, FailureMemoryStore, MemoryStatus, SCHEMA_VERSION, TaskStore,
};
use crate::time_util::{now_rfc3339_utc, now_unix_millis};
use std::fs;
use std::path::{Path, PathBuf};

fn memory_path(state_dir: &Path) -> PathBuf {
    state_dir.join("failure_memory.json")
}

fn tasks_path(state_dir: &Path) -> PathBuf {
    state_dir.join("tasks.json")
}

pub fn load_memory(state_dir: &Path) -> Result<FailureMemoryStore, String> {
    let path = memory_path(state_dir);
    if !path.exists() {
        return Ok(FailureMemoryStore {
            schema_version: SCHEMA_VERSION.to_string(),
            updated_at: now_rfc3339_utc(),
            entries: Vec::new(),
        });
    }
    let text = fs::read_to_string(&path).map_err(|e| format!("hafıza okunamadı: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("hafıza ayrıştırılamadı: {e}"))
}

pub fn save_memory(state_dir: &Path, store: &FailureMemoryStore) -> Result<(), String> {
    fs::create_dir_all(state_dir).map_err(|e| format!("state dizini oluşturulamadı: {e}"))?;
    let json =
        serde_json::to_string_pretty(store).map_err(|e| format!("hafıza serileştirilemedi: {e}"))?;
    fs::write(memory_path(state_dir), json).map_err(|e| format!("hafıza yazılamadı: {e}"))
}

pub fn add_memory_entry(
    state_dir: &Path,
    project: String,
    title: String,
    symptom: String,
    repro_command: String,
    evidence_run_id: Option<String>,
    status: MemoryStatus,
) -> Result<FailureMemoryEntry, String> {
    let mut store = load_memory(state_dir)?;
    let now = now_rfc3339_utc();
    let entry = FailureMemoryEntry {
        id: format!("mem-{}", now_unix_millis()),
        project,
        title,
        symptom,
        repro_command,
        evidence_run_id,
        status,
        created_at: now.clone(),
        updated_at: now.clone(),
    };
    store.entries.push(entry.clone());
    store.updated_at = now;
    save_memory(state_dir, &store)?;
    Ok(entry)
}

pub fn invalidate_memory_entry(state_dir: &Path, id: &str) -> Result<bool, String> {
    let mut store = load_memory(state_dir)?;
    let mut found = false;
    for entry in &mut store.entries {
        if entry.id == id {
            entry.status = MemoryStatus::Invalidated;
            entry.updated_at = now_rfc3339_utc();
            found = true;
        }
    }
    if found {
        store.updated_at = now_rfc3339_utc();
        save_memory(state_dir, &store)?;
    }
    Ok(found)
}

pub fn load_tasks(state_dir: &Path) -> Result<TaskStore, String> {
    let path = tasks_path(state_dir);
    if !path.exists() {
        return Ok(TaskStore {
            schema_version: SCHEMA_VERSION.to_string(),
            updated_at: now_rfc3339_utc(),
            tasks: Vec::new(),
        });
    }
    let text = fs::read_to_string(&path).map_err(|e| format!("tasks.json okunamadı: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("tasks.json ayrıştırılamadı: {e}"))
}
