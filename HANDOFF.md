# HANDOFF.md — Ajanlar Arası Görev Devri

Son güncelleme: 2026-12-23

## Tamamlanan İşler
- **Faz 0:** Araştırma, mimari, tehdit modeli, güvenlik politikası, ADR-001..007, EminHub sözleşme taslağı.
- **Faz 1 & Faz 1.1 (Güvenilirlik/Güvenlik Denetimi):**
  - Bağımsız Rust çekirdeği: [target/release/eminqa.exe](file:///c:/Users/User/Desktop/EminQA/target/release/eminqa.exe) (`2.9 MB`).
  - Düzeltilen denetim bulguları: Windows reparse point/junction kontrolü (`src/security.rs`), çakışmasız `unique_id`, zaman aşımında süreç ağacı temizleme (`taskkill /T /F`), `--untrusted` reddi (OS sandbox yokken `BLOCKED`), `run.in_progress` çökme işaretçisi, 1 MiB çıktı kesilmesi uyarısı, `gate` tutarlılık kontrolleri, `rustfmt` kurulumu, `doctor` düzeltmeleri.
- **Faz 2 (Gerçek Tarayıcı Motoru & Hata Laboratuvarı):**
  - `adapters/web/eminqa-web.mjs` (`playwright-core` + sistem Chrome `159`, sıfır LLM, ek tarayıcı indirmesi yok).
  - `src/web.rs` (`eminqa web-explore` ve `eminqa web-run` komutları, SHA-256 kanıt manifesti + ekran görüntüsü dahil).
  - `fixtures/web-lab/server.js` (kontrol sayfası + 9 bilerek hatalı sayfa) ve `suites/web-lab.json`.
  - v2 otonom keşifte **8 gerçek bulgu**, kontrol sayfasında **0 yanlış alarm** (`11.67 sn`).
  - Senaryo testlerinde `WL-01 PASS`, `WL-02/03/04 FAIL` (`4.08 sn`).

## Yarım Kalan İşler / Açık Kısıtlar
- OS düzeyinde gerçek güvenlik sandbox'ı (AppContainer/VM) henüz yok (`--untrusted` bu yüzden `BLOCKED` döner).
- Otonom DOM keşfi anlamsal hataları (`/fake-save`, `/wrong-math`, `/double-submit`) tek başına yakalayamaz; senaryo/oracle modu gerekir.
- Faz 3 (Windows masaüstü UIA/FlaUI), Faz 4 (kör değerlendirme + `cargo-mutants`), Faz 5–11 henüz uygulanmadı.
- EminHub canlı entegrasyonu doğrulanmadı (EminHub deposuna dokunulmadı).

## Son Başarılı Doğrulama
- `cargo fmt` → exit `0`
- `cargo clippy --all-targets -- -D warnings` → exit `0`
- `cargo test` → `8 passed; 0 failed` (`0.06s`)
- `cargo build --release` → exit `0` (`5.20s`, `2.9 MB`)
- `eminqa web-explore` (v2) → `8` gerçek bulgu, `0` kontrol sayfası yanlış alarmı (`Blocked`, exit `1`)
- `eminqa web-run` (`suites/web-lab.json`) → `WL-01 PASS`, `WL-02/03/04 FAIL`, `7/7` kanıt doğrulandı (`Blocked`, exit `1`)

## Sonraki Somut Görev
**T-007 (Faz 3):** Windows masaüstü uygulamaları için UI Automation / FlaUI adaptörünü değerlendirmek ve gerçek bir masaüstü kontrol/hatalı uygulama üzerinde doğrulamak (veya **T-008**: `cargo-mutants` + kör değerlendirme seti).

## Çalıştırılacak Komutlar
```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
.\target\release\eminqa.exe doctor
.\target\release\eminqa.exe status
```
