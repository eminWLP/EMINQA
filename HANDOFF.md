# HANDOFF.md — Ajanlar Arası Görev Devri

Son güncelleme: 2026-12-24

## Devam — AppContainer ve Windows dağıtımı (2026-12-24)
- `src/appcontainer.rs` Windows AppContainer profil yönetimi, özel hedef kopyası, capability'siz süreç token'ı, sınırlı handle mirası, alt süreç politikası, Job Object süreç/bellek limiti, zaman aşımı ve kurtarma lease'i içeriyor. `run --appcontainer` yolu runner'a bağlandı. İzolasyon doğrulama kilidi kapalı olduğundan hedef komutları halen `BLOCKED`; güvenilmeyen uygulama çalıştırılmıyor.
- Windows hedefli Rust kontrolü ve yerel `cargo test` geçti. Gerçek `whoami.exe` ve `cmd.exe` başlatmaları `0xC0000142` ile başarısız olduğundan izolasyon kabul edilmedi. Dosya sistemi yarış/ACL denetimi ve kişisel veri/ağ/reparse/masaüstü negatifleri bekliyor. `--appcontainer` ürün güvenlik onayı değildir.
- Dağıtım için yönetici istemeyen NSIS scripti, PowerShell build wrapper'ı ve Windows CI kurulum/doctor/kaldırma smoke adımları eklendi. CI installer'ı derledi; smoke testte `InstallDirRegKey` geçici hedefi yine kullanmadı. Yeni doğrulama registry girdisini ayarlamanın yanında hedef klasörü önceden oluşturuyor; son CI koşusu bekleniyor.
- `src/gui.rs` test paketi JSON'u ile hedef ve kanıt klasörü için yerel Windows seçicileri sunuyor. Dosya ve klasör diyalogları gerçek GUI'de açıldı; iptal sonrası alanlar aynı kaldı.
- Sonraki iş: paket CI düzeltmesini doğrula, sonra bağımsız kör benchmark veya hedef odaklı masaüstü keşif eylemleri için kaynak koduna devam et. AppContainer pozitif ve sınır testleri olmadan güvenilmeyen süreç yürütme kapalı kalmalı.

## Kör benchmark puanlama doğruluğu
- `eval_score` artık rapordaki yinelenen vaka kimliklerini hata olarak reddediyor. Önceki davranış son yineleneni sessizce kullanıp vaka sonucunu değiştirebiliyordu. Bu, değerlendirme doğruluğuna yönelik hedefli bir düzeltmedir; kör benchmarkın kendisi hâlâ oluşturulmadı.

## Devam — Salt okunur masaüstü keşfi (2026-12-24)
- `eminqa desktop-discover --pid <PID>` eklendi. Kullanıcı açıkça seçtiği mevcut pencere sürecini verir; uygulama başlatılmaz, tıklanmaz, yazı yazılmaz ve edit kontrol değerleri okunmaz. UIA ağacı 600 öğe ile sınırlandırılır ve sorgu 15 saniyede sonlandırılır.
- Gerçek Windows WinForms fixture'ında keşif `Inconclusive` (beklenen; bu kalite testi değil) olarak tamamlandı, 8 kontrol kaydetti, iki buton adını `Topla`/`Kaydet` olarak çıkardı; `values_read=false`, `actions_executed=false`. Kanıt manifest doğrulaması geçerli. Olmayan PID `BLOCKED` oldu.
- Dağıtım paketine UIA scriptleri eklendi; CI'daki ilk paket işi NSIS kurulumunu buldu fakat derleyici yolunu tespit edemedi. Build wrapper artık resmi `C:\Program Files (x86)\NSIS` yolunu da arıyor; sonraki CI sonucu bekleniyor.
- `src/gui.rs` ile yerel Win32 GUI dikey dilimi ve test paketi/hedef/kanıt alanları için dosya/klasör seçicileri eklendi. Gerçek GUI'de keşif sonucu gösterildi ve güven checkbox'ı kapalıyken üç hedef vaka `BLOCKED` kaldı. Görsel ve erişilebilirlik cilası açık.
- NSIS ilk kez CI'da başarıyla derlendi. `/D` argümanı boşluksuz ve tırnaksız gönderildiğinde de hedef dizine kurulum yapmadı. Registry override denemesi de hedef klasör önceden mevcut olmadığından yeterli olmadı; smoke testi şimdi geçici klasörü oluşturup installer'ın `InstallDirRegKey` girdisini ayarlıyor.

