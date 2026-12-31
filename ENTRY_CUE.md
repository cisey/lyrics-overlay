# Söz giriş göstergesi / Lyrics entry cue

Settings > Lyrics entry cue: Filling line (default), Three dots, 3-2-1 countdown or Off. The selection is saved locally with the existing appearance settings. No new audio, service, network request, permission or dependency.

The cue appears during the final three seconds before the first nonempty, verified synchronized line, after an explicit blank marker, or after a start-to-start gap of at least eight seconds. A long interval is a heuristic for an upcoming line, not a guarantee of instrumental silence. Estimated/unsynced or unverified lyrics, manual browsing, absent media and Off show none. The existing playback clock and offset are used, so pause freezes the cue and seek/offset recalculate it. Normal adjacent lyric lines do not get a cue. The cue uses the active theme color and, for transparent backgrounds, a contrast outline.

The pilot is based on the current Python main application; the separate experimental Rust branch remains unchanged. Automated fixtures use original placeholder text and synthetic timing only; they do not play audio or retrieve songs.

## Verification

`python -m unittest discover -s tests -v`

Windows additionally exercises the real Tk entry point and settings menu using an isolated profile, synthetic timestamps and disabled network/polling. Physical listening/real media acceptance is separate.


For the three reproducible own-window images on Windows (optional): set LYRICS_ENTRY_CUE_SCREENSHOTS to the existing local screenshots directory and run the test suite. The capture checks that the window belongs to the test process. No media polling, lyrics fetching or personal desktop capture.

### Physical Windows Chrome playback check (31 December 2026)

The pilot used the real Windows media session reported by Chrome while playing a local original 36-second audio fixture (synthetic speech with exact entry timestamps). No commercial music, external lyrics provider, account data or network requests were used. The filling cue appeared at playback 7.036 s for a 10.000 s target and was removed at 10.091 s; a seek to 28.666 s triggered the 29 s cue. Five paused observations stayed at 28.666 s, and resume removed the cue when the target arrived. The browser reported 36.00/36.00 at completion. All three visual modes and Off were exercised separately in the real Tk acceptance test. This validates the media-clock integration, not every third-party lyrics provider or song.
