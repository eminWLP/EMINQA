use crate::{discover, eval, evidence, mcp_tasks, memory, model, regression, security};
use serde_json::{Value, json};
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::Path;

const MAX_RPC_LINE_BYTES: usize = 1024 * 1024; // 1 MiB
const CURRENT_PROTOCOL_VERSION: &str = "2026-07-28";

/// Runs a minimal, zero-dependency, read-only/bounded stdio JSON-RPC 2.0 MCP server.
/// SECURITY: Does NOT expose arbitrary command execution and caps incoming line size.
pub fn serve_stdio() -> Result<(), String> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = stdout.lock();
    let mut reader = stdin.lock();
    let mut buf = Vec::new();

    loop {
        buf.clear();
        let n = reader
            .read_until(b'\n', &mut buf)
            .map_err(|e| format!("MCP stdin okunamadı: {e}"))?;
        if n == 0 {
            break;
        }
        if buf.len() > MAX_RPC_LINE_BYTES {
            let err = json!({
                "jsonrpc": "2.0",
                "id": Value::Null,
                "error": { "code": -32600, "message": "Request too large (max 1 MiB)" }
            });
            writeln!(out, "{err}").map_err(|e| e.to_string())?;
            out.flush().map_err(|e| e.to_string())?;
            continue;
        }
        let line = String::from_utf8_lossy(&buf);
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let req: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                let err = json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": { "code": -32700, "message": format!("Parse error: {e}") }
                });
                writeln!(out, "{err}").map_err(|e| e.to_string())?;
                out.flush().map_err(|e| e.to_string())?;
                continue;
            }
        };

        if let Some(resp) = handle_request(&req) {
            writeln!(out, "{resp}").map_err(|e| e.to_string())?;
            out.flush().map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub fn handle_request(req: &Value) -> Option<Value> {
    let id = req.get("id").cloned();
    let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");
    let params = req.get("params").cloned().unwrap_or(json!({}));

    // Notifications do not receive a response.
    if id.is_none() || method.starts_with("notifications/") {
        return None;
    }
    let id = id.unwrap_or(Value::Null);

    if method != "server/discover"
        && let Some(version) = params
            .get("_meta")
            .and_then(|meta| meta.get("io.modelcontextprotocol/protocolVersion"))
            .and_then(Value::as_str)
        && version != CURRENT_PROTOCOL_VERSION
    {
        return Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": {
                "code": -32002,
                "message": format!("Unsupported protocol version: {version}")
            }
        }));
    }

    let result = match method {
        "server/discover" => Ok(json!({
            "resultType": "complete",
            "supportedVersions": [CURRENT_PROTOCOL_VERSION],
            "capabilities": {
                "tools": {},
                "extensions": { "io.modelcontextprotocol/tasks": {} }
            },
            "_meta": {
                "io.modelcontextprotocol/serverInfo": {
                    "name": "eminqa-mcp",
                    "version": env!("CARGO_PKG_VERSION")
                }
            },
            "instructions": "EminQA exposes bounded project inspection, evidence and regression tools. It never exposes arbitrary command execution.",
            "ttlMs": 3600000,
            "cacheScope": "public"
        })),
        "initialize" => Ok(json!({
            "protocolVersion": "2024-11-05",
            "capabilities": { "tools": {} },
            "serverInfo": {
                "name": "eminqa-mcp",
                "version": "0.1.0",
                "security_note": "Read-only and bounded verification tools only. No arbitrary command execution."
            }
        })),
        "tools/list" => Ok(tools_list()),
        "tools/call" => call_tool(&params, client_supports_tasks(&params)),
        "tasks/get" => req_str(&params, "taskId").and_then(|task_id| mcp_tasks::get_task(&task_id)),
        "tasks/cancel" => req_str(&params, "taskId")
            .and_then(|task_id| mcp_tasks::cancel_task(&task_id))
            .map(|_| json!({ "resultType": "complete" })),
        _ => {
            return Some(json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": -32601, "message": format!("Method not found: {method}") }
            }));
        }
    };

    Some(match result {
        Ok(val) => json!({ "jsonrpc": "2.0", "id": id, "result": val }),
        Err(msg) => json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": -32000, "message": msg }
        }),
    })
}

