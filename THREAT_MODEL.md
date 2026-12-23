# THREAT_MODEL.md — Tehdit Modeli

| Tehdit ID | Tehdit | Etki | Mevcut Azaltma | Açık Risk / Plan |
|-----------|--------|------|----------------|------------------|
| T1 | Test edilen uygulamanın "PASS" / "ALL TESTS PASSED" yazarak sahte başarı üretmesi | Yüksek | Bağımsız oracle (`src/oracle.rs`): çıkış kodu tek başına yetmez; gerçek çıktı, dosya kalıcılığı ve negatif örüntü kontrol edilir. | Faz 4'te daha geniş kör değerlendirme seti eklenecek. |
| T2 | Proje tarama sırasında `.env` / özel anahtar sızması | Yüksek | `src/security.rs` hassas dosya kalıplarını tarama ve hash dışı bırakır. | Faz 2'de web/DOM günlükleri için regex maskeleme eklenecek. |
| T3 | Path traversal (`../`) ile proje dışı dosyalara erişim | Yüksek | Kök dizin kanonikleştirme ve prefix doğrulaması (`src/security.rs`). | Süreç içi çalışmada OS sandbox yok (bkz. T5). |
| T4 | Kanıt dosyalarının sonradan değiştirilmesi | Orta | `manifest.json` + artifact SHA-256 + `eminqa verify`. | Yönetici yetkili saldırgana karşı imzalı/uzak kopya yok. |
| T5 | Güvenilmeyen test edilen sürecin ağa/dosyalara erişmesi | Yüksek | Zaman aşımı ve süreç sonlandırma mevcut; OS düzeyinde ağ/dosya izolasyonu YOK. | Açık risk: Windows Job Objects / AppContainer Faz 11'de değerlendirilecek. |
| T6 | Prompt injection (uygulama/kaynak metninin test ajanını yönlendirmesi) | Yüksek | Faz 1 tamamen deterministik (LLM yok), bu yüzden prompt injection yüzeyi sıfırdır. | Faz 6'da LLM eklendiğinde katı girdi ayrımı zorunlu olacak. |
| T7 | Sonsuz döngü / kilitlenen uygulama | Orta | Adım başı sert zaman aşımı (`timeout_ms`) + `kill()`. | Alt süreç ağacının tamamının öldürülmesi Windows Job Object ile güçlendirilecek. |
| T8 | İki ajanın aynı anda yazıp çalışmayı bozması | Orta | `AGENTS.md` + `HANDOFF.md` + Git durumu kontrolü. | Dosya kilidi henüz yok. |
