import importlib.machinery
import importlib.util
import json
import os
import sys
import tempfile
import threading
import time
import unittest
from unittest import mock

REPO_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
MOD_PATH = os.path.join(REPO_DIR, "lyrics_overlay.pyw")


def load_module():
    loader = importlib.machinery.SourceFileLoader("lyrics_overlay", MOD_PATH)
    spec = importlib.util.spec_from_loader("lyrics_overlay", loader)
    mod = importlib.util.module_from_spec(spec)
    loader.exec_module(mod)
    return mod


lo = load_module()


class TestTextHelpers(unittest.TestCase):
    def test_norm_tokens_turkish_and_accents(self):
        self.assertEqual(lo.norm_tokens("Işıklar İçinde Café"), ["isiklar", "icinde", "cafe"])
        self.assertEqual(lo.norm_tokens("Şarkı Sözleri 2026"), ["sarki", "sozleri", "2026"])

    def test_clean_title_pipes_and_junk(self):
        self.assertEqual(lo.clean_title("Macklemore - Can't Hold Us (feat. Ray Dalton) [Official Video]"),
                         "Macklemore - Can't Hold Us")
        self.assertEqual(lo.clean_title("Artist - Song | Official Video"), "Artist - Song")
        self.assertEqual(lo.clean_title("Cool Music Channel | Artist - Song Title"), "Artist - Song Title")
        self.assertEqual(lo.clean_title("Official Audio | Midnight Sky"), "Midnight Sky")
        self.assertEqual(lo.clean_title("Duman - Senden Daha Güzel (Resmi Klip) Şarkı Sözleri"),
                         "Duman - Senden Daha Güzel")

    def test_guess_pairs_and_scoring(self):
        pairs = lo.guess_pairs("Daft Punk - Instant Crush (Official Video)", "Daft PunkVEVO")
        self.assertIn(("Daft Punk", "Instant Crush"), pairs)
        t_tokens = lo.norm_tokens("To Glory")
        self.assertGreater(lo.title_score(t_tokens, "To Glory"),
                           lo.title_score(t_tokens, "The Road to Glory"))
        self.assertTrue(lo.artist_ok(lo.norm_tokens("Daft Punk"), "Daft Punk", "Instant Crush"))
        self.assertFalse(lo.artist_ok(lo.norm_tokens("Daft Punk"), "Coldplay", "Yellow"))
        self.assertGreater(
            lo.pair_sim(lo.norm_tokens("Daft Punk"), lo.norm_tokens("Instant Crush"),
                        "Instant Crush", "Daft Punk"),
            lo.pair_sim(lo.norm_tokens("Daft Punk"), lo.norm_tokens("Instant Crush"),
                        "Instant Crush", "Other Artist"),
        )


class TestLyricsParsing(unittest.TestCase):
    def test_parse_lrc_standard_and_multitag(self):
        lrc = (
            "[00:10.00]Line two\n"
            "[00:05.00][00:20.00]Chorus\n"
            "[00:01.00]Producer: Someone\n"
        )
        times, lines = lo.parse_lrc(lrc)
        self.assertEqual(times, [5.0, 10.0, 20.0])
        self.assertEqual(lines, ["Chorus", "Line two", "Chorus"])

    def test_parse_lrc_offsets_and_credits(self):
        lrc_pos = "[offset:+500]\n[00:00.20]Too early\n[00:02.00]Second\n"
        times, lines = lo.parse_lrc(lrc_pos)
        self.assertEqual(times, [0.0, 1.5])
        self.assertEqual(lines, ["Too early", "Second"])

        lrc_neg = "[offset:-500]\n[00:01.00]Delayed\n"
        times, lines = lo.parse_lrc(lrc_neg)
        self.assertEqual(times, [1.5])

        lrc_unsigned = "[OFFSET: 500]\n[00:03.00]Shifted\n[00:00.50]作词：张三\n"
        times, lines = lo.parse_lrc(lrc_unsigned)
        self.assertEqual(times, [2.5])
        self.assertEqual(lines, ["Shifted"])

    def test_parse_any_synced_json_and_fallback(self):
        mxm_json = json.dumps([
            {"text": "Written by: Test", "time": {"total": 1.0}},
            {"text": "Broken", "time": {}},
            {"text": "Second line", "time": {"total": 12.5}},
            {"text": "First line", "time": {"total": 5.0}},
        ])
        times, lines = lo.parse_any_synced(mxm_json)
        self.assertEqual(times, [5.0, 12.5])
        self.assertEqual(lines, ["First line", "Second line"])

        times2, lines2 = lo.parse_any_synced("[00:04.00]Plain LRC\n")
        self.assertEqual(times2, [4.0])
        self.assertEqual(lines2, ["Plain LRC"])


