# MASTER_PLAN.md — V3.0 Ürün Yol Haritası

Bu plan, `docs/ENGINEERING_DIRECTIVE_V3.md` hedeflerini mevcut, doğrulanmış repo durumuna göre sıralar. V3.0 başarı eşikleri hedef ölçümlerdir; bugünkü sonuç değildir.

## Öncelik ve bağımlılıklar

1. **Güvenilir test oracle'ı ve değerlendirme** → web/CLI/desktop/oyun sonuçlarının doğruluğunun temeli.
2. **Uzun görev orkestrasyonu ve MCP** → iptal, durum, kurtarma ve güvenlik sınırları.
3. **Adaptör yetenek sözleşmeleri + gerçek negatif/pozitif benchmark** → test kapsamı ve hata yakalama ölçümü.
4. **Otonom hedef odaklı davranış ve deneyim hafızası** → tekrar azaltma ve yeni durum keşfi.
5. **Desktop ve oyun testleri** → gerçek UIA keşfi, güvenli oyun ajanı, telemetri.
6. **Security isolation** → sandbox/Job Object/AppContainer; güvenilmeyen kod çalıştırma kapısı.
7. **GUI, entegrasyon, paketleme** → yalnızca alttaki görev, kanıt ve izin sınırları hazır olduktan sonra.

## Fazlar ve ölçülebilir çıkış kriterleri

| Faz | Kapsam ve çıkış kriteri | Durum |
|---|---|---|
| P0 | Rust çekirdeği, CLI, kanıt bütünlüğü, fail-closed davranış, görev kayıtları | Uygulandı; geniş güvenlik değerlendirmesi açık |
| P1 | Web oracle: pozitif/negatif/dil varyantlarında kanıtlı PASS/FAIL/INCONCLUSIVE; yeniden yükleme ve gözlenebilir kalıcılık raporu | Kısmi; mevcut bug-lab fake-save sonucu yeniden denetleniyor |
| P2 | Değerlendirme ve benchmark: ayrı cevap anahtarı, en az 30 kör/karışık vaka, ölçüm aralıkları, tekrar üretim; cargo-mutants survivor sınıflandırması | Devam ediyor; benchmark henüz yok |
| P3 | MCP task lifecycle: current opt-in Tasks extension + backward-compatible local tools, start/status/cancel/result; durable ID, limits, concurrency and cancel negative tests | Kısmi; read-only `project_inspect` async, persisted status/result, cooperative cancel and restart failure state; no test-run task or input update |
| P4 | Web adaptörü: SPA, formlar, ağ koşulları, çok aşamalı akış, erişilebilirlik, görsel değişim; dil bağımsız test fixture matrisi | Kısmi; temel keşif var |
| P5 | Hedef planlama/World Model: açık hedef sözleşmesi, durum grafiği, risk/coverage önceliği, replay determinism ≥95% tanımlı örneklerde | Kısmi; graph/replay var, hedef planlama yok |
| P6 | Experience/regression: doğrulanmış hata → test, düzeltme sonrası replay, hassasiyet kapsamı, yinelenme metriği | Kısmi; promote var, otomatik döngü yok |
| P7 | Desktop otonom keşfi: UIA durum/kontrol grafiği, güvenli pozitif ve bozuk uygulama, yanlış pencere negatif testi | Başlangıç adaptörü var; keşif yok |
| P8 | Oyun ajanı: ücretsiz oyun prototipi, gerçek girdi, hedef, engel, save/load, frametime; telemetri/girdi güven sınırı | Sözleşme var; çalışan ajan yok |
| P9 | Security: trust boundary inventory, reparse/TOCTOU, ağ/komut, kaynak ve süreç ağacı negatif testleri; OS izolasyon kararı | Açık; gerçek sandbox yok |
| P10 | Provider interface + isteğe bağlı reasoning; kotasız Level 0/1 çalışması ve injection testleri | Planlandı |
| P11 | EminHub paket protokolü + ayrı örnek istemci; EminHub deposuna dokunmadan contract test | Sözleşme taslağı; canlı entegrasyon yok |
| P12 | Türkçe GUI, kurulum/kaldırma/güncelleme, temiz kurulum, release manifest/hash, bağımlılık lisansları | Planlandı |

## Kritik yol ve mevcut sıradaki iş

`P1 oracle yeniden doğrulaması → P2 mutant survivor incelemesi + blind benchmark → P3 MCP task lifecycle → P4/P5 web hedef odaklı keşif → P9 güvenlik kapıları → P7/P8 adaptörleri → P11/P12 ürünleştirme`.

P0'ın varlığı güvenlik kabulü veya ürün tamamlanması değildir. Güvenli EminHub kopyası, Unity ortamı, OS sandbox ve üçüncü taraf benchmark gibi dış bağımlılıklara takılan işler görev listesinde blokaj/alternatifleriyle tutulur; diğer işler sürer.
