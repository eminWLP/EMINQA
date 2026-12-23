# DECISIONS.md — Mimari Karar Kayıtları (ADR)

## ADR-2026-12-24 — AppContainer doğrulama kapısı
- AppContainer API ve runner entegrasyonu Windows'ta uygulanıyor, ancak güvenlik doğrulama sabiti gerçek negatif sınır testleri geçene kadar kapalı kalıyor. İlk süreç başlatmaları `0xC0000142` ile başarısız oldu; hedef uygulama çalıştırılmasına izin verilmedi.
- AppContainer VM olarak kabul edilmez. Dosya erişimi, ağ, UI/süreç etkileşimi, reparse point ve çökme temizliği için gerçek karşıt kanıtlar ile özel kopya TOCTOU sertleştirmesi tamamlanmadan güvenilmeyen koşu açılamaz.

## ADR-2026-12-24 — Masaüstü keşfi kapsamı
- İlk masaüstü keşif adımı mevcut ve kullanıcı tarafından açıkça seçilen PID üzerinde salt okunur UI Automation sorgusudur. Kontrol değerleri okunmaz; tıklama/yazma yapılmaz; çıktı 600 öğe ve süre 15 saniye ile sınırlandırılır.
- Keşif raporu ürün kalitesi için `INCONCLUSIVE` kalır. UI ağacının bulunması ürün davranışının doğru olduğunu göstermez.

## ADR-2026-12-24 — Windows kurulum paketi
- Ücretsiz yerel dağıtım için NSIS seçildi; kurulum yönetici istemez, `$LOCALAPPDATA\Programs\EminQA` altında kalır ve yalnızca kurduğu dosyaları kaldırır. CI paketi, kurulumu, doctor komutunu ve kaldırmayı sınar.

## ADR-2026-12-24 — Windows GUI başlangıcı
- İlk GUI için Windows'un yerleşik Win32 kontrolleri kullanıldı; WebView, GPU, daemon veya ek çalışma zamanı gerektirmez.
- Güvenilen yerel çalıştırma kutusu varsayılan kapalıdır. UIA keşfi salt-okunur kalır; test yürütmesi güven kutusu işaretlenmedikçe `BLOCKED` verir. Bu ilk dikey dilimdir; dosya seçiciler ve görsel/erişilebilirlik iyileştirmeleri sonraki iştir.

## ADR-001: Faz 1 Bağımlılıkları ve Rust-First Yaklaşımı
- **Karar:** `eminqa` tek bir Rust binary crate olarak `clap`, `serde`, `serde_json`, `sha2` ile geliştirilir.
- **Gerekçe:** Windows GNU (`stable-x86_64-pc-windows-gnu`) ortamında C/OpenSSL bağımlılığı olmadan hızlı, taşınabilir, düşük bellekli ve tamamı MIT/Apache-2.0 lisanslı derleme sağlar.

## ADR-002: RFC3339 Zaman Damgası İçin Harici Tarih Kütüphanesi Eklememek
- **Karar:** Zaman damgaları `std::time::SystemTime` üzerinden UTC RFC3339 biçiminde üretilir.
- **Gerekçe:** Bağımlılık sayısını ve derleme süresini minimumda tutmak.

## ADR-003: EminHub ile Tek Yönlü Sözleşme
- **Karar:** EminQA, EminHub'ın iç koduna veya API'lerine bağlanmaz. `docs/EMINHUB_CONTRACT.md` dosyası sürümlenmiş CLI + JSON sözleşmesini tanımlar.
- **Gerekçe:** EminHub incelemesinde Studio'nun henüz harici MCP sunucularını çağırmadığı doğrulandı. Bağımsız çalışma zorunludur.

## ADR-004: İlk Öz-Doğrulama Örneklerinde Node.js Kullanımı
- **Karar:** `fixtures/good-calc` ve `fixtures/buggy-calc` sıfır bağımlılıklı küçük Node.js script'leri olarak yazılır.
- **Gerekçe:** Sistemde `node v24.19.0` kurulu, Python kurulu değil. Rust dışı dil yalnızca test hedefi (sample fixture) olarak, derleme süresi harcamadan gerçek harici süreç testi göstermek için kullanıldı.

## ADR-005: Yapay Zekâ Çıkarımı Olmadan Tam Klasik Çekirdek
- **Karar:** Faz 1'de hiçbir LLM çağrısı yapılmaz.
- **Gerekçe:** Kota bittiğinde veya çevrimdışı ortamda EminQA tamamen çalışır durumda kalmalı; prompt injection riski çekirdekte sıfır olmalı.

## ADR-006: Faz 2 Web Adaptörü İçin `playwright-core` + Sistem Chrome
- **Karar:** `adapters/web/` altında `playwright-core` (Apache-2.0) kullanılır ve doğrudan sistemdeki Google Chrome (`C:\Program Files\Google\Chrome\Application\chrome.exe`) çalıştırılır. Orkestrasyon, SHA-256 kanıt manifesti ve yayın kapısı Rust çekirdeğinde (`src/web.rs`) kalır.
- **Gerekçe:** Ücretli API yoktur, ek ~200 MB Chromium indirmesi yapılmaz, Node `v24.19.0` ve Chrome zaten mevcuttur.

