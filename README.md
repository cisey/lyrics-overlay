# 🎵 Lyrics Overlay

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Python](https://img.shields.io/badge/Python-3.8%2B-blue.svg)](https://www.python.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows-0078D6.svg)](https://www.microsoft.com/windows)

![Lyrics Overlay Screenshot](screenshot.png)

<details open>
<summary><strong>🇹🇷 Türkçe Dokümantasyon (Aç / Kapat)</strong></summary>

Şu anda çalan şarkının (YouTube, Spotify veya Windows Medya Denetimlerini destekleyen herhangi bir medya oynatıcının) senkronize şarkı sözlerini küçük ve her zaman üstte duran bir pencerede gösteren hafif bir Windows uygulamasıdır.

## ✨ Özellikler

- 🎵 Windows Medya API (`winrt` / `winsdk`) üzerinden çalan şarkıyı **otomatik algılama**
- 🔍 **Çoklu kaynak araması**: LRCLIB, NetEase, KuGou, QQ Music, Musixmatch ve isteğe bağlı (`syncedlyrics` ile) Megalobiz & Genius; senkronize söz bulunamazsa tahmini zamanlamayla senkronize olmayan sözlere otomatik geçiş
- ⏱️ `[offset:...]` LRC başlık etiketi destekli **gerçek zamanlı senkronize şarkı sözleri**
- 🔁 İlk eşleşme doğru değilse **alternatif sonuçlar (`Next ▸`) ve tüm kaynaklarda derin arama**
- 🖱️ **Manuel arama ve `Auto` yenileme** (**Auto** butonuna basmak uzun parçalar için 10 dakikalık süre filtresini de devre dışı bırakır)
- ⚙️ Şarkı bazında hatırlanan **ayarlanabilir kaydırma (offset)** (`−5s`, `−0.5s`, `Reset`, `+0.5s`, `+5s`)
- 📜 8 saniye sonra otomatik olarak canlı satıra dönen **fare tekerleği ile gezinme**
- 👆 Mevcut senkron noktası olarak ayarlamak için **herhangi bir satıra tıklama**
- 🎨 **9 tema**: Dark, Pure black, Midnight purple, Ocean blue, Forest, Sunset, Neon, Light, Paper
- 🌈 **8 aktif satır rengi seçeneği**: Theme accent, Yellow, Orange, Green, Blue, Pink, White, Red
- 🔤 **Özel tipografi**: 6 yazı tipi (`Segoe UI`, `Calibri`, `Georgia`, `Verdana`, `Trebuchet MS`, `Consolas`) ve 5 metin boyutu
- 🪟 **Katman (overlay) iyileştirmeleri**: Kenarlıklı metinli şeffaf arka plan modu, otomatik gizlenen kontroller, opaklık kaydırıcısı (`30%` – `100%`), sağ alt boyutlandırma tutamacı ve çoklu monitör kenar yapışması
- 💾 **Yerel şarkı sözü önbelleği ve kalıcı ayarlar** (konum, boyut, opaklık, tema, renk, yazı tipi, şarkı bazlı kaydırmalar)
- 📌 Göster / Gizle / Çıkış seçenekli **sistem tepsisi simgesi** ve tek örnek (single-instance) koruması
- 🖥️ **Yüksek DPI (High-DPI) uyumlu**; reklam, takip ve hesap gerektirmez

## 📋 Gereksinimler

- Windows 10 veya Windows 11
- Python 3.8 veya üzeri
- `requirements.txt` dosyasında listelenen paketler (Python `< 3.12` sürümünde otomatik olarak `winsdk`, Python `>= 3.12` sürümünde `winrt-Windows.Media.Control` kullanır)

## 🚀 Kurulum

1. Bu depoyu klonlayın veya indirin.

2. Gerekli paketleri yükleyin:

   ```bash
   pip install -r requirements.txt
   ```

   *(İsteğe bağlı)* Megalobiz ve Genius yedek kaynaklarını da istiyorsanız `syncedlyrics` paketini kurun:

   ```bash
   pip install syncedlyrics
   ```

3. Uygulamayı çalıştırın:

   ```bash
   python lyrics_overlay.pyw
   ```

   Veya `lyrics_overlay.pyw` dosyasına çift tıklayın.

## 🎮 Kullanım

- YouTube, Spotify veya desteklenen herhangi bir medya oynatıcıda şarkı çalmaya başlayın.
- Şarkı sözleri otomatik olarak görünür.
- Yanlış şarkı sözleri gelirse veya senkron kayarsa:
  - Alternatif sonuçlar arasında geçiş yapmak veya tüm kaynaklarda derin arama başlatmak için **Next ▸** düğmesine tıklayın.
  - Şarkı adını elle girmek için **Search** kutusunu veya önbellek kaydını temizleyip yeniden aramak için **Auto** düğmesini kullanın (10 dakikadan uzun videolar için de çalışır).
  - Kaydırmayı ince ayarlamak için **±0.5s** / **±5s** düğmelerini kullanın (şarkı bazında kaydedilir).
  - Mevcut senkron noktası yapmak için **herhangi bir şarkı sözü satırına tıklayın**.
  - Sözler arasında kaydırma yapmak için **fare tekerleğini** kullanın.
- Tema, aktif satır rengi, yazı tipi, metin boyutu, şeffaf mod, otomatik gizlenen kontroller, kenar yapışması, kayıtlı sözleri temizleme veya günlük dosyasını açma işlemleri için **⚙** simgesine tıklayın (veya şarkı sözü alanına sağ tıklayın).
- Pencereyi sistem tepsisine gizlemek için **−** simgesine tıklayın.
- Çıkmak için **✕** simgesine tıklayın.

## ⚙️ Ayarlar ve Veri Dosyaları

Tüm kullanıcı verileri `%USERPROFILE%` dizininde saklanır:

- `%USERPROFILE%\.lyrics_overlay_settings.json` — pencere geometrisi, görünüm tercihleri ve şarkı bazlı kaydırmalar
- `%USERPROFILE%\.lyrics_overlay_cache.json` — en fazla 300 şarkı için önbelleğe alınmış sözler
- `%USERPROFILE%\.lyrics_overlay.log` — tanı günlük dosyası (~300 KB civarında otomatik döndürülür)

Sıfırlamak için `.lyrics_overlay_settings.json` veya `.lyrics_overlay_cache.json` dosyasını silin (ya da ayarlar menüsündeki **Clear saved lyrics** seçeneğini kullanın).

## 🔒 Gizlilik

Hesap veya analitik yoktur. Şarkı sözlerini bulmak için medya oynatıcınız tarafından bildirilen şarkı adı, sanatçı ve süre bilgileri `lrclib.net`, `music.163.com` (NetEase), `kugou.com`, `qq.com` adreslerine ve yüklüyse Musixmatch, Megalobiz ile Genius kaynaklarına gönderilir.

NetEase, KuGou, QQ Music, Musixmatch, Megalobiz ve Genius resmi olmayan arayüzler üzerinden kullanıldığı için herhangi bir zamanda çalışmayı durdurabilir. Uygulama kalan kaynaklarla çalışmaya devam eder.

## 📄 Lisans

Bu proje MIT Lisansı ile lisanslanmıştır — ayrıntılar için [LICENSE](LICENSE) dosyasına bakın.

## 🙏 Teşekkürler

- LRCLIB, NetEase, KuGou, QQ Music, Musixmatch ve isteğe bağlı `syncedlyrics` sağlayıcılarından alınan şarkı sözleri
- `winrt` / `winsdk`, `musicxmatch-api`, `pystray` ve `Pillow` ile geliştirilmiştir

## ⭐ Destek

Bu projeyi faydalı bulduysanız GitHub'da yıldız vermeyi düşünebilirsiniz!

</details>

---

<details>
<summary><strong>🇬🇧 English Documentation (Open / Close)</strong></summary>

A lightweight Windows application that displays synced lyrics of the currently playing song (YouTube, Spotify, or any media player that supports Windows Media Controls) in a small always-on-top window.

## ✨ Features

- 🎵 **Automatic detection** of the currently playing song via Windows Media API (`winrt` / `winsdk`)
- 🔍 **Multi-source lookup**: LRCLIB, NetEase, KuGou, QQ Music, Musixmatch, plus optional Megalobiz & Genius (via `syncedlyrics`), with automatic fallback to unsynced lyrics using estimated timing
- ⏱️ **Real-time synced lyrics** with `[offset:...]` LRC header tag support
- 🔁 **Alternative results (`Next ▸`) & deep search** across all sources if the first match isn't right
- 🖱️ **Manual search & `Auto` refresh** (clicking **Auto** also overrides the 10-minute duration filter for long tracks)
- ⚙️ **Adjustable offset** (`−5s`, `−0.5s`, `Reset`, `+0.5s`, `+5s`) remembered per song
- 📜 **Mouse-wheel browsing** that automatically returns to the live line after 8 seconds
- 👆 **Click any line** to set it as the current sync point
- 🎨 **9 themes**: Dark, Pure black, Midnight purple, Ocean blue, Forest, Sunset, Neon, Light, Paper
- 🌈 **8 active-line color options**: Theme accent, Yellow, Orange, Green, Blue, Pink, White, Red
- 🔤 **Custom typography**: 6 fonts (`Segoe UI`, `Calibri`, `Georgia`, `Verdana`, `Trebuchet MS`, `Consolas`) and 5 text sizes
- 🪟 **Overlay polish**: Transparent background mode with outlined text, auto-hiding controls, opacity slider (`30%` – `100%`), bottom-right resize grip, and multi-monitor edge snapping
- 💾 **Local lyrics cache & persistent settings** (position, size, opacity, theme, color, font, per-song offsets)
- 📌 **System tray icon** with Show / Hide / Exit and single-instance protection
- 🖥️ **High-DPI aware** and no ads, no tracking, no accounts

## 📋 Requirements

- Windows 10 or Windows 11
- Python 3.8 or newer
- Packages listed in `requirements.txt` (automatically uses `winsdk` on Python `< 3.12` and `winrt-Windows.Media.Control` on Python `>= 3.12`)

## 🚀 Installation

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

## 🎮 Usage

- Start playing a song on YouTube, Spotify, or any supported media player.
- The lyrics will appear automatically.
- If the wrong lyrics appear or the sync is off:
  - Click **Next ▸** to cycle through alternative results or trigger a deep search across all sources.
  - Use the **Search** box to manually enter the song name, or **Auto** to clear the cache entry and re-search (also works for videos longer than 10 minutes).
  - Use the **±0.5s** / **±5s** buttons to fine-tune the offset (saved per song).
  - **Click any lyric line** to set it as the current sync point.
  - Use the **mouse wheel** to scroll through the lyrics.
- Click the **⚙** icon (or right-click the lyrics area) to change the theme, active-line color, font, text size, transparent mode, auto-hide controls, edge snapping, clear saved lyrics, or open the log file.
- Click the **−** icon to hide the window to the system tray.
- Click the **✕** icon to exit.

## ⚙️ Settings & Data Files

All user data is stored in `%USERPROFILE%`:

- `%USERPROFILE%\.lyrics_overlay_settings.json` — window geometry, appearance preferences, and per-song offsets
- `%USERPROFILE%\.lyrics_overlay_cache.json` — cached lyrics for up to 300 songs
- `%USERPROFILE%\.lyrics_overlay.log` — diagnostic log file (rotated automatically at ~300 KB)

Delete `.lyrics_overlay_settings.json` or `.lyrics_overlay_cache.json` (or use **Clear saved lyrics** in the settings menu) to reset.

## 🔒 Privacy

There are no accounts and no analytics. To find lyrics, the song title, artist and duration reported by your media player are sent to lrclib.net, music.163.com (NetEase), kugou.com, qq.com and, if installed, Musixmatch, Megalobiz and Genius.

NetEase, KuGou, QQ Music, Musixmatch, Megalobiz and Genius are used through unofficial interfaces, so they may stop working at any time. The application keeps working with the remaining sources.

## 📄 License

This project is licensed under the MIT License — see the [LICENSE](LICENSE) file for details.

## 🙏 Credits

- Lyrics from LRCLIB, NetEase, KuGou, QQ Music, Musixmatch, and optional `syncedlyrics` providers
- Built with `winrt` / `winsdk`, `musicxmatch-api`, `pystray`, and `Pillow`

## ⭐ Support

If you find this project useful, please consider giving it a star on GitHub!

</details>