# VALIDATION.md — Gerçek Doğrulama Kayıtları

Tarih: 2026-12-23
Makine: Windows 11 x64 | i5-12400F (6C/12T) | 31.8 GB RAM | RTX 4060 8 GB
Derleme: `rustc 1.100.0 (stable-x86_64-pc-windows-gnu)` | `target/release/eminqa.exe` (2.8 MB)

## 1. Birim ve Statik Kontroller

| Komut | Sonuç | Not |
|-------|-------|-----|
| `cargo fmt --check` | Çalıştırılamadı | `rustfmt` bileşeni aktif `gnu` toolchain'de kurulu değil (shim var). |
| `cargo clippy --all-targets -- -D warnings` | `PASS` (exit 0) | Sıfır uyarı. |
| `cargo test` | `PASS` (5/5, 0.01s) | Zaman damgası, path traversal, hassas dosya, sahte başarı oracle, kanıt bozulma testleri. |
| `cargo build --release` | `PASS` (11.66s) | `target/release/eminqa.exe` = 2.8 MB. |

## 2. Gerçek Uçtan Uca Öz-Değerlendirme Sonuçları (Ham Sayılar)

| Senaryo | Beklenen | Gerçek | Çıkış Kodu | Kanıt Bütünlüğü |
|---------|----------|--------|------------|-----------------|
| `discover .` (EminQA) | `CliApp` / `Pass` | `CliApp` / `Pass` (33 dosya) | `0` | N/A |
| `discover c:\Users\User\Desktop\EminHub` (salt okunur) | `WindowsDesktop` (EminHub Studio) | `WindowsDesktop` (328 dosya, UI adaptörü eksik notu ile) | `0` | N/A |
| `discover fixtures\unsupported-unknown` | `Unsupported` | `Unsupported` (1 dosya) | `2` | N/A |
| `run suites\good-calc.json` (`fixtures\good-calc`) | 3/3 `Pass`, `Approved` | 3/3 `Pass`, `Approved` | `0` | `evidence/run-1798054603854` (8/8 geçerli) |
| `run suites\buggy-calc.json` (`fixtures\buggy-calc`) | 3 `Fail` + 1 `Inconclusive`, `Blocked` | 3 `Fail` + 1 `Inconclusive`, `Blocked` | `1` | `evidence/run-1798054604042` (10/10 geçerli) |

### Öz-Doğrulama Ölçütleri (Faz 1 Çekirdek Seti — Küçük CLI Örneklemi)
- **Bilinen hata yakalama oranı (buggy-calc):** `3 / 3` (`BC-01`, `BC-02`, `BC-03`)
- **Kontrolsüz sahte başarı reddi:** `1 / 1` (`BC-04` -> `Inconclusive`)
- **Doğru çalışan kontrol örneği yanlış alarm oranı (good-calc):** `0 / 3`
- **Kanıt bozulma tespiti (birim testi):** `1 / 1`
- **Model kullanımı:** `0` token / `0` LLM çağrısı
- **Ek parasal maliyet:** `0 TL / $0`

> Not: Bu sonuçlar yalnızca Faz 1 CLI/oracle/kanıt çekirdeğini doğrular; web (Playwright), Windows UI (FlaUI) ve oyun testleri henüz uygulanmamıştır.