## Tamamlanan İşler
- **Codex devralma (`9e62e03`):** Yerel Antigravity commit'i ve değişiklikleri korundu; MCP `evidence_read` / `bug_reproduce` dosya erişimi sınırlandırıldı, negatif testler eklendi (13 test PASS).
- **Gerçek yerel web lab doğrulaması:** Otonom keşif 10 sayfa/durum, 9 bulgu; `fake_save_not_persisted` yakalandı ve kontrol formu kalıcılık kontrolünü geçti. Senaryo koşusu WL-01 PASS, WL-02/03/04 FAIL (beklenen laboratuvar kusurları). Ayrıntı ve sınırlamalar `VALIDATION.md` içinde.
- **GitHub & CI:** `https://github.com/eminWLP/EMINQA` (`main`) yayında. `51424490052` ve `51424601986` CI koşuları **`success`**.
- **Faz 0–1.1:** Bağımsız Rust çekirdeği, fail-closed `run`/`desktop-run`, reparse-point koruması, `unique_id`, `taskkill /T /F`, `run.in_progress`, `rustfmt`.
- **Faz 2 / V1.5 (Otonom Web Keşfi):** `playwright-core` + sistem Chrome, origin/serviceWorker/indirme izolasyonu, **state-graph**, **coverage metrikleri**, **deterministic replay trace**, **metamorfik yenileme-kalıcılık sondası** (`fake_save_not_persisted` artık otonom yakalanıyor! `9` gerçek bulgu, kontrol sayfasında `0` yanlış alarm, `control_coverage_ratio: 1.0`).
- **Faz 3 & 4:** Yerleşik Windows UIA adaptörü (`desktop-run`), `eminqa eval` (`TP/FP/TN/FN/P/R/F1`).
- **Faz 5 (T-009):** `eminqa promote` (yalnızca doğrulanmış `FAIL` → kalıcı regresyon JSON).
- **Faz 8 (T-012):** `eminqa mcp` (stdio JSON-RPC 2.0, `1 MiB` sınır, **9 güvenli araç**: `project_inspect`, `test_plan`, `evidence_verify`, `evidence_read`, `release_gate`, `eval_score`, `memory_list`, `regression_generate`, `bug_reproduce`; keyfi komut çalıştırma yok).

## Sonraki Somut Görev
- **T-008b:** `cargo-mutants` ve genişletilmiş kör değerlendirme seti.
- **T-011:** Unity birincil oyun testi prototipi (`docs/GAME_ADAPTER_CONTRACT.md` temelinde).
- **T-014:** Sade Türkçe grafik arayüz (GUI).

## Bilinen Sınırlamalar
- OS düzeyinde gerçek sandbox (AppContainer/VM) hâlâ yoktur.
- EminHub canlı entegrasyonu doğrulanmadı (EminHub deposuna dokunulmadı).
- MCP rapor okuma girdileri 4 MiB ile sınırlıdır; `bug_reproduce` komutu yalnızca bilgi olarak döndürülür, yürütülmez.
- `cargo-mutants` bulunmadığından mutasyon testi henüz çalıştırılmadı.

## Current session — Metamorphic persistence oracle
- Reworked `adapters/web/eminqa-web.mjs` to avoid language-specific success text. Each probe reports `PASS`, `FAIL`, or `INCONCLUSIVE` with DOM/localStorage/sessionStorage evidence before and after reload; input text alone never counts as acceptance evidence.
- Real local Web Bug Lab run: control `/` PASS, `/fake-save` FAIL with `fake_save_not_persisted`; 10 pages, 9 findings. Independent temporary UI variants: English localStorage form PASS; Japanese textarea form with translated toast and no persistence INCONCLUSIVE.
- Validation commands passed: `cargo fmt --check`, `cargo test` 13/13, `cargo clippy --all-targets -- -D warnings`, `cargo run -- doctor`. `cargo-mutants` is not installed. Detailed evidence and limitations are in `VALIDATION.md`.
- Next: commit this bounded fix and docs; then continue T-008b blind benchmark/mutation work. The current oracle does not prove server-side persistence, IndexedDB/cookie semantics, or business correctness; insufficient evidence stays INCONCLUSIVE.

