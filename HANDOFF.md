# HANDOFF.md — Ajanlar Arası Görev Devri

Son güncelleme: 2026-12-23

## Tamamlanan İşler
- **Faz 0 / 1 / 1.1:** Bağımsız Rust çekirdeği (`target/release/eminqa.exe`), **varsayılan fail-closed** `eminqa run` (artık `--allow-trusted-local` olmadan `Blocked`), reparse-point/junction koruması, `unique_id`, `taskkill /T /F`, `run.in_progress`, proje-kapsamlı `memory list --project`, `rustfmt`.
- **Faz 2:** `playwright-core` + sistem Chrome web motoru (`web-explore`, `web-run`), **dış ağ ve indirme engelleme** (`acceptDownloads: false`, origin kilidi, incognito), Web Hata Laboratuvarı (`fixtures/web-lab`).
- **Faz 3:** Yerleşik Windows `System.Windows.Automation` masaüstü adaptörü (`desktop-run`, `adapters/desktop/eminqa-uia.ps1`, `src/desktop.rs`), WinForms kontrol + hatalı uygulamalar (`fixtures/desktop-lab`), gerçek PNG ekran görüntüsü ve tepe RAM ölçümü.
- **Faz 4 (çekirdek):** `eminqa eval` (`src/eval.rs`) ile ayrı cevap anahtarına göre `TP/FP/TN/FN/Precision/Recall/F1` hesaplama.

## Son Başarılı Doğrulama
- `cargo fmt --check` → exit `0`
- `cargo clippy --all-targets -- -D warnings` → exit `0`
- `cargo test` → `9 passed; 0 failed` (`0.05s`)
- `cargo build --release` → exit `0` (`4.68s`)
- `eminqa run` (varsayılan, `--allow-trusted-local` yok) → `3/3 Blocked` (`NeedsHumanReview`, exit `1`)
- `eminqa desktop-run` → `DL-01 PASS`, `DL-02 FAIL`, `DL-03 FAIL` (`7/7` kanıt geçerli, `3280 ms`)
- `eminqa eval` (`desktop-lab-key.json`) → `TP=2, FP=0, TN=1, FN=0, P=1.0, R=1.0, F1=1.0` (`0` LLM, `0.0$` ek maliyet)

## Bilinen Sınırlamalar
- OS düzeyinde gerçek güvenlik sandbox'ı (AppContainer/VM) hâlâ yoktur.
- `eval` sonuçları aynı ajan tarafından hazırlanan örnekler üzerindedir; üçüncü taraf kör benchmark değildir.
- Faz 7 (oyun), Faz 8 (MCP), Faz 9 (EminHub canlı entegrasyon), Faz 10 (Türkçe GUI) henüz uygulanmadı.
- EminHub deposuna dokunulmamıştır.

## Sonraki Somut Görev
**T-008b / T-009 / T-012:** `cargo-mutants` mutasyon testi değerlendirmesi, hata→regresyon testi dönüştürücü (`eminqa promote`) ve EminQA'nın `discover`/`verify`/`gate`/`eval` komutlarını sunan sıfır-bağımlılıklı MCP sunucusu.

## Çalıştırılacak Komutlar
```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
.\target\release\eminqa.exe doctor
```
