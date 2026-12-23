# EminHub Entegrasyon Sözleşmesi (v1.0.0)

> **Durum:** Taslak sözleşme. **Gerçek canlı entegrasyon DOĞRULANMADI.**
> EminHub deposuna (`c:\Users\User\Desktop\EminHub`) izinsiz değişiklik yapılmamıştır.

## Gözlemlenen EminHub Gerçeği (2026-12-23, salt okunur inceleme)
- EminHub Studio (`desktop/`) Rust 2024 + WebView2 masaüstü uygulamasıdır.
- EminHub'ın MCP bağlantısı şu anda **dışa yöneliktir** (`eminhub-cli.exe mcp <klasör>` salt okunur araçlar sunar).
- Studio henüz harici MCP sunucularını keşfetmez veya çalıştırmaz.

## Bağımlılık Yönü
EminQA tamamen bağımsız çalışır. EminHub isterse ileride aşağıdaki sürümlenmiş CLI/JSON sözleşmesiyle EminQA'yı çağırabilir:

### 1. Proje Tanıma
```powershell
eminqa.exe discover "<hedef-proje-klasörü>" --json
```
Çıktı: `schema_version: "1.0.0"` içeren `ProjectDiscovery` JSON belgesi.

### 2. Test Çalıştırma
```powershell
eminqa.exe run --suite "<suite.json>" --target "<hedef-proje-klasörü>" --evidence-dir "<kanıt-klasörü>"
```
Çıkış kodları:
- `0`: Tüm zorunlu testler `PASS` ve release gate `Approved`.
- `1`: Test başarısız (`FAIL`) veya `Blocked` / `Inconclusive`.
- `2`: Desteklenmeyen proje/senaryo (`UNSUPPORTED`) veya geçersiz argüman.
- `3`: Güvenlik/bütünlük ihlali veya çalışma hatası.

### 3. Kanıt Doğrulama
```powershell
eminqa.exe verify "<run-dir>"
```

### 4. Yayın Kapısı
```powershell
eminqa.exe gate --run-dir "<run-dir>"
```

## Güvenlik Kuralı
EminHub gelecekte EminQA'yı entegre ederken mevcut yerel onay/izin sınırından geçirmeli; EminQA sonuçlarını kullanıcıya **değiştirmeden** (özellikle `FAIL`, `BLOCKED`, `UNSUPPORTED` durumlarını `PASS`'e çevirmeden) göstermelidir.