## T-008b mutation progress
- Installed `cargo-mutants v27.1.0` locally (no project dependency change). Targeted `src/eval.rs` run after strengthening its mixed confusion-matrix test: 40 mutants, 34 caught, 5 missed, 1 unviable. Earlier run had 19 missed; the test now checks non-perfect precision/recall/F1, all confusion counts, evaluated count, and missing IDs.
- Five survivors remain in metric denominator/zero-guard arithmetic and need individual review. This is partial mutation evidence, not a complete mutation pass. Broad 412-mutant run was stopped after initial results to keep the run bounded.
- Next: inspect the five surviving mutants, add tests for zero-denominator boundaries if needed, then proceed to a wider blind benchmark. `cargo-mutants` remains an optional developer tool and is not added as a build dependency.
- GitHub Actions `51431018474` for commit `d03b189` completed successfully (format, Clippy, unit tests, release build).

## V3.0 current handoff (2026-12-23)
- Full directive copied to `docs/ENGINEERING_DIRECTIVE_V3.md`; `AGENTS.md` points to it. Plan and human/machine task boards refreshed.
- Latest web oracle matrix: correct English localStorage form PASS; Japanese transient-marker non-persistent form FAIL; Japanese generic notification without data evidence INCONCLUSIVE. Existing Turkish Web Bug Lab `/fake-save` is now INCONCLUSIVE on recheck; the former FAIL claim was not reproduced because the submitted marker was neither visible after action nor in browser storage and no persistence surface was available. Keep this limitation explicit.
- Latest `src/eval.rs` mutation run: 67 total, 65 caught, 1 equivalent survivor, 1 unviable. `cargo fmt --check`, `cargo test` 14/14 and Clippy passed.
- P1 oracle and P2 benchmark/mutation remain active. Current independent matrix is not a blind benchmark. Next inspect/verify CI after push, then build a separated answer-key benchmark and MCP task lifecycle.

## MCP protocol direction
- The current official MCP core is stateless, with `server/discover` and per-request version/capability metadata. Tasks is an opt-in extension; host support varies. EminQA now implements modern discovery but has not advertised Tasks or implemented start/status/cancel/result. See the protocol audit in `VALIDATION.md` and ADR-011.
- GitHub Actions `51434436853` for `be8410e` completed successfully.

## Oracle review update
- A counterexample review found unrelated storage mutations could formerly count as marker acceptance; this was fixed. Reloaded input values are also separated from persisted DOM/storage evidence.
- Current matrix recheck: two durable forms PASS, transient-marker form FAIL, ambiguous Japanese notification INCONCLUSIVE, unrelated storage-only counter INCONCLUSIVE. Turkish Web Bug Lab fake-save remains INCONCLUSIVE.
- T-008b current targeted result: 67 mutants, 65 caught, 1 equivalent, 1 unviable. Remaining benchmark requirement is independent blind evaluation.
- Final same-code Web Bug Lab regression: 10 pages, 8 findings, root PASS, `/fake-save` INCONCLUSIVE. Independent 5-page matrix retains PASS/FAIL/INCONCLUSIVE and unrelated-storage INCONCLUSIVE. See `VALIDATION.md` for exact evidence paths and limitations.

## MCP Tasks current handoff
- Opt-in Tasks extension is now wired for the read-only `project_inspect` tool: task create handle, `tasks/get`, cooperative `tasks/cancel`, persisted terminal result/error, restart recovery to FAILED. Legacy tools remain synchronous and test execution is not exposed.
- Task store is outside the target project, capped at 8 MiB / 100 records / 10 minute TTL. `tasks/update` and real host interoperability remain open. Cancellation can race with completion and does not stop the scan mid-flight.
- Local tests passed: 18/18; Clippy, format and Doctor passed. See `VALIDATION.md`.
- MCP Tasks step: opt-in read-only `project_inspect` task lifecycle was added and covered by request-level tests. Task state is bounded and restart-fails workers. No real host integration or test-execution task yet.

