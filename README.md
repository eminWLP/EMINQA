# EminQA

Bağımsız, yerel öncelikli, Rust çekirdekli ve kanıt tabanlı kalite kontrol platformu (Windows 11 öncelikli).

> **Durum:** Aktif ürün mühendisliği. Rust CLI, evidence, web/desktop çekirdek adaptörleri ve MCP stdio araçları uygulanmıştır; MCP Tasks yalnızca açık capability sunan istemciler için salt-okunur proje incelemesini asenkron çalıştırır. Gerçek OS sandbox, geniş bağımsız benchmark, gerçek oyun ajanı ve GUI henüz tamamlanmamıştır.

## Temel İlkeler
- **0 TL zorunlu maliyet:** Ücretli API, bulut aboneliği, GPU kiralama veya Docker zorunlu değildir.
- **LLM-siz çalışma:** Yapay zekâ kotası bittiğinde klasik test motoru, oracle, kanıt doğrulama, web/masaüstü adaptörleri ve MCP sunucusu çalışmaya devam eder.
- **Fail-closed güvenlik:** `eminqa run` ve `eminqa desktop-run` varsayılan olarak güvenilmeyen kodu reddeder (`Blocked`); yerel güvenilir çalıştırma için `--allow-trusted-local` gerekir.
- **Sahte başarı yasağı:** Atlanan, engellenen, kesilen veya desteklenmeyen testler `PASS` sayılmaz. Her çalıştırma SHA-256 `manifest.json` + `integrity.sha256` üretir.
- **EminHub'dan bağımsız:** EminHub olmadan tek başına çalışır; entegrasyon sözleşmesi `docs/EMINHUB_CONTRACT.md` dosyasındadır.

## Kurulum ve Derleme (Windows 11)
Gereksinimler: Rust (`cargo`), isteğe bağlı web testleri için Node.js + Google Chrome.

```powershell
cargo build --release
.\target\release\eminqa.exe doctor
```

İsteğe bağlı, kullanıcı hesabına kurulan Windows paketi için ücretsiz NSIS derleyicisi kurulu olmalıdır:
```powershell
.\packaging\windows\Build-WindowsPackage.ps1
```
Paket `dist\EminQA-Setup-0.1.0-x64.exe` altında üretilir; sistem geneline veya `PATH`'e yazmaz. NSIS'in kaynak kodu genel olarak zlib/libpng lisanslıdır; LZMA modülü ayrı CPL-1.0 lisansına sahiptir. Ayrıntı: [NSIS lisansı](https://nsis.sourceforge.io/License).

İsteğe bağlı web adaptörü (`adapters/web/`):
```powershell
cd adapters\web
npm install --no-audit --no-fund
```

## Temel Komutlar
```powershell
# Proje tanıma (salt okunur)
.\target\release\eminqa.exe discover <klasör> --json

# Klasik test paketi (varsayılan fail-closed; güvenilir yerel proje için --allow-trusted-local)
.\target\release\eminqa.exe run --suite suites\good-calc.json --target fixtures\good-calc --allow-trusted-local

# AppContainer deneme yolu (güvenlik kabul kilidi kapalı; hedef komutları BLOCKED)
eminqa run --suite <paket.json> --target <proje> --appcontainer

# Yerel Windows grafik arayüzü
eminqa gui

# Gerçek Chrome/Playwright web keşfi (sıfır-LLM) ve senaryo testi
.\target\release\eminqa.exe web-explore --url http://127.0.0.1:PORT --max-pages 15
.\target\release\eminqa.exe web-run --scenario suites\web-lab.json --base-url http://127.0.0.1:PORT

# Yerleşik Windows UI Automation masaüstü testi (varsayılan fail-closed)
.\target\release\eminqa.exe desktop-run --scenario suites\desktop-lab.json --allow-trusted-local

# Mevcut ve seçtiğiniz masaüstü sürecinin yapısını salt okunur keşfet (PID'yi Görev Yöneticisi'nden alın)
eminqa desktop-discover --pid <PID>

# Kanıt bütünlüğü ve yayın kapısı
.\target\release\eminqa.exe verify <run-dir>
.\target\release\eminqa.exe gate --run-dir <run-dir>

# Ayrı cevap anahtarıyla puanlama (TP/FP/TN/FN/Precision/Recall/F1)
.\target\release\eminqa.exe eval --report <run-dir>\report.json --answer-key eval\desktop-lab-key.json

# Başarısız bir testi kalıcı regresyon paketine dönüştürme
.\target\release\eminqa.exe promote --report <run-dir>\report.json --case <case-id> --out regressions\<id>.json

# Sınırlandırılmış stdio MCP sunucusu (keyfi komut çalıştırmaz)
.\target\release\eminqa.exe mcp
```

MCP modern `server/discover` protokolünü sunar ve eski stdio `initialize` akışını korur. Tasks extension yalnızca istemci güncel sürüm ve extension capability'sini request metadata'sında ilan ederse kullanılır; şu anda asenkron `project_inspect`, `tasks/get` ve cooperative `tasks/cancel` desteklenir. Bu görev test edilen kodu çalıştırmaz. CLI test paketi, web keşfi ve masaüstü eylemi MCP task olarak başlatılamaz. Görev durumu `%LOCALAPPDATA%\EminQA\mcp-tasks` altında saklanır.

## Doğrulama (CI ile aynı)
```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Belgeler
- [ARCHITECTURE.md](ARCHITECTURE.md) — Katmanlı mimari
- [SECURITY.md](SECURITY.md) & [THREAT_MODEL.md](THREAT_MODEL.md) — Güvenlik sınırları ve tehdit modeli
- [VALIDATION.md](VALIDATION.md) — Gerçek doğrulama sonuçları ve dürüst sınırlamalar
- [DECISIONS.md](DECISIONS.md) — Mimari karar kayıtları (ADR)
- [HANDOFF.md](HANDOFF.md) — Ajanlar arası görev devri durumu
- [docs/ENGINEERING_DIRECTIVE_V3.md](docs/ENGINEERING_DIRECTIVE_V3.md) — Kalıcı ürün mühendisliği direktifi
- [docs/EMINHUB_CONTRACT.md](docs/EMINHUB_CONTRACT.md) — EminHub sözleşmesi (canlı entegrasyon henüz doğrulanmadı)

## Lisans
Depo kökündeki [LICENSE](LICENSE) dosyası `MIT` olarak mevcuttur (yayın öncesi proje sahibi onayı önerilir).
