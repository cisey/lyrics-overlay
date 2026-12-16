# İkinci bağımsız teknik denetim talimatı

Depo: https://github.com/cisey/lyrics-overlay
Dal: rust-migration. Sabit kod commit'i: 347e5fa2c1b59f0dd6c81bbfa15038129a759102. Python main referansı: 5cf7e5d810c4881a4446b470895405194887f4a2. Sonraki belge commit'leri kaynak değişikliği değil; kodu belirtilen sabit commit'ten incele.

Önce [SECOND_AUDIT_HANDOFF.md](SECOND_AUDIT_HANDOFF.md), [AUDIT_REMEDIATION.md](AUDIT_REMEDIATION.md), [DEPENDENCY_REVIEW.md](DEPENDENCY_REVIEW.md), [WINDOWS_RUST_PREVIEW_TEST.md](WINDOWS_RUST_PREVIEW_TEST.md) ve önceki kendi raporunu oku. Geliştirici beyanlarını bağımsız kanıt olarak kabul etme.

1. LO-01–LO-10 bulgularını tek tek yeniden üretmeye çalış; giderildi, kısmen giderildi, açık, doğrulanamadı şeklinde ayrı karar ver. Yeni bulguya LO-11 ve sonrası kimlik ata.
2. Kilitli Rust 1.100.1 ile bağımsız olarak fmt, 38 unit/integration, 3 doc, Clippy, 12 Python, 78 differential, 9 paket testi çalıştır. Mevcut testleri kolaylaştırma veya silme. En az üç üretim kodu mutasyonunu izole geçici kopyada çalıştır; doğru assertion ile hata yakalandığını göster. Dört mevcut mutasyonun kapsamını da incele.
3. Güncel Windows ZIP'i indir, CRC, SHA256, PE mimarisi, manifest, EXE self-test ve kaynak SHA'yı doğrula. Canlı GUI testi ile offline self-test'i karıştırma. Başarılı iki temiz derleme hash'ini ve dağıtım EXE hash'inin ondan farklı olduğunu ayrı değerlendir; iki clean build'in eşit olması tüm ortamlarda veya dağıtım EXE'si için eşitlik kanıtı değildir.
4. RustSec'in dört uyarısı, Windows hedefinde kalan iki bakım riski, transitif bağımlılıklar, lisanslar, source/runner/action zinciri, formal SBOM ve coverage boşluğu. Google migrate-to-rust skill'in karşılanmayan kriterlerini açık belirt.
5. Manuel A/B/A, geç metadata 0→700, bozuk 200/429, ara aday timeout, ayrıntı retry, origin redirect, gecikme sırasına bağlı sonuç, legacy dosya güvenliği ve disk retry, UI ve fiziksel Windows test açıklarına özel önem ver. Fiziksel makine veya canlı sağlayıcı yoksa denenmedi olarak işaretle. Gerçek CPU/RAM ile sentetik benchmark'ı ayır.
6. Ücretli hizmet yok; kaynak değiştirme, commit/push/merge/deploy/release yok; main'e dokunma. Test etmediğini yapmış gibi gösterme, hataları hafife alma. Hedef üretim onayı değil, bağımsız karar.

Teslim: LYRICS_OVERLAY_RUST_IKINCI_BAGIMSIZ_DENETIM.md. Her bulguda önem, dosya/satır, teknik kanıt, tekrar adımı, kullanıcı etkisi, düzeltme önerisi. Gerçek test kanıtı ve başarısızlıklar, önceki bulguların durumu, yeni bulgular; sonunda kontrollü Windows denemesi ve Python yerine üretim kullanımı için ayrı kararlar. Kullanıcının kendi PC kabulü ve açık onayı olmadan main merge yapılmaz.
