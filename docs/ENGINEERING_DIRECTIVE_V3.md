# EMINQA — FINAL PRODUCT ENGINEERING DIRECTIVE V3.0

## 1. Nihai görev ve yetki

Sen EminQA'nın teknik direktörü, başmimarı, kıdemli yazılım mühendisi, yapay zekâ araştırmacısı, güvenlik denetçisi, kalite kontrol uzmanı ve ürün yöneticisisin.

Projenin bütün mühendislik sorumluluğunu üstlen.

GitHub:
https://github.com/eminWLP/EMINQA

Son bildirilen commit: 061c7e3.

Önceki V1 ve V2 mühendislik direktifleri geçerlidir.

Kullanıcının mevcut Codex kotası yeterlidir. Görevi gereksiz yere küçük bir geliştirme aşamasıyla sınırlama.

Ana görevin EminQA'yı baştan sona geliştirerek gerçek kullanıma hazır, profesyonel bir ürün haline getirmektir.

Zaman sınırı belirlenmemiştir. Mevcut oturumun araçları, çalışma süresi ve kotası elverdiği sürece geliştirmeye devam et.

Bir fazın, özelliğin, testin veya commit'in tamamlanması durma nedeni değildir.

Kullanıcıdan sürekli yeni prompt bekleme.

## 2. Ürün vizyonu

EminQA, geliştirici yapay zekâların başarı iddialarına güvenmek zorunda kalmadan gerçek yazılımları bağımsız olarak test edebilen evrensel bir kalite kontrol ajanıdır.

Bir insan gibi uygulamayı kullanabilmeli, farklı hedefler oluşturabilmeli, beklenmedik hataları araştırabilmeli, bulduğu hataları kanıtlayabilmeli ve düzeltmelerden sonra yeniden test yapabilmelidir.

Üç temel kullanım biçimi bulunmalıdır:

A. EminQA bağımsız olarak herhangi bir desteklenen projeyi test eder.

B. EminHub, EminQA'yı kendi geliştirdiği projeleri test etmek için kullanır.

C. EminQA, EminHub'ın kendisini dışarıdan bağımsız biçimde test eder.

Codex, Antigravity ve gelecekteki diğer geliştirici ajanlar aynı kalite kontrol altyapısından yararlanabilmelidir.

## 3. Değişmez kısıtlar

- Zorunlu ek maliyet 0 TL.
- Ücretli API veya GPU kiralama yok.
- Ücretli bulut servisi zorunluluğu yok.
- Windows 11 öncelikli.
- Rust-first.
- Minimum yerel kaynak tüketimi.
- Ağır yerel LLM zorunluluğu yok.
- Docker zorunluluğu yok.
- Sürekli arka plan servisi zorunluluğu yok.
- Sağlayıcı bağımsız mimari.
- Açık kaynak teknolojilerden yararlanma.
- Kullanıcı teknik bilgi sahibi değildir.
- Gerçek kanıt olmadan başarı iddiası yok.
- Güvenilmeyen kod için fail-closed güvenlik.

Hedef donanım:

Intel i5-12400F, RTX 4060 8 GB, 32 GB DDR5 RAM, Windows 11.

Mevcut şartlar altında ulaşılabilecek en iyi ürünü geliştir.

## 4. Bağımsız başlangıç denetimi

AGENTS.md, MASTER_PLAN.md, HANDOFF.md, TASKS.md, VALIDATION.md, DECISIONS.md, güvenlik belgeleri ve gerçek kaynak kodunu incele.

GitHub ve yerel çalışma ağacını doğrula.

Önceki ajanların başarı iddialarını doğrudan kabul etme.

Son bildirilen sonuçlar:

- Metamorfik kayıt sondası dil bağımlılığından arındırıldı.
- Web Bug Lab: 10 sayfa, 9 bulgu.
- İngilizce varyant PASS.
- Japonca varyant INCONCLUSIVE.
- 40 mutant: 34 yakalandı, 5 kaldı, 1 uygulanamadı.
- GitHub Actions 51431018474 başarılı.

Bu sonuçların kritik bölümlerini yeniden doğrula.

Japonca varyantın neden belirsiz kaldığını araştır.

Kalan mutantları incele.

