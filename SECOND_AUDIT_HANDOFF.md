# Lyrics Overlay Rust — ikinci bağımsız denetim hazırlığı

Bu belge geliştirici tarafından hazırlanmış kanıt indeksidir, bağımsız denetim sonucu değildir. İlk denetim LO-01–LO-10, denetlenen dal ucu 43703ad46b3081a7a54acbc4c445691984ab76c1. Python referansı ve korunacak main: 5cf7e5d810c4881a4446b470895405194887f4a2.

## Sabit kanıtlar

- Başarılı tam Windows/Linux kabul: [04e6620, CI 49783973620](https://github.com/cisey/lyrics-overlay/actions/runs/49783973620). Windows job 153374131773, Ubuntu job 153374131299. Her platformda 38 birim/entegrasyon, 3 doc, 12 Python, 78/78 sentetik diferansiyel, 9 paket regresyonu, strict fmt/Clippy, release. Windows EXE gerçekten --self-test ile başlatıldı ve 6 çevrimdışı kontrol, PE ve paket doğrulaması geçti.
- [Windows önizleme](https://github.com/cisey/lyrics-overlay/actions/runs/49783973620/artifacts/16993606519): 5.057.581 bayt ZIP; EXE 11.519.488 bayt, SHA256 705a38686d5ffa36195068e32e8462a89b13f22748fdf668ad6adaba76324ada. Bu paket bağlayıcı değişikliğini içermiyor. İmzasız ve deneysel.
- [Mutasyon 49783973590](https://github.com/cisey/lyrics-overlay/actions/runs/49783973590): 4/4, ayrı kaynak kopyasında tam isimli test ve assertion, derleme hatası sayılmaz.
- [RustSec 49779608691](https://github.com/cisey/lyrics-overlay/actions/runs/49779608691): kilitli bağımlılık taraması başarılı, dört uyarı açık. Windows normal/build hedef grafiğinde fxhash ve ttf-parser mevcut, glib ve proc-macro-error yok; tüm kilitteki uyarılar korunur.
- [İlk clean rebuild 49784458599](https://github.com/cisey/lyrics-overlay/actions/runs/49784458599): BAŞARISIZ, aynı 11.518.976 bayt uzunluk, farklı SHA256 (fdd52b12... ve 6a0c65b8...). Ham dosya eşitliği şartı kaldırılmadı.
- [347e5fa kaynak adayı](https://github.com/cisey/lyrics-overlay/commit/347e5fa2c1b59f0dd6c81bbfa15038129a759102): MSVC /Brepro ve /PDBALTPATH ayarları, salt okunur PE karşılaştırma. [Güncel core 49787717051](https://github.com/cisey/lyrics-overlay/actions/runs/49787717051) ve [clean rebuild 49787717074](https://github.com/cisey/lyrics-overlay/actions/runs/49787717074) tamamlandı ve başarılı; ayrıntılı güncel kanıtlar aşağıda. Sonuçları bağımsız olarak oku.

## LO-01–LO-10: ikinci denetimde tekrar sınanacak noktalar

| Bulgu | Geliştirici müdahalesi | Bağımsız denetimde gerekli kontrol |
|---|---|---|
| LO-01 | Manuel cache/ofset engeli, otomatik metadata yeniden doğrulaması, süre ve güven kapısı | Aynı süre A/B/A, yeniden başlatma, hatalı legacy/preview cache, aynı isimli kayıtlar; mutantın assertion'ı |
| LO-02 | Geç süre geldiğinde nesil değişimi, cache bypass, Auto/manual korunması | 0→700, normal jitter, eşik geçişi, eski cevap, süre 0→normal, fiziksel metadata |
| LO-03 | Şema kontrolleri, ara aday kanalı, ayrıntı retry, hata uyarısı | Geçerli boş liste, malformed 200, 429, ilk 503/ikinci başarılı, deadline, iptal, HTML ve canlı kaynak sınırları |
| LO-04 | HTTPS same-origin redirect, otomatik Referer kapalı, veri gönderimi bildirimi | Sahte işaretli anahtarın origin dışına çıkmaması, gerçek transport/redirect ve log kapsamı; canlı anahtar yok |
| LO-05 | Sınırlı fallback bekleme, sabit tie-break, deep varyantlar, düşük güven cache engeli | Ters gecikme sırası, aynı metadata farklı kayıt, deadline etkisi, manuel Next; gerçek sağlayıcı sırası |
| LO-06 | Uzun metin küçültme/hover ve sağ tık ayarlar | 300×220, uzun Unicode, görev çubuğu work area, negatif koordinat ve karma DPI fiziksel açık; opaklık ve UI farklarını kaydet |
| LO-07 | Lock/toolchain, strict locked, hedef bağımlılık ağacı, RustSec, EXE kanıtı, clean rebuild | Ham SHA eşitliği, iki bakım uyarısı, runner/action etiketleri ve formal SBOM boşluğu; aynı runner/path için ikinci clean rebuild geçti; dağıtım EXE hash'iyle eşitlik ve farklı makineler açık |
| LO-08 | Offline çekirdek self-test ve ölçüm aracı | Fiziksel Win10/11, Spotify/YouTube, iki oyuncu, sleep/resume, uzun süre RSS/CPU, tray/instance; gerçek performans yok |
| LO-09 | 38 unit/integration, 3 doc, 12 legacy, 78 differential, 4 mutation, 9 package, strict fmt | Yeni bağımsız test/mutant; %95 branch coverage ölçülmedi; gerçek GUI/network/migrasyon kabulü açık |
| LO-10 | Başarılı kayıt sonrası dirty temizliği, gerçek başarısız dosya yazma ve retry | Bozuk dosya korunması, başarısızlık ve tekrar, Python dosyası değişmez; UI retry yolu fiziksel açık |

## Denetim kuralları

Önceki denetim kararını ve bütün bulguları kaynak ve yürütme kanıtıyla yeniden değerlendir. Başarısız çalışmayı gizleme. Üretim ve kontrollü önizleme kararını ayır. Canlı servis veya Windows cihazı yoksa sonucu açıkça "doğrulanmadı" yaz. Ücretli servis, kaynak değişikliği, commit/push/merge/release yok. Main kesinlikle korunur. Tam dosya/satır, test ve mutant kanıtı, önem derecesi, kullanıcı etkisi ve çözüm önerisi sun. Sentetik performansı gerçek CPU/RAM diye sunma. Mevcut Python ile 78 fixture eşitliği tüm uygulama eşitliği değildir. Geliştirici takip dosyaları: [AUDIT_REMEDIATION.md](AUDIT_REMEDIATION.md), [DEPENDENCY_REVIEW.md](DEPENDENCY_REVIEW.md), [WINDOWS_RUST_PREVIEW_TEST.md](WINDOWS_RUST_PREVIEW_TEST.md).

## 16 Aralık 2026 — güncel kabul kanıtları

Denetlenecek sabit kaynak commit: **347e5fa2c1b59f0dd6c81bbfa15038129a759102**. Sonraki değişiklikler yalnız belge. [Core CI 49787717051](https://github.com/cisey/lyrics-overlay/actions/runs/49787717051) her iki platformda başarıyla tamamlandı (Windows job 153387005409; Ubuntu job 153387005780). Her platformda 38 unit/integration, 3 doctest, 12 legacy Python, 78/78 differential, 9 paket regresyonu, strict fmt/Clippy, locked release. Windows gerçek EXE çalıştırma ile altı offline-core self-test, PE/manifest, paket yükleme ve benchmark geçti.

- Güncel [Windows önizleme ZIP](https://github.com/cisey/lyrics-overlay/actions/runs/49787717051/artifacts/16995491868), 5057711 bayt, ZIP SHA256 4c2ffc74a3ce69c29aa06bae681a068a9a4efb6ffbf6e329dc1cc82642298425; EXE 11519488 bayt SHA256 c40079f89eb271560aa3a61cbe7fab5b64190faaded6c957e85062dd38606ecb. Artifact bitişi 2026-12-30 11:48:20 UTC. CI log ve artifact metadata doğrulandı; bağımsız denetçi ZIP'i ayrıca indirip incelemeli.
- [Clean rebuild 49787717074](https://github.com/cisey/lyrics-overlay/actions/runs/49787717074) job 153387005051 başarıyla tamamlandı. Aynı runner/path üzerinde temiz iki explicit x86_64-pc-windows-msvc build 11518976 bayt, her ikisi SHA256 8375986534b857e044e5bc0acd9aef0faad8103394d59c0a17362c05e779b5fd. Ham PE kıyaslaması identical=true, different_bytes=0. [Karşılaştırma kanıtı](https://github.com/cisey/lyrics-overlay/actions/runs/49787717074/artifacts/16995645884).
- ÖNEMLİ: clean rebuild hash'i dağıtım EXE hash'iyle aynı değil. Clean job explicit --target, farklı target path/runner image ve SOURCE_DATE_EPOCH kullanır. Bu iki temiz build'in kendi arasında eşitliğini kanıtlar; dağıtılan EXE'nin farklı runner veya başka makinede birebir yeniden üretildiğini kanıtlamaz. Farkın kesin nedenini ölçmeden varsayma. İlk başarısız karşılaştırma 49784458599 kayıtta tutulur.
- Sentetik çekirdek medyanı Windows Python 51.1016 ms / Rust 13.6463 ms (~3.74x); Linux 40.672594 ms / 6.347733 ms (~6.41x). Gerçek GUI, CPU/RSS, canlı ağ performansı değildir.
- 4/4 mutasyon kanıtı 04e6620 kaynaklı 49783973590; sonrasında Rust üretim/test mantığı değişmedi, derleme ayarı/PE aracı ve belgeler değişti. Yine de bunu 347e5fa üzerinde yeni mutasyon yürütmesi gibi sunma.
- Açık: fiziksel Windows GUI/WinRT/Spotify/YouTube, karma DPI/work area, canlı sağlayıcılar ve redirect, gerçek performans, formal SBOM, %95 branch coverage, fxhash/ttf-parser bakım uyarıları, dağıtım EXE'sinin makineler arası yeniden üretimi. Main korunuyor.