fn tools_list() -> Value {
    json!({
        "tools": [
            {
                "name": "project_inspect",
                "description": "Salt okunur proje keşfi ve SHA-256 parmak izi (komut çalıştırmaz).",
                "inputSchema": {
                    "type": "object",
                    "properties": { "path": { "type": "string" } },
                    "required": ["path"]
                }
            },
            {
                "name": "test_plan",
                "description": "Proje yapısına göre önerilen deterministik test planını üretir (komut çalıştırmaz).",
                "inputSchema": {
                    "type": "object",
                    "properties": { "path": { "type": "string" } },
                    "required": ["path"]
                }
            },
            {
                "name": "evidence_verify",
                "description": "Kanıt klasörünün SHA-256 manifest bütünlüğünü doğrular.",
                "inputSchema": {
                    "type": "object",
                    "properties": { "run_dir": { "type": "string" } },
                    "required": ["run_dir"]
                }
            },
            {
                "name": "release_gate",
                "description": "Kanıt bütünlüğünü ve yayın kararını (Approved/Blocked/NeedsHumanReview) döndürür.",
                "inputSchema": {
                    "type": "object",
                    "properties": { "run_dir": { "type": "string" } },
                    "required": ["run_dir"]
                }
            },
            {
                "name": "eval_score",
                "description": "report.json çıktısını ayrı bir cevap anahtarıyla puanlar (TP/FP/TN/FN/P/R/F1).",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "report": { "type": "string" },
                        "answer_key": { "type": "string" }
                    },
                    "required": ["report", "answer_key"]
                }
            },
            {
                "name": "memory_list",
                "description": "Proje bazlı kalıcı hata hafızasını listeler.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "state_dir": { "type": "string" },
                        "project": { "type": "string" }
                    }
                }
            },
            {
                "name": "regression_generate",
                "description": "Doğrulanmış bir FAIL vakasını kalıcı regresyon JSON kaydına dönüştürür.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "report": { "type": "string" },
                        "case_id": { "type": "string" },
                        "out": { "type": "string" }
                    },
                    "required": ["report", "case_id", "out"]
                }
            },
            {
                "name": "evidence_read",
                "description": "Kanıt dizini içindeki report.json veya report.md dosyasını güvenli sınırlarla okur.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "run_dir": { "type": "string" },
                        "file": { "type": "string" }
                    },
                    "required": ["run_dir"]
                }
            },
            {
                "name": "bug_reproduce",
                "description": "Doğrulanmış bir FAIL vakasının tekrar üretme komutunu ve detayını döndürür (çalıştırmaz).",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "report": { "type": "string" },
                        "case_id": { "type": "string" }
                    },
                    "required": ["report", "case_id"]
                }
            }
        ]
    })
}

fn client_supports_tasks(params: &Value) -> bool {
    params
        .get("_meta")
        .and_then(|meta| meta.get("io.modelcontextprotocol/protocolVersion"))
        .and_then(Value::as_str)
        == Some(CURRENT_PROTOCOL_VERSION)
        && params
            .get("_meta")
            .and_then(|meta| meta.get("io.modelcontextprotocol/clientCapabilities"))
            .and_then(|caps| caps.get("extensions"))
            .and_then(|extensions| extensions.get("io.modelcontextprotocol/tasks"))
            .is_some()
}

