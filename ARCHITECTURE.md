# ARCHITECTURE.md — EminQA Sistem Mimarisi

## Temel Prensip

EminQA ayrı bir süreç, ayrı bir depo ve EminHub'dan tamamen bağımsız bir kalite kontrol motorudur. Bağımlılık yönü tek taraflıdır: EminHub (veya Codex / Antigravity) EminQA'yı sürümlenmiş CLI/JSON/MCP sözleşmesi üzerinden çağırır; EminQA hiçbir iç EminHub API'sine bağlı değildir.

## Katmanlı Mimari

```mermaid
flowchart TD
    CLI["CLI (eminqa)"] --> CORE["Core Orchestration"]
    MCP["MCP Server"] --> CORE
    GUI["Windows GUI (Planlandı)"] --> CORE

    CORE --> DISC["Project Discovery (src/discover.rs)"]
    CORE --> SEC["Security Policy (src/security.rs)"]
    CORE --> RUN["Execution Engine (src/runner.rs)"]
    CORE --> MEM["Failure Memory & Tasks (src/memory.rs)"]

    RUN --> ORA["Test Oracle Engine (src/oracle.rs)"]
    RUN --> EVI["Evidence Engine & Hash Manifest (src/evidence.rs)"]
    ORA --> GATE["Release Gate"]
    EVI --> GATE
```

## Mevcut Uygulama Durumu (2026-12-24 kaynak denetimi)

| Katman | Dosya | Durum |
|--------|-------|-------|
| Veri şemaları (v1.0.0) | `src/model.rs` | Uygulandı |
| Güvenlik politikası ve yol sınırları | `src/security.rs` | Uygulandı |
| Proje tanıma sistemi | `src/discover.rs` | Uygulandı |
| Kanıt motoru & SHA-256 manifest | `src/evidence.rs` | Uygulandı |
| Bağımsız test oracle | `src/oracle.rs` | Uygulandı |
| Klasik test çalıştırma motoru | `src/runner.rs` | Uygulandı |
| Kalıcı görev ve hata hafızası | `src/memory.rs` | Uygulandı |
| CLI (`eminqa`) & release gate | `src/main.rs` | Uygulandı; blok/unsupported kapısı var |
| Playwright web adaptörü | `adapters/web/eminqa-web.mjs`, `src/web.rs` | Keşif, senaryo ve state graph/replay var; oracle bazı formlarda dürüstçe `INCONCLUSIVE` |
| Windows masaüstü UIA adaptörü | `adapters/desktop/eminqa-uia.ps1`, `adapters/desktop/discover.ps1`, `src/desktop.rs` | Senaryo eylemleri ve açık PID'de sınırlı salt-okunur UIA keşfi var; otonom desktop world model yok |
| Oyun adaptör sözleşmesi | `docs/GAME_ADAPTER_CONTRACT.md` | Sözleşme hazır; gerçek oyun ajanı yok |
| MCP sunucusu/task lifecycle | `src/mcp.rs`, `src/mcp_tasks.rs` | 2026-07-28 `server/discover`, per-request task opt-in, durable read-only `project_inspect` task, get/cancel; test execution tasks and tasks/update yok |
| Değerlendirme/mutasyon | `src/eval.rs` | TP/FP/TN/FN ve metrikler var; bağımsız kör benchmark yok |
| Regresyon | `src/regression.rs` | FAIL promote çekirdeği var; tam geliştirici döngüsü yok |
| EminHub sözleşme istemcisi | `docs/EMINHUB_CONTRACT.md` | Sözleşme taslağı, canlı entegrasyon doğrulanmadı |
| Türkçe kullanıcı arayüzü | `src/gui.rs` | Düşük kaynaklı yerel Win32 GUI: proje inceleme, açık güven checkbox'lı test başlatma ve test paketi/hedef/kanıt klasörü seçicileri; görsel/erişilebilirlik cilası açık |
| Windows paketleme | `packaging/windows/` | NSIS kullanıcı-scope paketi ve CI kurulum smoke akışı eklendi; `/D` ile test hedefi iki kez uygulanmadı, smoke testi şimdi kurulum registry değerini geçici dizine ayarlıyor |

### Planlanan evrensel test bileşenlerinin mevcut karşılığı

| Bileşen | Mevcut sınır |
|---|---|
| Observation | DOM/UIA gözlemi; kapsam adaptöre bağlı |
| Action | Playwright senaryo/DOM tıklaması ve masaüstü UIA eylemleri; hedef planlayıcı yok |
| World model | Web state graph var; çapraz adaptör ortak dünya modeli yok |
| Goal planning / risk | Henüz uygulanmadı |
| Oracle | CLI bağımsız oracle, web gözlenebilir kalıcılık probe'u, answer-key evaluator; anlamsal doğrulama kapsamı sınırlı |
| Experience | Hata memory ve regression promote çekirdeği; strateji öğrenme/mahremiyet ayrımı sınırlı |
| Evidence | Artifact/hash manifest ve raporlar; hassas içerik redaksiyonu kapsamı tamamlanmadı |
| Orchestration | CLI ve senkron MCP; kurtarılabilir uzun task lifecycle yok |
| Security policy | Fail-closed CLI ve dosya sınırları; AppContainer kodu eklendi fakat güvenlik kabul kilidi kapalı ve gerçek negatif testler eksik |
| Release gate | Kanıtlı PASS koşulu ve bloklayıcı sonuçlar; ürün kabulü için yeterli değil |

## Ücretsiz Yazılım vs Ücretsiz Yapay Zekâ Çıkarımı

- **Ücretsiz yazılım:** EminQA çekirdeği (MIT), Rust araç zinciri, Playwright (Apache-2.0), FlaUI (MIT), `cargo-mutants` (MIT), `proptest` (MIT/Apache-2.0) tamamen ücretsiz ve yerel çalışır.
- **Ücretsiz yapay zekâ çıkarımı:** Ücretsiz LLM kotası sınırlı, değişken ve sağlayıcıya bağlıdır. Bu yüzden EminQA'da test çalıştırma, oracle değerlendirme, kanıt toplama, hash doğrulama ve regresyon kapıları **sıfır LLM** ile çalışır. Yapay zekâ yalnızca ileriki fazlarda isteğe bağlı keşif/yorum katmanı olarak eklenir.

## Test Zekâsı Öncelik Sırası

1. Deterministik otomasyon (`eminqa run`)
2. Doğrulanmış regresyon testleri
3. Kural tabanlı karar verme
4. Durum makineleri
5. Keşif algoritmaları
6. Öğrenilmiş beceriler / hata hafızası (`memory`)
7. İsteğe bağlı yapay zekâ adaptörü