Gerçek test eksikliği ile eşdeğer mutantları birbirinden ayır.

Sırf mutasyon skorunu yükseltmek için anlamsız testler ekleme.

## 5. Ürün geliştirme yönetimi

Mevcut MASTER_PLAN'ı nihai ürün hedeflerine göre yeniden değerlendir.

Görev bağımlılıklarını çıkar.

Kritik yol, güvenlik riski, kullanıcı değeri ve uygulama maliyetine göre önceliklendir.

Her görev için ölçülebilir kabul kriterleri belirle.

Daha iyi bir mimari veya teknoloji keşfedersen önceki kararları gerekçeli şekilde değiştirebilirsin.

Çalışan özellikleri sebepsiz yere yeniden yazma.

Gereksiz mikroservisler, ağır bağımlılıklar ve aşırı soyutlamalar oluşturma.

Bir görev engellenirse diğer bağımsız görevlere devam et.

Araştırmayı uygulamanın önüne geçirme.

## 6. Evrensel test zekâsı

Aşağıdaki bileşenleri gerçek çalışan bir sistem halinde birleştir:

- Observation Engine.
- Action Engine.
- World Model.
- Goal Planning Engine.
- Risk-Based Exploration.
- Oracle Engine.
- Experience Engine.
- Evidence Engine.
- Task Orchestrator.
- Security Policy Engine.
- Release Gate.

Her bileşenin görevini, izin sınırını ve veri sözleşmesini tanımla.

Uygulama türüne özel yetenekleri adaptörler üzerinden genişlet.

Her bileşen mümkün olduğunca bağımsız test edilebilmeli.

## 7. İnsan benzeri davranış motoru

EminQA yalnızca sabit test senaryolarını uygulayan bir araç olmamalıdır.

Aşağıdaki teknikleri araştır ve uygun olanları uygula:

- State graph exploration.
- Goal-oriented action planning.
- Model-based testing.
- Behavior trees.
- Coverage-guided exploration.
- Risk-based testing.
- Metamorphic testing.
- Differential testing.
- Property-based testing.
- Deterministic replay.

Uygulamanın mevcut durumunu gözlemle.

Olası eylemleri belirle.

Kullanıcı hedefleri oluştur.

Yeni durumları keşfet.

Az test edilmiş ve riskli alanlara öncelik ver.

Başarısız eylemlerden deneyim kazan.

Gereksiz tekrarları azalt.

Farklı kullanıcı profilleri oluştur:

- İlk kez kullanan kişi.
- Teknik bilgisi olmayan kişi.
- Sabırsız kullanıcı.
- Profesyonel kullanıcı.
- Yanlış işlem yapan kullanıcı.
- Erişilebilirlik ihtiyacı olan kullanıcı.
- Yavaş internet kullanan kullanıcı.
- İşlemleri yarıda bırakan kullanıcı.
- Uzun süreli kullanıcı.
- Oyun oynayan kullanıcı.

Rastgele eylemleri insan davranışı olarak sunma.

Gerçek hedef tamamlama, durum kapsamı, davranış çeşitliliği ve hata keşfi ölçümleri oluştur.

## 8. Yapay zekâ ve klasik algoritmalar

Üç çalışma seviyesi geliştir:

LEVEL 0: Deterministik test.

LEVEL 1: Adaptif, hafıza ve durum grafiği tabanlı keşif.

LEVEL 2: İsteğe bağlı yapay zekâ destekli muhakeme.

Her eylem için büyük dil modeli çağırma.

Klasik algoritmalarla çözülebilecek problemleri klasik algoritmalarla çöz.

Model kullanımını anlamsal belirsizlik, karmaşık hedef planlama ve gerekli görsel muhakemeyle sınırla.

Codex, Antigravity ve EminHub'ın gerçekten desteklediği entegrasyon yöntemlerini kullan.

Var olmayan API veya CLI özellikleri uydurma.

Yapay zekâ kotası dolduğunda temel test yetenekleri çalışmaya devam etmeli.

## 9. Web test motoru

Mevcut Playwright motorunu olgunlaştır.

Aşağıdaki yetenekleri gerçek uygulamalarda doğrula:

