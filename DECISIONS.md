# DECISIONS.md — Mimari Karar Kayıtları (ADR)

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
