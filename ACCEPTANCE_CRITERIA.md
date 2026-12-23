# ACCEPTANCE_CRITERIA.md — Kabul Kriterleri

## Faz 1 Tamamlanma Kriterleri
1. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` hatasız geçer.
2. `eminqa doctor` yerel araç zincirini doğru raporlar.
3. `eminqa discover` hem `EminQA` üzerinde (Rust CLI) hem `EminHub` üzerinde (EminHub Studio / salt okunur) doğru tespit yapar ve desteklenmeyen klasörleri dürüstçe `UNSUPPORTED` olarak raporlar.
4. `eminqa run` çalışan kontrol örneğinde (`fixtures/good-calc`) `PASS` ve `Approved` release kararı üretir.
5. `eminqa run` bilerek hatalı örnekte (`fixtures/buggy-calc`) yanlış hesaplama, sahte test başarısı mesajı, kayıp dosya ve çökme hatalarını `FAIL` olarak yakalar ve `Blocked` release kararı üretir.
6. `eminqa verify` bozulmamış kanıt paketini doğrular; bir bayt bile değiştirilen kanıt paketini yakalar ve reddeder.
7. `eminqa memory` hata ekleme, listeleme ve geçersiz kılma (invalidate) işlemlerini kalıcı olarak yapar.
8. Tüm belgeler (`HANDOFF.md`, `VALIDATION.md`, `TASKS.md`, `.eminqa/tasks.json`) gerçek çıktılarla güncellenir.

## Yayın Kapısı Kuralı
- `FAIL`, `BLOCKED`, `UNSUPPORTED`, `INCONCLUSIVE` veya bütünlük hatası varsa yayın engellenir (`exit code != 0`).