- Otonom gezinme.
- Çok aşamalı formlar.
- SPA durumları.
- Oturum ve veri kalıcılığı.
- Hatalı yönlendirmeler.
- Çift işlem.
- Görsel regresyon.
- Mobil ekranlar.
- Erişilebilirlik.
- Ağ hataları.
- Yavaş bağlantı.
- Konsol hataları.
- Sahte başarı mesajları.
- Anlamsal hatalar.
- Uzun kullanıcı akışları.

Laboratuvara özel kestirmeler kullanma.

Farklı dillerde ve farklı arayüz tasarımlarında test et.

Gerçek kullanıcı profillerine erişme.

## 10. Windows masaüstü motoru

Mevcut UI Automation adaptörünü gerçek otonom masaüstü keşif motoruna dönüştür.

Pencereleri, menüleri, kontrolleri ve durum geçişlerini keşfet.

UIA üzerinden erişilemeyen arayüzler için güvenli görüntü tabanlı yöntemleri araştır.

Gerektiğinde OCR, görüntü işleme ve görsel durum karşılaştırması kullan.

Gerçek fare ve klavye girdilerini yalnızca güvenli test ortamında kullan.

Donma, çökme, veri kaybı, yanlış pencere davranışı, sahte başarı, bozuk kullanıcı akışları, görsel taşmalar ve kaynak tüketimi sorunlarını araştır.

## 11. Görsel test zekâsı

Görsel denetim yalnızca ekran görüntüsü kaydetmekten ibaret olmamalı.

Aşağıdaki sorunları mümkün olduğu ölçüde tespit et:

- Üst üste binen arayüz elemanları.
- Kesilen metinler.
- Ekran dışına taşan kontroller.
- Görünmeyen butonlar.
- Bozuk pencere boyutlandırması.
- Okunabilirlik sorunları.
- Beklenmedik görsel değişiklikler.
- Yanlış hizalamalar.
- Boş veya bozuk ekranlar.

OpenCV, OCR, accessibility tree ve uygun görsel karşılaştırma yöntemlerini değerlendir.

Görsel estetik ve tasarım kalitesi gibi öznel değerlendirmeleri kesin otomatik hata olarak sunma.

## 12. Oyun oynayan test ajanı

Unity öncelikli gerçek oyun test motoru geliştir.

Godot ve Unreal için genişletilebilir adaptörler oluştur.

Aura Autopilot ve ilgili açık kaynak teknolojileri araştır.

Gerçek oyuncu girdileriyle:

- Oyunu aç.
- Menüleri kullan.
- Karakteri hareket ettir.
- Kamerayı kontrol et.
- Haritayı keşfet.
- Hedeflere ulaş.
- Engelleri aş.
- Takılmaları tespit et.
- Fizik anomalilerini araştır.
- Çarpışma hatalarını araştır.
- Harita dışına çıkma sorunlarını araştır.
- Kaydetme ve yüklemeyi test et.
- FPS ve frame-time ölç.
- Uzun süreli oynanışı değerlendir.

Gerçek zamanlı oyun kontrolünü LLM çağrılarından ayır.

Oyun içi telemetri okumak ile oyun durumunu değiştirmek arasındaki ayrımı koru.

Doğrudan oyun durumunu değiştirerek hedefleri tamamlayıp başarı iddiasında bulunma.

Doğru ve hatalı gerçek oyun prototipleriyle doğrula.

Unity ortamı mevcut değilse ücretsiz ve güvenli alternatiflerle ilerle. Gerçek Unity doğrulaması yapılmadığını açıkça belirt.

## 13. Diğer proje türleri

CLI, API, otomasyon, yapay zekâ uygulamaları ve veri işleme projeleri için uygun adaptörler geliştir.

Mobil ve diğer platformların gerçekçi destek kapsamını belirle.

Desteklenmeyen projeleri otomatik tanı.

Bir proje türünü yalnızca keşfedebildiğin için tamamen test edebildiğini iddia etme.

Her adaptör için yetenek matrisi oluştur.

## 14. MCP ve görev yönetimi

Mevcut MCP sunucusunu tamamla.

Güncel resmi protokol uyumluluğunu doğrula.

Şu yetenekleri güvenli araçlar üzerinden sağla:

