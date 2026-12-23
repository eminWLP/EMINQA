# VALIDATION.md — Gerçek Doğrulama Kayıtları

Son güncelleme: 2026-12-23
Makine: Windows 11 x64 | i5-12400F (6C/12T) | 31.8 GB RAM | RTX 4060 8 GB
Araçlar: `rustc 1.100.0 (gnu)`, `rustfmt 1.11.0`, `node v24.19.0`, `playwright-core`, Chrome `159.0.8154.113`
Binary: `target/release/eminqa.exe` (`2.9 MB`)

## 1. Faz 1.1 Bağımsız Denetim ve Güvenilirlik Sonuçları

| Kontrol | Sonuç | Kanıt |
|---------|-------|-------|
| `cargo fmt` | `PASS` (exit `0`) | `rustfmt 1.11.0` kuruldu. |
| `cargo clippy --all-targets -- -D warnings` | `PASS` (exit `0`) | Sıfır uyarı. |
| `cargo test` | `PASS` (`8/8`, `0.06s`) | Unique ID, path traversal, sensitive files, fake pass oracle, tampered/extra/crashed evidence, unproven pass release gate, `--untrusted` refusal. |
| `cargo build --release` | `PASS` (`5.20s`) | `2.9 MB` tek çalıştırılabilir dosya. |

### Faz 1.1 Denetimde Bulunup Düzeltilen Gerçek Sorunlar
1. **Windows symlink/junction/reparse point riski:** `src/security.rs` içine `FILE_ATTRIBUTE_REPARSE_POINT` ve kanonik yol prefix kontrolü eklendi.
2. **Kimlik çakışması (`run_id`, `mem_id`):** Sadece millis yerine `millis + PID + monotonic counter` (`unique_id`) kullanıldı.
3. **Torun süreç sızıntısı:** Zaman aşımında Windows'ta `taskkill /T /F /PID` ile süreç ağacı sonlandırma eklendi (güvenlik sandbox'ı olmadığı açıkça belgelendi).
4. **Güvenilmeyen proje çalıştırma:** `--untrusted` bayrağı eklendi; OS sandbox olmadan kod çalıştırmayı reddedip `BLOCKED` üretir (birim testiyle doğrulandı).
5. **Çökme kurtarma & ekstra dosya tespiti:** `run.in_progress` işaretçisi ve `verify` içinde `run.in_progress` reddi eklendi.
6. **1 MiB çıktı kesilmesi:** `output_truncated` bayrağı eklendi; kesilme varsa sonuç `PASS` yerine `Inconclusive` olur.
7. **`gate` tutarlılığı:** `report.run_id == manifest.run_id` ve `total_cases == cases.len()` zorunlu kılındı.
8. **`doctor` doğruluğu:** `rustfmt`, `npm.cmd` ve yerel `playwright-core` doğru algılanıyor.

## 2. Faz 2 Gerçek Chrome/Playwright Web Hata Laboratuvarı Sonuçları

### A. Sıfır-LLM Otonom Web Keşfi (`eminqa web-explore`, v2)
- Çalıştırma: `web-explore-1798055086058-10116-0` (**11.67 sn**, `0` LLM çağrısı)
- **İlk v1 çalışmasında yakalanıp düzeltilen kendi hatalarımız:**
  - Kök URL normalizasyonu eksikti (`/` iki kez gezilmişti) → düzeltildi.
  - Boş metin girişli kontrol sayfasında (`/` "Kaydet") yanlış alarm (`dead_or_noop_button`) üretildi → düzeltildi.
- **v2 Ham Bulgular (`8` gerçek bulgu, `0` yanlış alarm kontrol sayfasında):**
  - `/dead-button` → `dead_or_noop_button` ("Artır")
  - `/js-crash` → `js_pageerror` (`Cannot read properties of null (reading 'boom')`)
  - `/broken-network` → `network_error` (`HTTP 500 /api/missing`)
  - `/mobile-overflow` → `mobile_overflow` (`scrollWidth=1258px > clientWidth=390px`)
  - `/obscured-button` → `obscured_or_unclickable_button` (`Timeout 1500ms exceeded`)
  - `/inaccessible` → `a11y_empty_button`, `a11y_non_semantic_clickable`, `dead_or_noop_button`
- **Otonom keşfin dürüstçe kaçırdığı anlamsal hatalar (DOM değiştiği için senaryo testi gerektirir):**
  - `/fake-save` (sahte `"Kaydedildi"` mesajı veriyor)
  - `/wrong-math` (`2 + 2 = 5`)
  - `/double-submit` (`1` tıklamada `2` sipariş)

### B. Declarative Gerçek Tarayıcı Senaryoları (`eminqa web-run suites/web-lab.json`)
- Çalıştırma: `web-scenario-1798055036641-15268-0` (**4.08 sn**, `7/7` kanıt geçerli)
- `WL-01` (Kontrol uygulaması: not ekleme + sayfa yenileme kalıcılığı + 390px taşma yok) → **`PASS`** (`1160 ms`)
- `WL-02` (Sahte kayıt formu + yenileme sonrası kalıcılık) → **`FAIL`** (`1117 ms`)
- `WL-03` (Yanlış hesaplama `2 + 2 = 4`) → **`FAIL`** (`600 ms`)
- `WL-04` (Çift gönderim `1 tıklama = 1 sipariş`) → **`FAIL`** (`584 ms`)
- Yayın kararı: **`Blocked`** (exit `1`)

## 3. Toplam Maliyet
- **LLM çağrısı:** `0`
- **Ek parasal maliyet:** `0 TL / $0`
- **Docker / arka plan servisi:** `0`
