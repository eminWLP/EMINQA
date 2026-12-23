use crate::discover;
use crate::security;
use crate::time_util::{now_rfc3339_utc, unique_id};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::thread;

const MAX_TASKS: usize = 100;
const MAX_STORE_BYTES: u64 = 8 * 1024 * 1024;
const TASK_TTL_MS: u64 = 10 * 60 * 1000;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredTask {
    task_id: String,
    status: String,
    status_message: Option<String>,
    created_at: String,
    created_unix_ms: u64,
    last_updated_at: String,
    ttl_ms: u64,
    poll_interval_ms: u64,
    cancel_requested: bool,
    result: Option<Value>,
    error: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct TaskStore {
    schema_version: String,
    updated_at: String,
    tasks: Vec<StoredTask>,
}

static STORE: OnceLock<Result<Mutex<TaskStore>, String>> = OnceLock::new();

fn store_path() -> Result<PathBuf, String> {
    let base = if let Some(configured) = std::env::var_os("EMINQA_STATE_DIR") {
        PathBuf::from(configured)
    } else if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
        PathBuf::from(local_app_data).join("EminQA")
    } else if let Some(xdg_state) = std::env::var_os("XDG_STATE_HOME") {
        PathBuf::from(xdg_state).join("eminqa")
    } else {
        return Err(
            "MCP task persistence requires EMINQA_STATE_DIR, LOCALAPPDATA, or XDG_STATE_HOME"
                .to_string(),
        );
    };
    if base.exists() && security::is_reparse_point(&base) {
        return Err("MCP task state base reparse point olamaz".to_string());
    }
    fs::create_dir_all(&base).map_err(|e| format!("MCP state dizini oluşturulamadı: {e}"))?;
    let state_dir = security::safe_join(&base, "mcp-tasks")?;
    fs::create_dir_all(&state_dir).map_err(|e| format!("MCP task dizini oluşturulamadı: {e}"))?;
    if security::is_reparse_point(&state_dir) {
        return Err("MCP task dizini reparse point olamaz".to_string());
    }
    Ok(state_dir.join("tasks.json"))
}

fn load_store() -> Result<TaskStore, String> {
    let path = store_path()?;
    if security::is_reparse_point(&path) {
        return Err("MCP task store reparse point olamaz".to_string());
    }
    if !path.exists() {
        return Ok(TaskStore {
            schema_version: "1.0.0".to_string(),
            updated_at: now_rfc3339_utc(),
            tasks: Vec::new(),
        });
    }
    let metadata = fs::metadata(&path).map_err(|e| format!("MCP task store okunamadı: {e}"))?;
    if metadata.len() > MAX_STORE_BYTES {
        return Err("MCP task store 8 MiB sınırını aşıyor".to_string());
    }
    let text = fs::read_to_string(&path).map_err(|e| format!("MCP task store okunamadı: {e}"))?;
    let mut store: TaskStore =
        serde_json::from_str(&text).map_err(|e| format!("MCP task store JSON geçersiz: {e}"))?;
    let changed = mark_interrupted_tasks(&mut store) | prune_expired_tasks(&mut store, epoch_ms());
    if changed {
        persist(&store)?;
    }
    Ok(store)
}

fn epoch_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

fn prune_expired_tasks(store: &mut TaskStore, now_ms: u64) -> bool {
    let old_len = store.tasks.len();
    store.tasks.retain(|task| {
        task.status == "working"
            || task.status == "input_required"
            || now_ms.saturating_sub(task.created_unix_ms) < task.ttl_ms
    });
    store.tasks.len() != old_len
}

fn mark_interrupted_tasks(store: &mut TaskStore) -> bool {
    let mut changed = false;
    for task in &mut store.tasks {
        if task.status == "working" {
            task.status = "failed".to_string();
            task.status_message =
                Some("MCP server yeniden başladı; çalışan görev kurtarılamadı".to_string());
            task.error = Some(serde_json::json!({
                "code": -32010,
                "message": "Task worker was interrupted by server restart"
            }));
            task.last_updated_at = now_rfc3339_utc();
            changed = true;
        }
    }
    changed
}

fn task_store() -> Result<&'static Mutex<TaskStore>, String> {
    match STORE.get_or_init(|| load_store().map(Mutex::new)) {
        Ok(store) => Ok(store),
        Err(error) => Err(error.clone()),
    }
}

fn persist(store: &TaskStore) -> Result<(), String> {
    let path = store_path()?;
    if security::is_reparse_point(&path) {
        return Err("MCP task store reparse point olamaz".to_string());
    }
    let content = serde_json::to_vec_pretty(store).map_err(|e| e.to_string())?;
    if content.len() as u64 > MAX_STORE_BYTES {
        return Err("MCP task store 8 MiB sınırını aşıyor".to_string());
    }
    let parent = path
        .parent()
        .ok_or_else(|| "MCP task store parent eksik".to_string())?;
    let tmp = parent.join(format!("{}.tmp", unique_id("mcp-tasks")));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)
        .map_err(|e| format!("MCP task store geçici dosyası güvenle açılamadı: {e}"))?;
    file.write_all(&content)
        .map_err(|e| format!("MCP task store geçici yazılamadı: {e}"))?;
    match fs::rename(&tmp, &path) {
        Ok(()) => Ok(()),
        Err(first) if path.exists() => {
            fs::remove_file(&path).map_err(|e| format!("eski task store değiştirilemedi: {e}"))?;
            fs::rename(&tmp, &path).map_err(|e| format!("MCP task store taşınamadı ({first}; {e})"))
        }
        Err(error) => Err(format!("MCP task store taşınamadı: {error}")),
    }
}