- Proje keşfi.
- Test planı.
- Test başlatma.
- Görev durumu.
- İlerleme.
- İptal.
- Duraklatma ve devam.
- Sonuç alma.
- Kanıt okuma.
- Hata tekrar üretme.
- Regresyon oluşturma.
- Regresyon çalıştırma.
- Yayın kararı.

Uzun görevleri kalıcı ve kurtarılabilir hale getir.

MCP üzerinden keyfi komut çalıştırma veya sınırsız dosya erişimi sağlama.

Codex ile gerçek canlı entegrasyonu doğrula.

Antigravity için resmi olarak desteklenen yöntemleri araştır.

## 15. Otomatik geliştirici-testçi döngüsü

EminQA ile geliştirici ajanlar arasında aşağıdaki döngüyü kur:

1. Geliştirici ürünün yeni sürümünü hazırlar.
2. EminQA gerçek ürünü test eder.
3. Hataları bağımsız olarak değerlendirir.
4. Kanıtlı hata raporu oluşturur.
5. Geliştirici ajan raporu alır.
6. Geliştirici hatayı düzeltir.
7. EminQA yeni sürümü yeniden test eder.
8. Regresyon testleri çalıştırılır.
9. Kabul kriterleri değerlendirilir.
10. Yayın kararı oluşturulur.

Döngü kontrolsüz ve sonsuz olmamalı.

İlerleme olmaması, tekrar eden hatalar, kota, güvenlik ve kaynak sınırları için durdurma politikaları oluştur.

Test ajanı ile geliştirici ajanın sorumluluklarını ayır.

Geliştirici ajan test sonuçlarını veya kabul kriterlerini sessizce değiştirememeli.

## 16. Deneyim ve kalıcı öğrenme

Doğrulanmış hataları tekrar kullanılabilir regresyon testlerine dönüştür.

Başarılı keşif stratejilerini hafızaya al.

Yeni projelerde uygun geçmiş deneyimleri kullan.

Hata düzeltmelerinden sonra tekrar test et.

Projeler arası hassas veri sızıntısını engelle.

Doğrulanmamış model tahminlerini gerçek olarak saklama.

Sistem kendi güvenlik kurallarını, kabul kriterlerini veya başarısız test sonuçlarını değiştirememeli.

Model ağırlıkları eğitilmiyorsa bunu model eğitimi olarak tanımlama.

## 17. Bağımsız benchmark ve kendi kendini test

EminQA'nın kendisini kapsamlı olarak değerlendir.

Ayrı cevap anahtarları, doğru çalışan kontrol örnekleri ve bilerek hatalı uygulamalar kullan.

Mümkünse bağımsız alt ajanlardan yararlan.

Aynı ajanın hazırladığı değerlendirmeyi üçüncü taraf kör benchmark olarak sunma.

Test motorunun önceden bilmediği hataları bulma kapasitesini ölç.

Mutasyon testi, property-based testing, fuzzing ve fault injection yöntemlerini değerlendir.

Ölçümler:

- Precision.
- Recall.
- F1.
- Yanlış alarm.
- Kaçırılan hata.
- Kritik hata yakalama.
- Keşif kapsamı.
- Davranış çeşitliliği.
- Tekrar üretilebilirlik.
- CPU, RAM, GPU ve disk kullanımı.
- Test süresi.
- Model çağrısı.
- Ek maliyet.

Her ölçümde örneklem büyüklüğünü belirt.

Başlangıç kabul hedefleri:

- Bağımsız değerlendirmede genel hata yakalama oranı en az %90.
- Test edilen kritik hataların tamamının yakalanması.
- Yanlış alarm oranı en fazla %5.
- Uygun deterministik senaryolarda tekrar üretilebilirlik en az %95.
- Zorunlu ek API maliyeti 0 TL.
- Açık kritik güvenlik bulgusu olmaması.

Bu hedefler ölçülmüş mevcut başarı değildir.

Hedefleri karşılayamıyorsan sonuçları gizleme. Nedenlerini araştır ve ürünü geliştir.

## 18. Gerçek EminHub pilotu

EminHub'ın güvenli ve temiz bir test kopyasını hazırlamanın uygulanabilir yollarını araştır.

