# VALIDATION.md — Gerçek Doğrulama Kayıtları

Son güncelleme: 2026-12-23
Makine: Windows 11 x64 | i5-12400F (6C/12T) | 31.8 GB RAM | RTX 4060 8 GB

## 1. GitHub Actions CI (windows-latest)
- Run `51424490052` (`2b7bcc6`): **`completed / success`** (`1m42s`)
- Run `51424601986` (`e64bcc5`): **`completed / success`** (`1m33s`)

## 2. Yerel Birim, Statik ve Güvenlik Kontrolleri
- `cargo fmt --check` → exit `0`
- `cargo clippy --all-targets -- -D warnings` → exit `0`
- `cargo test` → **`11 / 11 PASS`** (`0.06s`)
- `cargo build --release` → exit `0` (`5.98s`)
- `eminqa run` (varsayılan fail-closed) → `Blocked` (`NeedsHumanReview`, exit `1`)
- `eminqa desktop-run` (varsayılan fail-closed) → `Blocked` (`NeedsHumanReview`, exit `1`)
- `eminqa mcp` (stdio JSON-RPC 2.0, `1 MiB` satır sınırı) → 9 güvenli araç (`project_inspect`, `test_plan`, `evidence_verify`, `evidence_read`, `release_gate`, `eval_score`, `memory_list`, `regression_generate`, `bug_reproduce`); `shell_exec` `-32000` ile reddedildi.

## 3. Faz 2 / V1.5 — Otonom State-Graph + Metamorphic Web Keşfi (`eminqa web-explore`)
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