pub fn start_project_inspect(project_path: String) -> Result<Value, String> {
    let store = task_store()?;
    let now = now_rfc3339_utc();
    let now_ms = epoch_ms();
    let task = StoredTask {
        task_id: unique_id("task"),
        status: "working".to_string(),
        status_message: Some("Proje salt okunur inceleniyor".to_string()),
        created_at: now.clone(),
        created_unix_ms: now_ms,
        last_updated_at: now,
        ttl_ms: TASK_TTL_MS,
        poll_interval_ms: 500,
        cancel_requested: false,
        result: None,
        error: None,
    };
    let task_id = task.task_id.clone();
    {
        let mut guard = store
            .lock()
            .map_err(|_| "MCP task store lock poisoned".to_string())?;
        prune_expired_tasks(&mut guard, now_ms);
        if guard.tasks.len() >= MAX_TASKS {
            return Err(format!(
                "MCP task capacity reached ({MAX_TASKS}); retry after tasks finish"
            ));
        }
        guard.tasks.push(task.clone());
        guard.updated_at = now_rfc3339_utc();
        persist(&guard)?;
    }

    let worker_id = task_id.clone();
    if let Err(error) = thread::Builder::new()
        .name("eminqa-mcp-inspect".to_string())
        .spawn(move || {
            let result = discover::discover_project(Path::new(&project_path))
                .and_then(|value| serde_json::to_value(value).map_err(|e| e.to_string()));
            finish_task(&worker_id, result);
        })
    {
        finish_task(&task_id, Err(format!("task worker başlatılamadı: {error}")));
        return Err(format!("task worker başlatılamadı: {error}"));
    }

    Ok(task_handle(&task, true))
}

fn finish_task(task_id: &str, result: Result<Value, String>) {
    let Ok(store) = task_store() else { return };
    let Ok(mut guard) = store.lock() else { return };
    let Some(task) = guard.tasks.iter_mut().find(|task| task.task_id == task_id) else {
        return;
    };
    task.last_updated_at = now_rfc3339_utc();
    if task.cancel_requested {
        task.status = "cancelled".to_string();
        task.status_message =
            Some("Cancellation request observed after read-only inspection".to_string());
        task.result = None;
    } else {
        match result {
            Ok(value) => {
                task.status = "completed".to_string();
                task.status_message = Some("Salt okunur proje incelemesi tamamlandı".to_string());
                task.result = Some(serde_json::json!({
                    "content": [{"type":"text","text":serde_json::to_string_pretty(&value).unwrap_or_default()}]
                }));
            }
            Err(message) => {
                task.status = "failed".to_string();
                task.status_message = Some("Proje incelemesi başarısız".to_string());
                task.error = Some(serde_json::json!({ "code": -32000, "message": message }));
            }
        }
    }
    guard.updated_at = now_rfc3339_utc();
    let _ = persist(&guard);
}

pub fn get_task(task_id: &str) -> Result<Value, String> {
    let store = task_store()?;
    let mut guard = store
        .lock()
        .map_err(|_| "MCP task store lock poisoned".to_string())?;
    if prune_expired_tasks(&mut guard, epoch_ms()) {
        guard.updated_at = now_rfc3339_utc();
        persist(&guard)?;
    }
    let task = guard
        .tasks
        .iter()
        .find(|task| task.task_id == task_id)
        .ok_or_else(|| "MCP task not found".to_string())?;
    Ok(task_handle(task, false))
}

pub fn cancel_task(task_id: &str) -> Result<(), String> {
    let store = task_store()?;
    let mut guard = store
        .lock()
        .map_err(|_| "MCP task store lock poisoned".to_string())?;
    if prune_expired_tasks(&mut guard, epoch_ms()) {
        guard.updated_at = now_rfc3339_utc();
        persist(&guard)?;
    }
    let task = guard
        .tasks
        .iter_mut()
        .find(|task| task.task_id == task_id)
        .ok_or_else(|| "MCP task not found".to_string())?;
    if task.status == "working" {
        task.cancel_requested = true;
        task.status_message =
            Some("Cancellation requested; current read-only scan may finish first".to_string());
        task.last_updated_at = now_rfc3339_utc();
        guard.updated_at = now_rfc3339_utc();
        persist(&guard)?;
    }
    Ok(())
}

#[cfg(test)]
pub fn remove_test_task(task_id: &str) {
    if let Ok(store) = task_store()
        && let Ok(mut guard) = store.lock()
    {
        guard.tasks.retain(|task| task.task_id != task_id);
        guard.updated_at = now_rfc3339_utc();
        let _ = persist(&guard);
    }
}

