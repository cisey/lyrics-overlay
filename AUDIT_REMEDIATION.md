# Bağımsız denetim düzeltme kaydı
Referans: Dot'un 43703ad46b denetimi. Üretim kabulü yok; main değiştirilmeyecek. Testler gevşetilmeyecek. Her düzeltme CI ve gerektiğinde gerçek Windows kabulü ister.

| Bulgu | İlk müdahale | Açık doğrulama/iş |
|---|---|---|
| LO-01 yüksek | Manual cache/offset yazımını engelle; otomatik cache yalnız bilinen süreli güvenilir senkron kayıt | A/B/A disk roundtrip regresyonu, önceki preview cache temizliği; aynı adlı kayıtlar hâlâ ayırt edilemeyebilir |
| LO-02 yüksek | İlk bilinen süre, >25 s anlamlı fark veya 600 s eşik geçişinde nesil değiştir ve cache bypass; Auto override/Manual koru | Geç süre ve jitter regresyonu; gerçek Windows metadata |
| LO-03 yüksek | Açık | Şema, ayrıntı hatası, kısmi aday/deadline, UI uyarısı |
| LO-04 orta | HTTPS aynı-origin redirect sınırı, otomatik Referer kapalı, UI veri gönderimi bildirimi | Origin birim testi; canlı yönlendirme testi yapılmadı |
| LO-05 orta | LO-01 ile zayıf otomatik cache önlendi | Deterministik tie-break, gecikme sıralaması, varyantlar |
| LO-06 orta | Açık | Work area, karma DPI, uzun metin |
| LO-07 orta | Açık | Cargo.lock, zincir, SBOM, RustSec |
| LO-08 orta | Açık | Gerçek Windows oturumu ve ölçümler |
| LO-09 orta | Yeni hedefli regresyonlar | fmt, kapsam, fiziksel kabul |
| LO-10 düşük | Kirli bayrağı yalnız başarılı kayıtta temizle; hata tekrar denenecek | Geçici disk hatası testi; bozuk dosya koruması |

Bu committeki değişikliklerin CI sonucu henüz alınmadı. Önceki paketin gerçek Windows testi bekliyor. Eski preview cache içindeki manuel hatalı kayıtlar otomatik olarak tanınamaz; yeni temiz Rust profilinde test et veya Rust cache'i temizle. Python dosyalarına dokunma.
