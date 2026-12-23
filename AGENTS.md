# AGENTS.md — EminQA Ajan Çalışma Kuralları

Bu depo **EminQA** projesidir: farklı yazılım projelerini gerçek kullanıcı davranışları üzerinden test eden bağımsız, yerel öncelikli, Rust çekirdekli kalite kontrol platformu.

## Devralma Protokolü (Codex / Antigravity / İnsan)

İşe başlamadan önce sırayla oku:
1. `HANDOFF.md` — son durum, açık sorunlar, sonraki somut görev.
2. `TASKS.md` ve `.eminqa/tasks.json` — makine ve insan okunur görev listesi.
3. `ARCHITECTURE.md` ve `DECISIONS.md` — mimari sınırlar ve alınmış kararlar.
4. `SECURITY.md` ve `THREAT_MODEL.md` — güvenlik kuralları.
5. Gerçek kaynak kodu (`src/`) ve `git status` / `git log`.

**Belgelerle kod çelişirse gerçek durumu (kaynak kodunu ve doğrulama çıktısını) esas al, sonra belgeleri güncelle.**

## Değişmez Kısıtlar

- Zorunlu ücretli API, bulut aboneliği, GPU kiralama veya kredi kartı yok.
- Yapay zekâ kotası bittiğinde klasik test motoru çalışmaya devam etmeli.
- Docker ve sürekli çalışan arka plan servisi zorunlu değil.
- Birincil işletim sistemi: Windows 11.
- Rust-first yaklaşımı; başka dil yalnızca gerekçesi `DECISIONS.md` içinde belgelenerek kullanılabilir.
- EminHub'dan tamamen bağımsız çalışır. **EminHub deposuna izinsiz dokunma.**
- Test edilen projenin kaynak kodunu varsayılan olarak değiştirme.
- Sahte ekran görüntüsü, sahte günlük, uydurulmuş test sonucu veya "yüzde yüz kusursuz" iddiası yasak.
- Atlanan, engellenen veya desteklenmeyen testleri `PASS` olarak raporlama.

## Eşzamanlı Yazma Kuralı

Aynı çalışma alanında iki geliştirici ajan aynı anda yazamaz. İşe başlamadan önce `git status` kontrol et; bitirmeden önce `HANDOFF.md` dosyasını güncelle.

## Doğrulama Komutları

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run -- doctor
```
