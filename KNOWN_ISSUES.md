# KNOWN_ISSUES.md — Bilinen Sorunlar ve Sınırlamalar

1. **OS düzeyinde tam sandbox henüz yok:** `eminqa run` süreçleri zaman aşımı, çıktı sınırı ve çalışma dizini kapsamıyla çalıştırır; ancak Windows AppContainer/VM/ağ engelleme henüz uygulanmadı.
2. **EminHub canlı entegrasyonu doğrulanmadı:** `docs/EMINHUB_CONTRACT.md` hazırlandı; EminHub Studio henüz harici MCP/QA istemcisi çağırmadığı için canlı entegrasyon yapılmadı (izinsiz EminHub değişikliği yapılmadı).
3. **Web, masaüstü ve oyun adaptörleri henüz eklenmedi:** Faz 1 yalnızca klasik CLI/süreç çalıştırma, proje keşfi, bağımsız oracle, kanıt doğrulama ve hafıza katmanını kapsar. `Unity`, `Unreal`, `Godot`, `Mobile`, `Web` ve `Desktop` UI testleri için `discover` dürüstçe eksik adaptör/araç bildirir.
4. **Python ve Playwright bu makinede kurulu değil:** Faz 2 öncesinde Playwright kurulumu gerekecek.
5. **Örnek alt süreç ağacı temizleme:** `child.kill()` yalnızca doğrudan alt süreci sonlandırır; torun süreçler için Windows Job Object Faz 11'de eklenecek.
6. **Ekran görüntüsü/video kaydı:** Faz 2 (Playwright) ve Faz 3 (masaüstü UIA) ile birlikte eklenecek.
