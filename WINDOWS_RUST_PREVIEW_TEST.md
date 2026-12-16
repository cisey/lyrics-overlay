# Lyrics Overlay — Rust Windows deneme sürümü

Bu belge bir test planıdır; işaretlenmemiş maddeler başarılı kabul edilmez. Mevcut Python sürümü ve main dalı korunur. Rust denemesi için ücretli hizmet veya Python kurulumu gerekmez.

## 1. İndirme

1. [Rust dalı derlemelerini aç](https://github.com/cisey/lyrics-overlay/actions?query=branch%3Arust-migration).
2. En güncel düzeltmeleri içeren, Windows işi ve EXE self-test adımı başarılı çalışmayı seç. Commit kimliğini not et. Eski paketler denetim düzeltmelerinin tamamını içermeyebilir.
3. Artifacts bölümünden **lyrics-overlay-rust-windows-preview** paketini indir. GitHub oturumu gerekebilir. Paket yoksa henüz hazır değildir. Paketler 14 gün saklanır.
4. ZIP'i yeni bir klasöre çıkar. İçindeki SHA256SUMS.txt değerini PowerShell'de `Get-FileHash .\lyrics-overlay.exe -Algorithm SHA256` ile karşılaştır. Aynı değer dosyanın bütünlüğünü doğrular; dijital imza yerine geçmez.
5. Bu, imzasız deneysel bir sürümdür. Windows uyarısı veya güvenlik yazılımı engeli çıkarsa ayrıntıyı not et; güvenlik ayarlarını kapatma.
6. İlk testi mevcut Python uygulaması kapalıyken yap. Rust uygulamasının dosyaları %LOCALAPPDATA%\LyricsOverlayRust altındadır. Python ayar/önbellek dosyaları yalnız okunur. Denemeyi kaldırmak için EXE ve Rust veri klasörü kullanılmadığı zaman silinebilir; Python dosyalarına dokunma.

## 1.1 Çevrimdışı EXE kontrolü

Yeni kabul paketinde release-self-test.json bulunmalıdır. İstersen EXE'nin kendisini PowerShell ile ayrıca sınayabilirsin (rapor dosyası önceden mevcut olmamalı):

```powershell
$p = Start-Process -FilePath .\lyrics-overlay.exe -ArgumentList @('--self-test', 'local-self-test.json') -Wait -PassThru
$p.ExitCode
Get-Content .\local-self-test.json
```

Çıkış kodu 0 ve status passed beklenir. Bu test pencereyi açmaz, ağ kullanmaz, gerçek kullanıcı ayarlarını değiştirmez. Spotify/YouTube veya arayüz kabul testi yerine geçmez.

## 2. Kısa kabul testi (önce bu)

| Test | Beklenen davranış | Sonuç |
|---|---|---|
| EXE çift tık | Pencere açılır, Python gerektirmez | Bekliyor |
| Spotify veya YouTube'da şarkı aç | Başlık/sanatçı algılanır, söz araması başlar | Bekliyor |
| Duraklat / devam ettir | Söz zamanlaması durur / devam eder | Bekliyor |
| İleri / geri sar | Aktif satır yeni zamana geçer | Bekliyor |
| Başka şarkıya geç | Önceki sözler yeni şarkıyı ezmez | Bekliyor |
| Next / Auto / manuel arama | Alternatif veya yeni arama çalışır | Bekliyor |
| Şeffaflık / tema / yazı boyutu | Ayarlar görüntüye yansır | Bekliyor |
| Gizle / tepsiden Show | Pencere geri gelir | Bekliyor |
| Exit / yeniden aç | Ayarlar ve konum korunur | Bekliyor |

Bir sorun görülürse Windows sürümü, oynatıcı, commit, adım ve beklenen/gerçek davranışı not et. Şarkı adı ve API anahtarını paylaşmak zorunlu değildir. Ayarlardaki Local diagnostics penceresi mevcut oturumun kısa tanılama kayıtlarını gösterir.

## 3. Ayrıntılı test matrisi

- [ ] Windows 10 ve Windows 11, temiz bir kullanıcı ortamı.
- [ ] Spotify ve tarayıcıda YouTube; medya oturumu değişimi ve kapanması.
- [ ] Türkçe ve yabancı karakterler; senkronize / tahmini zamanlı / bulunamayan söz.
- [ ] Arama sırasında şarkı değiştirme ve ağ kesintisi; sonradan tekrar bağlanma.
- [ ] 600 saniye üstü video, Auto ile zorla arama; süre ilk başta bilinmiyorsa sonradan geldiğinde yeniden değerlendirme.
- [ ] A şarkısı çalarken B için manuel arama, ardından A'ya otomatik dönme; uygulamayı yeniden açınca A önbelleğinde B görünmemeli.
- [ ] Önceden hatalı önbellek kullanılmışsa Rust cache temizle; Python verilerine dokunma.
- [ ] ±0.5s / ±5s / Reset; satıra tıklama, fare tekerleği, 8 saniye dönüş.
- [ ] Tüm dokuz tema, sekiz vurgu seçeneği, beş boyut, mevcut altı yazı tipi.
- [ ] Şeffaf konturlu yazılar; küçük pencere ve uzun satırların okunabilirliği.
- [ ] Her zaman üstte, sürükleme, boyutlandırma ve 1.2 saniyelik kontrol gizleme.
- [ ] İki monitör (solda/yukarıda), farklı DPI, kenara yapışma, monitör sökülmesi.
- [ ] Sistem tepsisi: Show/Hide/Exit, ikinci örneğin engellenmesi.
- [ ] Rust verileri ayrık kalır; ayar/önbellek içe aktarma; bozuk Rust dosyası korunur.
- [ ] Yerel tanılama, önbellek temizleme, uyku/uyanma.

## 4. Performans

Aynı bilgisayarda Python ve Rust sürümlerini ayrı ayrı çalıştır. Aynı pencere boyutu, tema, müzik ve ekran koşullarında 60 saniye boşta, çalarken, duraklatılmışken ölç. Her durum için üç tekrar önerilir. Ölçüm aracı: [measure-desktop.ps1](rust/tools/measure-desktop.ps1). GitHub Actions sentetik çekirdek ölçümleri gerçek masaüstü RAM/CPU veya sağlayıcı hızını kanıtlamaz.

## 5. Yayın kapısı

Windows derleme, birim ve belge testleri, strict rustfmt/Clippy, kilitli bağımlılıklar, diferansiyel testler, mutasyon denetimi ve EXE self-test başarılı olmalı. RustSec uyarıları belgelenip değerlendirilmeli. İndirilebilir paketin SHA-256 değeri doğrulanmalı. Kısa ve ayrıntılı kabul testlerinin sonuçları kayıt altına alınmalı; bilinen farklar açıkça belgelenmeli. Kullanıcı onayı olmadan main'e birleştirme ya da resmî sürüm yayınlama yok.


## Temiz derleme ile eşleştirilmiş paket

Yeni iş akışında `lyrics-overlay-rust-windows-clean-verified-preview` artifact'i ancak iki ham EXE eşit, aynı EXE'nin self-test'i başarılı ve paket özeti iki clean build ile eşleşirse yüklenir. Bu aynı runner ve aynı hedef yolunda eşitliktir; farklı bilgisayarların eşit EXE üreteceği anlamına gelmez. Mevcut normal core preview ayrı bir kanıttır. Yeni paketler proje LICENSE dosyasını içerir; üçüncü taraf bildirimleri ve formal SBOM tamamlanmış sayılmaz.
