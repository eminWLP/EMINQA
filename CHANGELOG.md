# CHANGELOG.md

## [0.1.0] - 2026-12-23
### Added
- Faz 0 belgeleri: `AGENTS.md`, `ARCHITECTURE.md`, `MASTER_PLAN.md`, `REQUIREMENTS.md`, `ACCEPTANCE_CRITERIA.md`, `SECURITY.md`, `THREAT_MODEL.md`, `RESEARCH.md`, `DECISIONS.md`, `DEPENDENCIES.md`, `KNOWN_ISSUES.md`, `docs/EMINHUB_CONTRACT.md`, `LICENSE` (MIT).
- Faz 1 Rust çekirdeği (`eminqa`): `discover`, `run`, `verify`, `gate`, `status`, `memory`, `doctor` komutları.
- Bağımsız test oracle, SHA-256 kanıt manifesti, Türkçe özet rapor üretimi.
- Öz-doğrulama örnek uygulamaları (`fixtures/good-calc` ve `fixtures/buggy-calc`).

## [V3.0 engineering start] - 2026-12-23
### Changed
- Archived V3.0 product directive and refreshed architecture, prioritized plan, security limitations, and human/machine task state.
- Web persistence probes now reset to a clean state and report marker, local/session storage, input reset, and accessible outcome-region evidence separately. Ambiguous translated notifications remain INCONCLUSIVE.
- Added multilingual web persistence fixtures for durable, transient-marker, and generic-notification outcomes.
- Expanded evaluation metric tests for mixed/equal denominators and zero cases; fixed Doctor's cargo-mutants detection by invoking `cargo mutants --version`.
### Validation
- Local Rust checks: fmt, 14 tests, Clippy; local browser matrix: PASS/FAIL/INCONCLUSIVE cases verified.
- 67 evaluation mutants: 65 caught, 1 semantically equivalent survivor, 1 unviable.

### MCP
- Added modern `server/discover` and per-request protocol version validation while preserving legacy stdio initialization.
- Tasks remains unadvertised until its opt-in negotiation, durable state, cancellation, restart behavior, and real client support are verified.
### Oracle evidence tightening
- Changed storage is no longer sufficient: storage must contain the probe marker for submission evidence. Reloaded form-field content is recorded separately and cannot alone prove PASS.
- Tested unrelated storage-only side effect and ambiguous translated notification as INCONCLUSIVE cases.
### MCP Tasks slice
- Added opt-in task creation for read-only `project_inspect`, persisted status/result/error, `tasks/get`, cooperative `tasks/cancel`, bounded state store, and restart-to-failed recovery.
- CLI suite/web/desktop execution tasks remain disabled until trust authorization and process cancellation can be enforced. Real MCP host compatibility remains unverified.
- Added an opt-in MCP Tasks slice for asynchronous, read-only project inspection and retrieval/cancellation.
- Applied MCP task TTL pruning on store load, get, cancel, and create; added expired/live/active record boundary coverage.
- Evaluation metrics now exclude blocked, inconclusive, not-run, unsupported, and flaky cases from TP/FP/TN/FN and expose them as unresolved IDs.
- Eval output adds answer-key-wide coverage, resolved/uncertain/blocked rates, conservative end-to-end pass rate, and critical defect miss rate; desktop lab key marks its two core defect cases critical.
- P3 host verification attempted through installed Codex CLI and isolated config. Config parsing passed; actual `project_inspect` MCP call remains blocked by Codex local Ollama execution (no response with qwen3:8b), despite the model responding directly in Ollama CLI.
- Corrected P3 status: Codex app-server directly discovered and called EminQA `project_inspect` successfully in a temporary profile. Model-driven selection and Codex Tasks-extension support remain unverified.
