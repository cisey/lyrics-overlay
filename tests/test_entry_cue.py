import json
import math
import os
import tempfile
import time
import unittest
from pathlib import Path
from unittest import mock

from test_core import lo


class EntryCueTests(unittest.TestCase):
    times = [10.0, 14.0, 29.0, 33.0]
    lines = ["Sample A", "Sample B", "Sample C", "Sample D"]

    def cue(self, pos, **kwargs):
        return lo.entry_cue(self.times, self.lines, pos, **{"synced": True, **kwargs})

    def test_defaults_and_modes(self):
        for value in (None, "", 5, ["line"], "unknown"):
            self.assertEqual(lo.entry_cue_mode(value), "line")
        for mode in lo.ENTRY_CUE_MODES:
            self.assertEqual(lo.entry_cue_mode(mode), mode)
        self.assertIsNone(self.cue(8, mode="off"))
        for mode in ("line", "dots", "countdown"):
            self.assertEqual(self.cue(8, mode=mode), self.cue(8))

    def test_first_line_boundaries(self):
        self.assertIsNone(self.cue(6.999))
        self.assertEqual(self.cue(7), (0, 0.0, 3))
        self.assertAlmostEqual(self.cue(8)[1], 1 / 3)
        self.assertEqual(self.cue(9.999)[2], 1)
        self.assertIsNone(self.cue(10))

    def test_long_gap_and_normal_transition(self):
        self.assertIsNone(self.cue(12))
        self.assertEqual(self.cue(26), (2, 0.0, 3))
        self.assertEqual(self.cue(28)[2], 1)
        self.assertIsNone(self.cue(29))
        self.assertIsNone(self.cue(31))
        self.assertIsNone(self.cue(34))

    def test_explicit_blank_marker(self):
        cue = lo.entry_cue([5, 7, 11], ["A", "", "B"], 9, synced=True)
        self.assertEqual(cue[0], 2)
        self.assertIsNone(lo.entry_cue([5, 7], ["A", ""], 6, synced=True))
        self.assertEqual(lo.entry_cue([1, 10], ["", "A"], 8, synced=True)[0], 1)

    def test_invalid_nonplaying_display_and_manual_scroll(self):
        for flag in ({"synced": False}, {"scroll": 1}, {"scroll": -1}, {"has_media": False}):
            self.assertIsNone(self.cue(8, **flag))
        self.assertIsNone(self.cue(math.nan))
        self.assertIsNone(lo.entry_cue([10], [], 8, synced=True))
        self.assertIsNone(lo.entry_cue([], [], 8, synced=True))

    def test_pause_seek_offset(self):
        state = {"position": 8.0, "pos_time": time.monotonic() - 3, "playing": False}
        self.assertEqual(self.cue(lo.song_clock(state)), self.cue(8))
        state["position"] = 27
        self.assertEqual(self.cue(lo.song_clock(state))[0], 2)
        self.assertEqual(self.cue(lo.song_clock(state) + 1)[2], 1)
        state["position"] = 3
        self.assertIsNone(self.cue(lo.song_clock(state)))

    def test_set_lyrics_keeps_real_timing_distinct(self):
        original = dict(lo.state)
        try:
            for timings, verified, expected in ((self.times, True, True),
                                                 ([], True, False),
                                                 (self.times, False, False)):
                cand = lo.Cand("fixture", "Silent test", "Fixture", 36, 100,
                               timings, self.lines if timings else [], self.lines, verified)
                lo.set_lyrics(cand, "", 36)
                self.assertEqual(lo.state["lyrics_synced"], expected)
        finally:
            lo.state.clear()
            lo.state.update(original)


