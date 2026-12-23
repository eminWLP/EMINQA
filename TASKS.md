# TASKS.md — Görev Listesi

- [x] **T-001 (Faz 0):** Çalışma alanı ve yerel araç zinciri incelemesi.
- [x] **T-002 (Faz 0):** Araştırma ve EminHub salt okunur incelemesi.
- [x] **T-003 (Faz 0):** Mimari, güvenlik, tehdit modeli, ADR, lisans ve EminHub sözleşmesi.
- [x] **T-004 (Faz 1):** Rust çekirdeği (`model`, `security`, `discover`, `oracle`, `evidence`, `memory`, `runner`, `main`).
- [x] **T-005 (Faz 1):** CLI öz-doğrulama örnekleri (`good-calc`, `buggy-calc`, `unsupported-unknown`).
- [x] **T-005b (Faz 1.1):** Bağımsız denetim, reparse-point/junction koruması, `unique_id`, `taskkill /T /F`, `--untrusted` reddi, `run.in_progress` kurtarma, çıktı kesilme koruması, `rustfmt` kurulumu, negatif testler (`8/8 PASS`).
- [x] **T-006 (Faz 2):** `playwright-core` + sistem Chrome web adaptörü (`src/web.rs`, `adapters/web/eminqa-web.mjs`), Web Hata Laboratuvarı (`fixtures/web-lab/server.js`), sıfır-LLM DOM keşfi (`web-explore`) ve senaryo motoru (`web-run`).
- [ ] **T-007 (Faz 3):** Windows masaüstü uygulamaları için UI Automation / FlaUI adaptörü.
- [ ] **T-008 (Faz 4):** Genişletilmiş kör değerlendirme seti ve `cargo-mutants` mutasyon testi değerlendirmesi.
- [ ] **T-009 (Faz 5):** Hata → kalıcı regresyon testi dönüştürücü ve tekrar üretme (deterministic replay).
- [ ] **T-010 (Faz 6):** İsteğe bağlı sağlayıcı-bağımsız model keşif adaptörü (sıfır LLM fallback korunarak).
- [ ] **T-011 (Faz 7):** Katmanlı oyun test adaptörleri.
- [ ] **T-012 (Faz 8):** MCP sunucusu, Codex ve Antigravity resmi entegrasyonu.
- [ ] **T-013 (Faz 9):** EminHub canlı entegrasyonu (onay sonrası).
- [ ] **T-014 (Faz 10):** Teknik bilgi gerektirmeyen sade Türkçe arayüz ve kurulum paketi.
- [ ] **T-015 (Faz 11):** Windows AppContainer/izolasyon güçlendirme ve kapsamlı yayın denetimi.
