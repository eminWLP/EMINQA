# Oyun Test Adaptörü Sözleşmesi (Faz 7 Taslağı — v1.0.0)

> **Durum:** Mimari sözleşme. **Canlı Unity/Godot/Unreal adaptörü henüz uygulanmamıştır.**

## Katmanlı Mimari (Aura Autopilot İncelemesinden Çıkarım)

Gerçek zamanlı oyun kontrolü büyük dil modeli (LLM) çağrılarından kesin olarak ayrılır.

### Katman 1 — Gerçek Oyuncu Girdisi & Gözlem
- Gerçek klavye/fare/kontrolcü girdileri.
- Ekran görüntüsü, menü navigasyonu, başlatma/kapatma.
- **Kural:** Oyun içi durumu doğrudan değiştirerek hedefi tamamlamak yasaktır (yalnızca açıkça etiketlenmiş test hazırlığı hariç).

### Katman 2 — Motor Telemetri Adaptörü (Salt Okunur)
- Birincil hedef: **Unity** (genişletilebilir sözleşme: **Godot**, **Unreal Engine**).
- Okunabilir metrikler: FPS, frame-time, oyuncu konumu, çarpışma olayları, fizik anomalileri, sahne yükleme durumu.
- **Ayrım:** Telemetri okumak ile oyun durumunu değiştirmek ayrı izin seviyeleridir.

### Katman 3 — Hedef Odaklı Keşif
- Durum makinesi, davranış ağacı, kural tabanlı karar verme.
- Proje bazlı kalıcı hafıza (`memory`), isteğe bağlı (zorunlu olmayan) LLM yardımı.

## İnsan Doğrulaması Gerektiren Öznel Alanlar
- Eğlence, oyun hissi (game feel), estetik ve denge için otomatik `PASS` verilmez; `NeedsHumanReview` olarak raporlanır.
