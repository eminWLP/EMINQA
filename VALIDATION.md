# VALIDATION.md — Gerçek Doğrulama Kayıtları

Son güncelleme: 2026-12-23
Makine: Windows 11 x64 | i5-12400F (6C/12T) | 31.8 GB RAM | RTX 4060 8 GB

## 1. GitHub Actions CI (windows-latest)
- Run `51424490052` (`2b7bcc6`): **`completed / success`** (`1m42s`)
- Run `51424601986` (`e64bcc5`): **`completed / success`** (`1m33s`)
- Codex devralma değişikliği için yeni CI, push sonrasında ayrıca kontrol edilecek.

## 2. Yerel Birim, Statik ve Güvenlik Kontrolleri
- `cargo fmt --check` → exit `0`
- `cargo clippy --all-targets -- -D warnings` → exit `0`
- `cargo test` → **`11 / 11 PASS`** (`0.06s`)
- `cargo test` (MCP sınır negatif testleri dahil) → **`13 / 13 PASS`** (`0.06s`)
- `cargo build --release` → exit `0` (`4.97s`)
- `cargo run -- doctor` → Windows x86_64, Node, Chrome ve `playwright-core` mevcut; `cargo-mutants` yok.
- `eminqa run` (varsayılan fail-closed) → `Blocked` (`NeedsHumanReview`, exit `1`)
- `eminqa desktop-run` (varsayılan fail-closed) → `Blocked` (`NeedsHumanReview`, exit `1`)
- `eminqa mcp` (stdio JSON-RPC 2.0, `1 MiB` satır sınırı) → 9 güvenli araç (`project_inspect`, `test_plan`, `evidence_verify`, `evidence_read`, `release_gate`, `eval_score`, `memory_list`, `regression_generate`, `bug_reproduce`); `shell_exec` `-32000` ile reddedildi.
- MCP `evidence_read`: kanıt klasörü altındaki üç izinli dosya, symlink/junction reddi ve 4 MiB okuma limiti. `bug_reproduce`: yalnızca `report.json`, reparse-point reddi ve 4 MiB limit; komut çalıştırılmaz.