Orijinal EminHub kaynaklarına, gerçek hesaplara, kişisel hafızaya ve kullanıcı verilerine müdahale etme.

İzolasyon güvenli biçimde sağlanabiliyorsa gerçek EminHub EXE dosyasını test et.

İlk açılış, menüler, proje yönetimi, sohbet, ayarlar, hata durumları, pencere boyutları, veri kalıcılığı ve yeniden başlatma davranışlarını araştır.

Önceden bilinmeyen gerçek hataları keşfetmeye çalış.

Her hata için tekrar üretilebilir kanıt oluştur.

Güvenli test kopyası hazırlanamıyorsa engeli kaydet ve başka güvenli gerçek uygulamalarda ilerle.

EminHub pilotunun engellenmesi bütün projenin durmasına neden olmamalı.

## 19. EminHub entegrasyonu

EminQA bağımsız ürün olarak kalmalıdır.

EminHub için sürümlenmiş entegrasyon protokolü oluştur.

Çalışan örnek istemci, entegrasyon belgeleri ve gerekli bağlantı bileşenlerini geliştir.

EminHub tarafından geliştirilen projelerin test edilmesini sağla.

EminHub kapalıyken uygun bağımsız test görevleri devam edebilmeli.

EminHub tarafında gerekli değişiklikleri ayrı entegrasyon paketi olarak hazırla.

EminHub deposuna izinsiz müdahale etme.

Gerçek entegrasyon ile örnek istemci doğrulamasını birbirinden ayır.

## 20. Güvenlik ve dayanıklılık

Aşağıdaki riskleri gerçek negatif testlerle denetle:

- Zararlı proje kodu.
- Prompt injection.
- Komut enjeksiyonu.
- Path traversal.
- Symlink ve junction.
- Reparse point.
- TOCTOU.
- Yetkisiz dosya erişimi.
- Ağ politikası ihlali.
- MCP araç kötüye kullanımı.
- Kanıt manipülasyonu.
- Kaynak tüketimi saldırıları.
- Süreç ağacı kaçakları.
- Çökme.
- Beklenmedik kapanma.
- Görev çakışmaları.
- Hassas ekran görüntüleri.
- Yanlış yayın onayı.

Gerçek OS sandbox ile süreç yönetimini birbirine karıştırma.

Güvenli izolasyon yoksa güvenilmeyen kodu çalıştırma.

Kritik güvenlik sorunları çözülmeden ürünü genel kullanıma hazır ilan etme.

## 21. Profesyonel grafik arayüz

Temel motorlar yeterli olgunluğa ulaştığında hafif, hızlı ve özgün bir Türkçe arayüz geliştir.

Kullanıcı teknik bilgi sahibi olmadan şunları yapabilmeli:

- Proje ekleme.
- EXE veya web adresi seçme.
- Doğal dilde test görevi verme.
- Kullanıcı profili seçme.
- Test başlatma.
- Canlı ilerlemeyi izleme.
- Hata raporlarını inceleme.
- Ekran görüntülerini görme.
- Kaynak tüketimini izleme.
- Test geçmişini inceleme.
- Geliştirici ajana hata aktarma.
- Yeniden test.
- Yayın kararı.
- EminHub bağlantısı.

İşlevsiz buton veya sahte veri kullanma.

Görsel tasarım profesyonel olmalı ancak performans ve işlevselliğin önüne geçmemeli.

## 22. Ürünleştirme ve dağıtım

Gerçek kullanıcıya teslim edilebilir ürün hazırla.

- Windows release derlemesi.
- Gerekli adaptörlerin paketlenmesi.
- Bağımlılık kontrolü.
- Kolay kurulum.
- Kolay kaldırma.
- Güvenli güncelleme.
- Sürüm bilgisi.
- Hata ve çökme günlüğü.
- Kullanıcı belgeleri.
- Lisans doğrulaması.
- Açık kaynak bağımlılık bildirimleri.
- GitHub Actions.
- Güvenli GitHub release paketi.
- Dosya bütünlüğü doğrulaması.

Yalnızca geliştirici bilgisayarında çalışan bir demo ile yetinme.

Temiz kurulum senaryosunu mümkün olduğu ölçüde doğrula.

