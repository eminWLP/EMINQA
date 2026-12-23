# ARCHITECTURE.md — EminQA Sistem Mimarisi

## Temel Prensip

EminQA ayrı bir süreç, ayrı bir depo ve EminHub'dan tamamen bağımsız bir kalite kontrol motorudur. Bağımlılık yönü tek taraflıdır: EminHub (veya Codex / Antigravity) EminQA'yı sürümlenmiş CLI/JSON/MCP sözleşmesi üzerinden çağırır; EminQA hiçbir iç EminHub API'sine bağlı değildir.

## Katmanlı Mimari

```mermaid
flowchart TD
    CLI["CLI (eminqa)"] --> CORE["Core Orchestration"]
    MCP["MCP Server (Faz 8 - Planlandı)"] --> CORE
    GUI["Opsiyonel Arayüz (Faz 10 - Planlandı)"] --> CORE

    CORE --> DISC["Project Discovery (src/discover.rs)"]
    CORE --> SEC["Security Policy (src/security.rs)"]
    CORE --> RUN["Execution Engine (src/runner.rs)"]
    CORE --> MEM["Failure Memory & Tasks (src/memory.rs)"]

    RUN --> ORA["Test Oracle Engine (src/oracle.rs)"]
    RUN --> EVI["Evidence Engine & Hash Manifest (src/evidence.rs)"]
    ORA --> GATE["Release Gate"]
    EVI --> GATE
```

## Mevcut Uygulama Durumu (Faz 1 Çekirdek)

| Katman | Dosya | Durum |
|--------|-------|-------|
| Veri şemaları (v1.0.0) | `src/model.rs` | Uygulandı |
| Güvenlik politikası ve yol sınırları | `src/security.rs` | Uygulandı |
| Proje tanıma sistemi | `src/discover.rs` | Uygulandı |
| Kanıt motoru & SHA-256 manifest | `src/evidence.rs` | Uygulandı |
| Bağımsız test oracle | `src/oracle.rs` | Uygulandı |
| Klasik test çalıştırma motoru | `src/runner.rs` | Uygulandı |
| Kalıcı görev ve hata hafızası | `src/memory.rs` | Uygulandı |
| CLI (`eminqa`) & release gate | `src/main.rs` | Uygulandı |
| Playwright web adaptörü | Faz 2 | Planlandı |
| Windows masaüstü (UIA/FlaUI) adaptörü | Faz 3 | Planlandı |
| Oyun adaptörleri (katmanlı) | Faz 7 | Planlandı |
| MCP sunucusu | Faz 8 | Planlandı |
| EminHub sözleşme istemcisi | Faz 9 | Sözleşme hazır, canlı entegrasyon doğrulanmadı |
| Türkçe kullanıcı arayüzü | Faz 10 | Planlandı |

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