fn call_tool(params: &Value, task_capable: bool) -> Result<Value, String> {
    let name = params
        .get("name")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "tool name eksik".to_string())?;
    let args = params.get("arguments").cloned().unwrap_or(json!({}));

    let payload = match name {
        "project_inspect" => {
            let p = req_str(&args, "path")?;
            if task_capable {
                return mcp_tasks::start_project_inspect(p);
            }
            let res = discover::discover_project(Path::new(&p))?;
            serde_json::to_value(res).map_err(|e| e.to_string())?
        }
        "test_plan" => {
            let p = req_str(&args, "path")?;
            let disc = discover::discover_project(Path::new(&p))?;
            json!({
                "category": disc.category,
                "label_tr": disc.label_tr,
                "support_status": disc.support_status,
                "recommended_steps": disc.supported_now,
                "planned_adapters": disc.planned_capabilities,
                "missing_dependencies": disc.missing_dependencies,
                "requires_human_approval_to_run": true,
                "honest_note": disc.honest_summary_tr
            })
        }
        "evidence_verify" => {
            let p = req_str(&args, "run_dir")?;
            let res = evidence::verify_evidence_bundle(Path::new(&p))?;
            serde_json::to_value(res).map_err(|e| e.to_string())?
        }
        "release_gate" => {
            let p = req_str(&args, "run_dir")?;
            let dir = Path::new(&p);
            let ver = evidence::verify_evidence_bundle(dir)?;
            if !ver.valid {
                json!({ "integrity_valid": false, "decision": "blocked", "errors": ver.errors })
            } else {
                let text = fs::read_to_string(dir.join("report.json"))
                    .map_err(|e| format!("report.json okunamadı: {e}"))?;
                let report: model::RunReport =
                    serde_json::from_str(&text).map_err(|e| e.to_string())?;
                json!({
                    "integrity_valid": true,
                    "run_id": report.run_id,
                    "decision": report.release_decision.decision,
                    "reasons": report.release_decision.reasons
                })
            }
        }
        "eval_score" => {
            let rep = req_str(&args, "report")?;
            let key = req_str(&args, "answer_key")?;
            let res = eval::evaluate_against_key(Path::new(&rep), Path::new(&key))?;
            serde_json::to_value(res).map_err(|e| e.to_string())?
        }
        "memory_list" => {
            let state_dir = args
                .get("state_dir")
                .and_then(|v| v.as_str())
                .unwrap_or(".eminqa");
            let mut store = memory::load_memory(Path::new(state_dir))?;
            if let Some(proj) = args.get("project").and_then(|v| v.as_str()) {
                store.entries.retain(|e| e.project == proj);
            }
            serde_json::to_value(store).map_err(|e| e.to_string())?
        }
        "regression_generate" => {
            let rep = req_str(&args, "report")?;
            let case_id = req_str(&args, "case_id")?;
            let out = req_str(&args, "out")?;
            let res = regression::promote_failure_to_regression(
                Path::new(&rep),
                &case_id,
                Path::new(&out),
            )?;
            serde_json::to_value(res).map_err(|e| e.to_string())?
        }
        "evidence_read" => {
            let run_dir = req_str(&args, "run_dir")?;
            let file = args
                .get("file")
                .and_then(|v| v.as_str())
                .unwrap_or("report.md");
            if file != "report.json" && file != "report.md" && file != "manifest.json" {
                return Err(format!(
                    "yalnızca report.json, report.md veya manifest.json okunabilir: {file}"
                ));
            }
            let run_path = Path::new(&run_dir);
            if !run_path.is_dir() {
                return Err("run_dir kanıt klasörü olmalıdır".to_string());
            }
            let target = security::safe_join(run_path, file)?;
            if !target.is_file() {
                return Err(format!("kanıt dosyası bulunamadı: {file}"));
            }
            let metadata = fs::metadata(&target).map_err(|e| e.to_string())?;
            if metadata.len() > 4 * 1024 * 1024 {
                return Err("kanıt dosyası 4 MiB sınırını aşıyor".to_string());
            }
            let content = fs::read_to_string(&target)
                .map_err(|e| format!("kanıt dosyası okunamadı ({file}): {e}"))?;
            json!({ "file": file, "content": content })
        }
        "bug_reproduce" => {
            let rep = req_str(&args, "report")?;
            let case_id = req_str(&args, "case_id")?;
            let report_path = Path::new(&rep);
            let parent = report_path
                .parent()
                .ok_or_else(|| "report.json kanıt klasörü içinde olmalıdır".to_string())?;
            if report_path.file_name().and_then(|name| name.to_str()) != Some("report.json") {
                return Err("yalnızca kanıt klasöründeki report.json okunabilir".to_string());
            }
            if !parent.is_dir() {
                return Err("report.json kanıt klasörü bulunamadı".to_string());
            }
            let safe_report = security::safe_join(parent, "report.json")?;
            let metadata = fs::metadata(&safe_report).map_err(|e| e.to_string())?;
            if metadata.len() > 4 * 1024 * 1024 {
                return Err("report.json 4 MiB sınırını aşıyor".to_string());
            }
            let text = fs::read_to_string(&safe_report)
                .map_err(|e| format!("report.json okunamadı: {e}"))?;
            let report: model::RunReport =
                serde_json::from_str(&text).map_err(|e| e.to_string())?;
            let case = report
                .cases
                .iter()
                .find(|c| c.id == case_id)
                .ok_or_else(|| format!("vaka bulunamadı: {case_id}"))?;
            json!({
                "run_id": report.run_id,
                "case_id": case.id,
                "status": case.status,
                "repro_command": case.repro_command,
                "failures": case.failures,
                "executed_by_mcp": false
            })
        }
        other => {
            return Err(format!(
                "bilinmeyen veya izin verilmeyen MCP aracı: {other}"
            ));
        }
    };

    Ok(json!({
        "content": [{ "type": "text", "text": serde_json::to_string_pretty(&payload).unwrap_or_default() }]
    }))
}

