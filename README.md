# 🎵 Lyrics Overlay

**Dil / Language:** [Türkçe](#tr) | [English](#en)

---

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Python](https://img.shields.io/badge/Python-3.8%2B-blue.svg)](https://www.python.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows-0078D6.svg)](https://www.microsoft.com/windows)


### Themes / Temalar

| Forest | Midnight purple |
| :---: | :---: |
| ![Forest theme preview](screenshots/forest.png) | ![Midnight purple theme preview](screenshots/midnight.png) |

| Glacier blue | Sage garden |
| :---: | :---: |
| ![Glacier blue preview](screenshots/mist.png) | ![Sage garden preview](screenshots/sage.png) |

| Lavender cloud | Rose porcelain |
| :---: | :---: |
| ![Lavender cloud preview](screenshots/lavender.png) | ![Rose porcelain preview](screenshots/rose.png) |

| Light | Paper |
| :---: | :---: |
| ![Light theme preview](screenshots/light.png) | ![Paper theme preview](screenshots/paper.png) |

*Actual app screenshots: Forest/Midnight from Python v1.6; light themes from Python v1.7 source preview. Original synthetic sample text; no song is playing. v1.7 is a source update, not a claim that a new executable was published.*

*Gerçek uygulama görüntüleri: Forest/Midnight Python v1.6; açık temalar Python v1.7 kaynak önizlemesi. Özgün sentetik örnek metin; şarkı çalınmıyor. v1.7 kaynak güncellemesidir, yeni EXE yayınlandığı anlamına gelmez.*


### Lyrics entry cue / Söz giriş göstergesi

| Filling line (default) | Three dots | 3–2–1 countdown |
| :---: | :---: | :---: |
| ![Filling line in the real Python overlay](screenshots/entry-cue-line.png) | ![Three dots in the real Python overlay](screenshots/entry-cue-dots.png) | ![Numeric countdown in the real Python overlay](screenshots/entry-cue-countdown.png) |

Settings **Lyrics entry cue**: choose any of the three styles or **Off**. A cue appears during the last three seconds before the first timed line or a sufficiently long gap, never for estimated timing. The existing playback clock and sync offset are used. A long interval is only a next-line cue, not a guarantee of instrumental silence.

Ayarlar **Lyrics entry cue**: ince dolan çizgi (varsayılan), üç nokta, 3–2–1 veya kapalı. İlk girişten veya uzun aradan önce son üç saniyede belirir; tahmini zamanlamada gösterilmez. Uzun ara, kesin enstrümantal sessizlik anlamına gelmez.

*Actual Python pilot UI captures with synthetic placeholder text; no song, music playback or personal desktop capture. [Technical details and tests](ENTRY_CUE.md).*

### Transparent background mode / Şeffaf arka plan modu

| Dark desktop example (Forest) | Light desktop example (Lavender cloud) |
| :---: | :---: |
| ![Actual transparent overlay over a synthetic dark background](screenshots/transparent-dark.png) | ![Actual transparent overlay over a synthetic light background](screenshots/transparent-light.png) |

*Transparent background is a display mode, not a fourteenth theme. Actual Python v1.7 overlay-window captures composited over original synthetic backgrounds using the application's real Windows transparency key; auto-hide controls are active. No music is playing and no personal desktop was captured.*

*Şeffaf arka plan on dördüncü tema değil, temalardan bağımsız bir görüntüleme modudur. Gerçek Python v1.7 pencere görüntüleri uygulamanın Windows şeffaflık anahtarıyla özgün temsili arka planlara yerleştirildi; kontroller otomatik gizleniyor. Şarkı çalmıyor, kişisel masaüstü görüntüsü bulunmuyor.*

<details>
<summary>▶ Silent animated demo / Sessiz hareketli örnek (GIF, 5.6 s)</summary>

![Actual transparent UI with advancing original sample lines over a stationary synthetic background](screenshots/transparent-motion.gif)

Eight actual application frames with a stationary mock workspace window (5.6 seconds per loop): the demo table, chart and navigation stay visible between the advancing lyric lines. No music, personal desktop or real media playback. Static examples above remain available without animation.

Sabit temsili çalışma alanı penceresi üzerinde gerçek uygulamanın sekiz karesi (her döngü 5,6 saniye): örnek tablo, grafik ve menü ilerleyen sözlerin arkasından görünür. Müzik, kişisel masaüstü veya gerçek medya oynatma yoktur. Animasyonsuz örnekler yukarıda.

</details>

<details>
<summary>▶ Pastel background · Georgia + Pink / Pastel arka plan · Georgia + Pembe (GIF, 5.6 s)</summary>

![Actual Georgia text with pink active line over an original minimal pastel background](screenshots/transparent-pastel.gif)

Eight actual application frames with original sample text, a soft stationary pastel background, Georgia type and the Pink active-line setting. Silent, 5.6-second loop. No real media or personal desktop capture.

Özgün örnek metinle sekiz gerçek uygulama karesi; yumuşak sabit pastel arka plan, Georgia yazı tipi ve Pembe etkin satır ayarı. Sessiz, 5,6 saniyelik döngü; gerçek medya veya kişisel masaüstü görüntüsü yok.

</details>

---

<a id="tr"></a>

## Türkçe

Windows üzerinde o an çalan şarkının (YouTube, Spotify veya Windows Medya Denetimlerini destekleyen herhangi bir oynatıcı) senkronize şarkı sözlerini her zaman üstte duran küçük bir pencerede gösteren hafif masaüstü uygulaması.

### Özellikler

- 🎵 **Otomatik şarkı algılama** — Windows Media API (`winrt` / `winsdk`) ile çalan parçayı otomatik yakalar
- 🔍 **Çoklu söz kaynağı** — LRCLIB, NetEase, KuGou, QQ Music, Musixmatch ve (isteğe bağlı `syncedlyrics` ile) Megalobiz ve Genius; yalnızca düz metin varsa tahmini zamanlamayla senkronsuz söz gösterir
- ⏱️ **Gerçek zamanlı senkron sözler** — LRC başlıklarındaki `[offset:...]` etiketlerini de otomatik uygular
- ▸ **Alternatif sonuçlar (`Next ▸`) ve derin arama** — İlk eşleşme uymazsa sıradaki sonuçlara geçer, liste bitince tüm kaynaklarda derin arama yapar
- 🖱️ **Manuel arama ve `Auto` yenileme** — Arama kutusundan manuel arama yapılabilir; **Auto** önbelleği atlayıp yeniden arar (10 dakikadan uzun videolardaki süre filtresini de aşar)
- ⚙️ **Ayarlanabilir gecikme (offset)** — `−5s`, `−0.5s`, `Reset`, `+0.5s`, `+5s` düğmeleriyle ince ayar yapar ve şarkıya özel hatırlar
- 📜 **Fare tekerleğiyle gezinme** — Sözler arasında ileri/geri kaydırır ve 8 saniye sonra otomatik olarak canlı satıra döner
- 👆 **Satıra tıklayarak senkronlama** — Herhangi bir satıra tıklayıp o anı senkron noktası olarak ayarlar
- 🎨 **13 tema** — Dark, Pure black, Midnight purple, Ocean blue, Forest, Sunset, Neon, Light, Paper, Glacier blue, Sage garden, Lavender cloud, Rose porcelain; açık temalarda okunabilir etkin ve pasif satırlar
- 🌈 **8 etkin satır rengi** — Tema vurgusu (Theme accent), Yellow, Orange, Green, Blue, Pink, White, Red
- 🔤 **Özelleştirilebilir yazı tipi** — 6 yazı tipi (`Segoe UI`, `Calibri`, `Georgia`, `Verdana`, `Trebuchet MS`, `Consolas`) ve 5 metin boyutu
- 🪟 **Katman (overlay) özellikleri** — Konturlu metinle şeffaf arka plan modu, fare çıkınca otomatik gizlenen kontroller, opaklık ayarı (`%30` – `%100`), sağ alt köşeden yeniden boyutlandırma ve çoklu monitör destekli ekran kenarına yapışma
- 💾 **Yerel önbellek ve kalıcı ayarlar** — 300 şarkıya kadar söz önbelleği, pencere konumu/boyutu, tema, renk, yazı tipi ve şarkı bazlı offset değerlerini saklar
- 📌 **Sistem tepsisi simgesi** — Show / Hide / Exit menüsü, tek örnek (single-instance) koruması, yüksek DPI uyumluluğu ve dahili log görüntüleyici
- 🚫 **Reklam, takip ve hesap gerektirmez**

### Gereksinimler

- Windows 10 veya Windows 11
- Python 3.8 veya üzeri
- `requirements.txt` içindeki paketler (Python `< 3.12` için otomatik olarak `winsdk`, Python `>= 3.12` için `winrt-Windows.Media.Control` kurar)

### Kurulum

1. Bu depoyu klonlayın veya indirin.
2. Gerekli paketleri kurun:
   ```bash
   pip install -r requirements.txt
   ```
   *(İsteğe bağlı)* Megalobiz ve Genius kaynaklarını da kullanmak isterseniz `syncedlyrics` kurun:
   ```bash
   pip install syncedlyrics
   ```
3. Uygulamayı başlatın:
   ```bash
   python lyrics_overlay.pyw
   ```
   Veya `lyrics_overlay.pyw` dosyasına çift tıklayın.

### Kullanım

- YouTube, Spotify veya desteklenen herhangi bir medya oynatıcıda bir şarkı başlatın.
- Şarkı sözleri otomatik olarak ekrana gelir.
- Yanlış söz gelirse veya senkron kaymışsa:
  - **Next ▸** düğmesiyle alternatif sonuçlar arasında gezinin veya tüm kaynaklarda derin arama başlatın.
  - **Search** kutusuna şarkı adını manuel yazın; **Auto** ile önbelleği atlayıp baştan aratın (10 dakikadan uzun videolarda da çalışır).
  - **±0.5s** / **±5s** düğmeleriyle şarkıya özel senkron ayarı yapın.
  - Söylendiği anda **herhangi bir söz satırına tıklayarak** senkron noktasını ayarlayın.
  - **Fare tekerleği** ile sözlerde yukarı/aşağı gezinin.
- Tema, etkin satır rengi (temanın kendi vurgusu için Theme accent), yazı tipi, metin boyutu, şeffaf arka plan, otomatik gizleme, kenara yapışma, önbellek temizleme ve log dosyası için **⚙** simgesine tıklayın (veya söz alanına sağ tıklayın).
- Pencereyi sistem tepsisine küçültmek için **−**, çıkmak için **✕** simgesine tıklayın.

### Testler

Çevrimdışı birim test paketini çalıştırmak için:

```bash
python -m unittest discover -s tests -v
```

### Ayarlar ve Veri Dosyaları

Tüm kullanıcı verileri `%USERPROFILE%` altında saklanır:

- `%USERPROFILE%\.lyrics_overlay_settings.json` — pencere konumu/boyutu, görünüm tercihleri ve şarkı bazlı offset değerleri
- `%USERPROFILE%\.lyrics_overlay_cache.json` — en fazla 300 şarkı için önbelleğe alınmış sözler
- `%USERPROFILE%\.lyrics_overlay.log` — tanılama log dosyası (~300 KB boyutunda otomatik döndürülür)

Sıfırlamak için `.lyrics_overlay_settings.json` veya `.lyrics_overlay_cache.json` dosyasını silebilir (ya da ayarlar menüsünden **Clear saved lyrics** seçeneğini kullanabilirsiniz).

### Gizlilik

Hesap ve analiz (analytics) yoktur. Şarkı sözü bulmak için medya oynatıcının bildirdiği şarkı adı, sanatçı ve süre bilgisi lrclib.net, music.163.com (NetEase), kugou.com, qq.com ve kuruluysa Musixmatch, Megalobiz ve Genius servislerine gönderilir.

NetEase, KuGou, QQ Music, Musixmatch, Megalobiz ve Genius resmi olmayan arayüzler üzerinden kullanıldığından her an çalışmayı durdurabilir; uygulama kalan kaynaklarla çalışmaya devam eder.

### Lisans

MIT — ayrıntılar için [LICENSE](LICENSE) dosyasına bakın.

### Teşekkürler

- Şarkı sözü kaynakları: [lrclib.net](https://lrclib.net), NetEase Cloud Music, KuGou, QQ Music, Musixmatch ve isteğe bağlı `syncedlyrics` sağlayıcıları
- Kullanılan kütüphaneler: `winrt` / `winsdk`, `musicxmatch-api`, `pystray` ve `Pillow`

### Destek

Projeyi faydalı bulduysanız GitHub üzerinden yıldız vermeyi düşünebilirsiniz!

---

<a id="en"></a>

## English

A lightweight Windows application that displays synced lyrics of the currently playing song (YouTube, Spotify, or any media player that supports Windows Media Controls) in a small always-on-top window.

### Features

- 🎵 **Automatic detection** — Detects the currently playing song via Windows Media API (`winrt` / `winsdk`)
- 🔍 **Multi-source lookup** — LRCLIB, NetEase, KuGou, QQ Music, Musixmatch, plus optional Megalobiz & Genius (via `syncedlyrics`), with automatic fallback to unsynced lyrics using estimated timing
- ⏱️ **Real-time synced lyrics** — Supports `[offset:...]` LRC header tags automatically
- ▸ **Alternative results (`Next ▸`) & deep search** — Cycles through alternative matches and performs a deep search across all sources if needed
- 🖱️ **Manual search & `Auto` refresh** — Search manually via the search box, or click **Auto** to bypass cache and re-search (also overrides the 10-minute duration filter for long tracks)
- ⚙️ **Adjustable offset** — Fine-tune sync with `−5s`, `−0.5s`, `Reset`, `+0.5s`, `+5s`, remembered per song
- 📜 **Mouse-wheel browsing** — Scroll up/down through lyrics and automatically return to the live line after 8 seconds
- 👆 **Click any line to sync** — Click any lyric line to set it as the current sync point
- 🎨 **13 themes** — Dark, Pure black, Midnight purple, Ocean blue, Forest, Sunset, Neon, Light, Paper, Glacier blue, Sage garden, Lavender cloud, Rose porcelain; more legible active and passive lines on light palettes
- 🌈 **8 active-line colors** — Theme accent, Yellow, Orange, Green, Blue, Pink, White, Red
- 🔤 **Custom typography** — 6 fonts (`Segoe UI`, `Calibri`, `Georgia`, `Verdana`, `Trebuchet MS`, `Consolas`) and 5 text sizes
- 🪟 **Overlay polish** — Transparent background mode with outlined text, auto-hiding controls, opacity slider (`30%` – `100%`), bottom-right resize grip, and multi-monitor edge snapping
- 💾 **Local cache & persistent settings** — Caches up to 300 songs and remembers window geometry, theme, color, font, and per-song offsets
- 📌 **System tray icon** — Show / Hide / Exit menu, single-instance guard, high-DPI awareness, and built-in log viewer
- 🚫 **No ads, no tracking, no accounts**

### Requirements

- Windows 10 or Windows 11
- Python 3.8 or newer
- Packages listed in `requirements.txt` (automatically uses `winsdk` on Python `< 3.12` and `winrt-Windows.Media.Control` on Python `>= 3.12`)

### Installation

1. Clone or download this repository.
2. Install the required packages:
   ```bash
   pip install -r requirements.txt
   ```
   *(Optional)* Install `syncedlyrics` as well if you want Megalobiz and Genius fallback sources:
   ```bash
   pip install syncedlyrics
   ```
3. Run the application:
   ```bash
   python lyrics_overlay.pyw
   ```
   Or double-click `lyrics_overlay.pyw`.

### Usage

- Start playing a song on YouTube, Spotify, or any supported media player.
- The lyrics will appear automatically.
- If the wrong lyrics appear or the sync is off:
  - Click **Next ▸** to cycle through alternative results or trigger a deep search across all sources.
  - Use the **Search** box to manually enter the song name, or **Auto** to clear the cache entry and re-search (also works for videos longer than 10 minutes).
  - Use the **±0.5s** / **±5s** buttons to fine-tune the offset (saved per song).
  - **Click any lyric line** at the moment it is sung to set the sync point.
  - Use the **mouse wheel** to scroll through the lyrics.
- Click the **⚙** icon (or right-click the lyrics area) to change the theme, active-line color (choose Theme accent for a theme’s own accent), font, text size, transparent mode, auto-hide controls, edge snapping, clear saved lyrics, or open the log file.
- Click the **−** icon to hide the window to the system tray.
- Click the **✕** icon to exit.

### Tests

Run the offline unit test suite:

```bash
python -m unittest discover -s tests -v
```

### Settings & Data Files

All user data is stored in `%USERPROFILE%`:

- `%USERPROFILE%\.lyrics_overlay_settings.json` — window geometry, appearance preferences, and per-song offsets
- `%USERPROFILE%\.lyrics_overlay_cache.json` — cached lyrics for up to 300 songs
- `%USERPROFILE%\.lyrics_overlay.log` — diagnostic log file (rotated automatically at ~300 KB)

Delete `.lyrics_overlay_settings.json` or `.lyrics_overlay_cache.json` (or use **Clear saved lyrics** in the settings menu) to reset.

### Privacy

There are no accounts and no analytics. To find lyrics, the song title, artist and duration reported by your media player are sent to lrclib.net, music.163.com (NetEase), kugou.com, qq.com and, if installed, Musixmatch, Megalobiz and Genius.

NetEase, KuGou, QQ Music, Musixmatch, Megalobiz and Genius are used through unofficial interfaces, so they may stop working at any time. The application keeps working with the remaining sources.

### License

MIT — see [LICENSE](LICENSE).

### Credits

- Lyrics from [lrclib.net](https://lrclib.net), NetEase Cloud Music, KuGou, QQ Music, Musixmatch, and optional `syncedlyrics` providers
- Built with `winrt` / `winsdk`, `musicxmatch-api`, `pystray`, and `Pillow`

### Support

If you find this project useful, please consider giving it a star on GitHub!