## ADR-007: Windows Süreç Yönetimi vs Güvenlik Sandbox'ı Ayrımı
- **Karar:** `taskkill /T /F /PID` ve zaman aşımı yalnızca **süreç yaşam döngüsü yönetimidir**; güvenlik sandbox'ı değildir. `eminqa run` varsayılan olarak **fail-closed (`BLOCKED`)** çalışır; yalnızca güvenilir yerel projelerde `--allow-trusted-local` ile yürütülür.
- **Gerekçe:** Job Object tek başına dosya/ağ izolasyonu sağlamaz; varsayılan güven yasaktır.

## ADR-008: Faz 3 Windows Masaüstü Adaptörü İçin Yerleşik `System.Windows.Automation`
- **Karar:** FlaUI (.NET SDK gerektirdi, bu makinede `dotnet` yüklenemiyor) ve `pywinauto` (Python kurulu değil) yerine Windows 11'de yerleşik Microsoft `System.Windows.Automation` (UIA) PowerShell adaptörü (`adapters/desktop/eminqa-uia.ps1`) + Rust orkestratörü (`src/desktop.rs`) seçildi.
- **Gerekçe:** 0 ek bağımlılık, 0 indirme, 0 TL maliyet, kullanıcının aktif fare imlecini ele geçirmeden `InvokePattern` / `ValuePattern` ile gerçek native pencere testi.

## ADR-009: Web kalıcılık sondasında dile bağımsız kanıt
- **Karar:** Metamorfik kayıt sondası başarı metni aramaz. Sentetik değeri gönderir; işlem sonrası DOM'da (form dışı görünür içerik) ve local/session storage'da gözler, yenilemeden sonra aynı kanıt yüzeylerini kontrol eder. Gözlem yetersizse `INCONCLUSIVE`, işlem sonrası veri gözlenip yenilemeden sonra kaybolursa `FAIL`, yenilemeden sonra bulunursa `PASS` üretir.
- **Gerekçe:** Dil/arayüz kopyası başarı kanıtı değildir. Form alanında hâlâ duran sentetik değer de kaydedilmiş veri sayılmaz. Tarayıcı içi depolar ve sayfa içeriği bağımsız gözlem yüzeyleridir; sunucu tarafı depolama veya görünmeyen iş kuralları bu sonda ile kanıtlanamaz.

## ADR-010: Başarı metnini anlamlandıramadığımızda belirsizliği koru
- **Karar:** Kalıcılık probe'u her uygun formda temiz başlangıçtan çalışır ve marker görünmesi, tarayıcı depoları, alanın sıfırlanması, erişilebilir status/output bölgesinin değişmesi ve yenileme sonrası marker varlığı gibi kanıtları ayrı raporlar. Yalnızca alan sıfırlaması veya marker içermeyen genel bildirim, kaydın başarıyla kabul edildiğini ispatlamaz; bu durumda `INCONCLUSIVE` kalır. İşlem sonrası marker doğrulanıp yeniden açmada kaybolursa `FAIL`; yeniden açmada bulunursa `PASS`.
- **Gerekçe:** Dil bağımsız yapı sinyalleri yararlıdır fakat genel durum/uyarı metni hata bildirimi de olabilir. Bu sinyalleri kesin başarı saymak yanlış alarm üretir. Ayrı kanıt alanları sonraki oracle/model incelemesini destekler; sahte veri kalıcılığı iddiası üretmez.

## ADR-011: MCP modern discovery ve açıkça müzakere edilen Tasks extension
- **Karar:** MCP server modern `server/discover` yanında legacy stdio `initialize` yolunu korur. Güncel Tasks extension'ı yalnızca istemci aynı sürüm ve extension capability'sini per-request ilan ederse etkinleştirir. Asenkron task tipi şu an sadece salt-okunur `project_inspect` ile sınırlıdır.
- **Gerekçe:** Güncel Tasks core protokol özelliği değil, ayrıca müzakere edilen extension'dır; istemci desteği değişkendir. Bu nedenle uygulama local wire testleriyle doğrulanır ama gerçek Codex/ChatGPT host uyumluluğu diye sunulmaz.

## ADR-012: Yalnızca marker'a özgü veri kalıcılığını submission evidence say
- **Karar:** local/session storage'da unrelated değişiklik yalnızca yardımcı kanıt olarak tutulur; `FAIL` için işlemden sonra sentetik marker DOM'da veya storage içinde gözlenmiş olmalıdır. Yenileme sonrası input içine geri dolan marker tek başına `PASS` değildir. Generic status/output değişimi, alan temizliği ve unrelated storage yazımı raporlanır ama tek başına başarı/başarısızlık sınıfı belirlemez.
- **Gerekçe:** Başka bir buton yan etkisi fake-save hatası değildir; persisted draft da kayıtlı iş nesnesiyle aynı şey olmayabilir. Marker'ı bağımsız gözlenebilir bir yüzeyde aramak yanlış alarmı azaltır. Semantik belirsizlik `INCONCLUSIVE` olarak korunur.