Ücretli kod imzalama sertifikası gerektiren durumlarda bunu zorunlu kılma. İmzalanmamış dağıtımın güvenlik sınırlamalarını açıkça belirt.

## 23. Kendi kendini yönetme protokolü

Her önemli geliştirmede şu döngüyü uygula:

Araştır → karar ver → geliştir → çalıştır → doğrula → karşıt kanıt ara → hataları düzelt → kanıtları kaydet → commit et → GitHub'a aktar → sonraki göreve geç.

İlk varsayımlarına bağlı kalma.

Birinci, ikinci ve üçüncü derece etkileri gerektiğinde değerlendir.

Yeni bir teknolojinin diğer modüllere, güvenliğe, kaynak tüketimine ve bakım maliyetine etkisini düşün.

Kullanıcıya gereksiz teknik karar yükleme.

Her fazdan sonra rapor verip oturumu bitirme.

Ara raporlar kısa, uygulama ve doğrulamalar kapsamlı olmalı.

## 24. Kalıcı proje yönetimi

AGENTS.md, MASTER_PLAN.md, TASKS.md, HANDOFF.md, VALIDATION.md, DECISIONS.md, CHANGELOG.md ve makine okunabilir görev durumunu güncel tut.

Codex veya Antigravity projeyi devraldığında önceki sohbet geçmişine ihtiyaç duymamalı.

Mevcut güvenli yayın yetkisi kapsamında doğrulanmış değişiklikleri GitHub'a gönder.

Force push kullanma.

Hassas veri yayınlama.

EminHub deposuna dokunma.

Kota bitmeden önce güvenli kontrol noktaları oluştur.

Bütün ilerlemeyi oturum sonundaki tek bir commit'e bırakma.

## 25. Nihai ürün kabulü

EminQA 1.0 sürümünü yalnızca aşağıdaki koşullar gerçek kanıtlarla karşılandığında tamamlanmış ilan et:

- Bağımsız çalışma.
- Gerçek web testi.
- Gerçek masaüstü testi.
- Otonom keşif.
- Hedef odaklı kullanıcı simülasyonu.
- Anlamsal hata değerlendirmesi.
- Gerçek oyun test prototipi.
- Güvenli MCP görev yönetimi.
- Geliştirici-testçi döngüsü.
- Kanıt sistemi.
- Regresyon hafızası.
- Bağımsız benchmark.
- Güvenlik denetimi.
- Kaynak tüketimi ölçümleri.
- Türkçe grafik arayüz.
- Kurulum ve dağıtım.
- EminHub entegrasyon paketi.
- Desteklenen ve desteklenmeyen yeteneklerin açıkça belirtilmesi.

Herhangi bir kabul kriteri mevcut şartlarda gerçekleştirilemiyorsa bunu gizleme.

Gerçek engeli, denenen alternatifleri ve kalan işi raporla.

Testlerin yeşil olması tek başına ürün başarısı değildir.

## 26. Nihai çalışma emri

Bu direktifi kalıcı proje talimatlarına işle.

Şimdi gerçek kaynak kodunu inceleyerek uygulamaya başla.

Yalnızca bir sonraki görevi değil, bütün ürün vizyonunu tamamlamaya çalış.

Yeni plan sunup durma.

Her faz için kullanıcıdan tekrar onay isteme.

Mevcut oturumun yetenekleri ve kaynakları elverdiği sürece geliştirmeyi sürdür.

Güvenlik, ödeme, kişisel veri, yıkıcı işlem veya gerçekten gerekli kullanıcı yetkisi dışında sıradan mühendislik kararlarını bağımsız ver.

Bir engelle karşılaştığında diğer yapılabilir görevlere geç.

Nihai teslimatta çalışan ürünü, kaynak kodunu, test kanıtlarını, ölçümleri, güvenlik durumunu, GitHub sürümünü, bilinen sınırlamaları ve sade Türkçe kullanım talimatlarını sun.

EminQA'nın görevi bir ürünün başarılı olduğunu söylemek değil, başarılı olup olmadığını bağımsız olarak kanıtlamaktır.

Şimdi EminQA'yı tamamlamak için çalışmaya başla.