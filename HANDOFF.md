# HANDOFF.md — Ajanlar Arası Görev Devri

Son güncelleme: 2026-12-23

## Tamamlanan İşler
- **Faz 0:** Araştırma (`RESEARCH.md`), mimari (`ARCHITECTURE.md`), tehdit modeli (`THREAT_MODEL.md`), güvenlik politikası (`SECURITY.md`), ADR (`DECISIONS.md`), bağımlılık ve lisans listesi (`DEPENDENCIES.md`, `LICENSE`), EminHub sözleşme taslağı (`docs/EMINHUB_CONTRACT.md`).
- **Faz 1:** Bağımsız Rust çekirdeği ve CLI (`target/release/eminqa.exe`, 2.8 MB):
  - `discover`: salt okunur proje keşfi, hassas dosya atlama, SHA-256 parmak izi, desteklenmeyen proje için dürüst `UNSUPPORTED` (exit 2).
  - `run`: LLM gerektirmeyen deterministik test çalıştırma, zaman aşımı, 1 MiB çıktı sınırı, bağımsız oracle.
  - `verify`: `manifest.json` + `integrity.sha256` + izinsiz ekstra dosya tespiti.
  - `gate`: kanıt bütünlüğü ve yayın kapısı kararı (`Approved` / `Blocked` / `NeedsHumanReview`).
  - `memory` / `status` / `doctor`.
- **Öz-doğrulama örnekleri:** `fixtures/good-calc`, `fixtures/buggy-calc`, `fixtures/unsupported-unknown` gerçek `eminqa.exe` çalıştırmasıyla doğrulandı (ayrıntılar `VALIDATION.md`).

## Yarım Kalan İşler / Açık Kısıtlar
- Web (Playwright), Windows masaüstü (FlaUI/UIA), oyun adaptörleri (Faz 7), MCP sunucusu (Faz 8) ve Türkçe GUI (Faz 10) henüz uygulanmadı.
- OS düzeyinde tam sandbox (AppContainer / Windows Job Object) Faz 11'e bırakıldı.
- `rustfmt` aktif `stable-x86_64-pc-windows-gnu` araç zincirinde kurulu değil.
- EminHub canlı entegrasyonu doğrulanmadı (EminHub deposuna dokunulmadı).

## Son Başarılı Doğrulama
- `cargo clippy --all-targets -- -D warnings` → exit `0`
- `cargo test` → `5 passed; 0 failed` (0.01s)
- `cargo build --release` → exit `0` (11.66s, 2.8 MB)
- `eminqa run` (`good-calc`) → `Approved` (exit `0`, 8/8 artifact verified)
- `eminqa run` (`buggy-calc`) → `Blocked` (exit `1`, 3 `Fail` + 1 `Inconclusive`, 10/10 artifact verified)
- `eminqa discover` (`unsupported-unknown`) → `Unsupported` (exit `2`)

## Sonraki Somut Görev
**T-006 (Faz 2):** Node.js v24.19.0 + mevcut Chrome kullanarak Playwright tabanlı gerçek web E2E test adaptörünü oluşturmak, küçük bir hatalı/doğru yerel web uygulaması örneği ekleyip ekran görüntüsü kanıtı toplamayı doğrulamak.

## Çalıştırılacak Komutlar
```powershell
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
.\target\release\eminqa.exe doctor
.\target\release\eminqa.exe status
```

## Ortam Bilgisi
- Windows 11 x64, i5-12400F, 31.8 GB RAM, RTX 4060 8 GB
- Rust `1.100.0` (`stable-x86_64-pc-windows-gnu`), Node `v24.19.0`, npm `11.17.0`, Chrome mevcut.
- Python ve Playwright kurulu değil.