@unittest.skipUnless(os.name == "nt", "Windows-only real Tk entry-point check")
class EntryCueNativeTest(unittest.TestCase):
    def test_real_canvas_and_menu(self):
        import tkinter as tk
        import types
        # Test the existing main() and actual Tk widgets, but prevent media polling,
        # tray threads, provider requests and writes to the user's profile.
        old_state = dict(lo.state)
        real_tk = tk.Tk
        errors = []
        current_menu = []
        cfg = {"theme": "dark", "font_size": 17, "width": 480, "height": 340,
               "opacity": 100, "autohide": True, "x": 60, "y": 60}
        def capture_popup(menu, *args, **kwargs):
            current_menu[:] = [menu]
        no_threads = types.SimpleNamespace(Thread=lambda *a, **k: types.SimpleNamespace(start=lambda: None))
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "settings.json"
            lo.state.update(title="Silent UI fixture", artist="Fixture", duration=36,
                            position=8.5, pos_time=time.monotonic(), playing=False,
                            has_media=True, lyrics_times=[10, 14, 29, 33],
                            lyrics_lines=["Sample A", "Sample B", "Sample C", "Sample D"],
                            lyrics_synced=True, scroll_offset=0, note="", source="")
            tests = []
            def new_root(*args, **kwargs):
                root = real_tk(*args, **kwargs)
                def step():
                    try:
                        if not tests:
                            root.destroy()
                            return
                        tests.pop(0)()
                        root.after(170, step)
                    except Exception as e:
                        errors.append(e)
                        root.destroy()
                def widgets(w):
                    yield w
                    for child in w.winfo_children():
                        yield from widgets(child)
                def canvas():
                    return next(w for w in widgets(root) if isinstance(w, tk.Canvas))
                def check(mode, expected, text=None):
                    c = canvas()
                    ids = c.find_withtag("entry-cue")
                    self.assertEqual([c.type(i) for i in ids], expected, mode)
                    if text is not None:
                        self.assertEqual(c.itemcget(ids[-1], "text"), text)
                    capture = os.environ.get("LYRICS_ENTRY_CUE_SCREENSHOTS")
                    names = {"default line":"entry-cue-line.png", "dots":"entry-cue-dots.png",
                             "countdown":"entry-cue-countdown.png"}
                    if capture and mode in names:
                        # Capture only this process's own synthetic test window.
                        import ctypes
                        from PIL import ImageGrab
                        root.update_idletasks()
                        u = ctypes.windll.user32
                        u.GetAncestor.argtypes = [ctypes.c_void_p, ctypes.c_uint]
                        u.GetAncestor.restype = ctypes.c_void_p
                        u.GetWindowThreadProcessId.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_ulong)]
                        u.GetWindowThreadProcessId.restype = ctypes.c_ulong
                        hwnd = u.GetAncestor(root.winfo_id(), 2)
                        pid = ctypes.c_ulong()
                        u.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
                        self.assertEqual(pid.value, os.getpid())
                        img = ImageGrab.grab(window=hwnd).convert("RGB")
                        self.assertGreaterEqual(img.width, 300)
                        self.assertGreaterEqual(img.height, 220)
                        self.assertGreater(len(img.getcolors(img.width * img.height)), 20)
                        img.save(Path(capture) / names[mode])
                def select(label):
                    # Invoke actual app's settings menu and selected submenu command.
                    canvas().event_generate("<Button-3>", x=15, y=15)
                    self.assertTrue(current_menu, "Settings menu was not opened")
                    m = current_menu[0]
                    idx = next(i for i in range(m.index("end")+1)
                               if m.type(i) == "cascade" and m.entrycget(i,"label")=="Lyrics entry cue")
                    sub = root.nametowidget(m.entrycget(idx,"menu"))
                    match = next(i for i in range(sub.index("end")+1)
                                 if sub.entrycget(i,"label").endswith(label))
                    sub.invoke(match)
                def choose_theme(label):
                    canvas().event_generate("<Button-3>", x=15, y=15)
                    m=current_menu[0]
                    idx=next(i for i in range(m.index("end")+1)
                             if m.type(i)=="cascade" and m.entrycget(i,"label")=="Theme")
                    sub=root.nametowidget(m.entrycget(idx,"menu"))
                    match=next(i for i in range(sub.index("end")+1)
                               if sub.entrycget(i,"label").endswith(label))
                    sub.invoke(match)
                def toggle_transparent():
                    canvas().event_generate("<Button-3>", x=15, y=15)
                    m=current_menu[0]
                    idx=next(i for i in range(m.index("end")+1)
                             if m.type(i)=="command" and m.entrycget(i,"label").endswith("Transparent background"))
                    m.invoke(idx)
                def set_position(value, **kwargs):
                    lo.state.update(position=value, pos_time=time.monotonic(), **kwargs)
                def assert_saved(value):
                    self.assertEqual(json.loads(path.read_text(encoding="utf-8"))["entry_cue"], value)
                tests.extend([
                    lambda: check("default line", ["line", "line", "line"]),
                    lambda: select("Three dots"),
                    lambda: check("dots", ["oval"]*3),
                    lambda: assert_saved("dots"),
                    lambda: select("3-2-1 countdown"),
                    lambda: check("countdown", ["text"]*5, "2"),
                    lambda: set_position(28.2),
                    lambda: check("seek count", ["text"]*5, "1"),
                    lambda: select("Off"),
                    lambda: check("off", []),
                    lambda: assert_saved("off"),
                    lambda: select("Filling line"),
                    lambda: check("line restored", ["line"]*3),
                    lambda: set_position(28.2, lyrics_synced=False),
                    lambda: check("unsynced", []),
                    lambda: set_position(28.2, lyrics_synced=True, scroll_offset=1,
                                         scroll_time=time.monotonic()),
                    lambda: check("manual browse", []),
                    lambda: set_position(28.2, scroll_offset=0),
                    lambda: check("back in sync", ["line"]*3),
                    lambda: choose_theme("Light"),
                    lambda: check("light theme", ["line"]*3),
                    lambda: toggle_transparent(),
                    lambda: check("transparent theme", ["line"]*3),
                    lambda: toggle_transparent(),
                    lambda: set_position(29.0),
                    lambda: check("arrival", []),
                ])
                root.after(500, step)
                return root
            try:
                with mock.patch.object(lo, "acquire_single_instance", return_value=True), \
                     mock.patch.object(lo, "threading", no_threads), \
                     mock.patch.object(lo, "settings", cfg), \
                     mock.patch.object(lo, "SETTINGS_FILE", str(path)), \
                     mock.patch.object(lo, "LOG_FILE", str(Path(directory) / "app.log")), \
                     mock.patch.object(lo, "CACHE_FILE", str(Path(directory) / "cache.json")), \
                     mock.patch.object(lo, "new_song", side_effect=AssertionError("network search disallowed")), \
                     mock.patch.object(tk, "Tk", new_root), \
                     mock.patch.object(tk.Menu, "tk_popup", capture_popup):
                    lo.main()
                if errors:
                    raise errors[0]
                self.assertFalse(tests, "native test exited prematurely")
            finally:
                lo.state.clear()
                lo.state.update(old_state)


if __name__ == "__main__":
    unittest.main()
