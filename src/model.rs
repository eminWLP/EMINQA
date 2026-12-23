use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SCHEMA_VERSION: &str = "1.0.0";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TestStatus {
    Pass,
    Fail,
    Blocked,
    NotRun,
    Unsupported,
    Inconclusive,
    Flaky,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectCategory {
    WebApp,
    WindowsDesktop,
    UnityGame,
    UnrealGame,
    GodotGame,
    CliApp,
    ApiBackend,
    AiApp,
    Automation,
    MediaProduction,
    MobileApp,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OracleClaim {
    ActionExecuted,
    ExpectedOutcomeProduced,
    OutcomeProven,
    OutcomeEstimated,
    OutcomeUnverified,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReleaseDecisionKind {
    Approved,
    Blocked,
    NeedsHumanReview,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryStatus {
    Verified,
    Estimated,
    Stale,
    Invalidated,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectDiscovery {
    pub schema_version: String,
    pub target_path: String,
    pub category: ProjectCategory,
    pub label_tr: String,
    pub detection_confidence: String,
    pub evidence_signals: Vec<String>,
    pub supported_now: Vec<String>,
    pub planned_capabilities: Vec<String>,
    pub missing_dependencies: Vec<String>,
    pub support_status: TestStatus,
    pub honest_summary_tr: String,
    pub source_fingerprint_sha256: String,
    pub scanned_files: usize,
    pub skipped_sensitive_files: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestSuite {
    pub schema_version: String,
    pub name: String,
    pub target_category: Option<ProjectCategory>,
    pub default_timeout_ms: u64,
    pub cases: Vec<TestCase>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestCase {
    pub id: String,
    pub title: String,
    pub description: String,
    pub expected_outcome: String,
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
    pub timeout_ms: Option<u64>,
    #[serde(default)]
    pub required: bool,
    pub oracle: OracleExpectation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OracleExpectation {
    #[serde(default = "default_exit_code")]
    pub expected_exit_code: i32,
    #[serde(default)]
    pub stdout_contains: Vec<String>,
    #[serde(default)]
    pub stdout_not_contains: Vec<String>,
    #[serde(default)]
    pub stderr_not_contains: Vec<String>,
    #[serde(default)]
    pub json_equals: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    pub files_must_exist: Vec<String>,
    #[serde(default)]
    pub file_contains: BTreeMap<String, String>,
    #[serde(default)]
    pub forbid_self_reported_pass_without_checks: bool,
}

fn default_exit_code() -> i32 {
    0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaseResult {
    pub id: String,
    pub title: String,
    pub status: TestStatus,
    pub oracle_claim: OracleClaim,
    pub expected_outcome: String,
    pub actual_outcome: String,
    pub exit_code: Option<i32>,
    pub timed_out: bool,
    #[serde(default)]
    pub output_truncated: bool,
    pub duration_ms: u128,
    pub action_steps: Vec<String>,
    pub failures: Vec<String>,
    pub unverified_notes: Vec<String>,
    pub repro_command: String,
    pub stdout_log: Option<String>,
    pub stderr_log: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseDecision {
    pub decision: ReleaseDecisionKind,
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunReport {
    pub schema_version: String,
    pub run_id: String,
    pub suite_name: String,
    pub target_path: String,
    pub target_category: ProjectCategory,
    pub source_fingerprint_sha256: String,
    pub started_at: String,
    pub finished_at: String,
    pub os: String,
    pub environment_notes: Vec<String>,
    pub model_used: String,
    pub tools_used: Vec<String>,
    pub isolation_note: String,
    pub total_cases: usize,
    #[serde(default)]
    pub total_duration_ms: u128,
    #[serde(default)]
    pub captured_output_bytes: usize,
    pub counts: BTreeMap<String, usize>,
    pub cases: Vec<CaseResult>,
    pub release_decision: ReleaseDecision,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceArtifact {
    pub path: String,
    pub size_bytes: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceManifest {
    pub schema_version: String,
    pub run_id: String,
    pub created_at: String,
    pub source_fingerprint_sha256: String,
    pub target_path: String,
    pub artifacts: Vec<EvidenceArtifact>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskRecord {
    pub id: String,
    pub phase: String,
    pub title: String,
    pub status: String,
    pub owner: String,
    pub notes: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskStore {
    pub schema_version: String,
    pub updated_at: String,
    pub tasks: Vec<TaskRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FailureMemoryEntry {
    pub id: String,
    pub project: String,
    pub title: String,
    pub symptom: String,
    pub repro_command: String,
    pub evidence_run_id: Option<String>,
    pub status: MemoryStatus,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FailureMemoryStore {
    pub schema_version: String,
    pub updated_at: String,
    pub entries: Vec<FailureMemoryEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationResult {
    pub valid: bool,
    pub run_dir: String,
    pub checked_artifacts: usize,
    pub errors: Vec<String>,
}
