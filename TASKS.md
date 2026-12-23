# TASKS.md — V3.0 Görev Panosu

Durumlar kanıta göre tutulur. `BLOCKED`, `INCONCLUSIVE` veya araç eksikliği `PASS` değildir. Tam direktif: [docs/ENGINEERING_DIRECTIVE_V3.md](docs/ENGINEERING_DIRECTIVE_V3.md).

## Aktif kritik yol

- [ ] **P1 / WEB-ORACLE:** Form kalıcılık oracle'ını dil ve arayüz varyantlarında doğrula. Kabul: sağlam uygulama `PASS`; sentetik değeri işlem sonrası gösterip yeniden açınca kaybeden uygulama `FAIL`; yalnızca genel/semantiği bilinmeyen bildirim `INCONCLUSIVE`; her karar için DOM, tarayıcı deposu, alan sıfırlama ve yeniden açma kanıtı raporlanır.
- [ ] **P2 / T-008b:** `src/eval.rs` mutasyon survivor'larını sınıflandır; bağımsız kör benchmark ekle. Kabul: tüm survivor'lar caught/equivalent/unviable diye gerekçeli sınıflanır; benchmark cevap anahtarı runner'dan ayrıdır; en az 30 pozitif/negatif vaka ve örneklem büyüklüğü raporlanır. Eval artık PASS/FAIL dışındaki NOT_RUN/UNSUPPORTED/INCONCLUSIVE/FLAKY/BLOCKED vakalarını unresolved olarak ayrı raporlayıp kapsam, çözülme, belirsizlik, blokaj, kritik kaçırma ve uçtan uca geçiş oranlarını tüm cevap anahtarı üzerinden hesaplıyor. Son 67 mutant: 65 caught, 1 equivalent, 1 unviable; kör benchmark hâlâ yok.
- [ ] **P3 / MCP-TASK:** Test başlatma task'ları, restart/iptal negatif testleri, gerçek host uyumluluğu. Opt-in Tasks extension'ın güvenli temeli eklendi: salt-okunur `project_inspect` async, `tasks/get`, `tasks/cancel`, kalıcı görev kaydı. TTL yükleme/get/cancel/oluşturma yollarında uygulanıyor ve expiry birim testi var. Codex app-server ile gerçek `project_inspect` çağrısı doğrulandı; modelin aracı seçmesi ve Tasks uzantı desteği açık. Keyfi komut yok; CLI/web test çalıştırma task'ı henüz yok.

## Sonraki bağımlı işler

- [ ] **WEB-EXPLORE:** Çok aşamalı form, SPA, yavaş ağ, yönlendirme, çift işlem, görsel fark, uzun akış ve erişilebilirlikte fixture matrisi.
- [ ] **WORLD-MODEL:** Hedef sözleşmesi, durum grafiği, risk/coverage önceliği, deterministic replay ve davranış çeşitliliği ölçümleri.
- [ ] **EXPERIENCE:** Kanıtlı hata hafızası, regresyon üretme/yeniden çalıştırma, hassas veri sınırı ve geliştirici-testçi döngüsü.
- [~] **DESKTOP:** Açık PID'li salt-okunur UIA kontrol ağacı keşfi eklendi; kullanıcı verisi değerleri alınmıyor ve eylem yapılmıyor. Hedef odaklı etkileşim/gerçek davranış pozitif-negatif fixture doğrulaması açık.
- [ ] **GAME:** Ücretsiz gerçek prototipte hedef odaklı hareket, girdi ve telemetri ayrımı, save/load ve frametime.
- [ ] **SECURITY:** Windows OS izolasyonu, TOCTOU, süreç ağacı, kaynak sınırı, ağ ve hassas kanıt incelemesi.
- [~] **SECURITY / APPCONTAINER:** Windows API tabanlı AppContainer profil/süreç deneme yolu kodlandı; gerçek süreçler `0xC0000142` ile sonlandı. Kaynak güvenlik kilidi kapalı ve CLI hedef çalıştırmasını `BLOCKED` yapıyor. ACL/TOCTOU ve gerçek negatif testler geçmeden açılamaz.
- [ ] **PROVIDER:** İsteğe bağlı sağlayıcı adaptörü; Level 0/1 LLM'siz çalışmaya devam eder.
- [ ] **EMINHUB:** Sürümlü paket ve örnek istemci; EminHub canlı entegrasyonu ayrı doğrulanır ve deposuna izinsiz dokunulmaz.
- [~] **GUI/SHIP:** Yerel Win32 Türkçe GUI dikey dilimi ve test paketi/hedef/kanıt klasörü seçicileri eklendi, gerçek GUI'de açılış ve iptal denendi; görsel/erişilebilirlik cilası, güncelleme ve temiz kurulum kabulü açık.
- [~] **SHIP / NSIS:** GUI ve UIA scriptleriyle kullanıcı alanına kurulan/kaldırılan NSIS betiği eklendi. Installer CI'da derlendi; CI geçici hedef yönlendirmesini doğrulayamadı. Smoke testi temiz hosted runner'da ürünün gerçek `$LOCALAPPDATA\Programs\EminQA` kurulum varsayılanını kullanıyor; yeni doğrulama bekleniyor.

## Mevcut uygulanan alanlar

- [x] Rust çekirdek CLI, fail-closed çalışma, kanıt SHA-256, MCP stdio araçları ve Windows UIA adaptörü.
- [x] Playwright state graph/replay ve temel Web Bug Lab keşfi.
- [x] Değerlendirme, promote/regresyon çekirdeği ve test edilen MCP dosya sınırları.

## Açık engeller

- Unity ortamı ve güvenli EminHub test kopyası mevcut kanıtla doğrulanmadı.
- OS sandbox yok; güvenilmeyen kod güvenli izolasyon yoksa çalıştırılmamalı.
- Kör üçüncü taraf benchmark yok. İç fixture ölçümleri üçüncü taraf bağımsız benchmark değildir.
