# DEPENDENCIES.md — Bağımlılıklar ve Lisans Envanteri

## Doğrudan Rust Bağımlılıkları (`Cargo.toml`)

| Crate | Lisans | Ücretli Servis | Amaç |
|-------|--------|----------------|------|
| `clap` (derive) | MIT OR Apache-2.0 | Yok | CLI alt komutları ve argüman ayrıştırma |
| `serde` (derive) | MIT OR Apache-2.0 | Yok | Yapısal serileştirme |
| `serde_json` | MIT OR Apache-2.0 | Yok | Sürümlenmiş JSON şemaları, raporlar, manifestler |
| `sha2` | MIT OR Apache-2.0 | Yok | SHA-256 parmak izi ve kanıt bütünlük doğrulaması |

## Planlanan (Henüz Eklenmemiş) İsteğe Bağlı Adaptör Araçları

| Araç | Lisans | Durum |
|------|--------|-------|
| Playwright (`@playwright/mcp`) | Apache-2.0 | Faz 2'de değerlendirilecek (makinede kurulu değil) |
| FlaUI | MIT | Faz 3'te değerlendirilecek |
| `cargo-mutants` | MIT | Faz 4/11 doğrulama aracı (makinede kurulu değil) |
| `proptest` | MIT OR Apache-2.0 | Faz 4 property-based testler için aday |