## 3. Faz 2 / V1.5 — Otonom State-Graph + Metamorphic Web Keşfi (`eminqa web-explore`)
- Codex tekrar koşusu: yerel Web Bug Lab (`http://127.0.0.1:<ephemeral-port>`), Node server + sistem Chrome, **12.80 sn**; `evidence/codex-takeover-explore/web-report.json` (gitignored).
- Sonuç: `visited_pages=10`, `unique_states=10`, `states_discovered=10`, `edges_explored=8`, `controls_total=8`, `controls_exercised=8`, `control_coverage_ratio=1.0`, `findings_count=9`; kontrol sayfasında replay probe `persisted=true`, sahte kayıt sayfasında `fake_save_not_persisted` bulundu.
- Metamorfik örnekleme yalnızca metin girdisi bulunan ve başarı/kayıt sinyali veren sayfalara uygulanır; iş kurallarını veya genel semantik doğruluğu kanıtlamaz. Laboratuvar kendi fixture'larını içerir; bağımsız kör benchmark değildir.
- `cargo run -- web-run --scenario suites/web-lab.json`: WL-01 **PASS**, WL-02/03/04 **FAIL** (sahte kayıt, yanlış matematik, çift sipariş); exit `1` beklenen laboratuvar sonucu. Kanıt run ID `web-scenario-1798056390479-22276-0`.
- Çalıştırma: `web-explore-1798055972627-4044-0` (**13.25 sn**, `0` LLM çağrısı, **`0 TL`** ek maliyet)
- Kapsam: `states_discovered: 10`, `edges_explored: 8`, `controls_total: 8`, `controls_exercised: 8`, `control_coverage_ratio: 1.0`, `replay_trace: 22` adım.
- Kanıt doğrulama: **`valid: true` (`14/14` SHA-256 doğrulandı)**.
- **Kontrol sayfası (`/`) yanlış alarm:** **`0`** (metamorfic sonda `eminqa_probe_root` yazıp yeniledi ve kalıcılığı doğruladı!).
- **Otonom keşfedilen `9` gerçek bulgu (önceden hata listesi verilmeden):**
  - `/dead-button` → `dead_or_noop_button`
  - `/fake-save` → **`fake_save_not_persisted`** *(v2'de kaçırılmıştı, V1.5 metamorfik yenileme sondasıyla otonom yakalandı!)*
  - `/js-crash` → `js_pageerror`
  - `/broken-network` → `network_error` (`HTTP 500`)
  - `/mobile-overflow` → `mobile_overflow` (`1258px > 390px`)
  - `/obscured-button` → `obscured_or_unclickable_button`
  - `/inaccessible` → `a11y_empty_button`, `a11y_non_semantic_clickable`, `dead_or_noop_button`
- **Otonom keşfin dürüstçe kaçırdığı (senaryo/oracle modu gerektiren) anlamsal hatalar:** `/wrong-math`, `/double-submit` (bunlar `eminqa web-run suites/web-lab.json` ile yakalandı).

## 4. Faz 3 & 4 — Windows UIA & Cevap Anahtarı Puanlaması
- `desktop-uia-1798055375812-19388-0`: `DL-01 PASS`, `DL-02 FAIL`, `DL-03 FAIL` (`7/7` kanıt geçerli)
- `eminqa eval`: `TP=2, FP=0, TN=1, FN=0, P=1.0, R=1.0, F1=1.0` *(iç laboratuvar ölçümü; üçüncü taraf kör benchmark değildir)*

- Codex commits a317ec + 2e6e34: GitHub Actions Run 51427105670 → **completed / success** (1m02s); format, Clippy, unit tests, release build all passed. GitHub annotation: checkout@v4 Node.js 20 deprecation warning (not a job failure).

## 5. Metamorfik kalıcılık oracle düzeltmesi (2026-12-23)
- `adapters/web/eminqa-web.mjs` artık başarı/kayıt metnini veya belirli bir dili kontrol etmiyor. Sentetik değer işlem sonrası form dışı DOM içeriği ve local/session storage'da gözleniyor; yenileme sonrası bu yüzeyler tekrar kontrol ediliyor.
- Sonda sonucu `PASS` (yenilemeden sonra bulundu), `FAIL` (işlem sonrası gözlendi ancak yenileme sonrası kayıp) veya `INCONCLUSIVE` (işlem sonrası kabul kanıtı yok) olarak `persistence_probes` alanında raporlanıyor. Input'ta kalan değer başarı kanıtı sayılmıyor.
- Gerçek Web Bug Lab, Chrome: `/` kontrol formu `PASS`; `/fake-save` `FAIL` ve `fake_save_not_persisted` bulgusu; keşif 10 sayfa ve 9 bulgu. Komut: `node adapters/web/eminqa-web.mjs explore --url http://127.0.0.1:63718 --out evidence/oracle-recheck --max-pages 15`.
- Bağımsız geçici varyant sunucusu: İngilizce, localStorage'a kalıcı kayıt yapan farklı düzenli form `PASS`; Japonca başarı metni gösterip veriyi saklamayan textarea formu `INCONCLUSIVE` (metin sonucu etkilemedi). 2 sayfa, 0 bulgu. Geçici fixture repoya eklenmedi.
- `cargo fmt --check`, `cargo test` (13/13), `cargo clippy --all-targets -- -D warnings`, `cargo run -- doctor`: exit 0. Doctor, `cargo-mutants` bulunmadığını bildirdi.
- Sınırlama: Sonda local/session storage ve sayfa içi DOM ile sınırlıdır; sunucu tarafı veritabanını, çerez tabanlı/IndexedDB kayıtlarını veya ürünün görünmeyen iş kurallarını doğrudan doğrulamaz. Kanıt yoksa `INCONCLUSIVE` doğru sonuçtur.

## 6. T-008b mutation run (2026-12-23)
- `cargo install cargo-mutants --locked` → `cargo-mutants v27.1.0` installed locally; dependency manifest unchanged.
- İlk `src/eval.rs` hedefli koşusu: 40 mutant, 20 caught, 19 missed, 1 unviable. Test; karışık TP/FP/TN/FN senaryosu, tüm confusion count değerleri, toplam değerlendirilen kayıt, eksik ID'ler ve 2/3 precision/recall/F1 assert'leriyle genişletildi.
- Tekrar koşusu: 40 mutant, 34 caught, 5 missed, 1 unviable. Beş sağ kalan mutant metric denominator/zero-guard arithmetic çevresinde; ayrı incelenmeleri gerekiyor. Tam crate koşusu 412 mutant ürettiği için ilk birkaç sonuçtan sonra durduruldu. Bağımsız kör benchmark bu fazda tamamlanmadı.
- GitHub Actions run `51431018474` for `d03b189`: **completed / success** (format, Clippy, tests, release build).

## V3.0 independent recheck and oracle evidence (2026-12-23)
- Permanent V3 directive is stored at `docs/ENGINEERING_DIRECTIVE_V3.md` and referenced from `AGENTS.md`. `MASTER_PLAN.md`, `TASKS.md` and `.eminqa/tasks.json` were reconciled to actual code and V3 dependencies.
- The new, independent `fixtures/web-oracle-matrix/server.js` run used a correct English textarea/localStorage form, a Japanese fake form that placed the submitted marker in transient output, and a Japanese generic-notification form that did not expose/persist the marker. Observed results: good form `PASS`; transient-marker form `FAIL`; generic notification `INCONCLUSIVE`. 4 routes/pages explored, one unrelated finding.
- Rechecking the existing Web Bug Lab with the latest oracle produced 10 pages and 8 findings. Its `/fake-save` emitted generic Turkish toast text, left the synthetic value in the input, and exposed neither that value in content nor changed local/session storage. The current oracle correctly reports this case `INCONCLUSIVE`; the prior 9-finding `fake_save_not_persisted` claim is not supported by this newer independent evidence. No success-word matching was restored. This is a correction to prior validation, not evidence that the lab bug was fixed.
- Probe reports now include structural evidence (field cleared, status/output region changed, nonempty status region) separately. These signals alone do not turn a result into FAIL or PASS because a translated region may describe an error.
- `src/eval.rs`: mutation suite increased to 67 mutants. Latest completed run: 65 caught, 1 semantically equivalent survivor (`precision + recall == 0` guard changed to multiplication; for nonnegative rates result remains zero in both affected cases), 1 unviable. Unit test coverage includes unequal/equal denominators, zero denominators, mixed confusion counts, and missing IDs.
- Latest local `cargo fmt --check`, `cargo test` (14/14), and `cargo clippy --all-targets -- -D warnings` passed before the last successful mutation run. GitHub CI is pending until this V3 change is pushed.
- Limits remain: the matrix is an in-repository fixture, not a blind third-party benchmark; generic success notifications without observable submitted data remain inconclusive; no server DB/IndexedDB/cookie inspection.

## MCP protocol audit (2026-12-23)
- Official MCP core currently describes stateless requests with per-request capability negotiation and `server/discover`; Tasks is an opt-in extension, not a core feature. The extension requires the client to declare `io.modelcontextprotocol/tasks` in request `_meta`; servers return task handles only when negotiated and must persist task state before replying.
- The community client matrix lists ChatGPT Tasks support as partial and does not establish Codex task-extension support. Therefore EminQA does not claim interoperable task workflows yet and does not advertise the extension.
- EminQA added `server/discover` for `2026-07-28`, keeps the old stdio `initialize` path, and rejects explicitly declared unsupported per-request versions. Unit tests cover discovery identity/version and rejection.
- References: [MCP Specification](https://modelcontextprotocol.io/specification/2026-07-28), [Tasks extension overview](https://modelcontextprotocol.io/extensions/tasks/overview), [Tasks client support matrix](https://modelcontextprotocol.io/extensions/client-matrix), [OpenAI Codex MCP connections](https://developers.openai.com/learn/docs-mcp).
- GitHub Actions run `51434436853` for `be8410e`: completed / success.

## Oracle false-positive review (2026-12-23)
- Addressed two counterexamples: an unrelated storage counter mutation no longer counts as marker acceptance; a marker restored only into an input after reload no longer satisfies PASS.
- Latest 5-page matrix: real browser-data persistence PASS (two forms); transient marker shown then lost FAIL; Japanese generic notification INCONCLUSIVE; unrelated counter-only storage side effect INCONCLUSIVE. Each probe records marker-specific and structural evidence separately.
- The old `/fake-save` Bug Lab result remains INCONCLUSIVE in the latest run. A generic Turkish toast is not translated or treated as proof of successful save. This means earlier `fake_save_not_persisted` validation should be considered superseded.
- Latest 67-mutant run survivor (`precision + recall == 0` changed to product) is equivalent: precision/recall are nonnegative; when one is zero the F1 formula is zero either way, and when both are positive both guards calculate the formula. 65 caught, 1 equivalent, 1 unviable.
- Final regression run after marker-specific storage fix: Web Bug Lab 10 pages, 8 findings; root probe PASS and `/fake-save` INCONCLUSIVE with no marker in DOM/storage and no structural submission evidence. Evidence: `evidence/v3-web-lab-final/web-report.json` (gitignored).
- Final independent matrix after the same fix: 5 pages; persistent good forms PASS, transient marker form FAIL, generic Japanese output INCONCLUSIVE, unrelated storage-counter mutation INCONCLUSIVE. Evidence: `evidence/v3-matrix-storage/web-report.json` (gitignored).

## MCP Tasks extension implementation slice (2026-12-23)
- `server/discover` now advertises `io.modelcontextprotocol/tasks`. A `tools/call` for `project_inspect` returns a `resultType: task` handle only when the request declares the current protocol version and Tasks extension capability. Legacy/non-opted-in clients receive synchronous results.
- Added `tasks/get` and `tasks/cancel`; completed task results include the original tool content. Cancellation is cooperative and may race with completion; it does not kill an in-progress filesystem scan. `input_required` / `tasks/update` is not implemented because this task requests no client input.
- State is persisted outside the target project in `%LOCALAPPDATA%/EminQA/mcp-tasks` (Windows) or `EMINQA_STATE_DIR` / `XDG_STATE_HOME`; 8 MiB store cap, 100 task cap, 10 minute TTL. Worker tasks found in `working` on restart become `failed` with an explicit restart error.
- Only read-only `project_inspect` can currently be asynchronous. CLI test suite, web exploration, desktop action and arbitrary command execution are not exposed as MCP tasks; trust and cancellation guarantees are not complete.
- Negative/positive local protocol tests: explicit current capability required, unknown task error, `project_inspect` task create/get/cancel path, terminal wire results, restart conversion. `cargo test`: 18/18 passed; Clippy and Doctor passed.
- No real Codex/ChatGPT host task-extension interoperability test has been run. Official sources: [Tasks extension](https://modelcontextprotocol.io/extensions/tasks/overview), [client support matrix](https://modelcontextprotocol.io/extensions/client-matrix), [versioned schema](https://github.com/modelcontextprotocol/ext-tasks/blob/main/schema/2026-07-28/schema.ts).

## MCP task lifecycle verification update (2026-12-23)
- Implemented official opt-in task handles for read-only `project_inspect`, durable task/result/error state, `tasks/get`, cooperative `tasks/cancel`, 10-minute TTL, 100-task cap, 8 MiB store cap, and restart-to-failed recovery. State is stored outside target projects under the user state directory.
- Tests exercise request capability gating, task handle shapes, actual create/cancel/get over JSON-RPC handler, and worker restart recovery. `cargo test` now runs 18 tests; full results and limitations are above.
- Tasks are not real Codex/ChatGPT host-verified. Test execution tasks, input updates, and mid-scan cancellation remain out of scope.

## MCP task TTL expiry recheck (2026-12-23)
- Expired task records are now pruned when loading the store, starting a task, retrieving a task, or requesting cancellation. Active `working` / `input_required` records are preserved so restart recovery can classify them.
- Added unit coverage for expired terminal record removal, preservation of an unexpired terminal record, preservation of active work, and idempotent pruning.
- `cargo fmt`: exit 0; `cargo test`: 19/19 passed; `cargo clippy --all-targets -- -D warnings`: exit 0; `cargo run -- doctor`: exit 0; `git diff --check`: exit 0.
- GitHub Actions run `51438233074` for preceding commit `5cf1ebe` completed successfully. The TTL change is local until its commit is pushed and a new CI run completes.

## Evaluation uncertainty classification (2026-12-23)
- `eminqa eval` now scores only `PASS` and `FAIL` statuses in TP/FP/TN/FN. `INCONCLUSIVE`, `BLOCKED`, `NOT_RUN`, `UNSUPPORTED`, and `FLAKY` are reported separately in `unresolved_case_ids` and excluded from `total_evaluated`.
- Expanded the eval integration test with inconclusive and blocked labeled cases; both remain unresolved and do not alter confusion counts. This prevents unexecuted/uncertain outcomes from inflating defect detection metrics.
- `cargo fmt`, `cargo test` (19/19), Clippy, Doctor, and `git diff --check` passed after this change. Blind benchmark work remains open.
- Follow-up targeted `cargo mutants --file src/eval.rs --jobs 2`: 67 mutants, 65 caught, 1 unviable (mutant function returned `Ok(Default::default())` and prevented its test crate from building), 1 equivalent survivor. The survivor changes the F1 zero guard from `precision + recall == 0` to `precision * recall == 0`; because both rates are nonnegative, the guard agrees for zero/nonzero cases and the computed F1 remains zero when either rate is zero. Run output is local/ignored under `evidence/v3-eval-mutants/`.

## Evaluation coverage and end-to-end metrics (2026-12-23)
- Eval output now includes the answer-key scope, observed coverage, resolved count/rate, inconclusive count/rate, blocked count/rate, conservative end-to-end correct classification count/rate, and critical defect miss count/rate.
- Denominators use all answer-key cases. End-to-end success counts only correctly classified PASS-on-healthy cases and FAIL-on-buggy cases; missing, inconclusive, blocked, flaky, unsupported, not-run, false-positive and false-negative cases cannot improve this rate. Only explicit `FAIL` counts as caught for a critical defect; missing or unresolved critical defect cases count as misses.
- `critical_case_ids` is optional in answer keys for backward compatibility. If absent or empty, critical-miss rate is zero with a zero critical-defect denominator; it must not be read as proof that critical coverage was tested.
- Local unit test checks a 10-case sample (9 observed, 7 resolved, 1 inconclusive, 1 blocked, 3 correctly classified, 2 critical buggy cases both missed): coverage .90, resolved .70, inconclusive .10, blocked .10, end-to-end correct classification .30, critical miss 1.0. This is a unit fixture, not a product benchmark.
- Existing desktop lab report re-evaluation: `cargo run -- eval --report evidence/desktop-uia-1798055375812-19388-0/report.json --answer-key eval/desktop-lab-key.json` → scope 3, observed 3, resolved 3, inconclusive 0, blocked 0, correctly classified 3, critical bugs 2, critical misses 0; all rates are 0.0 or 1.0 as expected. This is an internal three-case smoke result, not an independent benchmark.

## Codex MCP host interoperability attempt (2026-12-24)
- Codex CLI v0.142.0 was invoked with a temporary `CODEX_HOME`. `codex mcp add` and `codex mcp list` accepted the EminQA stdio server configuration; the user’s normal Codex configuration was not changed.
- A real `codex exec --oss --local-provider ollama --model qwen3:8b` attempt did not produce a response or a confirmed `project_inspect` call within the bounded run and was cancelled. Codex logged unknown-model/fallback metadata and repeated telemetry warnings. A plain local `ollama run qwen3:8b --think=false` one-word probe succeeded in about one second, so the local model itself responds outside Codex.
- Initial result: host configuration parsing was confirmed, but the model-driven invocation did not yield a result. A later direct app-server MCP call succeeded; see the correction below. No paid/remote model was used. Temporary MCP registrations were removed. Automatic review rejected recursive deletion of the temporary profile directory, so a small temp directory may remain under `%TEMP%`.

## Codex app-server MCP call correction (2026-12-24)
- Followed the initial local-model attempt with a direct, model-free Codex app-server protocol test using another temporary `CODEX_HOME` registration. Codex `initialize` succeeded; `mcpServerStatus/list` found EminQA and one tool; an ephemeral Codex thread was created; `mcpServer/tool/call` invoked `project_inspect` and returned text containing the EminQA project identity. No paid/remote model was used.
- This verifies actual Codex host MCP configuration, discovery and tool-call interoperability for the base synchronous tool. It does not verify model-driven tool selection or Codex support for the MCP Tasks extension.
- Codex emitted expected unsupported `resources/list` and `resources/templates/list` warnings because EminQA exposes tools only. The temporary server entry was removed afterward.

## Temporary Codex profile cleanup review result (2026-12-24)
- Automatic review rejected recursive deletion of the temporary Codex profile. A later file-by-file cleanup attempt was also rejected by policy. The MCP entry was removed, but the unique temp profile remains and may contain Codex SQLite session state plus copied skills/plugin cache.
- No alternate deletion path was used to bypass review. This is a local temporary artifact; no repository data or normal user Codex configuration was removed.

## AppContainer implementation and Windows package slice (2026-12-24)
- Added Windows `windows-sys` AppContainer profile/process setup and connected an explicit `run --appcontainer` mode. Its security acceptance switch is closed; a negative test confirms target commands remain blocked. `cargo check --target x86_64-pc-windows-gnu` succeeded; native `cargo test` passed 23/23, Clippy and Doctor passed.
- Two real local process probes (`C:\Windows\System32\whoami.exe` and `cmd.exe /c exit 0`) were launched via the AppContainer path; both exited `0xC0000142` (DLL initialization failure). They are failed positive probes, not a security pass. No untrusted application is approved for this mode. Access-boundary negative probes have not been completed.
- Added an NSIS user-scope installer and PowerShell packaging entry point, plus CI steps for package, install, `doctor`, and uninstall. NSIS is an open-source, no-cost installer system under the published license terms ([NSIS license](https://nsis.sourceforge.io/License)); the LZMA module is separately licensed. `Build-WindowsPackage.ps1` built the release binary, then stopped with the expected `NSIS compiler not found` error. Local package execution remains unverified until CI or a local compiler run.
- Follow-up CI run successfully compiled the NSIS installer. Two smoke runs did not honor the CI destination passed by `/D`, including the unquoted form. The first `InstallDirRegKey` attempt also failed because the target path did not yet exist. The workflow now creates the runner temp path, then seeds `HKCU\Software\EminQA\InstallDir` before silent installation. A rerun is pending.

## Read-only desktop discovery (2026-12-24)
- Added `eminqa desktop-discover --pid <PID>` and a packaged PowerShell UIA adapter. A real repository WinForms fixture returned 8 controls and exposed the `Topla` and `Kaydet` button labels. Report status is `INCONCLUSIVE` because this is discovery evidence, not a quality verdict; it records `values_read=false` and `actions_executed=false`. Evidence manifest verification passed.
- A non-existent out-of-range PID was rejected and recorded `BLOCKED`; PID input is constrained to Windows process ID range. No process was created by discovery. The test fixture process started by this session was closed after probing.
- The first pushed packaging CI run failed because the build wrapper searched PATH but Chocolatey deployed NSIS to `C:\Program Files (x86)\NSIS`. The wrapper now checks that official install location; installer build and clean install/uninstall remain pending a rerun.

## Native Turkish GUI vertical slice (2026-12-24)
- Added `eminqa gui` using built-in Win32 controls; no browser runtime, GPU, daemon or new crate is required. Windows target check, Clippy and 23 unit tests passed.
- Opened the GUI on the actual Windows desktop. The read-only project discovery button showed the local fixture category. With the trust checkbox left off, clicking the test button produced three `BLOCKED` cases and an evidence bundle. The GUI process was closed after this smoke test.
- Added JSON suite and directory browse buttons. Opened both file and folder dialogs on the actual Windows GUI and canceled them; suite and target paths remained unchanged. Visual/accessibility polish and CI-installed GUI smoke remain open. The trust checkbox intentionally enables unsandboxed local testing only after the user checks it.

## Evaluation input integrity (2026-12-24)
- The scorer now rejects duplicate case IDs in `report.json`; previously the last duplicate silently replaced earlier results in the score map. The eval test now checks that duplicate input is rejected. Local format, Clippy, and 23 unit tests passed.