class TestCandidateSelectionAndIndex(unittest.TestCase):
    def _cand(self, source, sim=0.9, dur=200.0, synced=True, verified=True):
        times = [1.0, 2.0, 3.0] if synced else []
        lines = ["a", "b", "c"] if synced else []
        plain = [] if synced else ["a", "b", "c", "d"]
        return lo.Cand(source, "Song", "Artist", dur, sim, times, lines, plain, verified)

    def test_choose_rank_and_build_alts(self):
        plain = self._cand("Genius", sim=0.8, dur=200.0, synced=False, verified=False)
        unverified_synced = self._cand("Megalobiz", sim=0.5, dur=0.0, synced=True, verified=False)
        exact = self._cand("LRCLIB", sim=0.95, dur=202.0, synced=True, verified=True)
        chosen, note = lo.choose([plain, unverified_synced, exact], 200.0, manual=False)
        self.assertEqual(chosen.source, "LRCLIB")
        self.assertEqual(note, "")

        alts = lo.build_alts(chosen, [plain, unverified_synced, exact], 200.0, manual=False)
        self.assertEqual([c.source for c, _ in alts], ["LRCLIB", "Megalobiz", "Genius"])
        self.assertLess(lo.rank_key(exact, 200.0, False), lo.rank_key(plain, 200.0, False))

    def test_clamped_index(self):
        times = [10.0, 20.0, 30.0]
        self.assertEqual(lo.clamped_index(times, 5.0, 0), -1)
        self.assertEqual(lo.clamped_index(times, 5.0, -5), -1)
        self.assertEqual(lo.clamped_index(times, 15.0, 0), 0)
        self.assertEqual(lo.clamped_index(times, 25.0, 10), 2)
        self.assertEqual(lo.clamped_index(times, 35.0, -1), 1)


