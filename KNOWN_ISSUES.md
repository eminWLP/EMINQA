# KNOWN_ISSUES.md — Mevcut Sınırlamalar

1. **OS sandbox yok:** fail-closed izin politikası ve süreç süresi sınırı OS seviyesinde dosya/ağ izolasyonu sağlamaz. Güvenilmeyen kod izole ortam kanıtı olmadan çalıştırılmaz.
2. **Web kalıcılık oracle'ı kısmi:** DOM ile marker görünmesi ve local/session storage yeniden açma kanıtı verir. Marker veya doğrulanabilir kayıt yüzeyi olmayan genel durum bildirimi `INCONCLUSIVE` kalmalıdır. Sunucu veritabanı, IndexedDB ve çerez verisi doğrudan okunmuyor.
3. **MCP görevleri senkron:** uzun süreli görev için kalıcı start/status/cancel/recovery aracı yok.
4. **Desktop keşfi sınırlı:** UIA adaptörü etkileşir; tam state graph, görsel fallback ve kör masaüstü benchmark yok.
5. **Oyun testi prototipi yok:** yalnızca adaptör sözleşmesi mevcut; Unity ortamı ve gerçek oyun ölçümü doğrulanmadı.
6. **Benchmark bağımsız değil:** mevcut fixtures EminQA deposunda; V3 bağımsız kör değerlendirme hedefi henüz karşılanmadı.
7. **Kaynak ölçümü eksik:** web/desktop keşif için tutarlı CPU/RAM/disk/frame-time ölçüm paketi yok.
8. **Paket/GUI yok:** son kullanıcı Türkçe arayüzü, temiz kurulum, güncelleme ve kaldırma doğrulanmadı.
9. **EminHub canlı entegrasyonu yok:** yalnızca sözleşme taslağı var; EminHub deposuna bu oturumda dokunulmadı.