fn req_str(args: &Value, key: &str) -> Result<String, String> {
    args.get(key)
        .and_then(|v| v.as_str())
        .map(String::from)
        .ok_or_else(|| format!("eksik zorunlu argüman: {key}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcp_lists_safe_tools_only() {
        let discovery = handle_request(&json!({
            "jsonrpc":"2.0","id":0,"method":"server/discover",
            "params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28"}}
        }))
        .expect("discovery response");
        assert_eq!(
            discovery["result"]["supportedVersions"][0],
            CURRENT_PROTOCOL_VERSION
        );
        assert_eq!(
            discovery["result"]["_meta"]["io.modelcontextprotocol/serverInfo"]["name"],
            "eminqa-mcp"
        );
        assert!(
            discovery["result"]["capabilities"]["extensions"]
                .get("io.modelcontextprotocol/tasks")
                .is_some()
        );

        let init = handle_request(&json!({"jsonrpc":"2.0","id":1,"method":"initialize"}))
            .expect("init resp");
        assert_eq!(init["result"]["serverInfo"]["name"], "eminqa-mcp");

        let list = handle_request(&json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}))
            .expect("list resp");
        let tools = list["result"]["tools"].as_array().expect("tools arr");
        assert!(tools.len() >= 6);
        assert!(
            !tools
                .iter()
                .any(|t| t["name"].as_str() == Some("exec_command"))
        );

        let deny = handle_request(&json!({
            "jsonrpc":"2.0","id":3,"method":"tools/call",
            "params":{"name":"shell_exec","arguments":{"cmd":"whoami"}}
        }))
        .expect("deny resp");
        assert!(deny.get("error").is_some());

        let unsupported = handle_request(&json!({
            "jsonrpc":"2.0","id":4,"method":"tools/list",
            "params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2025-11-25"}}
        }))
        .expect("unsupported version response");
        assert_eq!(unsupported["error"]["code"], -32002);
    }

    #[test]
    fn evidence_read_rejects_missing_directory_and_large_files() {
        let missing = call_tool(
            &json!({
                "name": "evidence_read",
                "arguments": {"run_dir": "this-run-directory-does-not-exist"}
            }),
            false,
        );
        assert!(missing.is_err());

        let dir = std::env::temp_dir().join(format!("eminqa-mcp-test-{}", std::process::id()));
        fs::create_dir_all(&dir).expect("create temp dir");
        let report = dir.join("report.json");
        fs::write(&report, vec![b'x'; 4 * 1024 * 1024 + 1]).expect("write large report");
        let result = call_tool(
            &json!({
                "name": "evidence_read",
                "arguments": {"run_dir": dir.to_string_lossy(), "file": "report.json"}
            }),
            false,
        );
        assert!(result.is_err());
        fs::remove_dir_all(dir).expect("remove temp dir");
    }

    #[test]
    fn bug_reproduce_rejects_arbitrary_files() {
        let result = call_tool(
            &json!({
                "name": "bug_reproduce",
                "arguments": {"report": "Cargo.toml", "case_id": "anything"}
            }),
            false,
        );
        assert!(result.is_err());
    }

    #[test]
    fn task_capability_must_be_explicit_and_current() {
        let legacy =
            json!({ "_meta": { "io.modelcontextprotocol/protocolVersion": "2024-11-05" } });
        let current_no_extension = json!({ "_meta": { "io.modelcontextprotocol/protocolVersion": CURRENT_PROTOCOL_VERSION } });
        let current_with_extension = json!({ "_meta": {
            "io.modelcontextprotocol/protocolVersion": CURRENT_PROTOCOL_VERSION,
            "io.modelcontextprotocol/clientCapabilities": {
                "extensions": { "io.modelcontextprotocol/tasks": {} }
            }
        }});
        assert!(!client_supports_tasks(&legacy));
        assert!(!client_supports_tasks(&current_no_extension));
        assert!(client_supports_tasks(&current_with_extension));

        let unknown_task = handle_request(&json!({
            "jsonrpc":"2.0","id":8,"method":"tasks/get","params":{"taskId":"missing"}
        }))
        .expect("task error response");
        assert!(unknown_task.get("error").is_some());
        let unknown_cancel = handle_request(&json!({
            "jsonrpc":"2.0","id":12,"method":"tasks/cancel","params":{"taskId":"missing"}
        }))
        .expect("cancel error response");
        assert!(unknown_cancel.get("error").is_some());

        let dir = std::env::temp_dir().join(crate::time_util::unique_id("mcp-rpc-task"));
        fs::create_dir_all(&dir).expect("create task target");
        fs::write(dir.join("README.md"), "read-only MCP task").expect("write target");
        let started = handle_request(&json!({
            "jsonrpc":"2.0","id":9,"method":"tools/call",
            "params": {
                "name":"project_inspect",
                "arguments":{"path":dir.to_string_lossy()},
                "_meta": current_with_extension["_meta"].clone()
            }
        }))
        .expect("task start response");
        let task_id = started["result"]["taskId"]
            .as_str()
            .expect("task id")
            .to_string();
        assert_eq!(started["result"]["resultType"], "task");
        handle_request(&json!({
            "jsonrpc":"2.0","id":10,"method":"tasks/cancel","params":{"taskId":task_id}
        }))
        .expect("cancel acknowledgement");

        let mut final_state = Value::Null;
        for _ in 0..100 {
            final_state = handle_request(&json!({
                "jsonrpc":"2.0","id":11,"method":"tasks/get","params":{"taskId":task_id}
            }))
            .expect("task get response")["result"]
                .clone();
            if final_state["status"] != "working" {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(matches!(
            final_state["status"].as_str(),
            Some("completed" | "cancelled")
        ));
        assert_eq!(final_state["resultType"], "complete");
        crate::mcp_tasks::remove_test_task(&task_id);
        fs::remove_dir_all(dir).expect("remove task target");
    }
}