## MCP task TTL correction (2026-12-23)
- TTL expiry is now pruned on store load, task retrieval, cancellation, and task creation. Expired terminal records are removed; active work remains available for restart recovery.
- Added a boundary test proving expired terminal records are removed while unexpired and working records are retained.
- `cargo fmt`, `cargo test` (19/19), `cargo clippy --all-targets -- -D warnings`, `cargo run -- doctor`, and `git diff --check` passed. GitHub CI for preceding commit `5cf1ebe` completed successfully (run `51438233074`); this TTL correction still needs commit/push and CI verification.
- Next MCP slice: add persistence/restart and expiry endpoint-level tests with isolated state directories; then assess task concurrency/cancellation limits. Host interoperability remains unverified.

## Evaluation classification correction (2026-12-23)
- `eminqa eval` no longer counts `INCONCLUSIVE`, `BLOCKED`, `NOT_RUN`, `UNSUPPORTED`, or `FLAKY` as detected/not-detected defects. These IDs appear under `unresolved_case_ids` and do not affect confusion metrics or `total_evaluated`.
- Integration coverage now includes blocked and inconclusive labeled cases. Local format, 19/19 tests, Clippy, Doctor and diff checks passed.
- Independent blind benchmark and ≥30-case external fixture set remain open; this change improves score validity but does not complete P2.

## Evaluation mutation recheck (2026-12-23)
- Latest targeted `cargo mutants --file src/eval.rs --jobs 2`: 67 mutants, 65 caught, 1 unviable, 1 equivalent survivor. Survivor is `precision + recall == 0` → `precision * recall == 0`; nonnegative rates make the guard equivalent for F1 zero detection.
- Blind benchmark remains outstanding; in-repository fixture metrics are not independent benchmark evidence.

## V3 evaluation metrics expansion (2026-12-23)
- Added all-answer-key-denominator metrics: scope/observed coverage, resolved rate, inconclusive rate, blocked rate, end-to-end explicit PASS rate, and critical bug miss rate.
- End-to-end success is intentionally conservative: only answer-key-correct PASS-on-healthy and FAIL-on-buggy classifications contribute to the numerator; false results and all unresolved/missing cases stay in the denominator. Critical miss rate treats every critical buggy case without an explicit FAIL as missed.
- Added optional `critical_case_ids` answer-key field and marked DL-02/DL-03 critical in the existing desktop lab key. Existing keys remain compatible when field is omitted.
- Added integration assertions using a 10-case sample; local validation and real desktop smoke report re-evaluation are recorded below.

## V3 evaluation metrics verified (2026-12-23)
- Local `cargo fmt --check`, 19/19 unit tests, Clippy, Doctor and diff check passed.
- Real existing desktop lab report re-evaluated with the expanded metrics: 3/3 observed/resolved/correct, 2 critical bugs and 0 critical misses. Explicitly an internal smoke fixture, not a blind benchmark.

## Codex host integration blocker (2026-12-24)
- Installed Codex CLI accepted the EminQA MCP server in a temporary isolated profile. The user profile was untouched and the temporary MCP entry was removed afterward.
- Real tool invocation was attempted with local Ollama `qwen3:8b`. Codex did not return even a simple response during the bounded run; run cancelled. The same model answered through Ollama CLI. Do not report real host interoperability as passed.
- Temporary-profile recursive cleanup was rejected by automatic review; the session/config entry is removed, while a temporary directory may remain under `%TEMP%`.

## Codex app-server MCP direct call verified (2026-12-24)
- Corrected the earlier blocker classification: although `codex exec` with local Ollama did not respond, the real Codex app-server MCP protocol path succeeded.
- In an isolated temporary Codex profile: initialize succeeded; MCP status listed EminQA with one tool; ephemeral thread creation succeeded; Codex app-server `mcpServer/tool/call` successfully called read-only `project_inspect` and received the EminQA project identity.
- Base Codex MCP tool interoperability is verified. Model-driven tool choice and MCP Tasks extension support remain unverified. Temp registration removed; recursive cleanup review restriction left a small temp profile directory.

## Temporary Codex profile cleanup status
- The MCP registration is removed. Automatic review rejected both recursive and file-by-file deletion of this unique temp profile. SQLite session state and copied skills/plugin cache may remain under `%TEMP%`; no alternate deletion path was used to bypass review.
