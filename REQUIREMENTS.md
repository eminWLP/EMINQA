# REQUIREMENTS.md — Temel Gereksinimler

## Fonksiyonel (Faz 1)
- **REQ-01:** `eminqa discover <klasör>` hedef projeyi salt-okunur inceleyip kategori, kanıt sinyalleri, desteklenen yetenekler ve eksik araçları dürüstçe raporlamalı.
- **REQ-02:** Desteklenmeyen proje türleri `UNSUPPORTED` olarak işaretlenmeli; asla `PASS` gösterilmemeli.
- **REQ-03:** `eminqa run --suite <dosya> --target <klasör>` yapay zekâ/LLM olmadan deterministik test paketini çalıştırmalı.
- **REQ-04:** Bağımsız oracle, yalnızca exit code 0 veya uygulamanın kendi `"PASS"` yazısına güvenmemeli; çıktı, JSON alanı, dosya kalıcılığı ve negatif örüntüleri doğrulamalı.
- **REQ-05:** Her çalıştırma `manifest.json`, `report.json`, `report.md` (sade Türkçe), loglar ve `integrity.sha256` üretmeli.
- **REQ-06:** `eminqa verify <run-dir>` kanıt dosyalarının eksikliğini, değişikliğini veya izinsiz ekstra dosyayı tespit edip sıfır dışı çıkış kodu döndürmeli.
- **REQ-07:** `eminqa gate --run-dir <run-dir>` `FAIL`, `BLOCKED`, `INCONCLUSIVE`, `UNSUPPORTED` veya bozuk kanıt durumunda yayını engellemeli.
- **REQ-08:** `eminqa memory` doğrulanmış hataları, tahmini/eski/geçersiz sınıflandırmasıyla kalıcı olarak saklamalı.
- **REQ-09:** `eminqa doctor` yerel ortamı ve LLM-siz çalışabilirliği raporlamalı.

## Fonksiyonel Olmayan
- **NFR-01:** Sıfır zorunlu ücretli API / bulut / Docker / arka plan servisi.
- **NFR-02:** Windows 11 birincil hedef, Rust-first.
- **NFR-03:** Hedef projenin kaynak koduna dokunmamak.
- **NFR-04:** `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test` temiz geçmeli.
