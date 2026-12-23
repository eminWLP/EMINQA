# RESEARCH.md — Araştırma Bulguları ve Bağımlılık Değerlendirmesi

Araştırma tarihi: 2026-12-23. Pazarlama iddiaları doğrulanmış teknik gerçeklerden ayrılmıştır.

## İncelenen Başlangıç Kaynakları

| Proje / Araç | Lisans | Ücretli Bağımlılık | Windows 11 Uyumu | Durum / Not |
|--------------|--------|--------------------|------------------|-------------|
| `ramenvr/autopilot` | Apache-2.0 (paketlenen fontlar SIL OFL) | Opsiyonel LLM karar modeli gerektirir | Desteklenir (Python backend + WS bridge `ws://127.0.0.1:8765/v1/bridge`) | Düşük gecikmeli oyun testi için adaptif harness ve proje bazlı hafıza yaklaşımı incelendi; EminQA'da harici ücretli model zorunlu yapılmayacak. |
| `microsoft/playwright-mcp` | Apache-2.0 | Yok (Node.js üzerinden yerel çalışır) | Evet | Görsel ekran görüntüsü yerine erişilebilirlik ağacı (accessibility tree) kullanır; token tasarrufu ve determinizm sağlar. Faz 2'de opsiyonel web adaptörü adayı. |
| `microsoft/playwright` | Apache-2.0 | Yok | Evet (Chrome mevcut) | Faz 2 web E2E testi için birincil aday. |
| `microsoft/UFO` | MIT | Varsayılan akışta VLM/LLM ister (örn. GPT-4V) | Evet (Windows UI Automation) | Referans mimari olarak incelendi; LLM zorunluluğu nedeniyle çekirdek bağımlılık yapılmayacak. |
| `FlaUI/FlaUI` | MIT | Yok (.NET/UIA) | Evet (yalnızca Windows) | Faz 3 Windows masaüstü otomasyonu için birincil aday. Bu makinede `dotnet` kurulu ancak runtime kontrolü gerekir. |
| `cargo-mutants` | MIT | Yok | Evet | Rust test kalitesini ölçmek için Faz 4/11 doğrulama aracı (şu an makinede kurulu değil). |
| `proptest` (`proptest-rs`) | MIT OR Apache-2.0 | Yok | Evet | Property-based testing için uygun Rust crate. |
| `serde` / `serde_json` | MIT OR Apache-2.0 | Yok | Evet | Faz 1 çekirdek veri serileştirme. |
| `sha2` | MIT OR Apache-2.0 | Yok | Evet | Faz 1 kanıt manifesti SHA-256 doğrulama. |
| `clap` | MIT OR Apache-2.0 | Yok | Evet | Faz 1 CLI ayrıştırma. |

## Aura Autopilot Mimari Çıkarımı

`ramenvr/autopilot` üç teknik ayağa dayanır:
1. Gerçek zamanlı oyun kararlarını standart LLM gecikmesinden ayıran yerel köprü mimarisi.
2. Oyuna özel adaptif harness üretimi.
3. Proje bazlı kalıcı hafıza (`memory/<project>/runs/`).

EminQA bu fikirlerden **yerel hafıza** ve **LLM'den ayrılmış gerçek zamanlı / deterministik yürütme** prensibini alır; ücretli model bağımlılığını almaz.

## EminHub Doğrudan İnceleme Bulguları (Salt Okunur)

- Depo: `<yerel-EminHub-klasörü>` (değiştirilmedi).
- Ana ürün: `desktop/` (EminHub Studio — Rust 2024 + WebView2 Runtime).
- `src/eminhub/` Python katmanı dondurulmuş uyumluluk katmanıdır.
- Mevcut MCP desteği **dışa yöneliktir** (`eminhub-cli.exe mcp <klasör>` salt okunur listeleme/okuma/arama sunar).
- Studio henüz harici MCP sunucularını keşfedip çalıştırmaz. Bu nedenle `docs/EMINHUB_CONTRACT.md` iç API varsayımı yapmadan CLI/JSON sözleşmesi olarak hazırlanmıştır.

## Yerel Ortam Doğrulaması

- İşletim sistemi: Windows 11 x64
- CPU: Intel Core i5-12400F (6C/12T)
- RAM: 31.8 GB
- GPU: NVIDIA GeForce RTX 4060 (8 GB)
- Rust: `1.100.0` (`stable-x86_64-pc-windows-gnu` aktif, `msvc` kurulu, `clippy` ve `rustfmt` mevcut)
- Node.js: `v24.19.0`, npm `11.17.0`
- Google Chrome: Mevcut (`C:\Program Files\Google\Chrome\Application\chrome.exe`)
- Python: Kurulu değil (yalnızca Windows Store alias'ı mevcut)
- Playwright CLI: Kurulu değil
- `cargo-mutants`: Kurulu değil

## Windows AppContainer ve dağıtım kaynakları (2026-12-24)

- Microsoft [Implementing an AppContainer](https://learn.microsoft.com/en-us/windows/win32/secauthz/implementing-an-appcontainer) ve [UpdateProcThreadAttribute](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-updateprocthreadattribute) belgeleri incelendi. AppContainer SID'si `PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES` ile verilir; capability listesi verilmemesi ağ yeteneklerini açmaz. AppContainer tek başına genel VM/host izolasyonu değildir; EminQA dosya/masaüstü ve süreç negatif testleri geçmeden kod yürütmesini etkinleştirmez.
- [NSIS lisans sayfası](https://nsis.sourceforge.io/License) incelendi. Ana kod zlib/libpng şartlarına sahiptir, NSIS LZMA modülü CPL-1.0 altındadır; paketleme aracı için ücretli hizmet/API gerekmez.
