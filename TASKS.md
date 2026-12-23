# TASKS.md — Görev Listesi

- [x] **T-001..T-005b (Faz 0, 1, 1.1):** Araştırma, mimari, güvenlik, bağımsız Rust çekirdeği, fail-closed varsayılan politika (`--allow-trusted-local` gerekli), reparse-point koruması, `unique_id`, `taskkill /T /F`, `run.in_progress`, `rustfmt`.
- [x] **T-006 (Faz 2):** `playwright-core` + sistem Chrome web adaptörü (ağ/indirme/profil izolasyonlu), Web Hata Laboratuvarı, sıfır-LLM keşif ve senaryo motoru.
- [x] **T-007 (Faz 3):** Yerleşik Windows `System.Windows.Automation` masaüstü adaptörü (`src/desktop.rs`, `adapters/desktop/eminqa-uia.ps1`), WinForms kontrol/hatalı uygulama laboratuvarı, RAM ve ekran görüntüsü kanıtı.
- [x] **T-008a (Faz 4 — Çekirdek):** Bağımsız cevap anahtarı puanlama motoru (`eminqa eval`: `TP/FP/TN/FN/Precision/Recall/F1`).
- [ ] **T-008b (Faz 4):** Genişletilmiş kör değerlendirme seti ve `cargo-mutants` mutasyon testi.
- [ ] **T-009 (Faz 5):** Hata → kalıcı regresyon testi dönüştürücü ve tekrar oynatma.
- [ ] **T-010 (Faz 6):** İsteğe bağlı sağlayıcı-bağımsız model/reasoning adaptörü.
- [ ] **T-011 (Faz 7):** Katmanlı oyun test adaptörleri (Unity birincil, Godot/Unreal sözleşmesi).
- [ ] **T-012 (Faz 8):** MCP sunucusu, Codex ve Antigravity resmi entegrasyonu.
- [ ] **T-013 (Faz 9):** EminHub canlı entegrasyonu (onay sonrası).
- [ ] **T-014 (Faz 10):** Sade Türkçe kullanıcı arayüzü ve kurulum/kaldırma paketi.
- [ ] **T-015 (Faz 11):** Windows AppContainer / gerçek sandbox ve kapsamlı yayın denetimi.
