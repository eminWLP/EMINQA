# VALIDATION.md — Gerçek Doğrulama Kayıtları

Son güncelleme: 2026-12-23
Makine: Windows 11 x64 | i5-12400F (6C/12T) | 31.8 GB RAM | RTX 4060 8 GB

## 1. Birim, Statik ve Güvenlik Kontrolleri
- `cargo fmt --check` → exit `0`
- `cargo clippy --all-targets -- -D warnings` → exit `0`
- `cargo test` → **`9 / 9 PASS`** (`0.05s`)
- `cargo build --release` → exit `0` (`4.68s`)
- **Varsayılan fail-closed politikası (`eminqa run` tanpa `--allow-trusted-local`):** `run-1798055362664-21296-0` → tüm 3 test **`Blocked`** (`NeedsHumanReview`, exit `1`). Hiçbir komut çalıştırılmadı.
- **Web adaptörü izolasyonu (`adapters/web/eminqa-web.mjs`):** `acceptDownloads: false`, origin dışı ağ istekleri engelli (`context.route`), yönlendirme origin kontrolü ve `--incognito --disable-extensions` aktif.

## 2. Faz 2 — Gerçek Chrome/Playwright Web Hata Laboratuvarı
- **`eminqa web-explore` (v2, sıfır-LLM):** `11.67 sn`, `0` kontrol sayfası yanlış alarmı, **`8` gerçek bulgu** (`/dead-button`, `/js-crash`, `/broken-network`, `/mobile-overflow`, `/obscured-button`, `/inaccessible`).
- **`eminqa web-run` (`suites/web-lab.json`):** `4.08 sn`, `7/7` kanıt doğrulandı — `WL-01 PASS`, `WL-02/03/04 FAIL` (`Blocked`, exit `1`).

## 3. Faz 3 — Gerçek Windows Masaüstü UIA Laboratuvarı
- **`eminqa desktop-run` (`suites/desktop-lab.json`):**
  - Çalıştırma: `desktop-uia-1798055375812-19388-0` (`3280 ms`)
  - `DL-01` (kontrol WinForms uygulaması: `2+3=5`, dosya kalıcılığı, yanıt veriyor) → **`PASS`** (`1240 ms`, tepe RAM `100.8 MB`)
  - `DL-02` (hatalı WinForms: yanlış hesap `2+3=6`) → **`FAIL`** (`880 ms`, tepe RAM `94.6 MB`)
  - `DL-03` (hatalı WinForms: sahte kayıt mesajı, dosya yok) → **`FAIL`** (`802 ms`, tepe RAM `93.7 MB`)
  - Kanıt doğrulama (`verify`): **`valid: true` (`7/7` dosya, gerçek PNG ekran görüntüleri dahil)**
- **İlk çalıştırmada yakalanıp düzeltilen kendi hatamız:** WinForms'ta `AccessibleName` ayarlamak `AutomationElement.Current.Name` değerini `Text`'ten ayırarak ilk çalışmada `DL-01`'i yanlış pozitif (`F1=0.80`) yaptı. Düzeltildikten sonra:

## 4. Faz 4 — Bağımsız Cevap Anahtarı Puanlaması (`eminqa eval`)
- Değerlendirilen: `desktop-uia-1798055375812-19388-0/report.json` vs `eval/desktop-lab-key.json`
- `total_evaluated`: `3` | `TP`: `2` | `FP`: `0` | `TN`: `1` | `FN`: `0`
- `precision`: `1.0` | `recall`: `1.0` | `f1`: `1.0`
- `model_calls`: `0` | `extra_cost_usd`: `0.0`

> **Dürüstlük notu:** Hem test örnekleri hem de cevap anahtarı aynı ajan tarafından oluşturulduğu için bu sonuç **üçüncü taraf kör benchmark değildir**; kendi iç değerlendirme laboratuvarı ölçümüdür.
