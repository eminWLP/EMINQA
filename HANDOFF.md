# HANDOFF.md — Ajanlar Arası Görev Devri

Son güncelleme: 2026-12-23

## Tamamlanan İşler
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