class TestConcurrencyAndState(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.orig_settings_file = lo.SETTINGS_FILE
        self.orig_cache_file = lo.CACHE_FILE
        self.orig_log_file = lo.LOG_FILE
        lo.SETTINGS_FILE = os.path.join(self.tmp.name, "settings.json")
        lo.CACHE_FILE = os.path.join(self.tmp.name, "cache.json")
        lo.LOG_FILE = os.path.join(self.tmp.name, "app.log")
        with lo.cache_lock:
            lo._cache["data"] = None
        with lo.settings_lock:
            lo.settings.clear()
        with lo.lock:
            lo.state.update({
                "title": "", "artist": "", "duration": 0.0, "position": 0.0,
                "playing": False, "has_media": False,
                "lyrics_times": [], "lyrics_lines": [], "message": "Waiting for music...",
                "token": 0, "key": None, "offset": 0.0, "rec_duration": 0,
                "scroll_offset": 0, "scroll_time": 0.0, "source": "", "note": "",
                "alts": [], "alt_idx": 0, "deep_done": False, "deep_running": False,
                "manual": None, "from_cache": False,
            })

    def tearDown(self):
        lo.SETTINGS_FILE = self.orig_settings_file
        lo.CACHE_FILE = self.orig_cache_file
        lo.LOG_FILE = self.orig_log_file
        with lo.cache_lock:
            lo._cache["data"] = None
        self.tmp.cleanup()

    def test_search_all_thread_safety(self):
        exact = lo.Cand("NetEase", "Song", "Artist", 200.0, 0.95, [1.0, 2.0, 3.0], ["a", "b", "c"], [], True)
        slow_done = threading.Event()

        def slow_kugou(*args):
            time.sleep(0.15)
            slow_done.set()
            raise RuntimeError("late timeout")

        def slow_qq(*args):
            time.sleep(0.15)
            return [lo.Cand("QQ Music", "Song", "Artist", 200.0, 0.8, [1.0, 2.0, 3.0], ["x", "y", "z"], [], True)]

        with mock.patch.object(lo, "src_lrclib", return_value=[]), \
             mock.patch.object(lo, "src_netease", return_value=[exact]), \
             mock.patch.object(lo, "src_kugou", side_effect=slow_kugou), \
             mock.patch.object(lo, "src_qqmusic", side_effect=slow_qq), \
             mock.patch.object(lo, "MUSIXMATCH_AVAILABLE", False), \
             mock.patch.object(lo, "EXTRA_AVAILABLE", False):
            cands, errors, counts, q0 = lo.search_all("Song", "Artist", 200.0, None)
        slow_done.wait(timeout=1.0)
        self.assertTrue(any(c.source == "NetEase" for c in cands))
        self.assertIsInstance(errors, dict)
        self.assertIsInstance(counts, dict)
        self.assertTrue(q0)

    def test_next_result_preserves_manual_and_dedups_deep_search(self):
        alt1 = lo.Cand("LRCLIB", "Manual Song", "Artist", 180.0, 0.9, [1.0, 2.0, 3.0], ["1", "2", "3"], [], True)
        alt2 = lo.Cand("NetEase", "Manual Song", "Artist", 180.0, 0.85, [1.0, 2.0, 3.0], ["a", "b", "c"], [], True)

        with lo.lock:
            lo.state["token"] = 5
            lo.state["title"] = ""
            lo.state["artist"] = ""
            lo.state["duration"] = 0.0
            lo.state["manual"] = "Manual Song"
            lo.state["alts"] = [(alt1, "")]
            lo.state["alt_idx"] = 0

        started = threading.Event()
        release = threading.Event()
        seen_manuals = []

        def fake_search(title, artist, duration, manual, deep=False):
            seen_manuals.append(manual)
            started.set()
            release.wait(timeout=2.0)
            return [alt2], {}, {"NetEase": 1}, manual or ""

        with mock.patch.object(lo, "search_all", side_effect=fake_search):
            lo.next_result()
            self.assertTrue(started.wait(timeout=1.0))
            lo.next_result()  # rapid second click while deep_running=True must be ignored
            release.set()
            deadline = time.monotonic() + 2.0
            while time.monotonic() < deadline:
                with lo.lock:
                    if lo.state["deep_done"]:
                        break
                time.sleep(0.02)

        self.assertEqual(seen_manuals, ["Manual Song"])
        with lo.lock:
            self.assertTrue(lo.state["deep_done"])
            self.assertFalse(lo.state["deep_running"])
            self.assertEqual(lo.state["source"], "NetEase")

    def test_new_song_duration_cap_and_force_override(self):
        with mock.patch.object(lo, "fetch_lyrics") as mocked_fetch:
            lo.new_song("Long Symphony", "Artist", 750.0, manual=None, force=False)
            time.sleep(0.05)
            mocked_fetch.assert_not_called()
            with lo.lock:
                self.assertIn("too long", lo.state["message"])

            lo.new_song("Long Symphony", "Artist", 750.0, manual=None, force=True)
            deadline = time.monotonic() + 1.0
            while time.monotonic() < deadline and mocked_fetch.call_count == 0:
                time.sleep(0.02)
            self.assertEqual(mocked_fetch.call_count, 1)

    def test_atomic_settings_and_cache_roundtrip(self):
        lo.save_settings({"theme": "neon", "opacity": 80})
        self.assertFalse(os.path.exists(lo.SETTINGS_FILE + ".tmp"))
        with open(lo.SETTINGS_FILE, "r", encoding="utf-8") as f:
            self.assertEqual(json.load(f), {"theme": "neon", "opacity": 80})

        cand = lo.Cand("LRCLIB", "Track", "Artist", 200.0, 0.95, [1.0, 2.0, 3.0], ["l1", "l2", "l3"], [], True)
        lo.cache_put("Track", "Artist", cand)
        self.assertFalse(os.path.exists(lo.CACHE_FILE + ".tmp"))
        got = lo.cache_get("Track", "Artist", 205.0)
        self.assertIsNotNone(got)
        self.assertEqual(got.lines, ["l1", "l2", "l3"])
        self.assertIsNone(lo.cache_get("Track", "Artist", 300.0))


if __name__ == "__main__":
    unittest.main()
