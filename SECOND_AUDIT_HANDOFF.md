# Lyrics Overlay Rust — ikinci bağımsız denetim hazırlığı

Bu belge geliştirici tarafından hazırlanmış kanıt indeksidir, bağımsız denetim sonucu değildir. İlk denetim LO-01–LO-10, denetlenen dal ucu 43703ad46b3081a7a54acbc4c445691984ab76c1. Python referansı ve korunacak main: 5cf7e5d810c4881a4446b470895405194887f4a2.

## Sabit kanıtlar

- Başarılı tam Windows/Linux kabul: [04e6620, CI 49783973620](https://github.com/cisey/lyrics-overlay/actions/runs/49783973620). Windows job 153374131773, Ubuntu job 153374131299. Her platformda 38 birim/entegrasyon, 3 doc, 12 Python, 78/78 sentetik diferansiyel, 9 paket regresyonu, strict fmt/Clippy, release. Windows EXE gerçekten --self-test ile başlatıldı ve 6 çevrimdışı kontrol, PE ve paket doğrulaması geçti.
- [Windows önizleme](https://github.com/cisey/lyrics-overlay/actions/runs/49783973620/artifacts/16993606519): 5.057.581 bayt ZIP; EXE 11.519.488 bayt, SHA256 705a38686d5ffa36195068e32e8462a89b13f22748fdf668ad6adaba76324ada. Bu paket bağlayıcı değişikliğini içermiyor. İmzasız ve deneysel.
- [Mutasyon 49783973590](https://github.com/cisey/lyrics-overlay/actions/runs/49783973590): 4/4, ayrı kaynak kopyasında tam isimli test ve assertion, derleme hatası sayılmaz.
- [RustSec 49779608691](https://github.com/cisey/lyrics-overlay/actions/runs/49779608691): kilitli bağımlılık taraması başarılı, dört uyarı açık. Windows normal/build hedef grafiğinde fxhash ve ttf-parser mevcut, glib ve proc-macro-error yok; tüm kilitteki uyarılar korunur.
- [İlk clean rebuild 49784458599](https://github.com/cisey/lyrics-overlay/actions/runs/49784458599): BAŞARISIZ, aynı 11.518.976 bayt uzunluk, farklı SHA256 (fdd52b12... ve 6a0c65b8...). Ham dosya eşitliği şartı kaldırılmadı.
- [347e5fa kaynak adayı](https://github.com/cisey/lyrics-overlay/commit/347e5fa2c1b59f0dd6c81bbfa15038129a759102): MSVC /Brepro ve /PDBALTPATH ayarları, salt okunur PE karşılaştırma. [Güncel core 49787717051](https://github.com/cisey/lyrics-overlay/actions/runs/49787717051) ve [clean rebuild 49787717074](https://github.com/cisey/lyrics-overlay/actions/runs/49787717074) bu belge hazırlanırken devam ediyor. Sonuçları bağımsız olarak oku; önceki başarıyı bu commite atfetme.

## LO-01–LO-10: ikinci denetimde tekrar sınanacak noktalar

| Bulgu | Geliştirici müdahalesi | Bağımsız denetimde gerekli kontrol |
|---|---|---|
| LO-01 | Manuel cache/ofset engeli, otomatik metadata yeniden doğrulaması, süre ve güven kapısı | Aynı süre A/B/A, yeniden başlatma, hatalı legacy/preview cache, aynı isimli kayıtlar; mutantın assertion'ı |
| LO-02 | Geç süre geldiğinde nesil değişimi, cache bypass, Auto/manual korunması | 0→700, normal jitter, eşik geçişi, eski cevap, süre 0→normal, fiziksel metadata |
| LO-03 | Şema kontrolleri, ara aday kanalı, ayrıntı retry, hata uyarısı | Geçerli boş liste, malformed 200, 429, ilk 503/ikinci başarılı, deadline, iptal, HTML ve canlı kaynak sınırları |
| LO-04 | HTTPS same-origin redirect, otomatik Referer kapalı, veri gönderimi bildirimi | Sahte işaretli anahtarın origin dışına çıkmaması, gerçek transport/redirect ve log kapsamı; canlı anahtar yok |
| LO-05 | Sınırlı fallback bekleme, sabit tie-break, deep varyantlar, düşük güven cache engeli | Ters gecikme sırası, aynı metadata farklı kayıt, deadline etkisi, manuel Next; gerçek sağlayıcı sırası |
| LO-06 | Uzun metin küçültme/hover ve sağ tık ayarlar | 300×220, uzun Unicode, görev çubuğu work area, negatif koordinat ve karma DPI fiziksel açık; opaklık ve UI farklarını kaydet |
| LO-07 | Lock/toolchain, strict locked, hedef bağımlılık ağacı, RustSec, EXE kanıtı, clean rebuild | Ham SHA eşitliği, iki bakım uyarısı, runner/action etiketleri ve formal SBOM boşluğu; ikinci clean rebuild sonucu henüz alınmadı |
| LO-08 | Offline çekirdek self-test ve ölçüm aracı | Fiziksel Win10/11, Spotify/YouTube, iki oyuncu, sleep/resume, uzun süre RSS/CPU, tray/instance; gerçek performans yok |
| LO-09 | 38 unit/integration, 3 doc, 12 legacy, 78 differential, 4 mutation, 9 package, strict fmt | Yeni bağımsız test/mutant; %95 branch coverage ölçülmedi; gerçek GUI/network/migrasyon kabulü açık |
| LO-10 | Başarılı kayıt sonrası dirty temizliği, gerçek başarısız dosya yazma ve retry | Bozuk dosya korunması, başarısızlık ve tekrar, Python dosyası değişmez; UI retry yolu fiziksel açık |

## Denetim kuralları

Önceki denetim kararını ve bütün bulguları kaynak ve yürütme kanıtıyla yeniden değerlendir. Başarısız çalışmayı gizleme. Üretim ve kontrollü önizleme kararını ayır. Canlı servis veya Windows cihazı yoksa sonucu açıkça "doğrulanmadı" yaz. Ücretli servis, kaynak değişikliği, commit/push/merge/release yok. Main kesinlikle korunur. Tam dosya/satır, test ve mutant kanıtı, önem derecesi, kullanıcı etkisi ve çözüm önerisi sun. Sentetik performansı gerçek CPU/RAM diye sunma. Mevcut Python ile 78 fixture eşitliği tüm uygulama eşitliği değildir. Geliştirici takip dosyaları: [AUDIT_REMEDIATION.md](AUDIT_REMEDIATION.md), [DEPENDENCY_REVIEW.md](DEPENDENCY_REVIEW.md), [WINDOWS_RUST_PREVIEW_TEST.md](WINDOWS_RUST_PREVIEW_TEST.md).
