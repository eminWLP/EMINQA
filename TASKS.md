# TASKS.md — Görev Listesi

- [x] **T-001..T-005b (Faz 0, 1, 1.1):** Araştırma, mimari, güvenlik, bağımsız Rust çekirdeği, fail-closed varsayılan politika (`--allow-trusted-local`), reparse-point koruması, `unique_id`, `taskkill /T /F`, `run.in_progress`, `rustfmt`.
- [x] **T-006 (Faz 2):** `playwright-core` + sistem Chrome web adaptörü (origin kilidi, `acceptDownloads: false`, `serviceWorkers: 'block'`, incognito), Web Hata Laboratuvarı, sıfır-LLM keşif ve senaryo motoru.
- [x] **T-007 (Faz 3):** Yerleşik Windows `System.Windows.Automation` masaüstü adaptörü (fail-closed + PID doğrulama), WinForms kontrol/hatalı uygulama laboratuvarı, PNG ekran görüntüsü ve RAM ölçümü.
- [x] **T-008a (Faz 4 — Çekirdek):** Bağımsız cevap anahtarı puanlama motoru (`eminqa eval`: `TP/FP/TN/FN/Precision/Recall/F1`).
- [x] **T-009 (Faz 5 — Çekirdek):** Doğrulanmış `FAIL` → kalıcı regresyon dönüştürücü (`eminqa promote`, `src/regression.rs`).
- [x] **T-012 (Faz 8 — Çekirdek):** Sıfır bağımlılıklı, keyfi komut çalıştırmayan stdio JSON-RPC 2.0 MCP sunucusu (`eminqa mcp`, `src/mcp.rs`).
- [x] **T-000-GH (Yayın hazırlığı):** Gizli anahtar ve kişisel yol temizliği, `README.md`, ücretsiz GitHub Actions CI (`.github/workflows/ci.yml`).
- [x] **T-006b (Faz 2):** Otonom state graph, replay trace ve metamorfik kalıcılık sondası gerçek Web Bug Lab üzerinde doğrulandı. Dil bağımlı başarı metni kaldırıldı; PASS/FAIL/INCONCLUSIVE ve DOM + local/session storage kanıtı raporlanıyor.
- [x] **T-012b (Faz 8):** MCP kanıt okuma / tekrar üretme girdileri sınırlandı ve olumsuz güvenlik testleri eklendi.
- [ ] **T-008b (Faz 4):** Genişletilmiş kör değerlendirme seti ve `cargo-mutants` mutasyon testi.
- [ ] **T-008b-not:** Bu ortamda `cargo-mutants` kurulu değil; kör bağımsız benchmark da henüz yok.
- [ ] **T-010 (Faz 6):** İsteğe bağlı sağlayıcı-bağımsız model/reasoning adaptörü.
- [ ] **T-011 (Faz 7):** Katmanlı oyun test adaptörleri (Unity birincil, Godot/Unreal sözleşmesi).
- [ ] **T-013 (Faz 9):** EminHub canlı entegrasyonu (onay sonrası).
- [ ] **T-014 (Faz 10):** Sade Türkçe kullanıcı arayüzü ve kurulum/kaldırma paketi.
- [ ] **T-015 (Faz 11):** Windows AppContainer / gerçek sandbox ve kapsamlı yayın denetimi.
- [ ] **T-008b (Faz 4):** Daha geniş kör benchmark ve cargo-mutants hâlâ gerekli; bu oturumdaki arayüz varyantları oracle doğrulamasına yöneliktir.
- [ ] **T-008b (Faz 4):** `cargo-mutants v27.1.0` yerel kuruldu; `src/eval.rs` targeted koşusu 40 mutantta 34 caught, 5 missed, 1 unviable. Karışık TP/FP/TN/FN ve eksik vaka assert'leri eklendi. Kalan 5 mutant incelenecek; bağımsız kör benchmark hâlâ yok.
