# HANDOFF.md — Ajanlar Arası Görev Devri

Son güncelleme: 2026-12-23

## Tamamlanan İşler
- **Faz 0 / 1 / 1.1:** Bağımsız Rust çekirdeği (`target/release/eminqa.exe`), fail-closed `run`, reparse-point koruması, `unique_id`, `taskkill /T /F`, `run.in_progress`, `rustfmt`.
- **Faz 2:** `playwright-core` + sistem Chrome web motoru (`web-explore`, `web-run`), origin kilidi + `acceptDownloads: false` + `serviceWorkers: 'block'` + incognito.
- **Faz 3:** Yerleşik Windows `System.Windows.Automation` masaüstü adaptörü (`desktop-run`), **fail-closed (`--allow-trusted-local` gerekli)**, **PID doğrulaması**, PNG ekran görüntüsü, tepe RAM ölçümü.
- **Faz 4 (çekirdek):** `eminqa eval` (`TP/FP/TN/FN/Precision/Recall/F1`).
- **Faz 5 (çekirdek, T-009):** `eminqa promote` — yalnızca doğrulanmış `FAIL` vakalarını güvenlik politikasını değiştirmeyen kalıcı regresyon JSON kaydına dönüştürür.
- **Faz 8 (çekirdek, T-012):** `eminqa mcp` — sıfır ek bağımlılıklı stdio JSON-RPC 2.0 MCP sunucusu (6 güvenli araç, keyfi komut çalıştırma yok).
- **GitHub yayın hazırlığı:** Kişisel yollar temizlendi, gizli anahtar taraması temiz, [README.md](README.md) ve [.github/workflows/ci.yml](.github/workflows/ci.yml) hazır. **Uzak depo (`https://github.com/eminWLP/EMINQA`) boş; ilk push için kullanıcı onayı bekleniyor.**

## Son Başarılı Doğrulama
- `cargo fmt --check` → exit `0`
- `cargo clippy --all-targets -- -D warnings` → exit `0`
- `cargo test` → `11 passed; 0 failed` (`0.06s`)
- `cargo build --release` → exit `0` (`5.31s`)
- `eminqa desktop-run` (varsayılan, `--allow-trusted-local` yok) → `Blocked` (`NeedsHumanReview`, exit `1`)
- `eminqa promote` (`DL-02`) → `regressions/dl-02.json` oluşturuldu
- `eminqa mcp` (stdio JSON-RPC 2.0) → `initialize`, `tools/list`, `project_inspect` başarılı; `shell_exec` `-32000` ile reddedildi

## Sonraki Somut Görev
1. Kullanıcı onaylarsa `https://github.com/eminWLP/EMINQA` deposuna ilk `git push` (force push olmadan).
2. **T-008b / T-011 / T-014:** `cargo-mutants` değerlendirmesi, Unity oyun adaptörü sözleşmesi ve Türkçe kullanıcı arayüzü (GUI) iskeleti.
