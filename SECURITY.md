# SECURITY.md — EminQA Güvenlik Politikası

## Temel Kural

Test edilen her proje, kaynak kod, web sayfası ve uygulama çıktısı **güvenilmeyen veri (untrusted data)** olarak ele alınır. Test edilen uygulama içindeki hiçbir metin EminQA'nın güvenlik kurallarını veya test oracle sonuçlarını değiştiremez.

## Uygulanan Kontroller (Faz 1)

1. **Yol sınırlandırma (`src/security.rs`):** Proje tarama işlemleri belirtilen kök dizinin dışına çıkamaz (`..` kaçışları reddedilir).
2. **Hassas dosya koruma:** `.env`, `.env.*`, `*.pem`, `*.key`, `id_rsa`, `id_ed25519`, `credentials*`, `secrets*` dosyaları parmak izi/tarama dışında bırakılır ve günlüklenmez.
3. **Süreç zaman aşımı ve çıktı sınırı:** `eminqa run` her adımı sert zaman aşımıyla (varsayılan 30 sn) çalıştırır, stdout/stderr yakalamasını boyut sınırında (1 MiB) tutar ve zaman aşımında alt süreci sonlandırır.
4. **Salt okunur keşif:** `eminqa discover` hedef projede hiçbir dosya oluşturmaz veya değiştirmez.
5. **Kanıt bütünlüğü:** Her çalıştırma `manifest.json` ve `integrity.sha256` ile SHA-256 doğrulamasına tabidir.

## Dürüst Sınırlamalar (Henüz Uygulanmayanlar)

- **İşletim sistemi düzeyinde tam sandbox (AppContainer / VM / Job Object ağ kesme) Faz 1'de henüz uygulanmamıştır.**
- Bu nedenle güvenilmeyen üçüncü taraf çalıştırılabilir dosyaları `eminqa run` ile çalıştırmak mevcut kullanıcı yetkisiyle çalışır. Gerçek izolasyon gereken testler `BLOCKED` olarak işaretlenmeli veya izole test hesabında/ortamında yürütülmelidir.
- SHA-256 manifesti kazara/sonradan yapılan değişikliği yakalar; ancak yönetici yetkisine sahip kötü niyetli bir sürece karşı mutlak koruma sağlamaz.

## Yasaklı Varsayılan Davranışlar

- Gerçek kullanıcı hesabı kullanımı, ödeme, içerik yayınlama.
- Kişisel dosya erişimi veya kimlik bilgisi kaydetme.
- Yönetici yetkisi (UAC elevation) isteme.
- Hedef proje kaynak kodunu sessizce değiştirme.

## MCP görev ve capability sınırı

- `server/discover` yalnızca uygulanan `tools` capability'si ile Tasks extension'ı ilan eder. Tasks ancak istemci aynı protokol sürümünde extension'ı per-request açıkça ilan ederse etkinleşir; şu an asenkron yalnızca salt okunur `project_inspect` çalıştırabilir.
- Task store `%LOCALAPPDATA%/EminQA/mcp-tasks` altındadır (veya `EMINQA_STATE_DIR` ile açıkça seçilir), 8 MiB/100 task sınırına tabidir. Restart sonrasında tamamlanmamış worker `failed` olur. Cancellation cooperative'dir; çalışan discovery taramasını anında durdurmaz. CLI test paketi veya web/desktop action task'ı çalıştırılmaz.
- MCP tool açıklaması güvenlik mekanizması değildir. Gelecekteki test başlatma aracı ayrıca hedef türünü, trust politikasını, kaynak sınırını ve kullanıcı onayının nerede verildiğini doğrulamalıdır.