fn task_handle(task: &StoredTask, create: bool) -> Value {
    let mut value = serde_json::json!({
        "taskId": task.task_id,
        "status": task.status,
        "createdAt": task.created_at,
        "lastUpdatedAt": task.last_updated_at,
        "ttlMs": task.ttl_ms,
        "pollIntervalMs": task.poll_interval_ms,
    });
    if let Some(message) = &task.status_message {
        value["statusMessage"] = Value::String(message.clone());
    }
    if create {
        value["resultType"] = Value::String("task".to_string());
    } else {
        value["resultType"] = Value::String("complete".to_string());
        if task.status == "completed" {
            value["result"] = task.result.clone().unwrap_or(Value::Null);
        } else if task.status == "failed" {
            value["error"] = task.error.clone().unwrap_or(Value::Null);
        }
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(status: &str) -> StoredTask {
        StoredTask {
            task_id: "task-test".to_string(),
            status: status.to_string(),
            status_message: None,
            created_at: "2026-12-23T00:00:00Z".to_string(),
            created_unix_ms: 0,
            last_updated_at: "2026-12-23T00:00:00Z".to_string(),
            ttl_ms: TASK_TTL_MS,
            poll_interval_ms: 500,
            cancel_requested: false,
            result: Some(serde_json::json!({ "ok": true })),
            error: Some(serde_json::json!({ "code": -1, "message": "test" })),
        }
    }

    #[test]
    fn task_wire_shape_matches_status_and_creation_contract() {
        let created = task_handle(&task("working"), true);
        assert_eq!(created["resultType"], "task");
        assert_eq!(created["status"], "working");
        assert!(created.get("taskId").is_some());
        assert!(created.get("result").is_none());

        let completed = task_handle(&task("completed"), false);
        assert_eq!(completed["resultType"], "complete");
        assert_eq!(completed["result"]["ok"], true);

        let failed = task_handle(&task("failed"), false);
        assert_eq!(failed["error"]["code"], -1);

        let cancelled = task_handle(&task("cancelled"), false);
        assert_eq!(cancelled["status"], "cancelled");
        assert!(cancelled.get("result").is_none());
    }

    #[test]
    fn restart_recovery_fails_incomplete_workers_and_keeps_terminal_results() {
        let mut store = TaskStore {
            schema_version: "1.0.0".to_string(),
            updated_at: "2026-12-23T00:00:00Z".to_string(),
            tasks: vec![task("working"), task("completed")],
        };
        assert!(mark_interrupted_tasks(&mut store));
        assert_eq!(store.tasks[0].status, "failed");
        assert_eq!(store.tasks[0].error.as_ref().unwrap()["code"], -32010);
        assert_eq!(store.tasks[1].status, "completed");
        assert!(store.tasks[1].error.is_some());
    }

    #[test]
    fn expiration_prunes_old_terminal_tasks_but_keeps_live_and_working_tasks() {
        let mut expired = task("completed");
        expired.task_id = "expired".to_string();
        let mut live = task("completed");
        live.task_id = "live".to_string();
        live.created_unix_ms = 699_500;
        let mut working = task("working");
        working.task_id = "working".to_string();
        working.created_unix_ms = 0;
        let mut store = TaskStore {
            schema_version: "1.0.0".to_string(),
            updated_at: "2026-12-23T00:00:00Z".to_string(),
            tasks: vec![expired, live, working],
        };

        assert!(prune_expired_tasks(&mut store, 700_000));
        assert_eq!(
            store
                .tasks
                .iter()
                .map(|t| t.task_id.as_str())
                .collect::<Vec<_>>(),
            ["live", "working"]
        );
        assert!(!prune_expired_tasks(&mut store, 700_000));
    }

    #[test]
    fn read_only_project_inspection_completes_and_can_be_retrieved() {
        let dir = std::env::temp_dir().join(unique_id("mcp-task-fixture"));
        fs::create_dir_all(&dir).expect("create fixture");
        fs::write(dir.join("README.md"), "task inspect fixture").expect("write fixture");

        let handle = start_project_inspect(dir.to_string_lossy().to_string()).expect("start task");
        let task_id = handle["taskId"].as_str().expect("task id").to_string();
        assert_eq!(handle["resultType"], "task");
        cancel_task(&task_id).expect("request cooperative cancellation");

        let mut final_state = Value::Null;
        for _ in 0..100 {
            final_state = get_task(&task_id).expect("get task");
            if final_state["status"] != "working" {
                break;
            }
            thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(matches!(
            final_state["status"].as_str(),
            Some("completed" | "cancelled")
        ));
        assert_eq!(final_state["resultType"], "complete");
        if final_state["status"] == "completed" {
            assert!(
                final_state["result"]["content"][0]["text"]
                    .as_str()
                    .is_some_and(|text| text.contains("source_fingerprint_sha256"))
            );
        }

        remove_test_task(&task_id);
        fs::remove_dir_all(dir).expect("remove fixture");
    }
}
